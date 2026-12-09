local LSTATE = __lemni_int and __lemni_int.STATE
local CONSOLE = HUD_PRINTCONSOLE or 2

local function cheats()
	local cv = GetConVar("sv_cheats")
	return cv ~= nil and cv:GetBool()
end

local function cprint(ply, msg)
	if IsValid(ply) then ply:PrintMessage(CONSOLE, msg) else MsgN(msg) end
end

local function cheat_denied(ply, name)
	cprint(ply, "Can't use cheat command " .. name .. " in multiplayer, unless the server has sv_cheats set to 1.")
end

local ACTS = {
	agree = "ACT_GMOD_GESTURE_AGREE",
	becon = "ACT_GMOD_GESTURE_BECON",
	bow = "ACT_GMOD_GESTURE_BOW",
	cheer = "ACT_GMOD_TAUNT_CHEER",
	dance = "ACT_GMOD_TAUNT_DANCE",
	disagree = "ACT_GMOD_GESTURE_DISAGREE",
	forward = "ACT_SIGNAL_FORWARD",
	group = "ACT_SIGNAL_GROUP",
	halt = "ACT_SIGNAL_HALT",
	laugh = "ACT_GMOD_TAUNT_LAUGH",
	muscle = "ACT_GMOD_TAUNT_MUSCLE",
	pers = "ACT_GMOD_TAUNT_PERSISTENCE",
	robot = "ACT_GMOD_TAUNT_ROBOT",
	salute = "ACT_GMOD_TAUNT_SALUTE",
	wave = "ACT_GMOD_GESTURE_WAVE",
	zombie = "ACT_GMOD_GESTURE_TAUNT_ZOMBIE",
}

local function suicide(ply, explode)
	if not IsValid(ply) or not ply:Alive() then return end
	if hook.Run("CanPlayerSuicide", ply) == false then return end
	if explode then
		local d = __lemni_newdmg()
		ply:SetArmor(0)
		d:SetDamage(math.max(ply:Health(), 1))
		d:SetDamageType(bit.bor(DMG_BLAST or 64, DMG_ALWAYSGIB or 8192))
		d:SetAttacker(ply)
		d:SetInflictor(ply)
		d:SetDamagePosition(ply:WorldSpaceCenter())
		local dir = VectorRand()
		dir.z = math.abs(dir.z) + 0.5
		dir:Normalize()
		d:SetDamageForce(dir * 30000)
		ply:SetArmor(0)
		ply:TakeDamageInfo(d)
		if ply:Alive() then ply:Kill() end
	else
		ply:Kill()
	end
end

local function apply_force_kill(ply, vec, explode)
	if not IsValid(ply) or not ply:Alive() then return end
	local d = __lemni_newdmg()
	ply:SetArmor(0)
	d:SetDamage(math.max(ply:Health(), 1))
	d:SetDamageType(explode and bit.bor(DMG_BLAST or 64, DMG_ALWAYSGIB or 8192) or (DMG_GENERIC or 0))
	d:SetAttacker(ply)
	d:SetInflictor(ply)
	d:SetDamagePosition(ply:WorldSpaceCenter())
	d:SetDamageForce(vec)
	ply:SetArmor(0)
	ply:TakeDamageInfo(d)
end

local function find_player_by_name(name)
	for _, p in ipairs(player.GetAll()) do if p:Nick() == name then return p end end
	for _, p in ipairs(player.GetAll()) do if string.lower(p:Nick()) == string.lower(name) then return p end end
end

local CHEAT = {
	god = true, buddha = true, notarget = true, hurtme = true, give = true, givecurrentammo = true,
	setpos = true, setang = true, setpos_exact = true, setang_exact = true, killvector = true, explodevector = true,
	ch_createjeep = true, ch_createairboat = true, ch_createjalopy = true, ent_create = true,
	ent_teleport = true, ent_orient = true, npc_create = true, npc_create_aimed = true, prop_physics_create = true, prop_dynamic_create = true,
	ent_fire = true, ent_remove = true, ent_remove_all = true, ent_setname = true, ent_keyvalue = true, ent_dump = true, ent_info = true,
	npc_kill = true, npc_destroy = true, npc_heal = true, npc_freeze = true, npc_teleport = true, npc_go = true, npc_select = true,
	global_set = true, ai_disable = true, ai_step = true, ai_resume = true, nb_delete_all = true,
}

local function spawn_vehicle(ply, class, model, script)
	local tr = ply:GetEyeTrace()
	local ang = Angle(0, ply:EyeAngles().y + 90, 0)
	local e = ents.Create(class)
	if not IsValid(e) then return end
	e:SetModel(model)
	e:SetKeyValue("vehiclescript", script)
	e:SetKeyValue("solid", "6")
	e:SetPos(tr.HitPos + Vector(0, 0, 32))
	e:SetAngles(ang)
	e:Spawn()
	e:Activate()
