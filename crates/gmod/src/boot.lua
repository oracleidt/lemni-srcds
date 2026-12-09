local gmName = ...
local loading = {}
local currentGM

gmod = gmod or {}
function gmod.GetGamemode() return currentGM end

local function readInfo(name)
	local txt = file.Read("gamemodes/" .. name .. "/" .. name .. ".txt", "GAME")
	if not txt then return {} end
	local kv = util.KeyValuesToTable(txt) or {}
	return kv
end

local function loadGamemode(name)
	if gamemode.Get(name) or loading[name] then return gamemode.Get(name) end
	loading[name] = true
	local info = readInfo(name)
	if type(info.settings) == "table" then
		for _, st in pairs(info.settings) do
			if type(st) == "table" and type(st.name) == "string" and st.name ~= "" and not ConVarExists(st.name) then
				local flags = bit.bor(FCVAR_ARCHIVE or 128, FCVAR_NOTIFY or 256)
				if tostring(st.replicate or "1") ~= "0" then flags = bit.bor(flags, FCVAR_REPLICATED or 8192) end
				CreateConVar(st.name, tostring(st.default or "0"), flags, tostring(st.help or ""))
			end
		end
	end
	if name ~= "base" then
		local b = info.base
		if type(b) ~= "string" or b == "" then b = "base" end
		if b ~= name and not gamemode.Get(b) then loadGamemode(b) end
	end
	local prev = GM
	GM = {
		FolderName = name,
		Folder = "gamemodes/" .. name,
		Name = info.title or name,
		Author = info.author or "",
		Email = "", Website = "",
		TeamBased = false,
		IsSandboxDerived = false,
	}
	GM.__lemni_base = info.base
	__lemni_add_lua_path("gamemodes/" .. name .. "/entities/")
	include(name .. "/gamemode/init.lua")
	local derived = GM.__lemni_derived or info.base
	if derived == "" then derived = nil end
	GM.__lemni_derived = nil
	GM.__lemni_base = nil
	if name ~= "base" and (not derived or derived == "") then derived = "base" end
	if derived and derived ~= name and not gamemode.Get(derived) then
		local cur = GM
		loadGamemode(derived)
		GM = cur
	end
	gamemode.Register(GM, name, derived)
	GM = prev
	loading[name] = nil
	return gamemode.Get(name)
end

function DeriveGamemode(base)
	if not GM then return end
	GM.__lemni_derived = base
	if not gamemode.Get(base) then
		local cur = GM
		loadGamemode(base)
		GM = cur
	end
	local b = gamemode.Get(base)
	if b then
		for k, v in pairs(b) do
			if GM[k] == nil and k ~= "FolderName" and k ~= "Folder" and k ~= "Name" then GM[k] = v end
		end
		GM.BaseClass = b
	end
	if base == "sandbox" or (b and b.IsSandboxDerived) then GM.IsSandboxDerived = true end
end

local function autorun(dir)
	local files = file.Find(dir .. "/*.lua", "LUA")
	table.sort(files)
	for _, f in ipairs(files) do
		local ok, err = xpcall(include, __lemni_errhandler, dir .. "/" .. f)
		if not ok and err ~= nil then __lemni_report(err) end
	end
end

