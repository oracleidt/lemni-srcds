local E = __lemni_int and __lemni_int.E
if not E then return end
local type, tonumber, tostring, pairs = type, tonumber, tostring, pairs

E.hib_policy = E.hib_policy or setmetatable({}, { __mode = "k" })
E.hib_class = E.hib_class or {}

local SETTINGS = {
	"backdoor_guard", "anti_esp", "anti_esp_bypass", "anti_bhop", "anti_decompress_crash", "sv_lua_bundle",
	"net_ratelimit", "net_ratelimit_bytes", "net_ratelimit_overrides", "addon_permissions",
	"lemni_acoustics", "lemni_acoustics_range", "lemni_entity_streaming", "lemni_entity_streaming_distance",
	"lemni_entity_hibernation", "lemni_entity_hibernation_distance", "lemni_entity_hibernation_interval",
	"lemni_auto_purge", "lemni_trim_memory", "lemni_lua_gc_pause", "lemni_bot_wander", "lemni_superadmin_host", "lemni_perf", "lemni_workshop_auto_download",
}
local ALLOWED = {}
for _, n in ipairs(SETTINGS) do ALLOWED[n] = true end

local function idx_of(ent)
	if type(ent) == "number" then return ent end
	if IsValid(ent) then return ent:EntIndex() end
	return nil
end

local function vec(v)
	if type(v) == "Vector" then return v end
	if type(v) == "Player" and IsValid(v) then return v:EyePos() end
	if type(v) == "Entity" and IsValid(v) then return v:WorldSpaceCenter() end
	return nil
end

local L = {}

function L.Version() return E.lemni_version() end
function L.Website() return "https://lemnisrcds.com" end

function L.Info()
	return {
		version = E.lemni_version(),
		map = game.GetMap(),
		tick = engine.TickCount(),
		tickrate = 1 / engine.TickInterval(),
		curtime = CurTime(),
		uptime = SysTime(),
		players = player.GetCount(),
		maxplayers = game.MaxPlayers(),
		entities = ents.GetCount(),
		lua_memory_kb = collectgarbage("count"),
	}
end

function L.Traffic(ply)
	local i = idx_of(ply)
	if not i then return nil end
	local o, op, inn, ip = E.lemni_traffic(i)
	if not o then return nil end
	return { out_bytes = o, out_packets = op, in_bytes = inn, in_packets = ip }
end

function L.SetStreaming(ent, distance)
	local i = idx_of(ent)
	if not i then return false end
	return E.lemni_stream(i, tonumber(distance) or 0)
end

function L.SetHibernation(ent, mode)
	if not IsValid(ent) then return false end
	mode = tonumber(mode) or 0
	if mode == 0 then E.hib_policy[ent] = nil else E.hib_policy[ent] = math.Clamp(math.floor(mode), 1, 2) end
	return true
end

function L.GetHibernation(ent)
	if not IsValid(ent) then return 0 end
	return E.hib_policy[ent] or E.hib_class[ent:GetClass()] or 0
end

function L.SetClassHibernation(class, mode)
	if type(class) ~= "string" then return false end
	mode = tonumber(mode) or 0
	if mode == 0 then E.hib_class[class] = nil else E.hib_class[class] = math.Clamp(math.floor(mode), 1, 2) end
	return true
end

function L.SetVoiceLevel(listener, talker, level)
	local l, t = idx_of(listener), idx_of(talker)
	if not l or not t then return false end
	return E.lemni_voice_set(l, t, level == nil and -1 or math.Clamp(math.floor(tonumber(level) or 0), 0, 6))
end

function L.GetVoiceLevel(listener, talker)
	local l, t = idx_of(listener), idx_of(talker)
	if not l or not t then return 0 end
	return E.lemni_voice_get(l, t)
end

function L.AcousticLoss(a, b)
	a, b = vec(a), vec(b)
	if not a or not b then return nil end
	return E.lemni_acoustic_loss(a.x, a.y, a.z, b.x, b.y, b.z)
end

function L.IsIndoors(ply)
	if not IsValid(ply) or not ply.IsIndoors then return false end
	return ply:IsIndoors()
