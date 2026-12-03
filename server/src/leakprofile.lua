local L = __lemni_leakprofiler or {}
__lemni_leakprofiler = L
local pairs, type, tostring, pcall, getinfo, format = pairs, type, tostring, pcall, debug.getinfo, string.format
local E = __lemni_int and __lemni_int.E
local CACHE = {}

local function addon_of(src)
	if type(src) ~= "string" then return "?" end
	if src:sub(1, 1) == "@" then src = src:sub(2) end
	local a = src:match("^addons/([^/]+)/")
	if a then return "addon " .. a end
	local g = src:match("^gamemodes/([^/]+)/")
	if g then return "gamemode " .. g end
	local c = CACHE[src]
	if c == nil then
		local ok, n = pcall(E and E.addon_of or function() return nil end, src)
		if ok and type(n) == "string" then n = n:match("([^/\\]+)%.[gG][mM][aA]$") or n end
		c = (ok and n) and ("addon " .. n) or (src:sub(1, 4) == "lua/" and "lua (base and loose files)" or "engine")
		CACHE[src] = c
	end
	return c
end

local function fn_addon(f)
	local ok, i = pcall(getinfo, f, "S")
	if not ok or not i then return "?" end
	return addon_of(i.source)
end

local function caller_addon()
	for l = 3, 16 do
		local ok, i = pcall(getinfo, l, "S")
		if not ok or not i then break end
		if i.what ~= "C" and type(i.source) == "string" and i.source:sub(1, 6) ~= "=lemni" then
			local src = i.source:sub(1, 1) == "@" and i.source:sub(2) or i.source
			if src:sub(1, 13) ~= "lua/includes/" then return addon_of(i.source) end
		end
	end
	return "engine"
end

local function inc(t, k, n) t[k] = (t[k] or 0) + (n or 1) end

local function count_table(t, cap)
	local n = 0
	for _ in pairs(t) do
		n = n + 1
		if n >= cap then break end
	end
	return n
end