end

local H = {}

function H.god(ply)
	if ply:HasGodMode() then ply:GodDisable() cprint(ply, "godmode OFF") else ply:GodEnable() cprint(ply, "godmode ON") end
end

function H.buddha(ply)
	ply.__lemni_buddha = not ply.__lemni_buddha
	MsgN(ply.__lemni_buddha and "Buddha Mode on..." or "Buddha Mode off...")
end

function H.notarget(ply)
	local on = bit.band(ply:GetFlags(), FL_NOTARGET or 65536) == 0
	ply:SetNoTarget(on)
	cprint(ply, on and "notarget ON" or "notarget OFF")
end

function H.hurtme(ply, args)
	local n = math.floor(tonumber(args[1] or "") or 0)
	if not args[1] then return end
	local d = __lemni_newdmg()
	d:SetDamage(n)
	d:SetAttacker(ply)
	d:SetInflictor(ply)
	d:SetDamageType(DMG_PREVENT_PHYSICS_FORCE or 2048)
	d:SetDamagePosition(ply:GetPos())
	ply:TakeDamageInfo(d)
end

function H.give(ply, args)
	local item = args[1]
	if not item or item == "" then return end
	local e = ply:Give(item)
	if not IsValid(e) then
		local t = ents.Create(item)
		if IsValid(t) then
			t:SetPos(ply:GetPos())
			t:Spawn()
			t:Activate()
			if t:IsWeapon() and not IsValid(t:GetOwner()) then ply:PickupWeapon(t) end
		end
	end
end

function H.givecurrentammo(ply)
	local w = ply:GetActiveWeapon()
	if not IsValid(w) then return end
	local at = w:GetPrimaryAmmoType()
	if at == nil or at < 0 then return end
	local max = game.GetAmmoMax and game.GetAmmoMax(at) or 9999
	local cur = ply:GetAmmoCount(at)
	if max > cur then ply:GiveAmmo(max - cur, at, true) end
end

function H.fov(ply, args)
	if not cheats() then return end
	if not args[1] then
		cprint(ply, "\"fov\" is \"" .. math.floor(ply:GetFOV()) .. "\"")
		return
	end
	local v = math.Clamp(math.floor(tonumber(args[1]) or 0), 0, 179)
	ply:SetFOV(v, 0)
end

local function vec_args(args, base)
	local x = tonumber(args[1])
	local y = tonumber(args[2])
	if not x or not y then return nil end
	local z = tonumber(args[3])
	return Vector(x, y, z or base.z)
end

function H.setpos(ply, args)
	if #args < 2 then cprint(ply, "Usage:  setpos x y <z optional>") return end
	local v = vec_args(args, ply:GetPos())
	if not v then return end
	v.z = v.z - (ply:GetViewOffset().z)
	if not args[3] then v.z = ply:GetPos().z end
	ply:SetPos(v)
	ply:SetVelocity(-ply:GetVelocity())
end

function H.setpos_exact(ply, args)
	if #args < 2 then cprint(ply, "Usage:  setpos_exact x y <z optional>") return end
	local v = vec_args(args, ply:GetPos())
	if not v then return end
	ply:SetPos(v)
end

function H.setang(ply, args)
	if #args < 2 then cprint(ply, "Usage:  setang pitch yaw <roll optional>") return end
	local a = ply:EyeAngles()
	ply:SetEyeAngles(Angle(tonumber(args[1]) or a.p, tonumber(args[2]) or a.y, tonumber(args[3]) or a.r))
end
H.setang_exact = function(ply, args)
	if #args < 2 then cprint(ply, "Usage:  setang_exact pitch yaw <roll optional>") return end
	local a = ply:EyeAngles()
	local ang = Angle(tonumber(args[1]) or a.p, tonumber(args[2]) or a.y, tonumber(args[3]) or a.r)
	ply:SetEyeAngles(ang)
	ply:SetAngles(Angle(0, ang.y, 0))
end

function H.kill(ply) suicide(ply, false) end
function H.explode(ply) suicide(ply, true) end

function H.killvector(ply, args, from_console)
	if #args < 4 then return end
	local p = find_player_by_name(args[1])
	if not IsValid(p) then MsgN("couldn't find player " .. args[1]) return end
	apply_force_kill(p, Vector(tonumber(args[2]) or 0, tonumber(args[3]) or 0, tonumber(args[4]) or 0), false)
end
function H.explodevector(ply, args)
	if #args < 4 then return end
	local p = find_player_by_name(args[1])
	if not IsValid(p) then MsgN("couldn't find player " .. args[1]) return end
	apply_force_kill(p, Vector(tonumber(args[2]) or 0, tonumber(args[3]) or 0, tonumber(args[4]) or 0), true)
