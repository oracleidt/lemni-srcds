local M = __lemni_mapapi
local I = __lemni_int
local IDX, E, state, wrap, call_ent, SCRIPTED, CLASSES, STATE, TABLES = I.IDX, I.E, I.state, I.wrap, I.call_ent, I.SCRIPTED, I.CLASSES, I.STATE, I.TABLES
local EntityMeta = __lemni_metas.Entity
local PlayerMeta = __lemni_metas.Player
local MC = M.MC
local band, bor, bnot = bit.band, bit.bor, bit.bnot
local floor, abs, min, max, sqrt = math.floor, math.abs, math.min, math.max, math.sqrt
local lower, format = string.lower, string.format
local vparse, aparse, cparse, kn, kb, ks, hasf = M.vparse, M.aparse, M.cparse, M.kn, M.kb, M.ks, M.hasf
local lpos, lang, setprop, setfloat, getprop, addfx, remfx, addsf, remsf = M.lpos, M.lang, M.setprop, M.setfloat, M.getprop, M.addfx, M.remfx, M.addsf, M.remsf
local find_by_name, resolve, fire, max_delay, set_think, qpush = M.find_by_name, M.resolve, M.fire_output, M.max_delay, M.set_think, M.qpush
local esound, estop = M.esound, M.estop
local valid, isvalid, now, hurt = M.valid, M.isvalid, M.now, M.hurt

local EF_NOSHADOW, EF_NODRAW = 16, 32
local FSOLID_NOT_SOLID, FSOLID_TRIGGER, FSOLID_USE_TRIGGER_BOUNDS = 4, 8, 128
local SND_CHANGE_VOL, SND_CHANGE_PITCH, SND_STOP, SND_SPAWNING = 1, 2, 4, 8
local DMG_GENERIC, DMG_CRUSH, DMG_BURN, DMG_BLAST = 0, 1, 8, 64
local MOVETYPE_VPHYSICS = 6
local IN_ATTACK, IN_JUMP, IN_DUCK, IN_FORWARD, IN_BACK, IN_USE, IN_MOVELEFT, IN_MOVERIGHT, IN_ATTACK2 = 1, 2, 4, 8, 16, 32, 512, 1024, 2048
local UM_HUDTEXT, UM_HUDMSG, UM_ITEMPICKUP, UM_SHAKE, UM_FADE = 2, 5, 8, 9, 10

local function inherit(base, t) local d = {} for k, v in pairs(base) do d[k] = v end if t then for k, v in pairs(t) do d[k] = v end end if base.input then d.input = {} for k, v in pairs(base.input) do d.input[k] = v end if t and t.input then for k, v in pairs(t.input) do d.input[k] = v end end end return d end

local function send_um(id, target, writer)
	local um = __lemni_um_raw
	if not um then return end
	um.start(id, target, true)
	writer(um)
	um.send()
end

local function players_list() return player.GetAll() end

local PDYN = { input = {} }
local function pdyn_play(e, s, seq, isdefault)
	if not seq or seq < 0 then return false end
	e:ResetSequence(seq)
	setprop(e, "m_bClientSideAnimation", 1)
	s.seq = seq
	s.seqstart = now()
	s.seqdur = max(e:SequenceDuration(seq) or 0, 0.01) / max(abs(s.rate or 1), 0.001)
	s.isdefault = isdefault
	if not isdefault then M.CONT[e] = true end
	if not isdefault then fire(e, "OnAnimationBegun", nil) end
	return true
end
PDYN.init = function(e, s, kv)
	s.rate = 1
	local so = tonumber(kv.solid)
	if so and so ~= 0 and so == math.floor(so) and so >= 1 and so <= 8 then e:SetSolid(so) end
	if e:GetMoveType() == 0 and CLASSES[e] ~= "prop_dynamic_ornament" then e:SetMoveType(7) end
	if kb(kv, "startdisabled", false) then addfx(e, EF_NODRAW) end
	if hasf(s, 256) then addsf(e, FSOLID_NOT_SOLID) end
	if e:GetSolid() ~= 0 and CLASSES[e] ~= "prop_dynamic_ornament" and not kb(kv, "disablebonefollowers", false) then
		local info = util.GetModelInfo(e:GetModel() or "")
		local n = 0
		if info and info.KeyValues then for _ in string.gmatch(info.KeyValues, "solid%s*{") do n = n + 1 end end
		if n > 1 then addsf(e, bor(FSOLID_NOT_SOLID, 3)) end
	end
	if CLASSES[e] == "prop_dynamic_ornament" then addsf(e, FSOLID_NOT_SOLID) addfx(e, EF_NODRAW) end
	local da = kv.defaultanim
	if da and da ~= "" then
		s.defaultseq = e:LookupSequence(da)
		if s.defaultseq and s.defaultseq >= 0 then pdyn_play(e, s, s.defaultseq, true) end
	end
	local bg = kn(kv, "setbodygroup", 0)
	if bg ~= 0 then e:SetBodygroup(0, bg) end
	if kb(kv, "randomanimation", false) then s.randomnext = now() + math.Rand(kn(kv, "minanimtime", 5), kn(kv, "maxanimtime", 10)) M.CONT[e] = true end
end
PDYN.cont = function(e, s, t)
	if s.seq and s.seqdur and not s.held and t - s.seqstart >= s.seqdur then
		if s.isdefault then
			s.seqstart = t
		else
			fire(e, "OnAnimationDone", nil)
			if kb(s.lkv, "holdanimation", false) then
				s.held = true
				e:SetCycle(1)
				e:SetPlaybackRate(0)
			elseif s.defaultseq and s.defaultseq >= 0 then
				pdyn_play(e, s, s.defaultseq, true)
			else
				s.seq = nil
			end
		end
	end
	if s.randomnext and t >= s.randomnext then
		local cnt = e.GetSequenceCount and e:GetSequenceCount() or 0
		if cnt > 0 then pdyn_play(e, s, math.random(0, cnt - 1), false) end
		s.randomnext = t + math.Rand(kn(s.lkv, "minanimtime", 5), kn(s.lkv, "maxanimtime", 10))
	end
	if (not s.seq or s.isdefault or s.held) and not s.randomnext then M.CONT[e] = nil end
end
PDYN.input.setanimation = function(e, s, p) s.held = nil e:SetPlaybackRate(s.rate or 1) pdyn_play(e, s, e:LookupSequence(p), false) end
PDYN.input.setdefaultanimation = function(e, s, p) s.defaultseq = e:LookupSequence(p) if not s.seq or s.isdefault then pdyn_play(e, s, s.defaultseq, true) end end
PDYN.input.setplaybackrate = function(e, s, p) s.rate = tonumber(p) or 1 e:SetPlaybackRate(s.rate) end
PDYN.input.enablecollision = function(e) remsf(e, FSOLID_NOT_SOLID) end
PDYN.input.disablecollision = function(e) addsf(e, FSOLID_NOT_SOLID) end
PDYN.input.turnon = function(e) remfx(e, EF_NODRAW) end
PDYN.input.turnoff = function(e) addfx(e, EF_NODRAW) end
PDYN.input.enable = PDYN.input.turnon
PDYN.input.disable = PDYN.input.turnoff
PDYN.input.becomeragdoll = function(e) e:Remove() end
PDYN.input.fadeandkill = function(e) e:Remove() end
PDYN.input.setanimationnoreset = function(e, s, p) local q = e:LookupSequence(p) if q and q ~= s.seq then PDYN.input.setanimation(e, s, p) end end
MC.prop_dynamic = PDYN
MC.prop_dynamic_override = PDYN
MC.prop_dynamic_ornament = PDYN

local PHYSPROP = { input = {} }
PHYSPROP.input.wake = function(e) local ph = e:GetPhysicsObject() if IsValid(ph) then ph:Wake() end end
PHYSPROP.input.sleep = function(e) local ph = e:GetPhysicsObject() if IsValid(ph) then ph:Sleep() end end
PHYSPROP.input.enablemotion = function(e) local ph = e:GetPhysicsObject() if IsValid(ph) then ph:EnableMotion(true) ph:Wake() end end
PHYSPROP.input.disablemotion = function(e) local ph = e:GetPhysicsObject() if IsValid(ph) then ph:EnableMotion(false) end end
PHYSPROP.input["break"] = function(e, s, p, act) e:TakeDamage(e:Health() + 1000, act, act) if valid(e) then e:Remove() end end
PHYSPROP.input.disablefloating = function() end
PHYSPROP.brushphys = false
PHYSPROP.init = function(e, s, kv)
	local m = e:GetModel() or ""
	if m ~= "" and not file.Exists((m:gsub("%.mdl$", ".phy")), "GAME") then
		if e.PhysicsDestroy then e:PhysicsDestroy() end
		e:SetSolid(0)
		e:SetMoveType(0)
		if hasf(s, 4) then e:SetCollisionGroup(1) end
	end
end
MC.prop_physics = PHYSPROP
MC.prop_physics_override = PHYSPROP
MC.prop_physics_multiplayer = PHYSPROP
MC.prop_physics_respawnable = PHYSPROP

local PDOOR = { input = {} }
local DOOR_CLOSED, DOOR_OPENING, DOOR_OPEN, DOOR_CLOSING, DOOR_AJAR = 0, 1, 2, 3, 4
local function pdoor_state(e, s, st) s.doorstate = st setprop(e, "m_eDoorState", st) end
local function pdoor_portals(e, s, open)
	local name = e:GetName()
	if name == "" then return end
	for _, ap in ipairs(ents.FindByClass("func_areaportal")) do
		local as = STATE[ap]
		if as and as.lkv and lower(as.lkv.target or "") == lower(name) and as.def and as.def.setstate then as.def.setstate(ap, as, open) end
	end
end
local pdoor_close
local function pdoor_rot_done(e, s)
	if s.doorstate == DOOR_OPENING then
		pdoor_state(e, s, DOOR_OPEN)
		esound(e, s.snd_stopopen)
		estop(e, s.snd_move)
		fire(e, "OnFullyOpen", s.activator)
		if s.returndelay >= 0 then s.closeat = now() + s.returndelay set_think(e, s, s.closeat) end
	elseif s.doorstate == DOOR_CLOSING then
		pdoor_state(e, s, DOOR_CLOSED)
		esound(e, s.snd_stopclose)
		estop(e, s.snd_move)
		fire(e, "OnFullyClosed", s.activator)
		s.portalat = now() + 0.5
		set_think(e, s, s.portalat)
	end
end
local function pdoor_step(e, s, dt)
	if not s.goal then return end
	local a = lang(e)
	local dy = math.NormalizeAngle(s.goal.y - a.y)
	local step = s.speed * dt
	local na
	local done = false
	if abs(dy) <= step then na = Angle(a.p, a.y + dy, a.r) done = true else na = Angle(a.p, a.y + (dy > 0 and step or -step), a.r) end
	local mn, mx = e:OBBMins(), e:OBBMaxs()
	local pos = e:GetPos()
	local blocked = nil
	for _, p in ipairs(player.GetAll()) do
		if p:Alive() and p:GetMoveType() ~= MOVETYPE_NOCLIP and p:GetObserverMode() == 0 then
			local pp = p:GetPos()
			local lp = WorldToLocal(pp + Vector(0, 0, 36), Angle(0, 0, 0), pos, na)
			if lp.x > mn.x - 16 and lp.x < mx.x + 16 and lp.y > mn.y - 16 and lp.y < mx.y + 16 and lp.z > mn.z - 36 and lp.z < mx.z + 36 then
				local lp0 = WorldToLocal(pp + Vector(0, 0, 36), Angle(0, 0, 0), pos, a)
				local inside_old = lp0.x > mn.x - 16 and lp0.x < mx.x + 16 and lp0.y > mn.y - 16 and lp0.y < mx.y + 16
				if not inside_old then blocked = p break end
			end
		end
	end
	if blocked then
		if not s.blocked then
			s.blocked = true
			if s.doorstate == DOOR_OPENING then fire(e, "OnBlockedOpening", blocked) else fire(e, "OnBlockedClosing", blocked) end
		end
		if s.dmg > 0 then hurt(blocked, s.dmg, DMG_CRUSH, e, e) end
		return
	end
	if s.blocked then
		s.blocked = false
		if s.doorstate == DOOR_OPENING then fire(e, "OnUnblockedOpening", s.activator) else fire(e, "OnUnblockedClosing", s.activator) end
	end
	e:SetAngles(na)
	if done then s.goal = nil pdoor_rot_done(e, s) end
