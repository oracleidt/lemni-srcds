local type, tostring, pcall, select, find, rev, sub, gsub, format = type, tostring, pcall, select, string.find, string.reverse, string.sub, string.gsub, string.format
local GCN = GetConVarNumber
local RAWGI = __lemni_dgetinfo or debug.getinfo
local function internal_caller()
	local ok, i = pcall(RAWGI, 3, "S")
	return ok and i and type(i.source) == "string" and i.source:sub(1, 6) == "=lemni"
end
local MODE = 0
pcall(function() MODE = GCN("backdoor_guard") or 0 end)

local RING, RSET, RN = {}, {}, 0
local MAXLEN = 1048576

local function taint(s, src)
	if type(s) ~= "string" or #s < 8 or #s > MAXLEN or RSET[s] then return end
	RN = RN % 256 + 1
	local old = RING[RN]
	if old then RSET[old] = nil end
	RING[RN] = s
	RSET[s] = src or true
end

local function tainted(code)
	if type(code) ~= "string" or #code < 8 then return nil end
	local x = RSET[code]
	if x then return x end
	x = RSET[rev(code)]
	if x then return x end
	for i = 1, #RING do
		local s = RING[i]
		if s and #s >= 12 and #s <= #code and find(code, s, 1, true) then return RSET[s] end
	end
	return nil
end

local function clean(s, n)
	s = sub(tostring(s), 1, n)
	s = gsub(s, "[%c]", " ")
	return s
end

local function sender()
	local recv = net and net.Receivers
	if type(recv) ~= "table" then return nil end
	local fns = {}
	for name, f in pairs(recv) do if type(f) == "function" then fns[f] = name end end
	for l = 3, 40 do
		local ok, r = pcall(debug.getinfo, l, "f")
		if not ok or not r then break end
		local name = r.func and fns[r.func]
		if name then
			local ok2, _, ply = pcall(debug.getlocal, l, 2)
			return name, ok2 and ply or nil
		end
	end
	return nil
end

local function where()
	for l = 3, 12 do
		local ok, r = pcall(debug.getinfo, l, "Sl")
		if not ok or not r then break end
		if r.what ~= "C" and r.short_src then return r.short_src .. ":" .. tostring(r.currentline or 0) end
	end
	return "unknown"
end

local LAST = {}

local function report(fn, src, code)
	local at = where()
	local origin
	if type(src) == "string" then
		origin = src
	else
		local msg, ply = sender()
		local who = ""
		if type(ply) == "Player" and IsValid(ply) then who = format(" sent by %s (%s)", ply:Nick(), ply:SteamID()) end
		origin = msg and format("net message \"%s\"%s", msg, who) or "a net message"
	end
	local blocked = MODE >= 2
	local key = fn .. at
	local now = SysTime and SysTime() or 0
	if not LAST[key] or now - LAST[key] > 5 then
		LAST[key] = now
		local line = format("[backdoor_guard] %s %s with code from %s at %s: %s", blocked and "BLOCKED" or "detected", fn, origin, at, clean(code, 160))
		print(line)
		pcall(file.Append, "lemni_backdoor_guard.txt", os.date("%Y-%m-%d %H:%M:%S ") .. line .. "\n")
	end
	return blocked
end

local function wrap_src(tbl, key, label)
	local f = tbl and tbl[key]
	if type(f) ~= "function" then return end
	tbl[key] = function(...)
		if MODE <= 0 then return f(...) end
		local r = f(...)
		if type(r) == "string" and #r >= 8 then taint(r, label) end
		return r
	end
end

wrap_src(net, "ReadString", false)
wrap_src(net, "ReadData", false)

local function wrap_pass(tbl, key)
	local f = tbl and tbl[key]
	if type(f) ~= "function" then return end
	tbl[key] = function(s, ...)
		if MODE <= 0 then return f(s, ...) end
		local src = RSET[s]
		local r = f(s, ...)
		if src and type(r) == "string" then taint(r, src) end
		return r
	end
end

wrap_pass(util, "Decompress")
wrap_pass(util, "Base64Decode")

local function body_cb(cb, url)
	if type(cb) ~= "function" then return cb end
	return function(...)
		if MODE > 0 then
			local n = select("#", ...)
			for i = 1, n do
				local v = select(i, ...)
				if type(v) == "string" and #v >= 8 then taint(v, "HTTP " .. clean(url, 120)) end
			end
		end
		return cb(...)
	end
end

if type(HTTP) == "function" then
	local f = HTTP
	HTTP = function(t, ...)
		if MODE > 0 and type(t) == "table" and type(t.success) == "function" then
			local c = {}
			for k, v in pairs(t) do c[k] = v end
			c.success = body_cb(t.success, t.url)
			return f(c, ...)
		end
		return f(t, ...)
	end
end

if type(http) == "table" then
	local fetch, post = http.Fetch, http.Post
	if type(fetch) == "function" then
		http.Fetch = function(url, ok, ...)
			if MODE > 0 then return fetch(url, body_cb(ok, url), ...) end
			return fetch(url, ok, ...)
		end
	end
	if type(post) == "function" then
		http.Post = function(url, params, ok, ...)
			if MODE > 0 then return post(url, params, body_cb(ok, url), ...) end
			return post(url, params, ok, ...)
		end
	end
end

local function wrap_sink(tbl, key, blocked_ret)
	local f = tbl and tbl[key]
	if type(f) ~= "function" then return end
	tbl[key] = function(code, ...)
		if MODE > 0 and not internal_caller() then
			local src = tainted(code)
			if src and report(key, src, code) then return blocked_ret(...) end
		end
		return f(code, ...)
	end
end

local function blocked_err(ident, handle)
	if handle == false then return "blocked by backdoor_guard" end
	return nil
end

wrap_sink(_G, "RunString", blocked_err)
wrap_sink(_G, "RunStringEx", blocked_err)
wrap_sink(_G, "CompileString", blocked_err)
wrap_sink(game, "ConsoleCommand", function() end)

if type(RunConsoleCommand) == "function" then
	local f = RunConsoleCommand
	RunConsoleCommand = function(...)
		if MODE > 0 and not internal_caller() then
			local n = select("#", ...)
			for i = 1, n do
				local v = select(i, ...)
				local src = type(v) == "string" and tainted(v)
				if src then
					local line = ""
					for k = 1, n do line = line .. tostring((select(k, ...))) .. " " end
					if report("RunConsoleCommand", src, line) then return end
					break
				end
			end
		end
		return f(...)
	end
end

local base_think = __lemni_ent_think or function() end
local tick = 0
function __lemni_ent_think(now, ...)
	tick = tick + 1
	if tick >= 33 then
		tick = 0
		MODE = GCN("backdoor_guard") or 0
	end
	return base_think(now, ...)
end