end

function H.act(ply, args)
	local name = string.lower(args[1] or "")
	local actname = ACTS[name]
	if not actname then return end
	local act = _G[actname]
	if not act then return end
	if ply:IsPlayingTaunt() then return end
	if hook.Run("PlayerShouldTaunt", ply, act) == false then return end
	ply:AnimRestartGesture(GESTURE_SLOT_CUSTOM or 6, act, true)
	ply:DoAnimationEvent(PLAYERANIMEVENT_CUSTOM_GESTURE or 20, act)
	local seq = ply:SelectWeightedSequence(act)
	local len = seq >= 0 and ply:SequenceDuration(seq) or 0
	hook.Run("PlayerStartTaunt", ply, act, len)
end

function H.gm_showhelp(ply) hook.Run("ShowHelp", ply) end
function H.gm_showteam(ply) hook.Run("ShowTeam", ply) end
function H.gm_showspare1(ply) hook.Run("ShowSpare1", ply) end
function H.gm_showspare2(ply) hook.Run("ShowSpare2", ply) end

function H.ch_createjeep(ply) spawn_vehicle(ply, "prop_vehicle_jeep_old", "models/buggy.mdl", "scripts/vehicles/jeep_test.txt") end
function H.ch_createairboat(ply) spawn_vehicle(ply, "prop_vehicle_airboat", "models/airboat.mdl", "scripts/vehicles/airboat.txt") end
function H.ch_createjalopy(ply) spawn_vehicle(ply, "prop_vehicle_jeep", "models/vehicle.mdl", "scripts/vehicles/jalopy.txt") end

function H.ent_create(ply, args)
	local class = args[1]
	if not class then return end
	local tr = ply:GetEyeTrace()
	local e = ents.Create(class)
	if not IsValid(e) then return end
	local i = 2
	while args[i] and args[i + 1] do
		e:SetKeyValue(args[i], args[i + 1])
		i = i + 2
	end
	e:SetPos(tr.HitPos + tr.HitNormal * 4)
	e:Spawn()
	e:Activate()
	local mn = e:OBBMins()
	if mn.z < 0 then e:SetPos(tr.HitPos - Vector(0, 0, mn.z) + tr.HitNormal * 1) end
end

__lemni_ai_ctl = __lemni_ai_ctl or { disabled = false, stepping = false, steps = 0 }

local function ent_name(e)
	local n = e.GetName and e:GetName() or ""
	return n
end