end
local function pdoor_open(e, s, away)
	if s.doorstate == DOOR_OPEN or s.doorstate == DOOR_OPENING then return end
	local goal = s.openfwd
	if s.opendir == 1 then goal = s.openfwd
	elseif s.opendir == 2 then goal = s.openback
	elseif isvalid(away) then
		local right = e:GetAngles():Right()
		if right:Dot(away:GetPos()) > right:Dot(e:GetPos()) then goal = s.openback end
	end
	if s.doorstate == DOOR_CLOSING and s.lastopen then goal = s.lastopen end
	s.lastopen = goal
	pdoor_portals(e, s, true)
	s.portalat = nil
	pdoor_state(e, s, DOOR_OPENING)
	esound(e, s.snd_open)
	esound(e, s.snd_move)
	s.goal = goal
	s.closeat = nil
	M.CONT[e] = true
	fire(e, "OnOpen", s.activator)
end
pdoor_close = function(e, s)
	if s.doorstate == DOOR_CLOSED or s.doorstate == DOOR_CLOSING then return end
	pdoor_state(e, s, DOOR_CLOSING)
	esound(e, s.snd_close)
	esound(e, s.snd_move)
	s.goal = s.closed
	s.closeat = nil
	M.CONT[e] = true
	fire(e, "OnClose", s.activator)
end
PDOOR.init = function(e, s, kv)
	if not IsValid(e:GetPhysicsObject()) and e:GetModel() then e:PhysicsInitShadow(false, false) end
	if e:GetMoveType() == 0 or e:GetMoveType() == 6 then e:SetMoveType(MOVETYPE_PUSH or 7) end
	s.dist = kn(kv, "distance", 90)
	s.speed = kn(kv, "speed", 100)
	if s.speed <= 0 then s.speed = 100 end
	s.returndelay = kn(kv, "returndelay", -1)
	s.opendir = floor(kn(kv, "opendir", 0))
	s.dmg = kn(kv, "dmg", 0)
	s.locked = hasf(s, 2048)
	setprop(e, "m_bLocked", s.locked and 1 or 0)
	s.closed = lang(e)
	s.openfwd = Angle(s.closed.p, s.closed.y - s.dist, s.closed.r)
	s.openback = Angle(s.closed.p, s.closed.y + s.dist, s.closed.r)
	s.snd_open = ks(kv, "soundopenoverride", "Doors.FullOpen1")
	s.snd_stopopen = ks(kv, "soundopenoverride", nil) and nil or "Doors.FullOpen4"
	s.snd_close = ks(kv, "soundcloseoverride", nil)
	s.snd_stopclose = ks(kv, "soundcloseoverride", "Doors.FullClose1")
	s.snd_move = ks(kv, "soundmoveoverride", "Doors.Move1")
	s.snd_locked = ks(kv, "soundlockedoverride", "DoorHandles.Locked1")
	s.snd_unlocked = ks(kv, "soundunlockedoverride", "DoorHandles.Unlocked1")
	if hasf(s, 4096) then s.snd_open, s.snd_stopopen, s.snd_close, s.snd_stopclose, s.snd_move, s.snd_locked, s.snd_unlocked = nil, nil, nil, nil, nil, nil, nil end
	pdoor_state(e, s, DOOR_CLOSED)
	local sp = floor(kn(kv, "spawnpos", 0))
	if sp == 1 or hasf(s, 1) then e:SetAngles(s.openfwd) pdoor_state(e, s, DOOR_OPEN)
	elseif sp == 2 then e:SetAngles(s.openback) pdoor_state(e, s, DOOR_OPEN) end
	local aj = kv.ajarangles and aparse(kv.ajarangles)
	if sp == 3 and aj then e:SetAngles(aj) pdoor_state(e, s, DOOR_AJAR) end
end
PDOOR.activate = function(e, s) pdoor_portals(e, s, s.doorstate ~= DOOR_CLOSED) end
PDOOR.cont = function(e, s, t, dt) if s.goal then pdoor_step(e, s, dt) else M.CONT[e] = nil end end
PDOOR.think = function(e, s, t)
	if s.closeat and t >= s.closeat then s.closeat = nil if s.doorstate == DOOR_OPEN then pdoor_close(e, s) end end
	if s.portalat and t >= s.portalat then s.portalat = nil if s.doorstate == DOOR_CLOSED then pdoor_portals(e, s, false) end end
	local nt = s.closeat or s.portalat
	if nt then set_think(e, s, nt) end
end
PDOOR.use = function(e, s, act, caller)
	if isvalid(act) and act:IsPlayer() and hasf(s, 32768) then return end
	s.activator = act
	if s.doorstate == DOOR_CLOSED or s.doorstate == DOOR_AJAR or (s.doorstate == DOOR_OPEN and hasf(s, 8192)) then
		if s.locked then
			esound(e, s.snd_locked)
			fire(e, "OnLockedUse", act)
			return
		end
		if s.doorstate == DOOR_OPEN then pdoor_close(e, s) else esound(e, s.snd_unlocked) pdoor_open(e, s, act) end
	elseif (s.doorstate == DOOR_OPENING or s.doorstate == DOOR_CLOSING) and hasf(s, 8192) then
		if s.doorstate == DOOR_OPENING then pdoor_close(e, s) else pdoor_open(e, s, act) end
	end
end
PDOOR.input.open = function(e, s, p, act) s.activator = act if not s.locked then pdoor_open(e, s, nil) end end
PDOOR.input.openawayfrom = function(e, s, p, act, caller) s.activator = act if not s.locked then pdoor_open(e, s, resolve(p, act, caller, e)[1]) end end
PDOOR.input.close = function(e, s, p, act) s.activator = act pdoor_close(e, s) end
PDOOR.input.toggle = function(e, s, p, act) s.activator = act if s.doorstate == DOOR_CLOSED or s.doorstate == DOOR_CLOSING then if not s.locked then pdoor_open(e, s, act) end else pdoor_close(e, s) end end
PDOOR.input.lock = function(e, s) s.locked = true setprop(e, "m_bLocked", 1) end
PDOOR.input.unlock = function(e, s) s.locked = false setprop(e, "m_bLocked", 0) end
PDOOR.input.setrotationdistance = function(e, s, p) s.dist = tonumber(p) or s.dist s.openfwd = Angle(s.closed.p, s.closed.y - s.dist, s.closed.r) s.openback = Angle(s.closed.p, s.closed.y + s.dist, s.closed.r) end
PDOOR.input.setspeed = function(e, s, p) s.speed = tonumber(p) or s.speed end
MC.prop_door_rotating = PDOOR

local ITEM_DEFS = {
	item_healthkit = { health = 25, snd = "HealthKit.Touch", mdl = "models/items/healthkit.mdl" },
	item_healthvial = { health = 10, snd = "HealthVial.Touch", mdl = "models/healthvial.mdl" },
	item_grubnugget = { health = 1, snd = "GrubNugget.Touch", mdl = "models/grub_nugget_small.mdl" },
	item_battery = { armor = 15, snd = "ItemBattery.Touch", mdl = "models/items/battery.mdl" },
	item_ammo_pistol = { ammo = "Pistol", n = 20, mdl = "models/items/boxsrounds.mdl" }, item_ammo_pistol_large = { ammo = "Pistol", n = 100, mdl = "models/items/largeboxsrounds.mdl" },
	item_ammo_smg1 = { ammo = "SMG1", n = 45, mdl = "models/items/boxmrounds.mdl" }, item_ammo_smg1_large = { ammo = "SMG1", n = 225, mdl = "models/items/largeboxmrounds.mdl" },
	item_ammo_ar2 = { ammo = "AR2", n = 20, mdl = "models/items/combine_rifle_cartridge01.mdl" }, item_ammo_ar2_large = { ammo = "AR2", n = 60, mdl = "models/items/combine_rifle_cartridge01.mdl" },
	item_ammo_357 = { ammo = "357", n = 6, mdl = "models/items/357ammo.mdl" }, item_ammo_357_large = { ammo = "357", n = 20, mdl = "models/items/357ammobox.mdl" },
	item_ammo_crossbow = { ammo = "XBowBolt", n = 6, mdl = "models/items/crossbowrounds.mdl" }, item_box_buckshot = { ammo = "Buckshot", n = 20, mdl = "models/items/boxbuckshot.mdl" },
	item_rpg_round = { ammo = "RPG_Round", n = 1, mdl = "models/weapons/w_missile_closed.mdl" }, item_ammo_smg1_grenade = { ammo = "SMG1_Grenade", n = 1, mdl = "models/items/ar2_grenade.mdl" },
	item_ammo_ar2_altfire = { ammo = "AR2AltFire", n = 1, mdl = "models/items/combine_rifle_ammo01.mdl" }, item_box_sniper_rounds = { ammo = "SniperRound", n = 10, mdl = "models/items/boxsniperrounds.mdl" },
	item_suit = { suit = true, mdl = "models/items/hevsuit.mdl" },
}
local function item_respawn_time() local cv = GetConVar and GetConVar("sv_hl2mp_item_respawn_time") return cv and cv:GetFloat() or 30 end
local function item_hide(e, s, respawn)
	addfx(e, EF_NODRAW)
	remsf(e, FSOLID_TRIGGER)
	s.hidden = true
	if respawn then s.respawnat = now() + respawn set_think(e, s, s.respawnat) else timer.Simple(0, function() if isvalid(e) then e:Remove() end end) end
end
local ITEM = { input = {} }
ITEM.init = function(e, s, kv)
	s.item = ITEM_DEFS[CLASSES[e]]
	local m = e:GetModel()
	if (not m or m == "") and s.item and s.item.mdl then e:SetModel(s.item.mdl) end
	if getprop(e, "m_nSolidType", 0) == 0 then setprop(e, "m_nSolidType", 2) end
	setprop(e, "m_usSolidFlags", bor(getprop(e, "m_usSolidFlags", 0), FSOLID_TRIGGER + FSOLID_USE_TRIGGER_BOUNDS + FSOLID_NOT_STANDABLE))
	setprop(e, "m_triggerBloat", 24)
	e:SetCollisionGroup(COLLISION_GROUP_WEAPON)
	s.mapitem = kv.origin ~= nil
	s.home = e:GetPos()
	s.homeang = e:GetAngles()
	if e:GetSolid() == 0 then e:SetSolid(6) end
	if not hasf(s, 8) and e.PhysicsInit then
		e:PhysicsInit(6)
		local ph = e:GetPhysicsObject()
		if IsValid(ph) then ph:Wake() end
	end
end
ITEM.think = function(e, s, t)
	if s.respawnat and t >= s.respawnat then
		s.respawnat = nil
		s.hidden = false
		e:SetPos(s.home)
		e:SetAngles(s.homeang)
		remfx(e, EF_NODRAW)
		addsf(e, FSOLID_TRIGGER)
		esound(e, "Item.Materialize")
	end