local function registerFolder(kind, global, registerFn, dirs)
	local seen = {}
	for _, dir in ipairs(dirs) do
		local files, folders = file.Find(dir .. "/*", "LUA")
		for _, f in ipairs(files or {}) do
			if f:sub(-4) == ".lua" then
				local cls = f:sub(1, -5):lower()
				if not seen[cls] then
					seen[cls] = true
					local t = { Folder = dir .. "/" .. cls, ClassName = cls }
					if kind == "weapons" then t.Primary = {} t.Secondary = {} if t.ClassName ~= "weapon_base" then t.Base = "weapon_base" end end
					_G[global] = t
					local ok, err = xpcall(__lemni_include_checked, __lemni_errhandler, dir .. "/" .. f)
					if not ok and err ~= nil then __lemni_report(err) end
					ok = ok and err == true
					if ok and _G[global] and (kind == "weapons" or _G[global].Type ~= nil or _G[global].Base ~= nil) then registerFn(_G[global], cls) end
					_G[global] = nil
				end
			end
		end
		for _, fo in ipairs(folders or {}) do
			local f = fo:lower()
			if not seen[f] then
				local base = dir .. "/" .. fo .. "/"
				local entry = file.Exists(base .. "init.lua", "LUA") and "init.lua" or (file.Exists(base .. "shared.lua", "LUA") and "shared.lua")
				if entry then
					seen[f] = true
					local t = { Folder = dir .. "/" .. f, ClassName = f }
					if kind == "weapons" then t.Primary = {} t.Secondary = {} if t.ClassName ~= "weapon_base" then t.Base = "weapon_base" end end
					_G[global] = t
					local ok, err = xpcall(__lemni_include_checked, __lemni_errhandler, base .. entry)
					if not ok and err ~= nil then __lemni_report(err) end
					ok = ok and err == true
					if kind == "weapons" and entry == "init.lua" and not file.Exists(base .. "cl_init.lua", "LUA") then
						Msg("\n[ERROR] AddCSLuaFile: Couldn't find '" .. base .. "cl_init.lua'\n\n")
					end
					if ok and _G[global] and (kind == "weapons" or _G[global].Type ~= nil or _G[global].Base ~= nil) then registerFn(_G[global], f) end
					_G[global] = nil
				end
			end
		end
	end
end

if package then package.path = nil package.cpath = nil end
include("includes/init.lua")
do
	local Q, qn, wrapped = {}, 0, false
	local getinfo, type, tostring, pairs = debug.getinfo, type, tostring, pairs
	local function key(f)
		local i = getinfo(f, "S")
		if not i then return nil end
		local src = i.source or ""
		if src:sub(1, 1) == "@" then src = src:sub(2) end
		return src .. "	" .. tostring(i.linedefined) .. "	" .. tostring(i.lastlinedefined)
	end
	local qblocked, qset_add = __lemni_qblocked, __lemni_qset_add
	local function blocked(f)
		if qn == 0 or type(f) ~= "function" then return false end
		if qblocked then return qblocked(f) end
		local k = key(f)
		return k ~= nil and Q[k] == true
	end
	local function where(f)
		local i = getinfo(f, "S")
		return i and (i.short_src .. ":" .. tostring(i.linedefined)) or "?"
	end
	local function wrap()
		if wrapped or not timer then return end
		wrapped = true
		local tc, ts = timer.Create, timer.Simple
		local select = select
		timer.Create = function(...)
			local f = select(4, ...)
			if blocked(f) then
				MsgN("[Lemni] timer " .. tostring((...)) .. " from " .. where(f) .. " was not created: it crashed or froze the server before (data/lemni_quarantine.txt)")
				return
			end
			return tc(...)
		end
		timer.Simple = function(...)
			local _, f = ...
			if blocked(f) then return end
			return ts(...)
		end
	end
	function __lemni_quarantine_scan()
		if qn == 0 then return end
		local ht = hook and hook.GetTable and hook.GetTable()
		if type(ht) == "table" then
			for ev, t in pairs(ht) do
				if type(t) == "table" then
					for name, f in pairs(t) do
						if blocked(f) then
							hook.Remove(ev, name)
							MsgN("[Lemni] removed hook " .. tostring(ev) .. " " .. tostring(name) .. " from " .. where(f) .. ": it crashed or froze the server before (data/lemni_quarantine.txt)")
						end
					end
				end
			end
		end
		local fns, ids = nil, nil
		if __lemni_timer_tables then fns, ids = __lemni_timer_tables() end
		if type(fns) == "table" then
			local byorder = {}
			if type(ids) == "table" then for id, o in pairs(ids) do byorder[o] = id end end
			for o, f in pairs(fns) do
				if blocked(f) then
					local id = byorder[o]
					MsgN("[Lemni] removed timer " .. tostring(id or "(simple)") .. " from " .. where(f) .. ": it crashed or froze the server before (data/lemni_quarantine.txt)")
					if id ~= nil then timer.Remove(id) else fns[o] = nil end
				end
			end
		end
	end
	function __lemni_quarantine_add(src, first, last)
		local k = tostring(src) .. "	" .. tostring(first) .. "	" .. tostring(last)
		if not Q[k] then
			Q[k] = true
			qn = qn + 1
			if qset_add then qset_add(tostring(src), tonumber(first) or 0, tonumber(last) or 0) end
		end
		wrap()
		__lemni_quarantine_scan()
	end
	local pre = __lemni_quarantine
	__lemni_quarantine = nil
	if type(pre) == "table" then
		for _, e in ipairs(pre) do
			local k = tostring(e[1]) .. "	" .. tostring(e[2]) .. "	" .. tostring(e[3])
			if not Q[k] then
				Q[k] = true
				qn = qn + 1
				if qset_add then qset_add(tostring(e[1]), tonumber(e[2]) or 0, tonumber(e[3]) or 0) end
			end
		end
		if qn > 0 then wrap() end
	end