end

function L.GetSetting(name)
	if not ALLOWED[name] then return nil end
	return GetConVarString(name)
end

function L.SetSetting(name, value)
	if not ALLOWED[name] then return false end
	RunConsoleCommand(name, tostring(value))
	return true
end

function L.Settings()
	local out = {}
	for _, n in ipairs(SETTINGS) do out[n] = GetConVarString(n) end
	return out
end

function L.SetNetLimit(name, limit)
	if type(name) ~= "string" or not name:match("^[%w_%.%-]+$") then return false end
	local cur = GetConVarString("net_ratelimit_overrides") or ""
	local list, found = {}, false
	for part in string.gmatch(cur, "[^,; ]+") do
		local n, v = part:match("^(.+):(%d+)$")
		if n then
			if n:lower() == name:lower() then
				found = true
				if limit then list[#list + 1] = name .. ":" .. math.floor(limit) end
			else
				list[#list + 1] = n .. ":" .. v
			end
		end
	end
	if not found and limit then list[#list + 1] = name .. ":" .. math.floor(limit) end
	RunConsoleCommand("net_ratelimit_overrides", table.concat(list, ","))
	return true
end

function L.ScanBackdoors() RunConsoleCommand("check_backdoors") end

function L.Profile(kind, action)
	local cmd = ({ lua = "lemni_profile", net = "lemni_netprofile", leak = "lemni_leakprofile" })[kind]
	if not cmd then return false end
	RunConsoleCommand(cmd, tostring(action or "report"))
	return true
end

local function in_group(ply, g)
	if g == "superadmin" and ply:IsSuperAdmin() then return true end
	if g == "admin" and ply:IsAdmin() then return true end
	if ply:IsUserGroup(g) then return true end
	if ply.CheckGroup then
		local ok, r = pcall(ply.CheckGroup, ply, g)
		if ok and r then return true end
	end
	return false
end

local esp_state = setmetatable({}, { __mode = "k" })
local esp_tick = 0
local esp_base = __lemni_ent_think or function() end
function __lemni_ent_think(now, ...)
	esp_tick = esp_tick + 1
	if esp_tick >= 66 then
		esp_tick = 0
		local groups = {}
		for g in string.gmatch(string.lower(GetConVarString("anti_esp_bypass") or ""), "[^,%s]+") do groups[#groups + 1] = g end
		for _, ply in ipairs(player.GetHumans()) do
			local on = false
			for _, g in ipairs(groups) do
				if in_group(ply, g) then on = true break end
			end
			if esp_state[ply] ~= on then
				esp_state[ply] = on
				E.setbool(ply:EntIndex(), "esp_bypass", on)
			end
		end
	end
	return esp_base(now, ...)
end

rawset(_G, "lemni", L)
do
	local EM = __lemni_metas.Entity
	local function fold(name, keys, test)
		local m = __lemni_metas[name]
		if not m then return end
		for _, k in ipairs(keys) do
			local f, base = rawget(m, k), rawget(EM, k)
			if f ~= nil and base ~= nil then
				rawset(m, k, nil)
				EM[k] = function(self, ...) if test(self) then return f(self, ...) end return base(self, ...) end
			end
		end
	end
	fold("Player", { "GetAbsVelocity", "GetVelocity", "Spawn" }, function(e) return e:IsPlayer() end)
	fold("Weapon", { "GetModel" }, function(e) return e:IsWeapon() end)
	fold("Vehicle", { "GetForward", "GetRight", "GetVelocity" }, function(e) return e:IsVehicle() end)
	fold("NextBot", { "EyePos", "GetGroundEntity", "GetVelocity", "IsOnGround", "SetVelocity" }, function(e) return e:IsNextBot() end)
	local vm, nm = __lemni_metas.Vehicle, __lemni_metas.NextBot
	if vm then rawset(vm, "GetVehicleEntryAnim", nil) end
	if nm then rawset(nm, "PlaySequenceAndMove", nil) end
	local lm = __lemni_metas.CLuaLocomotion
	if lm then rawset(lm, "IsAscendingOrDescendingLadder", nil) end
end