end
ITEM.start = function(e, s, o)
	if s.hidden or not o:IsPlayer() or not o:Alive() then return end
	local d = s.item
	if not d then return end
	if hook.Run("PlayerCanPickupItem", o, e) == false then return end
	local took = false
	if d.health then
		if o:Health() < o:GetMaxHealth() then o:SetHealth(min(o:GetMaxHealth(), o:Health() + d.health)) took = true end
	elseif d.armor then
		local mx = o.GetMaxArmor and o:GetMaxArmor() or 100
		if o:Armor() < mx then o:SetArmor(min(mx, o:Armor() + d.armor)) took = true end
	elseif d.ammo then
		local id = game.GetAmmoID(d.ammo)
		local mx = game.GetAmmoMax(id)
		if id > 0 and o:GetAmmoCount(id) < mx then o:GiveAmmo(d.n, d.ammo) took = true end
		if took then esound(o, "BaseCombatCharacter.AmmoPickup") end
	elseif d.suit then
		took = true
	end
	if not took then return end
	if d.snd then esound(o, d.snd) end
	send_um(UM_ITEMPICKUP, o:EntIndex(), function(w) w.string(CLASSES[e]) end)
	fire(e, "OnPlayerTouch", o)
	fire(e, "OnCacheInteraction", o)
	hook.Run("PlayerPickedUpItem", o, e)
	item_hide(e, s, s.mapitem and item_respawn_time() or nil)
end
ITEM.use = function(e, s, act) if hasf(s, 256) then ITEM.start(e, s, act) end end
MC.__prefix = MC.__prefix or {}
table.insert(MC.__prefix, { "item_ammo_", ITEM })
for k in pairs(ITEM_DEFS) do MC[k] = ITEM end

local CHARGER = { input = {} }
CHARGER.init = function(e, s, kv)
	s.suit = CLASSES[e] == "item_suitcharger"
	s.juice = s.suit and (hasf(s, 8192) and 250 or 75) or 50
	s.max = s.juice
	setprop(e, "m_takedamage", 0)
	M.CONT[e] = true
end
CHARGER.use = function(e, s, act)
	if not isvalid(act) or not act:IsPlayer() then return end
	s.user = act
	s.lastuse = now()
end
CHARGER.cont = function(e, s, t)
	if s.recharge_at and t >= s.recharge_at then s.recharge_at = nil s.juice = s.max esound(e, s.suit and "SuitRecharge.ChargingLoop" or "WallHealth.Recharge") end
	local u = s.user
	if not isvalid(u) then return end
	if not u:KeyDown(IN_USE) or not u:Alive() or u:GetPos():Distance(e:GetPos()) > 100 then
		if s.charging then estop(e, s.suit and "SuitRecharge.ChargingLoop" or "WallHealth.LoopingContinueCharge") s.charging = false end
		s.user = nil
		return
	end
	if s.nextcharge and t < s.nextcharge then return end
	s.nextcharge = t + 0.1
	if s.juice <= 0 then
		if not s.denied then esound(e, s.suit and "SuitRecharge.Deny" or "WallHealth.Deny") s.denied = true end
		return
	end
	local full = s.suit and (u:Armor() >= (u.GetMaxArmor and u:GetMaxArmor() or 100)) or (u:Health() >= u:GetMaxHealth())
	if full then return end
	if not s.charging then s.charging = true esound(e, s.suit and "SuitRecharge.Start" or "WallHealth.Start") end
	if s.suit then u:SetArmor(u:Armor() + 1) else u:SetHealth(u:Health() + 1) end
	s.juice = s.juice - 1
	fire(e, "OutRemainingCharge", u, s.juice / s.max)
	if s.juice <= 0 then fire(e, "OnEmpty", u) s.recharge_at = t + (s.suit and 30 or 60) end
end
CHARGER.input.recharge = function(e, s) s.juice = s.max fire(e, "OnFull", nil) end
MC.item_healthcharger = CHARGER
MC.item_suitcharger = CHARGER
MC.func_healthcharger = CHARGER
MC.func_recharge = CHARGER

local WORLD_MODELS = {
	weapon_crowbar = "models/weapons/w_crowbar.mdl", weapon_stunstick = "models/weapons/w_stunbaton.mdl", weapon_pistol = "models/weapons/w_pistol.mdl",
	weapon_357 = "models/weapons/w_357.mdl", weapon_smg1 = "models/weapons/w_smg1.mdl", weapon_ar2 = "models/weapons/w_irifle.mdl",
	weapon_shotgun = "models/weapons/w_shotgun.mdl", weapon_crossbow = "models/weapons/w_crossbow.mdl", weapon_frag = "models/weapons/w_grenade.mdl",
	weapon_rpg = "models/weapons/w_rocket_launcher.mdl", weapon_slam = "models/weapons/w_slam.mdl", weapon_bugbait = "models/weapons/w_bugbait.mdl",
	weapon_physcannon = "models/weapons/w_physics.mdl", weapon_physgun = "models/weapons/w_physics.mdl", weapon_alyxgun = "models/weapons/w_alyx_gun.mdl",
	weapon_annabelle = "models/weapons/w_annabelle.mdl",
}
local function ground_weapon(e)
	local s = state(e)
	s.groundweapon = true
	s.pickup_after = s.pickup_after or now()
	setprop(e, "m_usSolidFlags", bor(band(getprop(e, "m_usSolidFlags", 0), bnot(FSOLID_NOT_SOLID)), FSOLID_TRIGGER + FSOLID_USE_TRIGGER_BOUNDS))
	setprop(e, "m_triggerBloat", 36)
	if getprop(e, "m_nSolidType", 0) == 0 then setprop(e, "m_nSolidType", 2) end
end
local WEAPON = { input = {} }
WEAPON.init = function(e, s, kv)
	s.mapweapon = kv.origin ~= nil
	s.home = e:GetPos()
	s.homeang = e:GetAngles()
	local m = e:GetModel()
	if (not m or m == "") and WORLD_MODELS[CLASSES[e]] then e:SetModel(WORLD_MODELS[CLASSES[e]]) end
	ground_weapon(e)
	if not isvalid(e:GetOwner()) then
		e:SetCollisionGroup(COLLISION_GROUP_WEAPON)
		addfx(e, EF_BONEMERGE_FASTCULL)
	end
	if not isvalid(e:GetOwner()) then
		if e:GetSolid() == 0 then e:SetSolid(6) end
		if not hasf(s, 1) and e.PhysicsInit then
			e:PhysicsInit(6)
			local ph = e:GetPhysicsObject()
			if IsValid(ph) then ph:Wake() end
		end
	end
end
WEAPON.input.hideweapon = function(e) addfx(e, EF_NODRAW) end
local function weapon_touch(w, p)
	if not isvalid(w) or not isvalid(p) or not p:Alive() then return end
	if isvalid(w:GetOwner()) then return end
	local s = state(w)
	if s.pickup_after and now() < s.pickup_after then return end
	if not s.groundweapon then return end
	if band(getprop(w, "m_usSolidFlags", 0), FSOLID_TRIGGER) == 0 then return end
	if hook.Run("PlayerCanPickupWeapon", p, w) == false then return end
	local cls = w:GetClass()
	local respawn = s.mapweapon and not s.dropped
	if p:HasWeapon(cls) then
		local id1 = w.GetPrimaryAmmoType and w:GetPrimaryAmmoType() or -1
		local c1 = w.Clip1 and w:Clip1() or 0
		local gave = false
		if id1 and id1 > 0 then
			local amt = (c1 and c1 > 0) and c1 or ((TABLES[w] and TABLES[w].Primary and TABLES[w].Primary.DefaultClip) or 0)
			if amt and amt > 0 and p:GetAmmoCount(id1) < game.GetAmmoMax(id1) then p:GiveAmmo(amt, id1) gave = true end
		end
		if not gave then return end
		if respawn then
			local ne = ents.Create(cls)
			if isvalid(ne) then ne:SetPos(s.home) ne:SetAngles(s.homeang) ne:SetKeyValue("origin", format("%g %g %g", s.home.x, s.home.y, s.home.z)) timer.Simple(item_respawn_time() * 2 / 3, function() if isvalid(ne) then ne:Spawn() end end) end
		end
		w:Remove()
		return
	end
	if not __lemni_pickup_weapon(p, w) then return end
	if respawn then
		local home, homeang = s.home, s.homeang
		timer.Simple(20, function()
			local ne = ents.Create(cls)
			if isvalid(ne) then ne:SetKeyValue("origin", format("%g %g %g", home.x, home.y, home.z)) ne:SetPos(home) ne:SetAngles(homeang) ne:Spawn() esound(ne, "Item.Materialize") end
		end)
	end
	if not isvalid(w) or not isvalid(p) then return end
	E.setint(IDX[w], "physremove", 1)
	setprop(w, "m_usSolidFlags", band(getprop(w, "m_usSolidFlags", 0), bnot(FSOLID_TRIGGER)))
	s.groundweapon = false
	esound(p, "Player.PickupWeapon")
	send_um(UM_ITEMPICKUP, p:EntIndex(), function(wr) wr.string(cls) end)
	fire(w, "OnPlayerPickup", p)
end
__lemni_weapon_touch = weapon_touch
table.insert(MC.__prefix, { "weapon_", WEAPON })
MC.weapon_striderbuster = { init = function(e) if (e:GetModel() or "") == "" then e:SetModel("models/magnusson_device.mdl") end end }
local base_wspawn = EntityMeta.Spawn
function EntityMeta:Spawn()
	base_wspawn(self)
	if IsValid(self) and self:IsWeapon() and not isvalid(self:GetOwner()) then
		local s = state(self)
		if not s.groundweapon and not s.wsetup then
			s.wsetup = true
			timer.Simple(0, function() if isvalid(self) and not isvalid(self:GetOwner()) then ground_weapon(self) end end)
		end
	end
end

function __lemni_mark_dropped_weapon(w, delay)
	local s = state(w)
	s.dropped = true
	s.mapweapon = false
	s.pickup_after = now() + delay
	ground_weapon(w)
end

local base_drop = PlayerMeta.DropWeapon
function PlayerMeta:DropWeapon(w, target, vel)
	w = w or self:GetActiveWeapon()
	if not isvalid(w) then return end
	base_drop(self, w, target, vel)
	if isvalid(w) then __lemni_mark_dropped_weapon(w, 1) end
end

local EQUIP = { input = {} }
local function equip_player(e, s, p)
	if not isvalid(p) or not p:IsPlayer() or not p:Alive() then return end
	for _, kvp in ipairs(s.kvlist or {}) do
		local k = lower(kvp[1])
		if k:sub(1, 7) == "weapon_" or k:sub(1, 5) == "item_" or k:sub(1, 5) == "ammo_" then
			local n = max(1, floor(tonumber(kvp[2]) or 1))
			for _ = 1, n do
				if k:sub(1, 7) == "weapon_" then
					if not p:HasWeapon(k) then p:Give(k) end
				else
					local it = ents.Create(k)
					if isvalid(it) then it:SetPos(p:GetPos()) it:Spawn() local is = STATE[it] if is and is.def and is.def.start then is.def.start(it, is, p) end if isvalid(it) and not (STATE[it] and STATE[it].hidden) then it:Remove() end end
				end
			end
		end
	end
end
EQUIP.use = function(e, s, act) equip_player(e, s, act) end
EQUIP.input.equipplayer = function(e, s, p, act) equip_player(e, s, act) end
EQUIP.input.equipallplayers = function(e, s) for _, p in ipairs(player.GetAll()) do equip_player(e, s, p) end end
MC.game_player_equip = EQUIP

MC.game_score = { input = { applyscore = function(e, s, p, act)
	if not isvalid(act) or not act:IsPlayer() then return end
	local pts = floor(kn(s.lkv, "points", 1))
	if pts < 0 and not hasf(s, 1) and act:Frags() + pts < 0 then pts = -act:Frags() end
	act:AddFrags(pts)
	if hasf(s, 2) and team and team.AddScore then team.AddScore(__lemni_eteam(act), pts) end
end }, use = function(e, s, act) MC.game_score.input.applyscore(e, s, "", act) end }

MC.game_end = { input = { endgame = function(e, s)
	if hook.Run("GameEnd") == true then return end
	print("game_end: EndGame")
	local nextmap = GetConVarString("nextlevel") or ""
	if nextmap ~= "" then game.ConsoleCommand("changelevel " .. nextmap .. "\n") end
end } }

