local P = __lemni_profiler or {}
__lemni_profiler = P
local SysTime, pairs, type, rawget, rawset, isfunction = SysTime, pairs, type, rawget, rawset, isfunction
local getinfo = debug.getinfo

local function origin(f)
	local ok, i = pcall(getinfo, f, "S")
	if not ok or not i then return "?", "?" end
	local src = i.source or "?"
	if src:sub(1, 1) == "@" then src = src:sub(2) end
	local where = src .. ":" .. tostring(i.linedefined or 0)
	local a = src:match("^addons/([^/]+)/")
	if a then return "addon " .. a, where end
	local g = src:match("^gamemodes/([^/]+)/")
	if g then return "gamemode " .. g, where end
	if src:sub(1, 4) == "lua/" then return "lua (base and loose files)", where end
	return "engine", where
end

local function stat(cat, key, f)
	local c = P.stats[cat]
	local s = c[key]
	if not s then
		local addon, where = origin(f)
		s = { n = 0, t = 0, m = 0, addon = addon, where = where }
		c[key] = s
	end
	return s
end

local function finish(s, t0, ...)
	local d = SysTime() - t0
	s.n = s.n + 1
	s.t = s.t + d
	if d > s.m then s.m = d end
	return ...
end

local function wrap(cat, key, f)
	local s = stat(cat, key, f)
	local w = function(...)
		local t0 = SysTime()
		return finish(s, t0, f(...))
	end
	P.orig[w] = f
	return w
end

local function hook_priority(event, id)
	local ut = hook.GetULibTable and hook.GetULibTable()
	if not ut or not ut[event] then return nil end
	for pr, t in pairs(ut[event]) do
		if type(t) == "table" and t[id] ~= nil then return pr end
	end
	return nil
end

local function wrap_hook(event, id, f)
	if P.orig[f] then return f end
	local key = tostring(event) .. " / " .. tostring(id)
	return wrap("hook", key, f)
end

local function wrap_ent(e)
	local t = e.GetTable and e:GetTable()
	if type(t) ~= "table" then return end
	local f = rawget(t, "Think")
	if type(f) ~= "function" or P.orig[f] then return end
	local cls = e:GetClass()
	local s1 = stat("entclass", cls, f)
	local s2 = stat("entity", cls .. " [" .. e:EntIndex() .. "]", f)
	local w = function(...)
		local t0 = SysTime()
		local function done(...)
			local d = SysTime() - t0
			s1.n = s1.n + 1 s1.t = s1.t + d if d > s1.m then s1.m = d end
			s2.n = s2.n + 1 s2.t = s2.t + d if d > s2.m then s2.m = d end
			return ...
		end
		return done(f(...))
	end
	P.orig[w] = f
	P.ents[e] = w
	rawset(t, "Think", w)
end

