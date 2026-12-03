local type, tostring, pcall, format, lower = type, tostring, pcall, string.format, string.lower
local GCN = GetConVarNumber
local E = __lemni_int and __lemni_int.E
local getinfo = debug.getinfo
local PMODE = 0
pcall(function() PMODE = GCN("addon_permissions") or 0 end)

local RULES, RULES_T, SEEN, CACHE = nil, -1, {}, {}
local PATH = "cfg/lemni_permissions.txt"
local TEMPLATE = [[
; Lemni SRCDS addon permissions, used when addon_permissions is 1 (log) or 2 (enforce).
; One line per addon: <addon> http=<hosts> file=<write|none>
; <addon> is the addon folder name or the workshop addon title shown in
; data/lemni_permissions_log.txt. Hosts are separated by commas; * allows every host,
; .example.com allows example.com and its subdomains, none allows nothing.
; Loose Lua files, gamemodes and the base game are always allowed.
; Example:
; myaddon http=api.example.com,.steampowered.com file=write
; * http=none file=none
]]

local function load_rules()
	local t = file.Time and file.Time(PATH, "GAME") or 0
	if RULES and t == RULES_T then return RULES end
	RULES_T = t
	RULES = {}
	CACHE = {}
	local txt = file.Read(PATH, "GAME")
	if not txt then return RULES end
	for line in string.gmatch(txt, "[^\r\n]+") do
		line = line:gsub(";.*$", ""):gsub("^%s+", ""):gsub("%s+$", "")
		if line ~= "" then
			local name, rest = line:match("^(%S+)%s*(.*)$")
			if name then
				local r = { http = {}, any = false, file = false }
				local h = rest:match("http=(%S+)")
				if h then
					for host in string.gmatch(h, "[^,]+") do
						host = lower(host)
						if host == "*" then r.any = true elseif host ~= "none" then r.http[#r.http + 1] = host end
					end
				end
				local f = rest:match("file=(%S+)")
				r.file = f ~= nil and lower(f) == "write"
				RULES[lower(name)] = r
			end
		end
	end
	return RULES
end

local function addon_from_src(src)
	if type(src) ~= "string" then return nil end
	if src:sub(1, 1) == "@" then src = src:sub(2) end
	local a = src:match("^addons/([^/]+)/")
	if a then return a, src end
	if src:sub(1, 13) == "lua/includes/" then return false, src end
	if src:sub(1, 10) == "gamemodes/" then return nil, src end
	local c = CACHE[src]
	if c == nil then
		local ok, name = pcall(E and E.addon_of or function() return nil end, src)
		if ok and type(name) == "string" then name = name:match("([^/\\]+)%.[gG][mM][aA]$") or name end
		c = (ok and name) or false
		CACHE[src] = c
	end
	if c then return c, src end
	return nil, src
end

local function calling_addon()
	for l = 3, 14 do
		local ok, i = pcall(getinfo, l, "Sl")
		if not ok or not i then break end
		if i.what ~= "C" and type(i.source) == "string" and i.source:sub(1, 6) ~= "=lemni" then
			local a, src = addon_from_src(i.source)
			if a ~= false then return a, (src or "?") .. ":" .. tostring(i.currentline or 0) end
		end
	end
	return nil, "?"
end

local function host_of(url)
	local h = tostring(url or ""):match("^%a[%w+.-]*://([^/:?#]+)")
	return h and lower(h) or "?"
end

local function host_ok(r, host)
	if r.any then return true end
	for _, h in ipairs(r.http) do
		if h == host then return true end
		if h:sub(1, 1) == "." and (host == h:sub(2) or host:sub(-#h) == h) then return true end
	end
	return false
end

local raw_append = file.Append

local function log(addon, kind, target, where, allowed)
	local key = addon .. "|" .. kind .. "|" .. target
	if SEEN[key] then return end
	SEEN[key] = true
	local line = format("[addon_permissions] %s %s %s %s at %s", allowed and "allowed" or (PMODE >= 2 and "BLOCKED" or "not allowed"), addon, kind, target, where)
	if not allowed or PMODE == 1 then print(line) end
	if raw_append then
		local hint = kind == "http" and format("%s http=%s", addon, target) or format("%s file=write", addon)
		pcall(raw_append, "lemni_permissions_log.txt", os.date("%Y-%m-%d %H:%M:%S ") .. line .. "    suggested line: " .. hint .. "\n")
	end
end

local function check(kind, target)
	if PMODE <= 0 then return true end
	local addon, where = calling_addon()
	if not addon then return true end
	local rules = load_rules()
	local r = rules[lower(addon)] or rules["*"]
	local allowed
	if kind == "http" then allowed = r ~= nil and host_ok(r, target) else allowed = r ~= nil and r.file end
	log(addon, kind, target, where, allowed)
	if allowed then return true end
	return PMODE < 2
end

if type(HTTP) == "function" then
	local f = HTTP
	HTTP = function(t, ...)
		if PMODE > 0 and type(t) == "table" then
			local host = host_of(t.url)
			if not check("http", host) then return false end
		end
		return f(t, ...)
	end
end

if type(http) == "table" then
	local fetch, post = http.Fetch, http.Post
	if type(fetch) == "function" then
		http.Fetch = function(url, ok, fail, ...)
			if PMODE > 0 and not check("http", host_of(url)) then
				if type(fail) == "function" then pcall(fail, "blocked by addon_permissions") end
				return
			end
			return fetch(url, ok, fail, ...)
		end
	end
	if type(post) == "function" then
		http.Post = function(url, params, ok, fail, ...)
			if PMODE > 0 and not check("http", host_of(url)) then
				if type(fail) == "function" then pcall(fail, "blocked by addon_permissions") end
				return
			end
			return post(url, params, ok, fail, ...)
		end
	end
end

if type(file) == "table" then
	local fopen = file.Open
	if type(fopen) == "function" then
		file.Open = function(name, mode, path, ...)
			if PMODE > 0 and type(mode) == "string" and (mode:find("w", 1, true) or mode:find("a", 1, true)) and not check("file", "write " .. tostring(name)) then return nil end
			return fopen(name, mode, path, ...)
		end
	end
	for _, key in ipairs({ "Write", "Append", "Delete", "Rename", "CreateDir" }) do
		local f = file[key]
		if type(f) == "function" then
			file[key] = function(name, ...)
				if PMODE > 0 and not check("file", lower(key) .. " " .. tostring(name)) then return nil end
				return f(name, ...)
			end
		end
	end
end

local function ensure_template()
	if PMODE <= 0 or not raw_append then return end
	if file.Exists(PATH, "GAME") then return end
	local d = "lemni_permissions_template.txt"
	if not file.Exists(d, "DATA") then pcall(raw_append, d, TEMPLATE) end
end

local base_think = __lemni_ent_think or function() end
local tick = 0
function __lemni_ent_think(now, ...)
	tick = tick + 1
	if tick >= 66 then
		tick = 0
		local m = GCN("addon_permissions") or 0
		if m ~= PMODE then
			PMODE = m
			SEEN = {}
			ensure_template()
		end
		if PMODE > 0 then load_rules() end
	end
	return base_think(now, ...)
end