local GUI = { input = {} }
local GUI_MAP = { { IN_MOVELEFT, "PressedMoveLeft", "UnpressedMoveLeft" }, { IN_MOVERIGHT, "PressedMoveRight", "UnpressedMoveRight" }, { IN_FORWARD, "PressedForward", "UnpressedForward" }, { IN_BACK, "PressedBack", "UnpressedBack" }, { IN_ATTACK, "PressedAttack", "UnpressedAttack" }, { IN_ATTACK2, "PressedAttack2", "UnpressedAttack2" } }
local function gui_off(e, s)
	local p = s.player
	s.player = nil
	if isvalid(p) then
		if hasf(s, 32) then p:Freeze(false) end
		if hasf(s, 64) and p.DrawViewModel then p:DrawViewModel(true) end
		fire(e, "PlayerOff", p)
	end
	M.CONT[e] = nil
end
GUI.input.activate = function(e, s, p, act)
	if not isvalid(act) or not act:IsPlayer() then return end
	if isvalid(s.player) then gui_off(e, s) end
	s.player = act
	s.lastbtn = E.get(IDX[act], "buttons") or 0
	s.start = now()
	if hasf(s, 32) then act:Freeze(true) end
	if hasf(s, 64) and act.DrawViewModel then act:DrawViewModel(false) end
	fire(e, "PlayerOn", act)
	M.CONT[e] = true
end
GUI.input.deactivate = function(e, s) gui_off(e, s) end
GUI.cont = function(e, s, t)
	local p = s.player
	if not isvalid(p) or not p:Alive() then gui_off(e, s) return end
	local btn = E.get(IDX[p], "buttons") or 0
	local pressed = band(btn, bnot(s.lastbtn))
	local released = band(s.lastbtn, bnot(btn))
	s.lastbtn = btn
	if t - (s.start or t) > 0.1 then
		if hasf(s, 128) and band(pressed, IN_USE) ~= 0 then gui_off(e, s) return end
		if hasf(s, 256) and band(pressed, IN_JUMP) ~= 0 then gui_off(e, s) return end
	end
	local fov = kn(s.lkv, "fieldofview", -1)
	if fov > -1 then
		local d = (e:GetPos() - p:EyePos()):GetNormalized()
		if d:Dot(p:GetAimVector()) < fov then gui_off(e, s) return end
	end
	for _, m in ipairs(GUI_MAP) do
		if band(pressed, m[1]) ~= 0 then fire(e, m[2], p) end
		if band(released, m[1]) ~= 0 then fire(e, m[3], p) end
	end
	if band(bor(pressed, released), IN_MOVELEFT + IN_MOVERIGHT) ~= 0 then
		local x = (band(btn, IN_MOVERIGHT) ~= 0 and 1 or 0) - (band(btn, IN_MOVELEFT) ~= 0 and 1 or 0)
		fire(e, "XAxis", p, x)
	end
	if band(bor(pressed, released), IN_FORWARD + IN_BACK) ~= 0 then
		local y = (band(btn, IN_FORWARD) ~= 0 and 1 or 0) - (band(btn, IN_BACK) ~= 0 and 1 or 0)
		fire(e, "YAxis", p, y)
	end
	if band(bor(pressed, released), IN_ATTACK) ~= 0 then fire(e, "AttackAxis", p, band(btn, IN_ATTACK) ~= 0 and 1 or 0) end
	if band(bor(pressed, released), IN_ATTACK2) ~= 0 then fire(e, "Attack2Axis", p, band(btn, IN_ATTACK2) ~= 0 and 1 or 0) end
end
MC.game_ui = GUI

local function snap_axis(v)
	local best, bi = -1, 1
	local c = { v.x, v.y, v.z }
	for i = 1, 3 do if abs(c[i]) > best then best = abs(c[i]) bi = i end end
	if best > 0.99 then
		local o = { 0, 0, 0 }
		o[bi] = c[bi] > 0 and 1 or -1
		return Vector(o[1], o[2], o[3])
	end
	return v
end
local function attached_phys(s)
	local o = s.target
	if not isvalid(o) then return nil end
	local ph = o:GetPhysicsObject()
	if not IsValid(ph) then return nil end
	return ph, o
end

local FORCE = { input = {} }
local function force_off(e, s)
	if not s.on then return end
	s.on = false
	s.offat = nil
	local ph = attached_phys(s)
	if ph then ph:Wake() end
end
local function force_on(e, s)
	if s.on then return end
	local ph, o = attached_phys(s)
	if not ph then return end
	local lin, ang = Vector(0, 0, 0), Vector(0, 0, 0)
	local cls = CLASSES[e]
	if cls == "phys_torque" then
		ang = ph:WorldToLocalVector(s.axis) * s.force
	else
		local thrust = (s.local_orient and s.local_ang or e:GetAngles()):Forward() * s.force
		if hasf(s, 16) then thrust = thrust * ph:GetMass() end
		if s.local_orient then
			local posw = o:LocalToWorld(s.local_origin)
			local fw = o:LocalToWorld(thrust) - o:GetPos()
			local lv, av = ph:CalculateVelocityOffset(fw, posw)
			lin = ph:WorldToLocalVector(lv)
			ang = av
		else
			local posw = o:LocalToWorld(s.local_origin)
			lin, ang = ph:CalculateVelocityOffset(thrust, posw)
		end
		if not hasf(s, 2) then lin = Vector(0, 0, 0) end
		if not hasf(s, 4) then ang = Vector(0, 0, 0) end
	end
	s.lin, s.ang = lin, ang
	s.lin_save, s.ang_save = lin, ang
	s.on = true
	M.CONT[e] = true
	ph:Wake()
	if s.forcetime and s.forcetime ~= 0 then s.offat = now() + s.forcetime set_think(e, s, s.offat) end
end
FORCE.init = function(e, s, kv)
	s.force = kn(kv, "force", 0)
	s.forcetime = kn(kv, "forcetime", 0)
	s.on = false
	if CLASSES[e] == "phys_torque" then
		s.spawnflags = bor(band(s.spawnflags or 0, bnot(2)), 4 + 16)
		local ax = (vparse(kv.axis) or e:GetPos()) - e:GetPos()
		ax = ax:Length() > 0 and ax:GetNormalized() or Vector(0, 0, 1)
		s.axis = snap_axis(ax)
	end
	s.local_orient = hasf(s, 8)
end
FORCE.activate = function(e, s, kv)
	if not isvalid(s.target) then s.target = find_by_name(kv.attach1 or "")[1] end
	local o = s.target
	s.local_origin = Vector(0, 0, 0)
	if isvalid(o) then
		s.local_origin = o:WorldToLocal(e:GetPos())
		if s.local_orient then local _, la = WorldToLocal(Vector(0, 0, 0), e:GetAngles(), o:GetPos(), o:GetAngles()) s.local_ang = la end
		if hasf(s, 32) then s.local_origin = Vector(0, 0, 0) end
	end
	if hasf(s, 1) then force_on(e, s) end
end
FORCE.cont = function(e, s, t, dt)
	if not s.on then M.CONT[e] = nil return end
	local ph, o = attached_phys(s)
	if not ph then return end
	local lin = s.lin
	if s.local_orient then lin = o:LocalToWorld(lin) - o:GetPos() end
	if lin:LengthSqr() > 0 then ph:AddVelocity(lin * dt) end
	if s.ang:LengthSqr() > 0 then ph:AddAngleVelocity(s.ang * dt) end
end
FORCE.think = function(e, s, t) if s.offat and t >= s.offat then force_off(e, s) end end
FORCE.input.activate = function(e, s) force_on(e, s) end
FORCE.input.deactivate = function(e, s) force_off(e, s) end
FORCE.input.scale = function(e, s, p)
	if not s.on then force_on(e, s) end
	if not s.on then return end
	local k = tonumber(p) or 1
	s.lin = s.lin_save * k
	s.ang = s.ang_save * k
	local ph = attached_phys(s)
	if ph then ph:Wake() end
end
MC.phys_thruster = FORCE
MC.phys_torque = FORCE

local MOTOR = { input = {} }
local function motor_accel(s)
	s.angaccel = s.spinup ~= 0 and abs(s.speed / s.spinup) or abs(s.speed)
end
MOTOR.init = function(e, s, kv)
	s.speed = kn(kv, "speed", 0)
	s.spinup = kn(kv, "spinup", 0)
	s.addaccel = kn(kv, "addangaccel", 0)
	s.inertiafactor = kn(kv, "inertiafactor", 1)
	s.mspeed = 0
	s.lastspeed, s.lastaccel, s.lastforce, s.damping, s.maxtorque = 0, 0, 0, 0, 0
	local ax = (vparse(kv.axis) or e:GetPos()) - e:GetPos()
	local l = ax:Length()
	if l > 1 then s.axis = snap_axis(ax / l) else s.dead = true timer.Simple(0, function() if IsValid(e) then e:Remove() end end) end
end
local function motor_inertia(ph, ax_ls)
	local i = ph:GetInertia()
	return abs(i.x * ax_ls.x) + abs(i.y * ax_ls.y) + abs(i.z * ax_ls.z)
end
local function motor_think_speed(e, s)
	local dt = now() - (s.lasttime or now())
	local target, cur, step = s.speed, s.mspeed, s.angaccel * dt
	if cur < target then cur = math.min(cur + step, target) elseif cur > target then cur = math.max(cur - step, target) end
	s.mspeed = cur
	s.lasttime = now()
	if s.mspeed ~= s.speed then set_think(e, s, now()) end
end
local function motor_on(e, s)
	local ph = attached_phys(s)
	if not ph then return end
	ph:Wake()
	s.lasttime = now() - engine.TickInterval()
	motor_think_speed(e, s)
	M.CONT[e] = true
end
MOTOR.activate = function(e, s, kv)
	if s.dead then return end
	if not isvalid(s.target) then
		local o = find_by_name(kv.attach1 or "")[1]
		if isvalid(o) and o:GetMoveType() == MOVETYPE_VPHYSICS then s.target = o end
	end
	local ph, o = attached_phys(s)
	if not ph then return end
	motor_accel(s)
	local ax_ls = ph:WorldToLocalVector(s.axis)
	s.maxtorque = motor_inertia(ph, ax_ls) * s.inertiafactor * (s.angaccel + s.addaccel)
	s.damping = 1
	if hasf(s, 4) and not s.hinge then
		local lp = o:WorldToLocal(e:GetPos())
		s.hinge = constraint.Axis(o, game.GetWorld(), 0, 0, lp, e:GetPos(), 0, 0, 0, hasf(s, 2) and 1 or 0, o:WorldToLocal(e:GetPos() + s.axis))
	end
	if hasf(s, 1) then motor_on(e, s) end
end
MOTOR.think = function(e, s) motor_think_speed(e, s) end
MOTOR.cont = function(e, s, t, dt)
	if s.mspeed == 0 then return end
	local ph = attached_phys(s)
	if not ph then return end
	local ax_ls = ph:WorldToLocalVector(s.axis)
	local cur = ph:GetAngleVelocity():Dot(ax_ls)
	local inertia = motor_inertia(ph, ax_ls)
	if inertia <= 0 then return end
	local accel = s.mspeed - cur
	local rot = accel * inertia * s.inertiafactor
	if abs(s.lastaccel) > 0 then
		local ds = cur - s.lastspeed
		if ds * accel > 0 then
			local f = 1 - math.Clamp(ds / s.lastaccel, 0, 1)
			rot = rot + s.lastforce * f * s.damping
		elseif cur ~= 0 then
			if abs(ds / s.lastaccel) < 0.05 then rot = rot + s.lastforce * s.damping end
		end
	end
	if s.maxtorque ~= 0 then rot = math.Clamp(rot, -s.maxtorque, s.maxtorque) end
	s.lastforce = rot
	s.lastaccel = rot / inertia
	s.lastspeed = cur
	ph:AddAngleVelocity(ax_ls * (rot / inertia) * dt)
	ph:Wake()
end
MOTOR.input.setspeed = function(e, s, p)
	local v = tonumber(p) or 0
	if s.speed == v then return end
	s.speed = v
	s.lasttime = now()
	set_think(e, s, now())
	motor_accel(s)
	local ph = attached_phys(s)
	if ph then ph:Wake() end
	M.CONT[e] = true