local function start()
	if P.on then return "lemni_profile: already on (lemni_profile off to stop and print the report)." end
	P.on = true
	P.t0 = SysTime()
	P.stats = { hook = {}, timer = {}, entclass = {}, entity = {}, net = {} }
	P.orig = setmetatable({}, { __mode = "k" })
	P.ents = setmetatable({}, { __mode = "k" })
	P.hooks = {}
	local n = 0
	for event, t in pairs(hook.GetTable()) do
		for id, f in pairs(t) do
			if isfunction(f) then
				local pr = hook_priority(event, id)
				local w = wrap_hook(event, id, f)
				P.hooks[#P.hooks + 1] = { event, id, w, f, pr }
				hook.Add(event, id, w, pr)
				n = n + 1
			end
		end
	end
	P.hook_add = hook.Add
	hook.Add = function(event, id, f, ...)
		if P.on and isfunction(f) and event ~= nil and id ~= nil then
			local w = wrap_hook(event, id, f)
			P.hooks[#P.hooks + 1] = { event, id, w, f, ... }
			return P.hook_add(event, id, w, ...)
		end
		return P.hook_add(event, id, f, ...)
	end
	local fns, ids = nil, nil
	if __lemni_timer_tables then fns, ids = __lemni_timer_tables() end
	P.fns = fns
	if fns then
		local names = {}
		if ids then for id, o in pairs(ids) do names[o] = id end end
		for o, f in pairs(fns) do
			if isfunction(f) and not P.orig[f] then
				local _, where = origin(f)
				fns[o] = wrap("timer", names[o] and ("timer " .. tostring(names[o])) or ("timer.Simple " .. where), f)
			end
		end
	end
	P.tcreate, P.tsimple = timer.Create, timer.Simple
	timer.Create = function(id, delay, reps, f, ...)
		if P.on and isfunction(f) then f = wrap("timer", "timer " .. tostring(id), f) end
		return P.tcreate(id, delay, reps, f, ...)
	end
	timer.Simple = function(delay, f, ...)
		if P.on and isfunction(f) then
			local _, where = origin(f)
			f = wrap("timer", "timer.Simple " .. where, f)
		end
		return P.tsimple(delay, f, ...)
	end
	P.nets = {}
	if net and type(net.Receivers) == "table" then
		for name, f in pairs(net.Receivers) do
			if isfunction(f) and not P.orig[f] then
				local w = wrap("net", tostring(name), f)
				net.Receivers[name] = w
				P.nets[name] = w
			end
		end
	end
	P.receive = net and net.Receive
	if P.receive then
		net.Receive = function(name, f, ...)
			if P.on and isfunction(f) and type(name) == "string" then
				local w = wrap("net", name:lower(), f)
				P.nets[name:lower()] = w
				return P.receive(name, w, ...)
			end
			return P.receive(name, f, ...)
		end
	end
	for _, e in ipairs(ents.GetAll()) do wrap_ent(e) end
	P.hook_add("OnEntityCreated", "__lemni_profile", function(e)
		timer.Simple(0, function() if P.on and IsValid(e) then wrap_ent(e) end end)
	end)
	return "lemni_profile: on (" .. n .. " hooks, " .. table.Count(P.nets) .. " net receivers, entity thinks and timers). Run lemni_profile off to stop and print the report."
end

local function ms(x) return string.format("%.3f", x * 1000) end

local function section(lines, title, cat, total, limit)
	local list = {}
	for k, s in pairs(P.stats[cat]) do if s.n > 0 then list[#list + 1] = { k, s } end end
	if #list == 0 then return end
	table.sort(list, function(a, b) return a[2].t > b[2].t end)
	lines[#lines + 1] = ""
	lines[#lines + 1] = "== " .. title .. " (" .. #list .. ") =="
	lines[#lines + 1] = string.format("%10s %9s %10s %9s %6s  %s", "total ms", "calls", "avg us", "max ms", "%", "name  [addon, source]")
	for i = 1, math.min(limit, #list) do
		local k, s = list[i][1], list[i][2]
		lines[#lines + 1] = string.format("%10s %9d %10.1f %9s %5.1f%%  %s  [%s, %s]", ms(s.t), s.n, s.t / s.n * 1e6, ms(s.m), total > 0 and s.t / total * 100 or 0, k, s.addon, s.where)
	end
end

local function report()
	local wall = SysTime() - (P.t0 or SysTime())
	local total = 0
	for _, cat in ipairs({ "hook", "timer", "entclass", "net" }) do
		for _, s in pairs(P.stats[cat]) do total = total + s.t end
	end
	local addons = {}
	for _, cat in ipairs({ "hook", "timer", "entclass", "net" }) do
		for _, s in pairs(P.stats[cat]) do
			local a = addons[s.addon] or { t = 0, n = 0 }
			a.t = a.t + s.t
			a.n = a.n + s.n
			addons[s.addon] = a
		end
	end
	local lines = {}
	lines[#lines + 1] = "Lemni SRCDS Lua profile"
	lines[#lines + 1] = string.format("Duration %.1f s, profiled Lua time %s ms (%.2f%% of one core)", wall, ms(total), wall > 0 and total / wall * 100 or 0)
	local al = {}
	for k, a in pairs(addons) do if a.n > 0 then al[#al + 1] = { k, a } end end
	table.sort(al, function(a, b) return a[2].t > b[2].t end)
	lines[#lines + 1] = ""
	lines[#lines + 1] = "== Addons =="
	lines[#lines + 1] = string.format("%10s %9s %6s  %s", "total ms", "calls", "%", "addon")
	for i = 1, math.min(40, #al) do
		local k, a = al[i][1], al[i][2]
		lines[#lines + 1] = string.format("%10s %9d %5.1f%%  %s", ms(a.t), a.n, total > 0 and a.t / total * 100 or 0, k)
	end
	section(lines, "Hooks", "hook", total, 40)
	section(lines, "Timers", "timer", total, 30)
	section(lines, "Entity Think by class", "entclass", total, 30)
	section(lines, "Entity Think by entity", "entity", total, 30)
	section(lines, "Net receivers", "net", total, 30)
	return table.concat(lines, "\n")
end

local function stop()
	if not P.on then return "lemni_profile: not running (lemni_profile on to start)." end
	local text = report()
	P.on = false
	hook.Add = P.hook_add
	hook.Remove("OnEntityCreated", "__lemni_profile")
	local ht = hook.GetTable()
	for _, h in ipairs(P.hooks) do
		local event, id, w, f = h[1], h[2], h[3], h[4]
		if ht[event] and ht[event][id] == w then
			hook.Add(event, id, f, hook_priority(event, id))
		end
	end
	timer.Create, timer.Simple = P.tcreate, P.tsimple
	if P.fns then
		for o, f in pairs(P.fns) do
			local orig = P.orig[f]
			if orig then P.fns[o] = orig end
		end
	end
	if P.receive then net.Receive = P.receive end
	if net and type(net.Receivers) == "table" then
		for name, w in pairs(P.nets) do
			if net.Receivers[name] == w then net.Receivers[name] = P.orig[w] end
		end
	end
	for e, w in pairs(P.ents) do
		if IsValid(e) then
			local t = e:GetTable()
			if type(t) == "table" and rawget(t, "Think") == w then rawset(t, "Think", P.orig[w]) end
		end
	end
	P.hooks, P.nets, P.ents = {}, {}, setmetatable({}, { __mode = "k" })
	return text
end

return function(arg)
	arg = string.lower(tostring(arg or ""))
	if arg == "on" or arg == "1" or arg == "start" then return start(), false end
	if arg == "off" or arg == "0" or arg == "stop" then
		local was = P.on
		return stop(), was
	end
	if arg == "report" then
		if not P.on then return "lemni_profile: not running (lemni_profile on to start).", false end
		return report(), true
	end
	if arg == "reset" then
		if not P.on then return "lemni_profile: not running.", false end
		for _, c in pairs(P.stats) do for _, s in pairs(c) do s.n, s.t, s.m = 0, 0, 0 end end
		P.t0 = SysTime()
		return "lemni_profile: counters reset.", false
	end
	return "lemni_profile is " .. (P.on and "on" or "off") .. ". Usage: lemni_profile on | off | report | reset", false
end
