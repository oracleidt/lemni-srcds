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
				local cls = f:sub(1, -5)
				if not seen[cls] then
					seen[cls] = true
					local t = { Folder = dir .. "/" .. cls, ClassName = cls }
					if kind == "weapons" then t.Primary = {} t.Secondary = {} if t.ClassName ~= "weapon_base" then t.Base = "weapon_base" end end
					_G[global] = t
					hook.Run("PreRegister" .. (kind == "weapons" and "SWEP" or "SENT"), t, cls)
					local ok, err = xpcall(include, __lemni_errhandler, dir .. "/" .. f)
					if not ok and err ~= nil then __lemni_report(err) end
					if _G[global] and (kind == "weapons" or _G[global].Type ~= nil or _G[global].Base ~= nil) then registerFn(_G[global], cls) end
					_G[global] = nil
				end
			end
		end
		for _, f in ipairs(folders or {}) do
			if not seen[f] then
				local base = dir .. "/" .. f .. "/"
				local entry = file.Exists(base .. "init.lua", "LUA") and "init.lua" or (file.Exists(base .. "shared.lua", "LUA") and "shared.lua")
				if entry then
					seen[f] = true
					local t = { Folder = dir .. "/" .. f, ClassName = f }
					if kind == "weapons" then t.Primary = {} t.Secondary = {} if t.ClassName ~= "weapon_base" then t.Base = "weapon_base" end end
					_G[global] = t
					hook.Run("PreRegister" .. (kind == "weapons" and "SWEP" or "SENT"), t, f)
					local ok, err = xpcall(include, __lemni_errhandler, base .. entry)
					if not ok and err ~= nil then __lemni_report(err) end
					if kind == "weapons" and entry == "init.lua" and not file.Exists(base .. "cl_init.lua", "LUA") then
						Msg("\n[ERROR] AddCSLuaFile: Couldn't find '" .. base .. "cl_init.lua'\n\n")
					end
					if _G[global] and (kind == "weapons" or _G[global].Type ~= nil or _G[global].Base ~= nil) then registerFn(_G[global], f) end
					_G[global] = nil
				end
			end
		end
	end
end

if package then package.path = nil package.cpath = nil end
include("includes/init.lua")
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
autorun("autorun")
autorun("autorun/server")
autorun("autorun/server/sensorbones")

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

hook.Call("CreateTeams", GAMEMODE)
hook.Call("PreGamemodeLoaded", GAMEMODE)
hook.Call("OnGamemodeLoaded", GAMEMODE)
hook.Call("PostGamemodeLoaded", GAMEMODE)
hook.Call("Initialize", GAMEMODE)
if __lemni_build_ammo then __lemni_build_ammo() end
if __lemni_post_boot then __lemni_post_boot() end

function __lemni_cl_refresh(path, targets)
	local src = file.Read(path, "GAME")
	if not src then return end
	local c = util.Compress(src) or ""
	if #c == 0 or #c > 63000 then
		MsgN("Lua refresh: " .. path .. " is too large to push to clients, they get it on reconnect")
		return
	end
	local list = {}
	for _, i in ipairs(targets or {}) do
		local p = Entity(i)
		if IsValid(p) and p:IsPlayer() then list[#list + 1] = p end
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
		local t = { Folder = kind .. "/" .. cls, ClassName = cls }
		if kind == "weapons" then t.Primary = {} t.Secondary = {} if t.ClassName ~= "weapon_base" then t.Base = "weapon_base" end end
		local entry = full
		if rest then
			if file.Exists(folder .. "/init.lua", "GAME") then entry = folder .. "/init.lua" elseif file.Exists(folder .. "/shared.lua", "GAME") then entry = folder .. "/shared.lua" end
		end
		local prev = _G[global]
		_G[global] = t
		local ok, err = pcall(include, entry)
		if not ok then ErrorNoHalt(tostring(err) .. "\n") end
		if _G[global] then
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
		hook.Run("OnReloaded")
		return true
	end
	return false
end