end
MOTOR.input.turnon = function(e, s) motor_on(e, s) end
MOTOR.input.turnoff = function(e, s) s.mspeed = 0 s.nt = nil end
MC.phys_motor = MOTOR

local UPRIGHT = { input = {} }
local function align_axes(test, alignv, cur, damping, scale, maxs)
	local axis = test:Cross(alignv)
	local cosv = test:Dot(alignv)
	local sinv = axis:Length()
	if sinv > 0 then axis = axis / sinv end
	local ang = math.deg(math.atan2(sinv, cosv))
	local a = axis * (scale * ang) - axis * (damping * cur:Dot(axis))
	local l = a:Length()
	if l > maxs and l > 0 then a = a * (maxs / l) end
	return a
end
UPRIGHT.init = function(e, s, kv)
	s.limit = kn(kv, "angularlimit", 15)
	s.on = not hasf(s, 1)
	s.goal = e:GetAngles():Up()
end
UPRIGHT.activate = function(e, s, kv)
	if not isvalid(s.target) then s.target = find_by_name(kv.attach1 or "")[1] end
	if not attached_phys(s) then timer.Simple(0, function() if IsValid(e) then e:Remove() end end) return end
	M.CONT[e] = true
end
UPRIGHT.cont = function(e, s, t, dt)
	if not s.on then return end
	local ph, o = attached_phys(s)
	if not ph then return end
	local cur = ph:GetAngleVelocity()
	local target_ls = ph:WorldToLocalVector(s.goal)
	ph:AddAngleVelocity(align_axes(Vector(0, 0, 1), target_ls, cur, 1.0, 1 / dt, s.limit))
end
UPRIGHT.input.turnon = function(e, s) s.on = true end
UPRIGHT.input.turnoff = function(e, s) s.on = false end
UPRIGHT.input.setangularlimit = function(e, s, p) s.limit = tonumber(p) or s.limit end
MC.phys_keepupright = UPRIGHT

local SPRING = { input = {} }
SPRING.init = function(e, s, kv)
	s.constant = kn(kv, "constant", 150)
	s.length = kn(kv, "length", 0)
	s.damping = kn(kv, "damping", 2)
	s.reldamping = kn(kv, "relativedamping", 0.01)
	s.stretch_only = hasf(s, 1)
	s.p_start = e:GetPos()
	s.p_end = vparse(kv.springaxis) or e:GetPos()
end
SPRING.activate = function(e, s, kv)
	local a = find_by_name(kv.attach1 or "")[1]
	local b = find_by_name(kv.attach2 or "")[1]
	local function near(o, p1, p2) return (o:GetPos() - p1):LengthSqr() < (o:GetPos() - p2):LengthSqr() end
	if isvalid(a) and isvalid(b) and near(a, s.p_end, s.p_start) and near(b, s.p_start, s.p_end) then a, b = b, a end
	s.a, s.b = a, b
	s.la = isvalid(a) and a:WorldToLocal(s.p_start) or s.p_start
	s.lb = isvalid(b) and b:WorldToLocal(s.p_end) or s.p_end
	if s.length == 0 then s.length = (s.p_end - s.p_start):Length() end
	M.CONT[e] = true
end
SPRING.cont = function(e, s, t, dt)
	local a, b = s.a, s.b
	local pa = isvalid(a) and a:LocalToWorld(s.la) or s.la
	local pb = isvalid(b) and b:LocalToWorld(s.lb) or s.lb
	local d = pb - pa
	local len = d:Length()
	if len < 0.001 then return end
	local dir = d / len
	local pha = isvalid(a) and a:GetPhysicsObject() or nil
	local phb = isvalid(b) and b:GetPhysicsObject() or nil
	if pha and not IsValid(pha) then pha = nil end
	if phb and not IsValid(phb) then phb = nil end
	if not pha and not phb then return end
	local va = pha and pha:GetVelocityAtPoint(pa) or Vector(0, 0, 0)
	local vb = phb and phb:GetVelocityAtPoint(pb) or Vector(0, 0, 0)
	local relv = (vb - va):Dot(dir) * 0.0254
	local stretch = (len - s.length) * 0.0254
	if s.stretch_only and stretch <= 0 then return end
	local f = math.max(0, s.constant) * stretch + (math.max(0, s.damping) + math.Clamp(s.reldamping, 0, 1000)) * relv
	local imp = dir * (f * dt / 0.0254)
	if pha then pha:ApplyForceOffset(imp, pa) pha:Wake() end
	if phb then phb:ApplyForceOffset(-imp, pb) phb:Wake() end
end
SPRING.input.setspringconstant = function(e, s, p) s.constant = tonumber(p) or s.constant if __lemni_cspring then __lemni_cspring(e, "setspringconstant", p) end end
SPRING.input.setspringdamping = function(e, s, p) s.damping = tonumber(p) or s.damping if __lemni_cspring then __lemni_cspring(e, "setspringdamping", p) end end
SPRING.input.setspringlength = function(e, s, p) s.length = tonumber(p) or s.length if __lemni_cspring then __lemni_cspring(e, "setspringlength", p) end end
MC.phys_spring = SPRING

MC.skybox_swapper = {
	input = {
		trigger = function(e, s)
			__lemni_cv.__Set("sv_skyname", s.lkv.skyboxname or "")
		end,
	},
}

local MAGNET = { input = {} }
local function magnet_detach(e, s)
	for o, c in pairs(s.held) do
		if IsValid(c) then c:Remove() end
		if isvalid(o) then fire(e, "OnDetach", o) end
	end
	s.held = {}
	s.count = 0
end
MAGNET.init = function(e, s, kv)
	s.force = kn(kv, "forcelimit", 0)
	s.torque = kn(kv, "torquelimit", 0)
	s.massscale = kn(kv, "massScale", kn(kv, "massscale", 0))
	s.maxobjects = kn(kv, "maxobjects", 0)
	s.overriderad = kn(kv, "overridescript", 0)
	s.on = not hasf(s, 2)
	s.held = {}
	s.count = 0
	local model = kv.model
	if model and model ~= "" then
		e:SetModel(model)
		e:PhysicsInit(SOLID_VPHYSICS or 6)
		e:SetMoveType(MOVETYPE_VPHYSICS)
		e:SetSolid(SOLID_VPHYSICS or 6)
		local ph = e:GetPhysicsObject()
		if IsValid(ph) then
			if hasf(s, 4) then ph:EnableMotion(false) else ph:Wake() end
		end
	end
	e:AddCallback("PhysicsCollide", function(ent, data)
		if not s.on then return end
		local o = data.HitEntity
		if not isvalid(o) or o:IsWorld() or s.held[o] then return end
		if s.maxobjects > 0 and s.count >= s.maxobjects then return end
		if hasf(s, 1) and o:GetClass() == "prop_ragdoll" then return end
		local oph = o:GetPhysicsObject()
		if not IsValid(oph) or not oph:IsMotionEnabled() then return end
		timer.Simple(0, function()
			if not IsValid(e) or not IsValid(o) or s.held[o] or not s.on then return end
			local c = constraint.Weld(e, o, 0, 0, s.force, true)
			if IsValid(c) then
				s.held[o] = c
				s.count = s.count + 1
				fire(e, "OnAttach", o)
			end
		end)
	end)
end
MAGNET.input.turnon = function(e, s) s.on = true end
MAGNET.input.turnoff = function(e, s) s.on = false magnet_detach(e, s) end
MAGNET.input.toggle = function(e, s) if s.on then MAGNET.input.turnoff(e, s) else MAGNET.input.turnon(e, s) end end
MC.phys_magnet = MAGNET

local OBS = setmetatable({}, { __mode = "k" })
function PlayerMeta:Spectate(mode)
	local i = IDX[self]
	if not i then return end
	OBS[self] = now()
	E.setint(i, "obsmode", floor(tonumber(mode) or 0))
end
function PlayerMeta:SpectateEntity(e)
	local i = IDX[self]
	if not i then return end
	OBS[self] = now()
	E.setint(i, "obstarget", (isvalid(e) and IDX[e]) or (e == game.GetWorld() and 0) or -1)
end
function PlayerMeta:UnSpectate()
	local i = IDX[self]
	if not i then return end
	OBS[self] = now()
	E.setint(i, "obsmode", 0)
end
function PlayerMeta:GetObserverMode() local i = IDX[self] return i and E.get(i, "obsmode") or 0 end
function PlayerMeta:GetObserverTarget() local i = IDX[self] if not i then return NULL end local t = E.get(i, "obstarget") if t == 0 then return game.GetWorld() end return (t and t > 0) and wrap(t) or NULL end
function PlayerMeta:IsObserver() return self:GetObserverMode() ~= 0 end
local base_tdi = EntityMeta.TakeDamageInfo
local function inner_tdi(self, dmg)
	local s = STATE[self]
	local d = s and s.def
	if d and d.damage and not SCRIPTED[IDX[self] or -1] then
		if d.damage(self, s, dmg) then return true end
	end
	if s and s.damagefilter and s.damagefilter ~= "" then
		local att = dmg:GetAttacker()
		if not M.passes_filter(s.damagefilter, self, att) then return false end
	end
	return base_tdi(self, dmg) == true
end
EntityMeta.TakeDamageInfo = inner_tdi

local SS_NEXT = 0
local HOOKED = false
local prev_tick = __lemni_mapents_tick
function __lemni_mapents_tick(t, dt)
	if prev_tick then prev_tick(t, dt) end
	if not HOOKED and hook and hook.Add then
		HOOKED = true
		__lemni_ihook_add("PlayerSpawn", function(ply) timer.Simple(0, function() if isvalid(ply) then __lemni_equip_on_spawn(ply) end end) end)
	end
	M.ambient_new_players(t)
	if t >= SS_NEXT then
		SS_NEXT = t + 0.5
		local ok, err = pcall(M.ss_update, t)
		if not ok then ErrorNoHalt("soundscape: " .. tostring(err) .. "\n") end
	end
end

local function equip_on_spawn(ply)
	for _, e in ipairs(ents.FindByClass("game_player_equip")) do
		local s = STATE[e]
		if s and not hasf(s, 1) then equip_player(e, s, ply) end
	end
end
__lemni_equip_on_spawn = equip_on_spawn

local DIED = {}
local raw_setint = E.setint
E.setint = function(i, k, v)
	if k == "die" then DIED[i] = true elseif k == "respawn" then DIED[i] = nil end
	return raw_setint(i, k, v)
end
function __lemni_players_think_base() end
function __lemni_should_deaththink(i)
	return DIED[i] or (E.get(i, "obsmode") or 0) == 0
end