local function sample()
	local s = { t = SysTime(), mem = collectgarbage("count"), ents = {}, hooks = {}, timers = {}, nets = {}, globals = {} }
	for e, a in pairs(L.creator) do
		if IsValid(e) then inc(s.ents, a) end
	end
	for _, e in ipairs(ents.GetAll()) do
		if L.creator[e] == nil then inc(s.ents, "map and engine") end
	end
	local ht = hook.GetTable and hook.GetTable() or {}
	for _, list in pairs(ht) do
		if type(list) == "table" then
			for _, f in pairs(list) do if type(f) == "function" then inc(s.hooks, fn_addon(f)) end end
		end
	end
	for name, a in pairs(L.timers) do
		if timer.Exists(name) then inc(s.timers, a) else L.timers[name] = nil end
	end
	inc(s.timers, "(timer.Simple pending)", L.simple_pending)
	if net and type(net.Receivers) == "table" then
		for _, f in pairs(net.Receivers) do if type(f) == "function" then inc(s.nets, fn_addon(f)) end end
	end
	for k, v in pairs(_G) do
		if type(v) == "table" and type(k) == "string" and v ~= _G and k:sub(1, 7) ~= "__lemni" then
			s.globals[k] = count_table(v, 1000000)
		end
	end
	L.samples[#L.samples + 1] = s
	if #L.samples > 2000 then table.remove(L.samples, 2) end
end

local function start(interval)
	if L.on then return "lemni_leakprofile: already running." end
	L.on = true
	L.samples = {}
	L.creator = setmetatable({}, { __mode = "k" })
	L.timers = {}
	L.simple_pending = 0
	L.interval = interval
	L.tcreate, L.tsimple = timer.Create, timer.Simple
	timer.Create = function(name, delay, reps, f, ...)
		if name ~= "__lemni_leakprofile" then L.timers[tostring(name)] = caller_addon() end
		return L.tcreate(name, delay, reps, f, ...)
	end
	timer.Simple = function(delay, f, ...)
		L.simple_pending = L.simple_pending + 1
		return L.tsimple(delay, function(...)
			L.simple_pending = math.max(L.simple_pending - 1, 0)
			if type(f) == "function" then return f(...) end
		end, ...)
	end
	hook.Add("OnEntityCreated", "__lemni_leakprofile", function(e) L.creator[e] = caller_addon() end)
	sample()
	L.tcreate("__lemni_leakprofile", interval, 0, sample)
	return format("lemni_leakprofile: on, sampling every %d s. Let the server run (ideally an hour or more with players), then lemni_leakprofile report or off.", interval)
end

local function growth(first, last, hours)
	local d = last - first
	return d, hours > 0 and d / hours or 0
end

local function section(lines, title, key, a, b, hours)
	local keys = {}
	for k in pairs(a[key]) do keys[k] = true end
	for k in pairs(b[key]) do keys[k] = true end
	local rows = {}
	for k in pairs(keys) do
		local x, y = a[key][k] or 0, b[key][k] or 0
		local d, ph = growth(x, y, hours)
		rows[#rows + 1] = { k, x, y, d, ph }
	end
	table.sort(rows, function(p, q) return p[4] > q[4] end)
	lines[#lines + 1] = ""
	lines[#lines + 1] = "== " .. title .. " =="
	lines[#lines + 1] = format("%10s %10s %10s %10s  %s", "first", "last", "change", "per hour", "owner")
	local shown = 0
	for _, r in ipairs(rows) do
		if shown >= 30 then break end
		if r[4] ~= 0 or shown < 10 then
			lines[#lines + 1] = format("%10d %10d %+10d %+10.1f  %s%s", r[2], r[3], r[4], r[5], r[1], r[4] > 0 and r[5] > 50 and "  <- growing" or "")
			shown = shown + 1
		end
	end
end

local function steady(key, k)
	local n, last, ups = #L.samples, nil, 0
	for i = 1, n do
		local v = L.samples[i][key][k] or 0
		if last and v > last then ups = ups + 1 end
		last = v
	end
	return n > 2 and ups >= (n - 1) * 0.7
end

local function report()
	if not L.on then return "lemni_leakprofile: not running (lemni_leakprofile on to start)." end
	sample()
	local a, b = L.samples[1], L.samples[#L.samples]
	local hours = (b.t - a.t) / 3600
	local lines = {}
	lines[#lines + 1] = "Lemni SRCDS leak profile"
	lines[#lines + 1] = format("%d samples over %.1f minutes. Lua memory %.1f MB -> %.1f MB (%+.1f MB per hour)", #L.samples, (b.t - a.t) / 60, a.mem / 1024, b.mem / 1024, hours > 0 and (b.mem - a.mem) / 1024 / hours or 0)
	lines[#lines + 1] = "Owners whose count keeps rising across samples are marked; short runs can show normal warm up growth."
	section(lines, "Entities alive by creating addon", "ents", a, b, hours)
	section(lines, "Hooks by addon", "hooks", a, b, hours)
	section(lines, "Named timers alive by addon", "timers", a, b, hours)
	section(lines, "Net receivers by addon", "nets", a, b, hours)
	section(lines, "Global tables (entries)", "globals", a, b, hours)
	local flagged = {}
	for _, key in ipairs({ "ents", "hooks", "timers", "globals" }) do
		for k, v in pairs(b[key]) do
			if v > (a[key][k] or 0) and steady(key, k) then flagged[#flagged + 1] = key .. ": " .. k .. " (" .. (a[key][k] or 0) .. " -> " .. v .. ")" end
		end
	end
	lines[#lines + 1] = ""
	lines[#lines + 1] = "== Steadily growing =="
	if #flagged == 0 then lines[#lines + 1] = "nothing grows steadily" end
	for _, f in ipairs(flagged) do lines[#lines + 1] = f end
	return table.concat(lines, "\n")
end

local function stop()
	timer.Remove("__lemni_leakprofile")
	if L.tcreate then timer.Create, timer.Simple = L.tcreate, L.tsimple end
	hook.Remove("OnEntityCreated", "__lemni_leakprofile")
	L.on = false
end

return function(arg)
	local a, n = string.match(string.lower(tostring(arg or "")), "^(%S*)%s*(%d*)")
	if a == "on" or a == "1" or a == "start" then return start(math.Clamp(tonumber(n) or 30, 5, 600)), false end
	if a == "off" or a == "0" or a == "stop" then
		if not L.on then return "lemni_leakprofile: not running.", false end
		local text = report()
		stop()
		return text, true
	end
	if a == "report" then
		if not L.on then return "lemni_leakprofile: not running (lemni_leakprofile on to start).", false end
		return report(), true
	end
	if a == "reset" then
		if not L.on then return "lemni_leakprofile: not running.", false end
		L.samples = {}
		sample()
		return "lemni_leakprofile: samples reset.", false
	end
	return "lemni_leakprofile is " .. (L.on and "on" or "off") .. ". Usage: lemni_leakprofile on [seconds between samples] | off | report | reset", false
end