end
do
	local E = __lemni_int and __lemni_int.E
	if ents and E and E.ents_gen then
		local inext = ipairs({})
		local cache, gen = nil, -1
		local getall = ents.GetAll
		function ents.Iterator()
			local gp = E.GENP
			local g = gp and gp[0] or E.ents_gen()
			if cache == nil or g ~= gen then
				cache = getall()
				gen = g
			end
			return inext, cache, 0
		end
	end
end
if util and util.AddNetworkString then util.AddNetworkString("lemni_luarefresh") end

local LEMNI_REFRESH_RECEIVER = "net.Receive(\"lemni_luarefresh\",function() local p=net.ReadString() local s=util.Decompress(net.ReadData(net.ReadUInt(32))) if not s then return end local l=string.lower(p) local f=CompileString(s,p,false) if type(f)~=\"function\" then ErrorNoHalt(tostring(f)..\"\\n\") return end local k,c=string.match(l,\"^lua/(%a+)/([^/]+)\") if not k then k,c=string.match(l,\"^gamemodes/[^/]+/entities/(%a+)/([^/]+)\") end if c then c=string.gsub(c,\"%.lua$\",\"\") end local ok,er if k==\"entities\" and scripted_ents then local o=ENT local st=scripted_ents.GetStored(c) ENT=table.Copy(st and st.t or {}) ENT.Folder=\"entities/\"..c ENT.ClassName=c ok,er=pcall(f) scripted_ents.Register(ENT,c) ENT=o elseif k==\"weapons\" and weapons then local o=SWEP SWEP=table.Copy(weapons.GetStored(c) or {}) SWEP.Folder=\"weapons/\"..c SWEP.ClassName=c ok,er=pcall(f) weapons.Register(SWEP,c) SWEP=o elseif string.find(l,\"^gamemodes/[^/]+/gamemode/\") and GAMEMODE then local o=GM GM=GAMEMODE ok,er=pcall(f) GM=o else ok,er=pcall(f) end if not ok then ErrorNoHalt(tostring(er)..\"\\n\") end if hook and hook.Run then hook.Run(\"OnReloaded\") end end)"
local refresh_ready = setmetatable({}, { __mode = "k" })
local function refresh_targets(ids)
	local list = {}
	for _, i in ipairs(ids or {}) do
		local p = Entity(i)
		if IsValid(p) and p:IsPlayer() and not p:IsBot() then list[#list + 1] = p end
	end
	return list
end
local function install_receiver(p)
	if refresh_ready[p] then return end
	refresh_ready[p] = true
	local src = LEMNI_REFRESH_RECEIVER
	p:SendLua("__lemni_rr=''")
	for i = 1, #src, 180 do
		p:SendLua("__lemni_rr=__lemni_rr.." .. string.format("%q", string.sub(src, i, i + 179)))
	end
	p:SendLua("RunString(__lemni_rr,'lemni_refresh') __lemni_rr=nil")
end
function __lemni_cl_refresh(path, targets, plain)
	local src = file.Read(path, "GAME")
	if not src then return end
	local c = util.Compress(src) or ""
	if #c == 0 or #c > 63000 then
		MsgN("Lua refresh: " .. path .. " is too large to push to clients, they get it on reconnect")
		return
	end
	local list = refresh_targets(targets)
	for _, p in ipairs(refresh_targets(plain)) do
		install_receiver(p)
		list[#list + 1] = p
	end
	if #list == 0 then return end
	net.Start("lemni_luarefresh")
	net.WriteString(path)
	net.WriteUInt(#c, 32)
	net.WriteData(c, #c)
	net.Send(list)
end

function __lemni_autorefresh(full, rooted)
	local rel = full
	rel = rel:gsub("^lua/", "")
	rel = rel:gsub("^gamemodes/[^/]+/entities/", "")
	local kind, cls, rest = rel:match("^(entities)/([^/]+)/(.+)$")
	if not kind then kind, cls, rest = rel:match("^(weapons)/([^/]+)/(.+)$") end
	if not kind then
		kind, cls = rel:match("^(entities)/([^/]+)%.lua$")
		if not kind then kind, cls = rel:match("^(weapons)/([^/]+)%.lua$") end
	end
	if kind and cls then
		local folder = full:match("^(.*)/[^/]+$")
		local global = kind == "weapons" and "SWEP" or "ENT"
		cls = cls:lower()
		local t = { Folder = kind .. "/" .. cls, ClassName = cls }
		if kind == "weapons" then t.Primary = {} t.Secondary = {} if t.ClassName ~= "weapon_base" then t.Base = "weapon_base" end end
		local entry = full
		if rest then
			if file.Exists(folder .. "/init.lua", "GAME") then entry = folder .. "/init.lua" elseif file.Exists(folder .. "/shared.lua", "GAME") then entry = folder .. "/shared.lua" end
		end
		local prev = _G[global]
		_G[global] = t
		local ok, err = pcall(__lemni_include_checked, entry)
		if not ok then ErrorNoHalt(tostring(err) .. "\n") end
		if ok and err == true and _G[global] then
			if kind == "weapons" then weapons.Register(_G[global], cls) elseif _G[global].Type ~= nil or _G[global].Base ~= nil then scripted_ents.Register(_G[global], cls) end
		end
		_G[global] = prev
		return true
	end
	local gm = full:match("^gamemodes/([^/]+)/gamemode/")
	if gm and GAMEMODE then
		local prev = GM
		GM = GAMEMODE
		local ok, err = pcall(include, full)
		if not ok then ErrorNoHalt(tostring(err) .. "\n") end
		GM = prev
		hook.Run("OnReloaded")
		return true
	end
	if rooted or full:find("^lua/autorun/") then
		local ok, err = pcall(include, full)
		if not ok then ErrorNoHalt(tostring(err) .. "\n") end
		return true
	end
	return false
end

autorun("autorun")
autorun("autorun/server")
autorun("autorun/server/sensorbones")
__lemni_quarantine_scan()

local gm = loadGamemode(gmName)
if not gm then
	MsgN("Couldn't load gamemode '", gmName, "', falling back to base")
	gm = loadGamemode("base")
end
currentGM = gm
GAMEMODE = gm

registerFolder("weapons", "SWEP", function(t, n) weapons.Register(t, n) end, { "weapons" })
if weapons.OnLoaded then weapons.OnLoaded() end
registerFolder("entities", "ENT", function(t, n) scripted_ents.Register(t, n) end, { "entities" })
if scripted_ents.OnLoaded then scripted_ents.OnLoaded() end

if TOOL == nil and file.Exists("weapons/gmod_tool/stools", "LUA") then end

local function bootcall(f, ...)
	local ok, err = xpcall(f, __lemni_errhandler, ...)
	if not ok and err ~= nil then __lemni_report(err) end
end
bootcall(hook.Call, "CreateTeams", GAMEMODE)
bootcall(hook.Call, "PreGamemodeLoaded", GAMEMODE)
bootcall(hook.Call, "OnGamemodeLoaded", GAMEMODE)
bootcall(hook.Call, "PostGamemodeLoaded", GAMEMODE)
bootcall(hook.Call, "Initialize", GAMEMODE)
if __lemni_build_ammo then bootcall(__lemni_build_ammo) end
if __lemni_post_boot then bootcall(__lemni_post_boot) end
__lemni_quarantine_scan()