local KEEP_CLEANUP = {
	worldspawn = true, env_fog_controller = true, env_sun = true, shadow_control = true, env_tonemap_controller = true, env_skypaint = true,
	sky_camera = true, water_lod_control = true, light_environment = true, lua_run = true, keyframe_rope = true, move_rope = true,
	info_player_start = true, info_player_deathmatch = true, info_player_combine = true, info_player_rebel = true, gmod_player_start = true,
	info_player_terrorist = true, info_player_counterterrorist = true, env_soundscape = true, env_soundscape_proxy = true,
	env_soundscape_triggerable = true, info_ladder_dismount = true, func_useableladder = true, env_wind = true, color_correction = true,
	info_node = true, info_node_hint = true, info_node_air = true, info_node_air_hint = true, info_node_climb = true, info_hint = true,
}
local base_cleanup = __lemni_cleanup_map
function __lemni_cleanup_map(dontSend, filters)
	base_cleanup(dontSend, filters)
	local keep = {}
	for k in pairs(KEEP_CLEANUP) do keep[k] = true end
	if type(filters) == "table" then for _, c in ipairs(filters) do keep[c] = true end end
	M.clear_queue()
	for _, e in ipairs(ents.GetAll()) do
		local s = STATE[e]
		local i = IDX[e]
		if s and s.mapent and i and i > 0 and not e:IsPlayer() and not keep[e:GetClass()] then
			local owner = e.GetOwner and e:GetOwner()
			if not (isvalid(owner) and owner:IsPlayer() and e:IsWeapon()) then e:Remove() end
		end
	end
	__lemni_remove_pending()
	__lemni_remove_flush()
	__lemni_cleanup_round = true
	M.begin_batch()
	local made = {}
	for _, d in ipairs(M.MAPDATA) do
		if not keep[d.cls] then
			local ne = ents.Create(d.cls)
			if isvalid(ne) then
				if d.mcid then E.MCID[ne] = d.mcid end
				for _, p in ipairs(d.kvlist) do if lower(p[1]) ~= "classname" then ne:SetKeyValue(p[1], p[2]) end end
				local s = state(ne)
				s.mapent = true
				if not d.sent then
					E.setstr(IDX[ne], "mapspawn", M.serialize_kv(s))
					E.setint(IDX[ne], "mapent", 1)
					E.setint(IDX[ne], "physinit_map", 1)
				end
				made[#made + 1] = ne
			end
		end
	end
	for _, ne in ipairs(made) do if isvalid(ne) then ne:Spawn() end end
	M.end_batch()
	for _, ne in ipairs(made) do if isvalid(ne) then ne:Activate() end end
	if E.resolve_map_parents then E.resolve_map_parents() end
	__lemni_cleanup_round = false
end

local function map_savefields(e, s)
	local t = {}
	if s.ts ~= nil then t.m_toggle_state = s.ts end
	if s.locked ~= nil then t.m_bLocked = s.locked end
	if s.doorstate ~= nil then t.m_eDoorState = s.doorstate end
	if s.wait ~= nil then t.m_flWait = s.wait end
	if s.speed ~= nil then t.m_flSpeed = s.speed end
	if s.disabled ~= nil then t.m_bDisabled = s.disabled end
	if s.value ~= nil then t.m_OutValue = s.value t.m_bInValue = s.value end
	if s.pos1 then t.m_vecPosition1 = s.pos1 t.m_vecPosition2 = s.pos2 end
	if s.ang1 then t.m_vecAngle1 = s.ang1 t.m_vecAngle2 = s.ang2 end
	if s.dmg ~= nil then t.m_flBlockDamage = s.dmg end
	if s.lkv then t.m_iszMessage = s.lkv.message t.m_target = s.lkv.target t.m_iParent = s.lkv.parentname t.spawnflags = s.sf end
	return t
end
local base_gst = EntityMeta.GetSaveTable
function EntityMeta:GetSaveTable(...)
	local out = base_gst(self, ...)
	local s = STATE[self]
	if s and s.def then for k, v in pairs(map_savefields(self, s)) do out[k] = v end end
	return out
end
local base_giv = EntityMeta.GetInternalVariable
function EntityMeta:GetInternalVariable(k)
	local s = STATE[self]
	if s and s.def then
		local v = map_savefields(self, s)[tostring(k)]
		if v ~= nil then return v end
	end
	return base_giv(self, k)
end

local PLAT_TS_TOP, PLAT_TS_BOTTOM, PLAT_TS_UP, PLAT_TS_DOWN = 0, 1, 2, 3
local PLAT = { input = {} }
local plat_go_up, plat_go_down
local function plat_should_toggle(ut, on)
	if ut ~= 3 and ut ~= 2 then
		if (on and ut == 1) or (not on and ut == 0) then return false end
	end
	return true
end
local function plat_move_sound(e, s)
	if s.snd_playing then estop(e, s.snd_move) end
	esound(e, s.snd_move, s.volume, 75, 100, 0, 6)
	s.snd_playing = true
end
local function plat_stop_sound(e, s)
	if s.snd_playing then estop(e, s.snd_move) s.snd_playing = false end
end
local function plat_arrive(e, s)
	plat_stop_sound(e, s)
	esound(e, s.snd_arrive, s.volume, 75, 100, 0, 1)
end
local function plat_rot_move(e, s, dest)
	if not s.rotplat or not s.mv then return end
	local cur = lang(e)
	local dv = Vector(dest.p - cur.p, dest.y - cur.y, dest.r - cur.r)
	local lin = (s.mv.dest - lpos(e)):Length()
	local t = s.mv.speed > 0 and lin / s.mv.speed or 0
	if t <= 0 then return end
	s.mv.adest = Angle(dest.p, dest.y, dest.r)
	s.mv.aspeed = dv:Length() / t
end
local function plat_hit_top(e, s)
	plat_arrive(e, s)
	s.ts = PLAT_TS_TOP
	if s.rotplat then e:SetAngles(s.rot_end) end
	if not hasf(s, 1) then
		s.godown = now() + 3
		set_think(e, s, s.godown)
	end
end
local function plat_hit_bottom(e, s)
	plat_arrive(e, s)
	s.ts = PLAT_TS_BOTTOM
	if s.rotplat then e:SetAngles(s.rot_start) end
end
plat_go_down = function(e, s)
	plat_move_sound(e, s)
	s.ts = PLAT_TS_DOWN
	s.godown = nil
	M.move_linear(e, s, s.pos2, s.speed, plat_hit_bottom)
	plat_rot_move(e, s, s.rot_start)
end
plat_go_up = function(e, s)
	plat_move_sound(e, s)
	s.ts = PLAT_TS_UP
	s.godown = nil
	M.move_linear(e, s, s.pos1, s.speed, plat_hit_top)
	plat_rot_move(e, s, s.rot_end)
end
PLAT.init = function(e, s, kv)
	s.speed = kn(kv, "speed", 150)
	if s.speed == 0 then s.speed = 150 end
	s.volume = kn(kv, "volume", 0.85)
	if s.volume == 0 then s.volume = 0.85 end
	s.height = kn(kv, "height", 0)
	s.snd_move = ks(kv, "noise1", nil) or "Plat.DefaultMoving"
	s.snd_arrive = ks(kv, "noise2", nil) or "Plat.DefaultArrive"
	if s.snd_move == "" then s.snd_move = "Plat.DefaultMoving" end
	if s.snd_arrive == "" then s.snd_arrive = "Plat.DefaultArrive" end
	e:SetAngles(Angle(0, 0, 0))
	local o = lpos(e)
	local mn, mx = e:OBBMins(), e:OBBMaxs()
	s.pos1 = Vector(o.x, o.y, o.z)
	s.pos2 = Vector(o.x, o.y, s.height ~= 0 and (o.z - s.height) or (o.z - (mx.z - mn.z) + 8))
	if not hasf(s, 1) then
		local tmin = Vector(mn.x + 25, mn.y + 25, mn.z)
		local tmax = Vector(mx.x + 25, mx.y + 25, mx.z + 8)
		tmin.z = tmax.z - (s.pos1.z - s.pos2.z + 8)
		if mx.x - mn.x <= 50 then tmin.x = (mn.x + mx.x) / 2 tmax.x = tmin.x + 1 end
		if mx.y - mn.y <= 50 then tmin.y = (mn.y + mx.y) / 2 tmax.y = tmin.y + 1 end
		s.trig_min = o + tmin
		s.trig_max = o + tmax
		M.CONT[e] = true
	end
	local named = (s.name or "") ~= ""
	s.useok = named
	if named then
		e:SetPos(s.pos1)
		s.ts = PLAT_TS_TOP
	else
		e:SetPos(s.pos2)
		s.ts = PLAT_TS_BOTTOM
	end
	s.rot_start, s.rot_end = Angle(0, 0, 0), Angle(0, 0, 0)
	if CLASSES[e] == "func_platrot" then
		local r = kn(kv, "rotation", 0)
		if r ~= 0 then
			local axis = hasf(s, 64) and Angle(0, 0, 1) or (hasf(s, 128) and Angle(1, 0, 0) or Angle(0, 1, 0))
			s.rot_start = lang(e)
			s.rot_end = Angle(s.rot_start.p + axis.p * r, s.rot_start.y + axis.y * r, s.rot_start.r + axis.r * r)
			s.rotplat = true
		end
		if named then e:SetAngles(s.rot_end) end
	end
end
PLAT.cont = function(e, s)
	if not s.trig_min then return end
	for _, p in ipairs(player.GetAll()) do
		if p:Alive() then
			local pp = p:GetPos()
			local pmn, pmx = pp + p:OBBMins(), pp + p:OBBMaxs()
			if pmx.x >= s.trig_min.x and pmn.x <= s.trig_max.x and pmx.y >= s.trig_min.y and pmn.y <= s.trig_max.y and pmx.z >= s.trig_min.z and pmn.z <= s.trig_max.z then
				if s.ts == PLAT_TS_BOTTOM then
					plat_go_up(e, s)
				elseif s.ts == PLAT_TS_TOP and s.godown then
					s.godown = now() + 1
					set_think(e, s, s.godown)
				end
			end
		end
	end
end
PLAT.think = function(e, s, t)
	if s.godown and t >= s.godown and s.ts == PLAT_TS_TOP then plat_go_down(e, s) end
end
PLAT.use = function(e, s, act, caller, ut, val)
	if not s.useok then return end
	if hasf(s, 1) then
		local on = s.ts == PLAT_TS_BOTTOM
		if not plat_should_toggle(ut or 3, on) then return end
		if s.ts == PLAT_TS_TOP then plat_go_down(e, s) elseif s.ts == PLAT_TS_BOTTOM then plat_go_up(e, s) end
	else
		s.useok = false
		if s.ts == PLAT_TS_TOP then plat_go_down(e, s) end
	end
end
PLAT.input.toggle = function(e, s)
	if hasf(s, 1) then
		if s.ts == PLAT_TS_TOP then plat_go_down(e, s) elseif s.ts == PLAT_TS_BOTTOM then plat_go_up(e, s) end
	else
		s.useok = false
		if s.ts == PLAT_TS_TOP then plat_go_down(e, s) end
	end
end
PLAT.input.goup = function(e, s) if s.ts == PLAT_TS_BOTTOM then plat_go_up(e, s) end end
PLAT.input.godown = function(e, s) if s.ts == PLAT_TS_TOP then plat_go_down(e, s) end end
PLAT.blocked = function(e, s, o)
	if isvalid(o) then hurt(o, 1, DMG_CRUSH, e, e) end
	if s.ts == PLAT_TS_UP then plat_go_down(e, s) elseif s.ts == PLAT_TS_DOWN then plat_go_up(e, s) end
end
MC.func_plat = PLAT
MC.func_platrot = PLAT

local SURF_PANEL, SURF_MAXP, SURF_MAX_SUPPORT, SURF_BREAK_SUPPORT = 12, 16, 6.75, 0.20
local SURF_SMALL_SHARD, SURF_LARGE_SHARD = 4, 7
local SURF = { input = {} }
local function surf_dirs(s)
	local a = (-s.normal):Angle()
	return a, a:Right(), a:Up()
end
local function surf_bit(e, s, w, h, on)
	local off = w + h * s.nw
	if off < 0 or off >= 256 then return end
	if s.bits[off] ~= on then
		s.bits[off] = on
		setprop(e, format("m_RawPanelBitVec.%03d", off), on and 1 or 0)
	end
end
local function surf_set_support(e, s, w, h, v)
	s.support[w] = s.support[w] or {}
	s.support[w][h] = v
	surf_bit(e, s, w, h, v >= 0)
end
local function surf_get_support(s, w, h)
	local c = s.support[w]
	return max(0, c and c[h] or 1)
end
local function surf_is_broken(s, w, h)
	if w < 0 or w >= s.nw or h < 0 or h >= s.nh then return true end
	local c = s.support[w]
	return c ~= nil and c[h] == -1
end
local function surf_shards(e, s, pos, ang, force, fpos, w, h)
	local tile = s.stype == 1
	local p, f = pos, force
	local fr, fg, fb, br, bg, bb = 255, 255, 255, 255, 255, 255
	if tile then
		p = pos - s.normal * 8
		f = force * -0.75
		fr, fg, fb, br, bg, bb = 89, 120, 83, 99, 76, 21
	end
	E.tempent("CTEShatterSurface", { m_vecOrigin = { p.x, p.y, p.z }, m_vecAngles = { ang.p, ang.y, ang.r }, m_vecForce = { f.x, f.y, f.z }, m_vecForcePos = { fpos.x, fpos.y, fpos.z }, m_flWidth = w, m_flHeight = h, m_flShardSize = SURF_SMALL_SHARD, m_nSurfaceType = s.stype, ["m_uchFrontColor[0]"] = fr, ["m_uchFrontColor[1]"] = fg, ["m_uchFrontColor[2]"] = fb, ["m_uchBackColor[0]"] = br, ["m_uchBackColor[1]"] = bg, ["m_uchBackColor[2]"] = bb }, { p.x, p.y, p.z }, nil)
end
local function surf_damage_sound(e)
	esound(e, "Breakable.MatGlass", 1, 75, 100, 0, 0)
end
local surf_break_think
local function surf_break_pane(e, s, w, h)
	if w < 0 or w >= s.nw or h < 0 or h >= s.nh then return end
	s.nbroken = s.nbroken + 1
	surf_set_support(e, s, w, h, -1)
	s.dothink = true
	set_think(e, s, now())
end
local function surf_shatter_pane(e, s, w, h, force, fpos)
	if w < 0 or w >= s.nw or h < 0 or h >= s.nh then return false end
	if surf_is_broken(s, w, h) then return false end
	surf_break_pane(e, s, w, h)
	local a, wd, hd = surf_dirs(s)
	local bp = s.corner + wd * (w * s.pw) + hd * (h * s.ph)
	surf_shards(e, s, bp, a, force, fpos, s.pw, s.ph)
	surf_damage_sound(e)
	return true
end
local function surf_drop_pane(e, s, w, h)
	if w < 0 or w >= s.nw or h < 0 or h >= s.nh then return end
	if surf_is_broken(s, w, h) then return end
	surf_break_pane(e, s, w, h)
	local a, wd, hd = surf_dirs(s)
	local bp = s.corner + wd * (w * s.pw) + hd * (h * s.ph)
	surf_shards(e, s, bp, a, Vector(0, 0, 0), Vector(0, 0, 0), SURF_PANEL, SURF_PANEL)
	surf_damage_sound(e)
	local pane = ents.Create("prop_physics")
	if isvalid(pane) then
		pane:SetModel("models/brokenglass_piece.mdl")
		pane:SetPos(bp)
		pane:SetAngles(a)
		pane:SetCollisionGroup(COLLISION_GROUP_DEBRIS or 1)
		pane:Spawn()
		local ph = pane:GetPhysicsObject()
		if IsValid(ph) then ph:AddAngleVelocity(Vector(math.Rand(-120, 120), math.Rand(-120, 120), math.Rand(-120, 120))) end
		pane:AddCallback("PhysicsCollide", function(p2)
			if p2.lemni_dead then return end
			p2.lemni_dead = true
			timer.Simple(0, function()
				if not IsValid(p2) then return end
				local v = -p2:GetVelocity()
				local pp, pa = p2:GetPos(), p2:GetAngles()
				E.tempent("CTEShatterSurface", { m_vecOrigin = { pp.x, pp.y, pp.z }, m_vecAngles = { pa.p, pa.y, pa.r }, m_vecForce = { v.x, v.y, v.z }, m_vecForcePos = { pp.x, pp.y, pp.z }, m_flWidth = SURF_PANEL, m_flHeight = SURF_PANEL, m_flShardSize = SURF_SMALL_SHARD, m_nSurfaceType = 0, ["m_uchFrontColor[0]"] = 255, ["m_uchFrontColor[1]"] = 255, ["m_uchFrontColor[2]"] = 255, ["m_uchBackColor[0]"] = 255, ["m_uchBackColor[1]"] = 255, ["m_uchBackColor[2]"] = 255 }, { pp.x, pp.y, pp.z }, nil)
				p2:Remove()
			end)
		end)
	end
end
local function surf_break_all(e, s)
	for w = 0, s.nw - 1 do for h = 0, s.nh - 1 do surf_break_pane(e, s, w, h) end end
	s.nbroken = s.nw * s.nh
end
local function surf_recalc(s, w, h)
	local v = 0.01
	v = v + ((h == s.nh - 1) and 1.0 or surf_get_support(s, w, h + 1))
	v = v + ((h == 0) and 1.25 or 1.25 * surf_get_support(s, w, h - 1))
	v = v + ((w == 0) and 1.0 or surf_get_support(s, w - 1, h))
	v = v + ((w == s.nw - 1) and 1.0 or surf_get_support(s, w + 1, h))
	v = v + ((h == 0 or w == 0) and 1.0 or surf_get_support(s, w - 1, h - 1))
	v = v + ((h == 0 or w == s.nw - 1) and 1.0 or surf_get_support(s, w + 1, h - 1))
	v = v + ((h == s.nh - 1 or w == s.nw - 1) and 0.25 or 0.25 * surf_get_support(s, w + 1, h + 1))
	v = v + ((h == s.nh - 1 or w == 0) and 0.25 or 0.25 * surf_get_support(s, w - 1, h + 1))
	return v
end
surf_break_think = function(e, s)
	if s.stype == 1 then return end
	local calc = {}
	for w = 0, s.nw - 1 do
		calc[w] = {}
		for h = 0, s.nh - 1 do if not surf_is_broken(s, w, h) then calc[w][h] = surf_recalc(s, w, h) end end
	end
	local brk = SURF_BREAK_SUPPORT * (s.fragility / 100)
	for w = 0, s.nw - 1 do
		for h = 0, s.nh - 1 do
			if not surf_is_broken(s, w, h) then
				surf_set_support(e, s, w, h, calc[w][h] / SURF_MAX_SUPPORT)
				if s.support[w][h] < brk then
					if math.random(0, 1) == 1 then surf_drop_pane(e, s, w, h) else surf_shatter_pane(e, s, w, h, Vector(0, 0, 0), Vector(0, 0, 0)) end
					set_think(e, s, now())
				end
			end
		end
	end
end
local function surf_pane_pos(s, p)
	local _, wd, hd = surf_dirs(s)
	local v = p - s.corner
	return wd:Dot(v) / s.pw, hd:Dot(v) / s.ph
end
local function surf_die(e, s, breaker, dir)
	if s.broken then return end
	local sd = util.GetSurfaceData and util.GetSurfaceData(util.GetSurfaceIndex(s.stype == 1 and "tile" or "glass"))
	esound(e, sd and sd.breakSound or "Glass.Break", 1, 75, 100, 0, 0)
	s.broken = true
	e:SetHealth(0)
	fire(e, "OnBreak", isvalid(breaker) and breaker or e)
	local fdir = -1
	if dir and dir:LengthSqr() > 0.001 and s.normal:Dot(dir) < 0 then
		s.ll = s.ll + s.normal s.lr = s.lr + s.normal s.ul = s.ul + s.normal s.ur = s.ur + s.normal
		s.normal = -s.normal
		fdir = 1
	end
	local vw = s.ll - s.lr
	local vh = s.ll - s.ul
	s.normal = vw:Cross(vh):GetNormalized()
	local a, wd, hd = surf_dirs(s)
	if math.abs(wd:Dot(vw)) < 0.5 then vw, vh = vh * fdir, vw * fdir end
	local left = wd:Dot(vw) < 0
	local lower = hd:Dot(vh) < 0
	if left then s.corner = lower and s.ll or s.ul else s.corner = lower and s.lr or s.ur end
	local fw, fh = vw:Length(), vh:Length()
	s.nw = math.min(math.floor(fw / SURF_PANEL), SURF_MAXP)
	s.nh = math.min(math.floor(fh / SURF_PANEL), SURF_MAXP)
	if s.nw < 1 then s.nw = 1 end
	if s.nh < 1 then s.nh = 1 end
	s.pw = fw / s.nw
	s.ph = fh / s.nh
	for w = 0, SURF_MAXP - 1 do for h = 0, SURF_MAXP - 1 do s.support[w] = s.support[w] or {} s.support[w][h] = 1 end end
	for i = 0, 255 do s.bits[i] = nil end
	for w = 0, s.nw - 1 do for h = 0, s.nh - 1 do surf_bit(e, s, w, h, true) end end
	setprop(e, "m_nNumWide", s.nw)
	setprop(e, "m_nNumHigh", s.nh)
	setfloat(e, "m_flPanelWidth", s.pw)
	setfloat(e, "m_flPanelHeight", s.ph)
	E.setvec(IDX[e], "prop:m_vNormal", s.normal.x, s.normal.y, s.normal.z)
	E.setvec(IDX[e], "prop:m_vCorner", s.corner.x, s.corner.y, s.corner.z)
	setprop(e, "m_bIsBroken", 1)
	E.setint(IDX[e], "physdestroy", 1)
	addsf(e, bor(FSOLID_TRIGGER, FSOLID_NOT_SOLID))
	E.setint(IDX[e], "wanttouch", 1)
end
SURF.init = function(e, s, kv)
	s.stype = kn(kv, "surfacetype", 0)
	s.fragility = kn(kv, "fragility", 100)
	s.ll = vparse(kv.lowerleft) or Vector(0, 0, 0)
	s.ul = vparse(kv.upperleft) or Vector(0, 0, 0)
	s.lr = vparse(kv.lowerright) or Vector(0, 0, 0)
	s.ur = vparse(kv.upperright) or Vector(0, 0, 0)
	s.normal = Vector(0, 0, 0)
	s.corner = Vector(0, 0, 0)
	s.support, s.bits = {}, {}
	s.nw, s.nh, s.pw, s.ph, s.nbroken = 0, 0, 0, 0, 0
	local err = kn(kv, "error", 0)
	if err ~= 0 then timer.Simple(0, function() if IsValid(e) then e:Remove() end end) return end
	e:SetCollisionGroup(COLLISION_GROUP_BREAKABLE_GLASS or 6)
	setprop(e, "m_nSurfaceType", s.stype)
	setprop(e, "m_bIsBroken", 0)
	for i = 0, 255 do setprop(e, format("m_RawPanelBitVec.%03d", i), 1) s.bits[i] = true end
	e:SetHealth(kn(kv, "health", 1))
	setprop(e, "m_takedamage", 2)
	e:AddCallback("PhysicsCollide", function(ent, data)
		if s.broken or not data then return end
		local other = data.HitEntity
		local m = IsValid(data.HitObject) and data.HitObject:GetMass() or 0
		local speed = data.Speed or 0
		local dmg = 0.5 * m * (speed * 0.0254) ^ 2 / 100
		if dmg > 10 then
			local n = data.HitNormal or Vector(0, 0, 0)
			surf_die(e, s, other, n)
			local fw, fh = surf_pane_pos(s, data.HitPos or e:WorldSpaceCenter())
			for w = math.floor(fw) - 1, math.floor(fw) + 1 do for h = math.floor(fh) - 1, math.floor(fh) + 1 do surf_shatter_pane(e, s, w, h, n * speed, data.HitPos or e:WorldSpaceCenter()) end end
		end
	end)
end
SURF.think = function(e, s, t)
	if s.dothink then s.dothink = false surf_break_think(e, s) end
end
SURF.damage = function(e, s, dmg)
	local dt = dmg:GetDamageType()
	local att = dmg:GetAttacker()
	local pos = dmg:GetDamagePosition()
	local force = dmg:GetDamageForce()
	local dir = force:LengthSqr() > 0 and force:GetNormalized() or (isvalid(att) and (pos - att:WorldSpaceCenter()):GetNormalized() or Vector(0, 0, 0))
	if not s.broken and dt == DMG_CRUSH then surf_die(e, s, att, force) return true end
	if s.stype == 0 and band(dt, DMG_BLAST) ~= 0 and not s.broken then
		local inf = dmg:GetInflictor()
		local v = (isvalid(inf) and inf:GetPos() or pos) - e:WorldSpaceCenter()
		surf_die(e, s, att, v:GetNormalized())
	end
	if s.stype == 0 and band(dt, 4) ~= 0 and not s.broken then surf_die(e, s, att, force) end
	local was = s.broken
	e:SetHealth(e:Health() - dmg:GetDamage())
	fire(e, "OnHealthChanged", att, e:Health())
	if not s.broken then surf_die(e, s, att, dir) end
	if band(dt, bor(DMG_BULLET or 2, 128)) ~= 0 then
		local fw, fh = surf_pane_pos(s, pos)
		local nw, nh = math.floor(fw), math.floor(fh)
		if surf_shatter_pane(e, s, nw, nh, dir * 500, pos) then
			local ed = EffectData()
			ed:SetNormal(s.normal)
			ed:SetOrigin(pos)
			util.Effect("GlassImpact", ed)
		end
		if s.stype == 0 then
			local wr, hr = fw - nw, fh - nh
			if wr > 0.8 and nw ~= s.nw - 1 then surf_shatter_pane(e, s, nw + 1, nh, dir * 500, pos) elseif wr < 0.2 and nw ~= 0 then surf_shatter_pane(e, s, nw - 1, nh, dir * 500, pos) end
			if hr > 0.8 and nh ~= s.nh - 1 then surf_shatter_pane(e, s, nw, nh + 1, dir * 500, pos) elseif hr < 0.2 and nh ~= 0 then surf_shatter_pane(e, s, nw, nh - 1, dir * 500, pos) end
			if math.random(0, 1) == 0 then
				surf_shatter_pane(e, s, nw, nh + 1, dir * 1000, pos)
				if math.random(0, 1) == 0 then surf_shatter_pane(e, s, nw, nh + 2, dir * 1000, pos) end
			end
		end
	elseif band(dt, bor(DMG_BLAST, 2097152)) ~= 0 then
		if s.stype == 1 then
			local fw, fh = surf_pane_pos(s, isvalid(att) and att:GetPos() or pos)
			local nw, nh = math.floor(fw), math.floor(fh)
			for w = nw - 4, nw + 3 do for h = nh - 4, nh + 3 do if math.abs(nw - w) + math.abs(nh - h) < math.random(2, 5) then surf_shatter_pane(e, s, w, h, dir * 500, pos) end end end
		else
			local bd = (s.normal:Dot(dir) > 0 and 3000 or -3000) * s.normal
			if s.nbroken >= s.nw * s.nh then return true end
			local a, wd, hd = surf_dirs(s)
			if s.nbroken < 0.1 * s.nw * s.nh then
				surf_shards(e, s, s.corner, a, bd, pos, s.nw * s.pw, s.nh * s.ph)
			else
				for w = 0, s.nw - 1 do
					local cnt = 0
					local h = 0
					while h < s.nh do
						if not surf_is_broken(s, w, h) then cnt = cnt + 1
						elseif cnt > 0 then
							surf_shards(e, s, s.corner + wd * (w * s.pw) + hd * ((h - cnt) * s.ph), a, bd, pos, s.pw, cnt * s.ph)
							cnt = 0
						end
						h = h + 1
					end
					if cnt > 0 then surf_shards(e, s, s.corner + wd * (w * s.pw) + hd * ((h - cnt) * s.ph), a, bd, pos, s.pw, cnt * s.ph) end
				end
			end
			surf_break_all(e, s)
		end
	end
	return true
end
SURF.touch = function(e, s, o)
	if not s.broken or not isvalid(o) then return end
	if s.stype == 1 and o:GetVelocity():Length() < 500 then return end
	local mn, mx = o:WorldSpaceAABB()
	local function proj(p) local d = s.normal:Dot(p - s.corner) return p + s.normal * d end
	local w1, h1 = surf_pane_pos(s, proj(mx))
	local w2, h2 = surf_pane_pos(s, proj(mn))
	local minw = math.floor(math.max(0, math.min(w1, w2)))
	local maxw = math.ceil(math.min(s.nw, math.max(w1, w2)))
	local minh = math.floor(math.max(0, math.min(h1, h2)))
	local maxh = math.ceil(math.min(s.nh, math.max(h1, h2)))
	local hv = o:GetVelocity() * 5
	local op = o:GetPos()
	for h = minh, maxh - 1 do
		if math.random(0, 1) == 1 then surf_shatter_pane(e, s, minw - 1, h, hv, op) end
		for w = minw, maxw - 1 do surf_shatter_pane(e, s, w, h, hv, op) end
		if math.random(0, 1) == 1 then surf_shatter_pane(e, s, maxw + 1, h, hv, op) end
	end
end
SURF.input.shatter = function(e, s, p)
	local v = vparse(p) or Vector(0.5, 0.5, 0)
	if not s.broken then surf_die(e, s, nil, Vector(0, 0, 0)) end
	local cx, cy = v.x * s.nw, v.y * s.nh
	local minx = math.max(0, math.floor(cx - v.z / s.pw))
	local maxx = math.min(s.nw, math.floor(cx + v.z / s.pw) + 1)
	local miny = math.max(0, math.floor(cy - v.z / s.ph))
	local maxy = math.min(s.nh, math.floor(cy + v.z / s.ph) + 1)
	local _, wd, hd = surf_dirs(s)
	local acx, acy = cx * s.pw, cy * s.ph
	for w = minx, maxx - 1 do
		for h = miny, maxy - 1 do
			local px, py = (w + 0.5) * s.pw, (h + 0.5) * s.pw
			if (px - acx) ^ 2 + (py - acy) ^ 2 <= v.z * v.z then
				surf_shatter_pane(e, s, w, h, s.normal * 500, s.corner + wd * (w * s.pw) + hd * (h * s.ph))
			end
		end
	end
end
SURF.input["break"] = function(e, s, p, act) surf_die(e, s, act, Vector(0, 0, 0)) surf_break_all(e, s) end
MC.func_breakable_surf = SURF

local ROPE = { input = {}, brushphys = false }
ROPE.init = function(e, s, kv)
	local i = IDX[e]
	e:SetLocalAngles(Angle(0, 0, 0))
	setfloat(e, "m_Width", kn(kv, "width", 2))
	setfloat(e, "m_TextureScale", kn(kv, "texturescale", 1))
	setprop(e, "m_Slack", floor(kn(kv, "slack", 0)))
	setprop(e, "m_Subdiv", floor(kn(kv, "subdiv", 2)))
	local ty = floor(kn(kv, "type", 0))
	setprop(e, "m_nSegments", ty == 0 and 10 or (ty == 1 and 4 or 2))
	s.locked = kb(kv, "dangling", false) and 1 or 3
	setprop(e, "m_fLockedPoints", s.locked)
	local flags = bor(8, 64)
	if kb(kv, "collide", false) then flags = bor(flags, 4) end
	if kb(kv, "barbed", false) then flags = bor(flags, 2) end
	if kb(kv, "breakable", false) then flags = bor(flags, 16) end
	if kb(kv, "nowind", false) then flags = bor(flags, 32) end
	s.ropeflags = flags
	setprop(e, "m_RopeFlags", flags)
	local mat = ks(kv, "ropematerial", "")
	if mat == "" then mat = ks(kv, "ropeshader", "cable/cable") end
	if not mat:lower():find("%.vmt$") then mat = mat .. ".vmt" end
	setprop(e, "m_iRopeMaterialModelIndex", E.precache_model(mat) or 0)
	E.setint(i, "handle:m_hStartPoint", i)
	E.setint(i, "handle:m_hEndPoint", -1)
	setprop(e, "m_RopeLength", 0)
end
ROPE.activate = function(e, s, kv)
	local i = IDX[e]
	local nk = ks(kv, "nextkey", "")
	local t = nk ~= "" and find_by_name(nk)[1] or nil
	local flags = s.ropeflags or bor(8, 64)
	if t and isvalid(t) then
		E.setint(i, "handle:m_hEndPoint", IDX[t])
		if hasf(s, 1) then flags = bor(flags, 1) end
		setprop(e, "m_RopeLength", floor((t:GetPos() - e:GetPos()):Length()))
	elseif band(s.locked or 3, 2) ~= 0 then
		flags = band(flags, bnot(8))
	end
	s.ropeflags = flags
	setprop(e, "m_RopeFlags", flags)
end
ROPE.input.setscrollspeed = function(e, s, p) setfloat(e, "m_flScrollSpeed", tonumber(p) or 0) end
ROPE.input.setforce = function(e, s, p) end
ROPE.input["break"] = function(e, s) e:Remove() end
MC.keyframe_rope = ROPE
MC.move_rope = ROPE
local function ornament_attach(e, name)
	local t = find_by_name(name or "")[1]
	if not isvalid(t) then return end
	e:SetParent(t)
	e:SetLocalPos(Vector(0, 0, 0))
	e:SetLocalAngles(Angle(0, 0, 0))
	addfx(e, 1)
	remfx(e, EF_NODRAW)
end
PDYN.input.setattached = function(e, s, p) if CLASSES[e] == "prop_dynamic_ornament" then ornament_attach(e, p) end end
PDYN.input.detach = function(e, s) if CLASSES[e] == "prop_dynamic_ornament" then e:SetParent(nil) addfx(e, EF_NODRAW) end end
PDYN.activate = function(e, s, kv)
	if CLASSES[e] == "prop_dynamic_ornament" then
		local o = ks(kv, "initialowner", "")
		if o ~= "" then ornament_attach(e, o) end
	end
end

local DLIGHT = { input = {}, brushphys = false }
local function dlight_color(e, v)
	local r, g, b = tostring(v or ""):match("(%S+)%s+(%S+)%s+(%S+)")
	if r then e:SetColor(Color(tonumber(r) or 255, tonumber(g) or 255, tonumber(b) or 255, 255)) end
end
DLIGHT.init = function(e, s, kv)
	dlight_color(e, kv._light or "255 255 255")
	setprop(e, "m_Exponent", floor(kn(kv, "brightness", 0)))
	setfloat(e, "m_Radius", kn(kv, "distance", 120))
	setfloat(e, "m_InnerAngle", kn(kv, "_inner_cone", 0))
	setfloat(e, "m_OuterAngle", kn(kv, "_cone", 0))
	setfloat(e, "m_SpotRadius", kn(kv, "spotlight_radius", 0))
	setprop(e, "m_LightStyle", floor(kn(kv, "style", 0)))
	s.dflags = band(s.sf or 0, 15)
	s.don = true
	setprop(e, "m_Flags", s.dflags)
	if kv.pitch and kv.pitch ~= "" then local a = e:GetLocalAngles() e:SetLocalAngles(Angle(kn(kv, "pitch", 0), a.y, a.r)) end
	setprop(e, "m_nSolidType", 0)
end
DLIGHT.input.turnon = function(e, s) s.don = true setprop(e, "m_Flags", s.dflags or 0) end
DLIGHT.input.turnoff = function(e, s) s.don = false setprop(e, "m_Flags", 3) end
DLIGHT.input.toggle = function(e, s) if s.don == false then DLIGHT.input.turnon(e, s) else DLIGHT.input.turnoff(e, s) end end
DLIGHT.input.color = function(e, s, p) dlight_color(e, p) end
DLIGHT.input.brightness = function(e, s, p) setprop(e, "m_Exponent", floor(tonumber(p) or 0)) end
DLIGHT.input.distance = function(e, s, p) setfloat(e, "m_Radius", tonumber(p) or 0) end
DLIGHT.input._inner_cone = function(e, s, p) setfloat(e, "m_InnerAngle", tonumber(p) or 0) end
DLIGHT.input._cone = function(e, s, p) setfloat(e, "m_OuterAngle", tonumber(p) or 0) end
DLIGHT.input.spotlight_radius = function(e, s, p) setfloat(e, "m_SpotRadius", tonumber(p) or 0) end
DLIGHT.input.style = function(e, s, p) setprop(e, "m_LightStyle", floor(tonumber(p) or 0)) end
MC.light_dynamic = DLIGHT
MC.shadow_control = { brushphys = false, init = function(e) e:SetLocalAngles(Angle(0, 0, 0)) end }