local function match_ents(target)
	local out = {}
	if not target or target == "" then return out end
	local lt = string.lower(target)
	local num = tonumber(target)
	if num then
		local e = Entity(num)
		if IsValid(e) then out[1] = e end
		return out
	end
	for _, e in ipairs(ents.GetAll()) do
		if IsValid(e) and (string.lower(ent_name(e)) == lt or string.lower(e:GetClass()) == lt) then out[#out + 1] = e end
	end
	if #out == 0 and string.find(lt, "*", 1, true) then
		local pat = "^" .. string.gsub(string.gsub(lt, "[%.%-%+%?%[%]%^%$%(%)%%]", "%%%0"), "%*", ".*") .. "$"
		for _, e in ipairs(ents.GetAll()) do
			if IsValid(e) and (string.match(string.lower(ent_name(e)), pat) or string.match(string.lower(e:GetClass()), pat)) then out[#out + 1] = e end
		end
	end
	return out
end

local function edict_count()
	local n = 0
	for _, e in ipairs(ents.GetAll()) do if e:EntIndex() > 0 or e:GetClass() == "worldspawn" then n = n + 1 end end
	return n
end

local function class_report(filter)
	local counts, total = {}, 0
	for _, e in ipairs(ents.GetAll()) do
		if not filter or filter(e) then
			local c = e:GetClass()
			if c == "hint" then c = "ai_hint" elseif c == "network" then c = "ai_network" end
			counts[c] = (counts[c] or 0) + 1
			total = total + 1
		end
	end
	local names = {}
	for k in pairs(counts) do names[#names + 1] = k end
	table.sort(names)
	for _, k in ipairs(names) do MsgN("Class: " .. k .. " (" .. counts[k] .. ")") end
	return total
end

local C = {}

function C.report_entities()
	local total = class_report(nil)
	MsgN("Total " .. total .. " entities (0 empty, " .. edict_count() .. " edicts)")
end

function C.report_simthinklist()
	local total = class_report(function(e) local c = e:GetClass() return c == "scene_manager" or (e.Think ~= nil and e.IsScripted and e:IsScripted()) or e:IsNPC() or e:IsNextBot() end)
	MsgN("Total " .. total .. " entities (0 empty, " .. total .. " edicts)")
end

function C.report_touchlinks()
	local total = class_report(function(e)
		local p = e.GetPhysicsObject and e:GetPhysicsObject()
		return IsValid(p) and e:GetSolid() ~= 0 and not p:IsAsleep()
	end)
	MsgN("Total " .. total .. " entities (0 empty, " .. total .. " edicts)")
end

function C.groundlist(args)
	local only = tonumber(args[1] or "")
	for _, e in ipairs(ents.GetAll()) do
		if not only or e:EntIndex() == only then
			local g = e.GetGroundEntity and e:GetGroundEntity() or NULL
			local gi, gn = -1, "NULL"
			if IsValid(g) then gi, gn = g:EntIndex(), g:GetClass() end
			MsgN(e:EntIndex() .. " : " .. e:GetClass() .. " (ground " .. gi .. " " .. gn .. ")")
		end
	end
end

function C.find_ent(args)
	local sub = args[1]
	if not sub then
		MsgN("Total entities: " .. #ents.GetAll() .. " (" .. edict_count() .. " edicts)")
		MsgN("Format: find_ent <substring>")
		return
	end
	MsgN("Searching for entities with class/target name containing substring: '" .. sub .. "'")
	local n = 0
	local ls = string.lower(sub)
	for _, e in ipairs(ents.GetAll()) do
		if string.find(string.lower(e:GetClass()), ls, 1, true) or string.find(string.lower(ent_name(e)), ls, 1, true) then
			MsgN("   '" .. e:GetClass() .. "' : '" .. ent_name(e) .. "' (entindex " .. e:EntIndex() .. ") ")
			n = n + 1
		end
	end
	MsgN("Found " .. n .. " matches.")
end

function C.find_ent_index(args)
	local i = tonumber(args[1] or "")
	if not i then MsgN("Format: find_ent_index <index>") return end
	local e = Entity(i)
	if IsValid(e) or i == 0 then
		MsgN("   '" .. e:GetClass() .. "' : '" .. ent_name(e) .. "' (entindex " .. e:EntIndex() .. ") ")
	else
		MsgN("Found no entity at " .. i .. ".")
	end
end

function C.dump_globals()
	MsgN("-- Globals --")
	local map = game.GetMap()
	MsgN("skill.cfg: " .. map .. " (On) = 0")
	MsgN("is_console: " .. map .. " (Off) = 0")
	MsgN("is_pc: " .. map .. " (On) = 0")
	local list = __lemni_global_list and __lemni_global_list() or {}
	for _, g in ipairs(list) do
		if g.name ~= "skill.cfg" and g.name ~= "is_console" and g.name ~= "is_pc" then
			local st = g.state == 1 and "On" or (g.state == 2 and "Dead" or "Off")
			MsgN(g.name .. ": " .. map .. " (" .. st .. ") = " .. (g.counter or 0))
		end
	end
end

local function desc_ent(e)
	if not IsValid(e) then return "None" end
	local n = ent_name(e)
	if n ~= "" then return n end
	return e:GetClass()
end

function C.dumpeventqueue()
	local M = __lemni_mapapi
	MsgN(string.format("Dumping event queue. Current time is: %.2f", CurTime()))
	if M and M.QUEUE then
		for _, ev in ipairs(M.QUEUE) do
			MsgN(string.format("   (%.2f) Target: '%s', Input: '%s', Parameter '%s'. Activator: '%s', Caller '%s'.  ", ev.t, tostring(ev.target), tostring(ev.input), tostring(ev.param or ""), desc_ent(ev.activator), desc_ent(ev.caller)))
		end
	end
	MsgN("Finished dump.")
end

function C.ent_pause()
	local M = __lemni_mapapi
	if not M or not M.IOCTL then return end
	M.IOCTL.paused = not M.IOCTL.paused
	M.IOCTL.step = 0
	if M.IOCTL.paused then MsgN("Pausing entity I/O events") else MsgN("Unpausing entity I/O events") end
end

function C.ent_step(args)
	local M = __lemni_mapapi
	if not M or not M.IOCTL then return end
	if not M.IOCTL.paused then MsgN("ent_step only runs when ent_pause is set to 1.") return end
	M.IOCTL.step = M.IOCTL.step + math.max(1, math.floor(tonumber(args[1] or "1") or 1))
end

function C.ent_cancelpendingentfires()
	local M = __lemni_mapapi
	if not M or not M.QUEUE then return end
	for i = #M.QUEUE, 1, -1 do
		if M.QUEUE[i].from_console then table.remove(M.QUEUE, i) end
	end
end

function C.ent_fire(args)
	local target = args[1]
	if not target then
		MsgN("Usage:")
		MsgN("   ent_fire <target> [action] [value] [delay]")
		return
	end
	local action = args[2] or "Use"
	local value = args[3] or ""
	local delay = tonumber(args[4] or "0") or 0
	local M = __lemni_mapapi
	if M and M.qpush then
		M.qpush(CurTime() + delay, target, action, value, game.GetWorld(), game.GetWorld(), nil)
		local q = M.QUEUE[#M.QUEUE]
		if q then q.from_console = true end
		return
	end
	for _, e in ipairs(match_ents(target)) do e:Fire(action, value, delay) end
end

function C.ent_remove(args)
	for _, e in ipairs(match_ents(args[1])) do
		if not e:IsPlayer() and e:EntIndex() ~= 0 then e:Remove() end
	end
end

function C.ent_remove_all(args)
	local target = args[1]
	if not target then
		MsgN("Removes all entities of the specified type")
		MsgN("\tArguments:   \t{entity_name} / {class_name}")
		return
	end
	local n = 0
	for _, e in ipairs(match_ents(target)) do
		if not e:IsPlayer() and e:EntIndex() ~= 0 then
			e:Remove()
			n = n + 1
		end
	end
	if n > 0 then MsgN("Removed " .. n .. " " .. target .. "'s") else MsgN("No " .. target .. " found.") end
end

function C.ent_setname(args)
	local newname = args[1]
	if not newname then return end
	for _, e in ipairs(match_ents(args[2])) do
		e:SetName(newname)
		MsgN("Set name of entity " .. e:EntIndex() .. " to '" .. newname .. "'")
	end
end

function C.ent_keyvalue(args)
	if #args < 3 then
		MsgN("Format: ent_keyvalue <entity id> \"key1\" \"value1\" \"key2\" \"value2\" ... \"keyN\" \"valueN\"")
		return
	end
	local id = tonumber(args[1])
	local e
	for _, x in ipairs(ents.GetAll()) do
		if x:MapCreationID() == id then
			e = x
			break
		end
	end
	if not IsValid(e) and id then e = Entity(id) end
	if not IsValid(e) then
		MsgN("Entity ID " .. tostring(args[1]) .. " not found.")
		return
	end
	local i = 2
	while args[i] and args[i + 1] do
		e:SetKeyValue(args[i], args[i + 1])
		i = i + 2
	end
end

function C.ent_dump(args)
	if not args[1] then return end
	local list = match_ents(args[1])
	if #list == 0 then MsgN("ent_dump: no such entity " .. args[1]) return end
	for _, e in ipairs(list) do
		MsgN("  classname: " .. e:GetClass())
		local kv = e:GetKeyValues() or {}
		local keys = {}
		for k in pairs(kv) do keys[#keys + 1] = k end
		table.sort(keys)
		for _, k in ipairs(keys) do MsgN("  " .. k .. ": " .. tostring(kv[k])) end
	end
end

function C.ent_info(args)
	if not args[1] then return end
	local e = ents.Create(args[1])
	if not IsValid(e) then MsgN("No such entity class " .. args[1]) return end
	local io = __lemni_class_io and __lemni_class_io(args[1]) or nil
	if io then
		for _, n in ipairs(io.outputs or {}) do MsgN("  output: " .. n) end
		for _, n in ipairs(io.inputs or {}) do MsgN("  input: " .. n) end
	end
	e:Remove()
end

local function named_npcs(target)
	local out = {}
	for _, e in ipairs(match_ents(target)) do if e:IsNPC() then out[#out + 1] = e end end
	return out
end

function C.npc_kill(args)
	for _, e in ipairs(named_npcs(args[1])) do
		local d = __lemni_newdmg()
		d:SetDamage(e:Health() + 1000)
		d:SetDamageType(DMG_GENERIC or 0)
		d:SetAttacker(game.GetWorld())
		d:SetInflictor(game.GetWorld())
		e:TakeDamageInfo(d)
	end
end
function C.npc_destroy(args) for _, e in ipairs(named_npcs(args[1])) do e:Remove() end end
function C.npc_heal(args) for _, e in ipairs(named_npcs(args[1])) do e:SetHealth(e:GetMaxHealth()) end end
function C.npc_freeze(args)
	for _, e in ipairs(named_npcs(args[1])) do
		e.__lemni_frozen = not e.__lemni_frozen
		if e.__lemni_frozen then e:AddFlags(FL_FROZEN or 64) else e:RemoveFlags(FL_FROZEN or 64) end
	end
end
function C.npc_thinknow(args) for _, e in ipairs(named_npcs(args[1])) do e:NextThink(CurTime()) end end
function C.npc_ammo_deplete(args)
	for _, e in ipairs(named_npcs(args[1])) do
		local w = e:GetActiveWeapon()
		if IsValid(w) then w:SetClip1(0) end
	end
end

function C.nb_delete_all(args)
	local cls = args[1]
	for _, e in ipairs(ents.GetAll()) do
		if e:IsNextBot() and (not cls or e:GetClass() == cls) then e:Remove() end
	end
end
function C.nb_debug(args)
	if #args == 0 then MsgN("Debugging stopped") return end
	MsgN("Debugging enabled for: " .. table.concat(args, " "))
end
function C.nb_debug_filter(args)
	if #args == 0 then MsgN("Debug filter cleared.") return end
	MsgN("Debug filter: " .. table.concat(args, " "))
end
function C.nb_command(args)
	if #args == 0 then MsgN("Missing command string") return end
	local text = table.concat(args, " ")
	for _, e in ipairs(ents.GetAll()) do
		if e:IsNextBot() and e.OnCommand then e:OnCommand(text) end
	end
end

function C.global_set(args)
	if #args < 2 then return end
	if game.SetGlobalState then game.SetGlobalState(args[1], math.floor(tonumber(args[2]) or 0)) end
end

function C.ai_disable() __lemni_ai_ctl.disabled = not __lemni_ai_ctl.disabled end
function C.ai_step()
	__lemni_ai_ctl.stepping = true
	__lemni_ai_ctl.steps = (__lemni_ai_ctl.steps or 0) + 1
end
function C.ai_resume()
	__lemni_ai_ctl.stepping = false
	__lemni_ai_ctl.steps = 0
end

function C.ent_orient(args)
	MsgN("Format: ent_orient <entity name> <optional: allangles>")
end
function C.ent_teleport(args)
	MsgN("Format: ent_teleport <entity name>")
end
local function listen_only() MsgN("UTIL_GetListenServerHost() called from a dedicated server or single-player game.") end
C.nb_select = listen_only
C.nb_force_look_at = listen_only
C.nb_move_to_cursor = listen_only

function C.scene_flush()
	MsgN("Reloading")
	MsgN("   done")
end

local bot_names = 0
function C.bot()
	bot_names = bot_names + 1
	__lemni_create_engine_bot(string.format("Bot%02i", bot_names))
end

local function fn_src(f)
	local i = f and debug.getinfo(f, "S")
	if not i then return "" end
	return "@" .. tostring(i.short_src) .. " (line " .. tostring(i.linedefined) .. ")"
end

function C.lua_dumptimers_sv()
	local list = __lemni_timer_dump and __lemni_timer_dump() or {}
	local simple, named = {}, {}
	for _, t in ipairs(list) do
		if t.id then named[#named + 1] = t else simple[#simple + 1] = t end
	end
	MsgN("Simple Timers:")
	if #simple == 0 then MsgN("    No simple timers!") end
	for _, t in ipairs(simple) do MsgN(string.format("    Simple Timer Time Left: %.2f", t.left) .. "\t" .. fn_src(t.fn)) end
	MsgN("Timers:")
	if #named == 0 then MsgN("    No timers!") end
	for _, t in ipairs(named) do
		MsgN(string.format("    Timer '%s' Time Left: %.2f, Reps Left: %d, Paused: %d", t.id, t.left, t.reps, t.paused and 1 or 0) .. "\t" .. fn_src(t.fn))
	end
end

function C.lua_filestats()
	local st = __lemni_lua_filestats and __lemni_lua_filestats() or {}
	MsgN("Lua File Stats ------")
	MsgN("Files In Cache: " .. (st.cached or 0))
	MsgN("m_iCacheHits: " .. (st.hits or 0))
	MsgN("m_iFailedLoads: " .. (st.failed or 0))
	MsgN("m_iSuccessfulLoads: " .. (st.loaded or 0))
	MsgN("m_iDiskLoads: " .. (st.disk or 0))
	MsgN(string.format("Time Spent Loading Files: %f seconds (%f milliseconds)", st.load_time or 0, (st.load_time or 0) * 1000))
	MsgN(string.format("Time Spent Working Out CRCs: %f seconds (%f milliseconds)", st.crc_time or 0, (st.crc_time or 0) * 1000))
	MsgN(string.format("Time Spent Checking Filestamps: %f seconds (%f milliseconds)", 0, 0))
end

local function find_in(t, text, prefix, seen, depth)
	if depth > 6 or seen[t] then return end
	seen[t] = true
	for k, v in pairs(t) do
		local name = prefix .. tostring(k)
		if string.find(string.lower(name), text, 1, true) then MsgN(name .. " = " .. tostring(v)) end
		if type(v) == "table" and type(k) == "string" and k ~= "_G" and k ~= "package" then find_in(v, text, name .. ".", seen, depth + 1) end
	end
end

function C.lua_find(args)
	if not args[1] then MsgN("Usage: lua_find <text>") return end
	find_in(_G, string.lower(args[1]), "", {}, 0)
end

function C.lua_findhooks(args)
	if not args[1] then MsgN("Usage: lua_findhooks <event name> [hook identifier]") return end
	local t = hook.GetTable()[args[1]]
	if not t then MsgN("No hooks for event " .. args[1]) return end
	for id, f in pairs(t) do
		if not args[2] or tostring(id) == args[2] then MsgN(tostring(id) .. "\t" .. fn_src(f)) end
	end
end

function C.ai_dump_hints()
	local i = 0
	for _, e in ipairs(ents.FindByClass("info_hint")) do
		local p = e:GetPos()
		local st = LSTATE and LSTATE[e]
		local kv = st and st.kv or {}
		MsgN(string.format("(%.1f, %.1f, %.1f) -- Node ID: %d; WC id %d; type %d", p.x, p.y, p.z, i, e:MapCreationID(), tonumber(kv.hinttype or 0) or 0))
		i = i + 1
	end
end

function C.listRecentNPCSpeech()
	MsgN("Recent NPC speech:")
	for _, l in ipairs(__lemni_npc_speech or {}) do MsgN(string.format("%8.3f: %s", l.t, l.text)) end
	MsgN(string.format("Current time:  %.3f", CurTime()))
end
C.listrecentnpcspeech = C.listRecentNPCSpeech

function C.nav_place_list()
	local places = {}
	if navmesh and navmesh.GetAllNavAreas then
		for _, a in ipairs(navmesh.GetAllNavAreas()) do
			local p = a.GetPlace and a:GetPlace() or ""
			if p ~= "" then places[p] = true end
		end
	end
	local list = {}
	for k in pairs(places) do list[#list + 1] = k end
	table.sort(list)
	MsgN("Map uses " .. #list .. " place names:")
	for _, k in ipairs(list) do MsgN("    " .. k) end
end


local function picker(ply)
	local tr = ply:GetEyeTrace()
	if IsValid(tr.Entity) then return tr.Entity end
	return nil
end

local function resolve_for(ply, target)
	if not target or target == "" or target == "!picker" then
		local e = picker(ply)
		return e and { e } or {}
	end
	if target == "!self" or target == "!player" then return { ply } end
	return match_ents(target)
end

function H.ent_teleport(ply, args)
	if not args[1] then cprint(ply, "Format: ent_teleport <entity name>") return end
	local tr = ply:GetEyeTrace()
	for _, e in ipairs(resolve_for(ply, args[1])) do
		e:SetPos(tr.HitPos + tr.HitNormal * 4)
		local p = e:GetPhysicsObject()
		if IsValid(p) then p:Wake() end
	end
end

function H.ent_orient(ply, args)
	if not args[1] then cprint(ply, "Format: ent_orient <entity name> <optional: allangles>") return end
	local a = ply:EyeAngles()
	local all = args[2] == "allangles"
	for _, e in ipairs(resolve_for(ply, args[1])) do
		if all then e:SetAngles(Angle(a.p, a.y, a.r)) else e:SetAngles(Angle(0, a.y, 0)) end
	end
end

local function spawn_npc(ply, class, aimed, name)
	if not class then return end
	local tr = ply:GetEyeTrace()
	local e = ents.Create(class)
	if not IsValid(e) then return end
	if name then e:SetName(name) end
	local yaw = ply:EyeAngles().y + 180
	if aimed then yaw = ply:EyeAngles().y end
	e:SetPos(tr.HitPos + tr.HitNormal * 8)
	e:SetAngles(Angle(0, yaw, 0))
	e:Spawn()
	e:Activate()
	local mn = e:OBBMins()
	if mn.z < 0 then e:SetPos(tr.HitPos - Vector(0, 0, mn.z) + tr.HitNormal * 2) end
end

function H.npc_create(ply, args) spawn_npc(ply, args[1], false, args[2]) end
function H.npc_create_aimed(ply, args) spawn_npc(ply, args[1], true, args[2]) end

local function prop_model(m)
	if not m then return nil end
	m = string.gsub(m, "\\", "/")
	if not string.find(string.lower(m), "^models/") then m = "models/" .. m end
	if not string.find(string.lower(m), "%.mdl$") then m = m .. ".mdl" end
	return m
end

local function spawn_prop(ply, class, model)
	local m = prop_model(model)
	if not m then return end
	local tr = ply:GetEyeTrace()
	local e = ents.Create(class)
	if not IsValid(e) then return end
	e:SetModel(m)
	e:SetPos(tr.HitPos + tr.HitNormal * 16)
	e:SetAngles(Angle(0, ply:EyeAngles().y + 180, 0))
	e:Spawn()
	e:Activate()
	local mn = e:OBBMins()
	e:SetPos(tr.HitPos - tr.HitNormal * mn.z)
end

function H.prop_physics_create(ply, args) spawn_prop(ply, "prop_physics", args[1]) end
function H.prop_dynamic_create(ply, args) spawn_prop(ply, "prop_dynamic", args[1]) end

function H.ent_fire(ply, args)
	local target = args[1]
	if not target then return end
	local action = args[2] or "Use"
	local value = args[3] or ""
	local delay = tonumber(args[4] or "0") or 0
	for _, e in ipairs(resolve_for(ply, target)) do e:Fire(action, value, delay, ply, ply) end
end

function H.ent_remove(ply, args)
	for _, e in ipairs(resolve_for(ply, args[1])) do
		if not e:IsPlayer() and e:EntIndex() ~= 0 then e:Remove() end
	end
end

function H.ent_remove_all(ply, args) C.ent_remove_all(args) end
function H.ent_setname(ply, args)
	if not args[1] then return end
	for _, e in ipairs(resolve_for(ply, args[2])) do e:SetName(args[1]) end
end
function H.ent_keyvalue(ply, args) C.ent_keyvalue(args) end
function H.ent_dump(ply, args) C.ent_dump(args) end
function H.ent_info(ply, args) C.ent_info(args) end

local function npcs_for(ply, target)
	local out = {}
	for _, e in ipairs(resolve_for(ply, target)) do if e:IsNPC() then out[#out + 1] = e end end
	return out
end

function H.npc_kill(ply, args)
	for _, e in ipairs(npcs_for(ply, args[1])) do
		local d = __lemni_newdmg()
		d:SetDamage(e:Health() + 1000)
		d:SetAttacker(ply)
		d:SetInflictor(ply)
		e:TakeDamageInfo(d)
	end
end
function H.npc_destroy(ply, args) for _, e in ipairs(npcs_for(ply, args[1])) do e:Remove() end end
function H.npc_heal(ply, args) for _, e in ipairs(npcs_for(ply, args[1])) do e:SetHealth(e:GetMaxHealth()) end end
function H.npc_freeze(ply, args)
	for _, e in ipairs(npcs_for(ply, args[1])) do
		e.__lemni_frozen = not e.__lemni_frozen
		if e.__lemni_frozen then e:AddFlags(FL_FROZEN or 64) else e:RemoveFlags(FL_FROZEN or 64) end
	end
end
function H.npc_teleport(ply, args)
	local tr = ply:GetEyeTrace()
	for _, e in ipairs(npcs_for(ply, args[1])) do e:SetPos(tr.HitPos + tr.HitNormal * 4) end
end
function H.npc_go(ply, args)
	local tr = ply:GetEyeTrace()
	for _, e in ipairs(ents.GetAll()) do
		if e:IsNPC() and e.__lemni_selected and e.SetLastPosition then
			e:SetLastPosition(tr.HitPos)
			if e.SetSchedule then e:SetSchedule(args[1] == "1" and (SCHED_FORCED_GO_RUN or 71) or (SCHED_FORCED_GO or 70)) end
		end
	end
end
function H.npc_select(ply, args)
	for _, e in ipairs(npcs_for(ply, args[1])) do e.__lemni_selected = not e.__lemni_selected end
end
function H.global_set(ply, args) C.global_set(args) end
function H.ai_disable(ply) C.ai_disable() end
function H.ai_step(ply) C.ai_step() end
function H.ai_resume(ply) C.ai_resume() end
function H.nb_delete_all(ply, args) C.nb_delete_all(args) end

local SERVER_ONLY = { killvector = true, explodevector = true }

function __lemni_stock_client_cmd(ply, name, args)
	local f = H[name]
	if not f then return false end
	if SERVER_ONLY[name] and IsValid(ply) then return false end
	if CHEAT[name] and not cheats() then
		cheat_denied(ply, name)
		return true
	end
	if not IsValid(ply) then
		if SERVER_ONLY[name] then f(nil, args, true) end
		return true
	end
	f(ply, args)
	return true
end

function __lemni_stock_console_cmd(name, args)
	local cf = C[name]
	if cf then
		local ok, err = pcall(cf, args)
		if not ok then ErrorNoHalt(tostring(err) .. string.char(10)) end
		return true
	end
	local f = H[name]
	if not f then return false end
	if CHEAT[name] and not cheats() then
		MsgN("Can't use cheat command " .. name .. " in multiplayer, unless the server has sv_cheats set to 1.")
		return true
	end
	if SERVER_ONLY[name] then f(nil, args, true) end
	return true
end
