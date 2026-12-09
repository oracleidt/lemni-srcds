local M = __lemni_mapapi
local I = __lemni_int
local IDX, E, state, wrap, call_ent, SCRIPTED, CLASSES, STATE = I.IDX, I.E, I.state, I.wrap, I.call_ent, I.SCRIPTED, I.CLASSES, I.STATE
local MC = M.MC
local band, bor, bnot = bit.band, bit.bor, bit.bnot
local floor, abs, min, max, sqrt = math.floor, math.abs, math.min, math.max, math.sqrt
local lower, format = string.lower, string.format
local vparse, aparse, cparse, kn, kb, ks, hasf = M.vparse, M.aparse, M.cparse, M.kn, M.kb, M.ks, M.hasf
local lpos, lang, setprop, setfloat, getprop, addfx, remfx, addsf, remsf = M.lpos, M.lang, M.setprop, M.setfloat, M.getprop, M.addfx, M.remfx, M.addsf, M.remsf
local find_by_name, resolve, fire, max_delay, set_think = M.find_by_name, M.resolve, M.fire_output, M.max_delay, M.set_think
local esound, estop, move_linear, move_angular, stop_move = M.esound, M.estop, M.move_linear, M.move_angular, M.stop_move
local valid, isvalid, now, hurt = M.valid, M.isvalid, M.now, M.hurt

local EF_NOSHADOW, EF_NODRAW = 16, 32
local FSOLID_NOT_SOLID, FSOLID_TRIGGER, FSOLID_USE_TRIGGER_BOUNDS = 4, 8, 128
local DMG_GENERIC, DMG_CRUSH, DMG_BULLET, DMG_BURN, DMG_BLAST = 0, 1, 2, 8, 64
local TS_AT_TOP, TS_AT_BOTTOM, TS_GOING_UP, TS_GOING_DOWN = 0, 1, 2, 3
local USE_OFF, USE_ON, USE_SET, USE_TOGGLE = 0, 1, 2, 3
local MOVETYPE_NONE, MOVETYPE_LADDER, MOVETYPE_NOCLIP, MOVETYPE_VPHYSICS = 0, 9, 8, 6
local IN_USE = 32

local function inherit(base, t) local d = {} for k, v in pairs(base) do d[k] = v end if t then for k, v in pairs(t) do d[k] = v end end if base.input then d.input = {} for k, v in pairs(base.input) do d.input[k] = v end if t and t.input then for k, v in pairs(t.input) do d.input[k] = v end end end return d end

local function movedir_of(kv, key)
	local a = aparse(kv[key or "movedir"] or "0 0 0")
	if a.p == 0 and a.y == -1 and a.r == 0 then return Vector(0, 0, 1) end
	if a.p == 0 and a.y == -2 and a.r == 0 then return Vector(0, 0, -1) end
	return a:Forward()
end

local function obbsize(e)
	local mn, mx = e:OBBMins(), e:OBBMaxs()
	return mx - mn
end

local function dotabs(a, b) return abs(a.x * b.x) + abs(a.y * b.y) + abs(a.z * b.z) end

local function brush_solid(e, on)
	if on then remsf(e, FSOLID_NOT_SOLID) else addsf(e, FSOLID_NOT_SOLID) end
	local i = IDX[e]
	if on then E.setint(i, "physinit_map", 1) else E.setint(i, "physremove", 1) end
end

local function update_area_portals(e, s, open)
	local name = e:GetName()
	if name == "" then return end
	for _, ap in ipairs(ents.FindByClass("func_areaportal")) do
		local as = STATE[ap]
		if as and as.lkv and lower(as.lkv.target or "") == lower(name) then
			if as.def and as.def.setstate then as.def.setstate(ap, as, open) end
		end
	end
	for _, ap in ipairs(ents.FindByClass("func_areaportalwindow")) do end
end

local DOOR = { input = {} }
local function door_rotating(s) return s.rot end
local function door_play_move(e, s, closing)
	if hasf(s, 4096) then return end
	if s.snd_moving_playing then estop(e, s.snd_moving_playing) end
	local snd = (closing and s.snd_closemove) or s.snd_move
	s.snd_moving_playing = snd
	esound(e, snd)
end
local function door_play_stop(e, s, closing)
	if hasf(s, 4096) then return end
	if s.snd_moving_playing then estop(e, s.snd_moving_playing) s.snd_moving_playing = nil end
	esound(e, (closing and s.snd_closestop) or s.snd_stop)
end

local door_go_down
local function door_hit_top(e, s)
	door_play_stop(e, s, false)
	s.ts = TS_AT_TOP
	if hasf(s, 32) or s.wait == -1 then
		s.touchok = true
	else
		s.waitdown = now() + s.wait
		set_think(e, s, s.waitdown)
	end
	if hasf(s, 1) then fire(e, "OnFullyClosed", s.activator) else fire(e, "OnFullyOpen", s.activator) end
end
local function door_hit_bottom(e, s)
	door_play_stop(e, s, true)
	s.ts = TS_AT_BOTTOM
	s.touchok = true
	if hasf(s, 1) then fire(e, "OnFullyOpen", s.activator) else fire(e, "OnFullyClosed", s.activator) end
	s.portalclose = now() + 0.5
	set_think(e, s, s.portalclose)
end
local function door_go_up(e, s)
	update_area_portals(e, s, true)
	if s.ts ~= TS_GOING_UP and s.ts ~= TS_GOING_DOWN then door_play_move(e, s, false) end
	s.ts = TS_GOING_UP
	s.waitdown = nil
	s.portalclose = nil
	if s.rot then
		local sign = 1
		local act = s.activator
		if isvalid(act) and not hasf(s, 16) and s.moveang.y ~= 0 then
			local org = e:GetPos()
			local vec = act:GetPos() - org
			local a = act:IsPlayer() and act:EyeAngles() or act:GetAngles()
			a = Angle(0, a.y, 0)
			local vnext = (act:GetPos() + a:Forward() * 10) - org
			if (vec.x * vnext.y - vec.y * vnext.x) < 0 then sign = -1 end
		end
		local a2 = s.ang2
		move_angular(e, s, Angle(a2.p * sign, a2.y * sign, a2.r * sign), s.speed, door_hit_top)
	else
		move_linear(e, s, s.pos2, s.speed, door_hit_top)
	end
	if hasf(s, 1) then fire(e, "OnClose", s.activator) else fire(e, "OnOpen", s.activator) end
end
door_go_down = function(e, s)
	if s.ts ~= TS_GOING_UP and s.ts ~= TS_GOING_DOWN then door_play_move(e, s, true) end
	s.ts = TS_GOING_DOWN
	s.waitdown = nil
	if s.rot then move_angular(e, s, s.ang1, s.speed, door_hit_bottom) else move_linear(e, s, s.pos1, s.speed, door_hit_bottom) end
	if hasf(s, 1) then fire(e, "OnOpen", s.activator) else fire(e, "OnClose", s.activator) end
end
local function door_activate(e, s)
	if hasf(s, 32) and s.ts == TS_AT_TOP then
		door_go_down(e, s)
	else
		if not hasf(s, 4096) then esound(e, s.snd_unlocked) end
		if s.ts ~= TS_AT_TOP and s.ts ~= TS_GOING_UP then door_go_up(e, s) end
	end
end
DOOR.init = function(e, s, kv)
	s.speed = kn(kv, "speed", 100)
	if s.speed == 0 then s.speed = 100 end
	s.wait = kn(kv, "wait", 4)
	s.lip = kn(kv, "lip", 0)
	s.dmg = kn(kv, "dmg", 0)
	s.forceclosed = kb(kv, "forceclosed", false)
	s.ignorenonplayer = kb(kv, "ignoredebris", false)
	s.locked = hasf(s, 2048)
	s.ts = TS_AT_BOTTOM
	s.touchok = true
	local cls = CLASSES[e]
	s.rot = cls == "func_door_rotating"
	local defmove, defstop, deflock = "DoorSound.DefaultMove", "DoorSound.DefaultArrive", "DoorSound.DefaultLocked"
	if s.rot then defmove, defstop, deflock = "RotDoorSound.DefaultMove", "RotDoorSound.DefaultArrive", "RotDoorSound.DefaultLocked" end
	s.snd_move = ks(kv, "noise1", defmove)
	s.snd_stop = ks(kv, "noise2", defstop)
	s.snd_closemove = ks(kv, "startclosesound", nil)
	s.snd_closestop = ks(kv, "closesound", nil)
	s.snd_locked = ks(kv, "locked_sound", deflock)
	s.snd_unlocked = ks(kv, "unlocked_sound", "DoorSound.Null")
	if s.rot then
		if hasf(s, 64) then s.moveang = Angle(0, 0, 1) elseif hasf(s, 128) then s.moveang = Angle(1, 0, 0) else s.moveang = Angle(0, 1, 0) end
		if hasf(s, 2) then s.moveang = Angle(-s.moveang.p, -s.moveang.y, -s.moveang.r) end
		local dist = kn(kv, "distance", 90)
		s.ang1 = lang(e)
		s.ang2 = Angle(s.ang1.p + s.moveang.p * dist, s.ang1.y + s.moveang.y * dist, s.ang1.r + s.moveang.r * dist)
		if hasf(s, 1) then
			e:SetLocalAngles(s.ang2)
			s.ang2, s.ang1 = s.ang1, s.ang2
		end
		if kn(kv, "spawnpos", 0) == 1 then e:SetLocalAngles(s.ang2) s.ts = TS_AT_TOP end
	else
		s.movedir = movedir_of(kv)
		s.pos1 = lpos(e)
		local sz = obbsize(e) - Vector(2, 2, 2)
		s.pos2 = s.pos1 + s.movedir * (dotabs(s.movedir, sz) - s.lip)
		if hasf(s, 1) then
			e:SetLocalPos(s.pos2)
			s.pos2 = s.pos1
			s.pos1 = lpos(e)
		end
		if kn(kv, "spawnpos", 0) == 1 then e:SetLocalPos(s.pos2) s.ts = TS_AT_TOP end
	end
	setprop(e, "m_vecFinalDest", s.rot and Vector(s.ang1.p, s.ang1.y, s.ang1.r) or s.pos1)
end
DOOR.activate = function(e, s)
	update_area_portals(e, s, s.ts ~= TS_AT_BOTTOM)
end
DOOR.think = function(e, s, t)
	if s.waitdown and t >= s.waitdown then
		s.waitdown = nil
		if s.ts == TS_AT_TOP then door_go_down(e, s) end
	end
	if s.portalclose and t >= s.portalclose then
		s.portalclose = nil
		if s.ts == TS_AT_BOTTOM then update_area_portals(e, s, false) end
	end
	local nt = s.waitdown or s.portalclose
	if nt then set_think(e, s, nt) end
end
DOOR.use = function(e, s, act, caller, ut, val)
	s.activator = act
	if isvalid(act) and act:IsPlayer() then
		if hasf(s, 32768) then return end
		if not hasf(s, 256) then if not hasf(s, 4096) then esound(e, s.snd_locked) end return end
	end
	local allow
	if hasf(s, 65536) then
		allow = (s.ts == TS_AT_BOTTOM or s.ts == TS_GOING_DOWN) or (hasf(s, 32) and (s.ts == TS_AT_TOP or s.ts == TS_GOING_UP))
	else
		allow = s.ts == TS_AT_BOTTOM or (hasf(s, 32) and s.ts == TS_AT_TOP)
	end
	if allow then
		if s.locked then
			fire(e, "OnLockedUse", act, nil, caller)
			if not hasf(s, 4096) then esound(e, s.snd_locked) end
		else
			door_activate(e, s)
		end
	end
end
DOOR.start = function(e, s, o)
	if not o:IsPlayer() then return end
	if not hasf(s, 1024) or not s.touchok then return end
	if s.locked then
		fire(e, "OnLockedUse", o)
		if not hasf(s, 4096) then esound(e, s.snd_locked) end
		return
	end
	s.activator = o
	s.touchok = false
	door_activate(e, s)
end
DOOR.blocked = function(e, s, o)
	if s.dmg ~= 0 and isvalid(o) then hurt(o, s.dmg, DMG_CRUSH, e, e) end
	if isvalid(o) and not o:IsPlayer() and s.ignorenonplayer then return end
	if s.forceclosed then return end
	if s.wait >= 0 then
		if s.ts == TS_GOING_DOWN then door_go_up(e, s) else door_go_down(e, s) end
	end
end
DOOR.blockstart = function(e, s, o)
	if s.ts == TS_GOING_UP then fire(e, "OnBlockedOpening", o) else fire(e, "OnBlockedClosing", o) end
end
DOOR.blockend = function(e, s)
	if s.ts == TS_GOING_UP then fire(e, "OnUnblockedOpening", s.activator) else fire(e, "OnUnblockedClosing", s.activator) end
end
DOOR.input.open = function(e, s, p, act)
	s.activator = act
	if s.ts == TS_AT_TOP or s.ts == TS_GOING_UP then return end
	if s.locked then return end
	if not hasf(s, 4096) then esound(e, s.snd_unlocked) end
	door_go_up(e, s)
end
DOOR.input.close = function(e, s, p, act)
	s.activator = act
	if s.ts ~= TS_AT_BOTTOM and s.ts ~= TS_GOING_DOWN then door_go_down(e, s) end
end
DOOR.input.toggle = function(e, s, p, act)
	s.activator = act
	if s.locked then return end
	if s.ts == TS_AT_BOTTOM then door_go_up(e, s) elseif s.ts == TS_AT_TOP then door_go_down(e, s) end
end
DOOR.input.lock = function(e, s) s.locked = true end
DOOR.input.unlock = function(e, s) s.locked = false end
DOOR.input.setspeed = function(e, s, p) s.speed = tonumber(p) or s.speed if s.mv then s.mv.speed = s.speed end end
DOOR.input.setsoundmovement = function() end
DOOR.wantstouch = function(e, s) return hasf(s, 1024) end
MC.func_door = DOOR
MC.func_door_rotating = DOOR
MC.func_water_analog_door = DOOR

local BUTTON = { input = {} }
local function button_sound(n)
	n = tonumber(n) or 0
	if n <= 0 then return nil end
	return "Buttons.snd" .. n
end
local function button_back_home(e, s)
	s.ts = TS_AT_BOTTOM
	fire(e, "OnOut", s.activator)
	setprop(e, "m_iTextureFrameIndex", 0)
end
local function button_return(e, s)
	s.ts = TS_GOING_DOWN
	s.retat = nil
	if s.rot then move_angular(e, s, s.ang1, s.speed, button_back_home) else move_linear(e, s, s.pos1, s.speed, button_back_home) end
	setprop(e, "m_iTextureFrameIndex", 0)
end
local function button_trigger_wait(e, s)
	if s.locked then return end
	s.ts = TS_AT_TOP
	if s.wait == -1 or hasf(s, 32) then
	else
		s.retat = now() + s.wait
		set_think(e, s, s.retat)
	end
	setprop(e, "m_iTextureFrameIndex", 1)
	fire(e, "OnIn", s.activator)
end
local function button_activate(e, s)
	esound(e, s.snd)
	if s.locked then
		esound(e, s.snd_locked)
		return false
	end
	esound(e, s.snd_unlocked)
	s.ts = TS_GOING_UP
	if s.rot then move_angular(e, s, s.ang2, s.speed, button_trigger_wait) else move_linear(e, s, s.pos2, s.speed, button_trigger_wait) end
	return true
end
local function button_press(e, s, act, caller)
	if s.ts == TS_GOING_UP or s.ts == TS_GOING_DOWN then return end
	s.activator = act
	if s.ts == TS_AT_TOP then
		if hasf(s, 32) then
			esound(e, s.snd)
			fire(e, "OnPressed", act, nil, caller)
			button_return(e, s)
		end
	else
		if s.locked then
			fire(e, "OnUseLocked", act, nil, caller)
			esound(e, s.snd_locked)
			return
		end
		fire(e, "OnPressed", act, nil, caller)
		button_activate(e, s)
	end
end
BUTTON.init = function(e, s, kv)
	s.rot = CLASSES[e] == "func_rot_button"
	s.speed = kn(kv, "speed", 0)
	if s.speed == 0 then s.speed = 40 end
	s.wait = kn(kv, "wait", 3)
	if s.wait == 0 then s.wait = 1 end
	s.lip = kn(kv, "lip", 0)
	if s.lip == 0 then s.lip = 4 end
	s.locked = hasf(s, 2048)
	s.ts = TS_AT_BOTTOM
	s.snd = button_sound(kv.sounds)
	s.snd_locked = button_sound(kv.locked_sound)
	s.snd_unlocked = button_sound(kv.unlocked_sound)
	if kn(kv, "health", 0) > 0 then setprop(e, "m_takedamage", 2) end
	if s.rot then
		local axis
		if hasf(s, 64) then axis = Angle(0, 0, 1) elseif hasf(s, 128) then axis = Angle(1, 0, 0) else axis = Angle(0, 1, 0) end
		if hasf(s, 2) then axis = Angle(-axis.p, -axis.y, -axis.r) end
		local dist = kn(kv, "distance", 90)
		s.ang1 = lang(e)
		s.ang2 = Angle(s.ang1.p + axis.p * dist, s.ang1.y + axis.y * dist, s.ang1.r + axis.r * dist)
	else
		s.movedir = movedir_of(kv)
		s.pos1 = lpos(e)
		local sz = obbsize(e) - Vector(2, 2, 2)
		s.pos2 = s.pos1 + s.movedir * (dotabs(s.movedir, sz) - s.lip)
		if (s.pos2 - s.pos1):Length() < 1 or hasf(s, 1) then s.pos2 = s.pos1 end
	end
end
BUTTON.think = function(e, s, t)
	if s.retat and t >= s.retat then
		s.retat = nil
		if s.ts == TS_AT_TOP then button_return(e, s) end
	elseif s.retat then set_think(e, s, s.retat) end
end
BUTTON.use = function(e, s, act, caller)
	if isvalid(act) and act:IsPlayer() and not hasf(s, 1024) then return end
	button_press(e, s, act, caller)
end
BUTTON.start = function(e, s, o)
	if not hasf(s, 256) or not o:IsPlayer() then return end
	button_press(e, s, o, o)
end
BUTTON.damage = function(e, s, dmg)
	if not hasf(s, 512) then return false end
	local att = dmg:GetAttacker()
	fire(e, "OnDamaged", att)
	button_press(e, s, att, att)
	return true
end
BUTTON.input.lock = function(e, s) s.locked = true end
BUTTON.input.unlock = function(e, s) s.locked = false end
BUTTON.input.press = function(e, s, p, act, caller) button_press(e, s, act, caller) end
BUTTON.input.pressin = function(e, s, p, act, caller)
	if s.ts == TS_AT_BOTTOM or s.ts == TS_GOING_DOWN then s.activator = act fire(e, "OnPressed", act, nil, caller) button_activate(e, s) end
end
BUTTON.input.pressout = function(e, s, p, act)
	s.activator = act
	if s.ts == TS_AT_TOP or s.ts == TS_GOING_UP then button_return(e, s) end
end
BUTTON.wantstouch = function(e, s) return hasf(s, 256) end
MC.func_button = BUTTON
MC.func_rot_button = BUTTON

local MOMENTARY = { input = {} }
local function mom_pos(e, s)
	local a = lang(e)
	local d = Vector(a.p - s.ang1.p, a.y - s.ang1.y, a.r - s.ang1.r):Dot(Vector(s.axis.p, s.axis.y, s.axis.r))
	if s.dist == 0 then return 0 end
	return math.Clamp(d / s.dist, 0, 1)
end
local function mom_set_target(e, s, frac, speed)
	frac = math.Clamp(frac, 0, 1)
	local target = Angle(s.ang1.p + s.axis.p * s.dist * frac, s.ang1.y + s.axis.y * s.dist * frac, s.ang1.r + s.axis.r * s.dist * frac)
	move_angular(e, s, target, speed, function(e2, s2)
		local p = mom_pos(e2, s2)
		if p >= 1 then fire(e2, "OnFullyOpen", s2.activator) elseif p <= 0 then fire(e2, "OnFullyClosed", s2.activator) end
		fire(e2, "OnReachedPosition", s2.activator)
	end)
end
MOMENTARY.init = function(e, s, kv)
	if hasf(s, 64) then s.axis = Angle(0, 0, 1) elseif hasf(s, 128) then s.axis = Angle(1, 0, 0) else s.axis = Angle(0, 1, 0) end
	s.dist = kn(kv, "distance", 90)
	if kn(kv, "startdirection", 1) == -1 then s.axis = Angle(-s.axis.p, -s.axis.y, -s.axis.r) end
	s.speed = kn(kv, "speed", 0)
	if s.speed == 0 then s.speed = 100 end
	s.returnspeed = kn(kv, "returnspeed", 0)
	s.ang1 = lang(e)
	s.locked = hasf(s, 2048)
	s.snd = button_sound(kv.sounds)
	s.dir = 1
	local sp = kn(kv, "startposition", 0)
	if sp > 0 then
		local a = Angle(s.ang1.p + s.axis.p * s.dist * sp, s.ang1.y + s.axis.y * s.dist * sp, s.ang1.r + s.axis.r * s.dist * sp)
		e:SetAngles(a)
	end
	s.lastpos = mom_pos(e, s)
	M.CONT[e] = true
end
MOMENTARY.cont = function(e, s, t, dt)
	local p = mom_pos(e, s)
	if abs(p - (s.lastpos or 0)) > 0.0001 then
		s.lastpos = p
		fire(e, "Position", s.activator, p)
		fire(e, "OnPosition", s.activator, p)
	end
	if s.user then
		if not isvalid(s.user) or not s.user:KeyDown(IN_USE) then
			s.user = nil
			fire(e, "OnUnpressed", s.activator)
			if s.returnspeed > 0 then mom_set_target(e, s, 0, s.returnspeed) else stop_move(e, s) end
		end
	end
end
MOMENTARY.use = function(e, s, act)
	if s.locked then esound(e, button_sound(s.lkv.locked_sound)) return end
	s.activator = act
	if isvalid(act) and act:IsPlayer() then
		if s.user == act then return end
		s.user = act
		fire(e, "OnPressed", act)
		esound(e, s.snd)
		local target = hasf(s, 32) and ((mom_pos(e, s) >= 0.5) and 0 or 1) or ((s.dir > 0) and 1 or 0)
		if not hasf(s, 32) and not hasf(s, 16) then s.dir = -s.dir end
		if hasf(s, 16) then target = 1 end
		mom_set_target(e, s, target, s.speed)
	else
		mom_set_target(e, s, 1, s.speed)
	end
end
MOMENTARY.input.lock = function(e, s) s.locked = true end
MOMENTARY.input.unlock = function(e, s) s.locked = false end
MOMENTARY.input.setposition = function(e, s, p, act) s.activator = act mom_set_target(e, s, tonumber(p) or 0, s.speed) end
MOMENTARY.input.setpositionimmediately = function(e, s, p)
	local f = math.Clamp(tonumber(p) or 0, 0, 1)
	stop_move(e, s)
	M.push_to(e, lpos(e), Angle(s.ang1.p + s.axis.p * s.dist * f, s.ang1.y + s.axis.y * s.dist * f, s.ang1.r + s.axis.r * s.dist * f))
end
MOMENTARY.input._disableupdatetarget = function() end
MOMENTARY.input._enableupdatetarget = function() end
MOMENTARY.input.enable = function(e, s) s.locked = false end
MOMENTARY.input.disable = function(e, s) s.locked = true end
MC.momentary_rot_button = MOMENTARY

local ROT = { input = {} }
local function rot_sound(e, s)
	if not s.snd or s.snd == "" then return end
	local pct = s.maxspeed ~= 0 and abs(s.cur / s.maxspeed) or 0
	if pct <= 0 then
		if s.sndon then estop(e, s.snd) s.sndon = false end
		return
	end
	local pitch = floor(30 + (100 - 30) * pct)
	local vol = math.Clamp(s.volume * pct, 0, 1)
	if not s.sndon then
		esound(e, s.snd, vol, 80, pitch, 0, 6)
		s.sndon = true
	elseif abs(pitch - (s.lastpitch or 0)) >= 2 then
		esound(e, s.snd, vol, 80, pitch, 1 + 2, 6)
	end
	s.lastpitch = pitch
end
ROT.init = function(e, s, kv)
	s.maxspeed = kn(kv, "maxspeed", 100)
	if s.maxspeed == 0 then s.maxspeed = 100 end
	s.friction = max(kn(kv, "fanfriction", 20), 1) / 100
	s.volume = math.Clamp(kn(kv, "volume", 10) / 10, 0, 1)
	s.dmg = kn(kv, "dmg", 0)
	s.snd = ks(kv, "message", nil)
	if hasf(s, 4) then s.axis = Angle(0, 0, 1) elseif hasf(s, 8) then s.axis = Angle(1, 0, 0) else s.axis = Angle(0, 1, 0) end
	if hasf(s, 2) then s.axis = Angle(-s.axis.p, -s.axis.y, -s.axis.r) end
	s.cur = 0
	s.target = 0
	s.startang = lang(e)
	if hasf(s, 1) then s.target = s.maxspeed end
	if s.target ~= 0 and not hasf(s, 16) then s.cur = s.target end
	M.CONT[e] = true
end
ROT.cont = function(e, s, t, dt)
	if s.cur ~= s.target then
		if hasf(s, 16) then
			local step = 0.2 * s.maxspeed * s.friction * (dt / 0.1)
			if abs(s.target) > abs(s.cur) or (s.target ~= 0 and (s.target > 0) ~= (s.cur > 0)) then
				if s.target > s.cur then s.cur = min(s.cur + step, s.target) else s.cur = max(s.cur - step, s.target) end
			else
				if s.target > s.cur then s.cur = min(s.cur + step, s.target) else s.cur = max(s.cur - step, s.target) end
			end
		else
			s.cur = s.target
		end
		rot_sound(e, s)
	end
	if s.cur == 0 then
		if s.stopatstart then s.stopatstart = nil end
		return
	end
	local a = lang(e)
	local d = s.cur * dt
	local na = Angle(a.p + s.axis.p * d, a.y + s.axis.y * d, a.r + s.axis.r * d)
	local blocker = M.push_to(e, lpos(e), na)
	if blocker and isvalid(blocker) and s.dmg ~= 0 then hurt(blocker, s.dmg, DMG_CRUSH, e, e) end
	if s.stopatstart and s.target == 0 then
		local function ad(x) x = x % 360 if x > 180 then x = x - 360 end return x end
		local diff = Vector(ad(na.p - s.startang.p), ad(na.y - s.startang.y), ad(na.r - s.startang.r)):Length()
		if diff < abs(d) * 2 then
			M.push_to(e, lpos(e), s.startang)
			s.cur = 0
			s.stopatstart = nil
			rot_sound(e, s)
		end
	end
end
ROT.touch = function(e, s, o)
	if hasf(s, 32) and s.dmg ~= 0 and s.cur ~= 0 then hurt(o, s.dmg * abs(s.cur / s.maxspeed), DMG_CRUSH, e, e) end
end
local function rot_set(e, s, sp) s.target = sp if not hasf(s, 16) then s.cur = sp rot_sound(e, s) end end
ROT.input.setspeed = function(e, s, p) local f = math.Clamp(tonumber(p) or 0, -1, 1) rot_set(e, s, s.maxspeed * f * (s.dirsign or 1)) end
ROT.input.start = function(e, s) rot_set(e, s, s.maxspeed * (s.dirsign or 1)) end
ROT.input.stop = function(e, s) rot_set(e, s, 0) end
ROT.input.startforward = function(e, s) s.dirsign = 1 rot_set(e, s, s.maxspeed) end
ROT.input.startbackward = function(e, s) s.dirsign = -1 rot_set(e, s, -s.maxspeed) end
ROT.input.toggle = function(e, s) if s.target ~= 0 then rot_set(e, s, 0) else rot_set(e, s, s.maxspeed * (s.dirsign or 1)) end end
ROT.input.reverse = function(e, s) s.dirsign = -(s.dirsign or 1) rot_set(e, s, -s.target) end
ROT.input.stopatstartpos = function(e, s) s.stopatstart = true rot_set(e, s, 0) if not hasf(s, 16) then s.cur = s.maxspeed * 0.25 * (s.dirsign or 1) end end
ROT.wantstouch = function(e, s) return hasf(s, 32) end
MC.func_rotating = ROT

local MOVELINEAR = { input = {} }
MOVELINEAR.init = function(e, s, kv)
	s.movedir = movedir_of(kv)
	s.dist = kn(kv, "movedistance", 100)
	s.speed = kn(kv, "speed", 100)
	if s.speed == 0 then s.speed = 100 end
	s.dmg = kn(kv, "blockdamage", 0)
	local sp = kn(kv, "startposition", 0)
	local o = lpos(e)
	s.pos1 = o - s.movedir * s.dist * sp
	s.pos2 = s.pos1 + s.movedir * s.dist
	s.snd_start = ks(kv, "startsound", nil)
	s.snd_stop = ks(kv, "stopsound", nil)
end
local function ml_done(e, s)
	estop(e, s.snd_start)
	esound(e, s.snd_stop)
	if (lpos(e) - s.pos2):Length() < 0.1 then fire(e, "OnFullyOpen", s.activator) elseif (lpos(e) - s.pos1):Length() < 0.1 then fire(e, "OnFullyClosed", s.activator) end
end
local function ml_go(e, s, dest, act)
	s.activator = act
	if not s.mv then esound(e, s.snd_start) end
	move_linear(e, s, dest, s.speed, ml_done)
end
MOVELINEAR.input.open = function(e, s, p, act) ml_go(e, s, s.pos2, act) end
MOVELINEAR.input.close = function(e, s, p, act) ml_go(e, s, s.pos1, act) end
MOVELINEAR.input.setposition = function(e, s, p, act) local f = tonumber(p) or 0 ml_go(e, s, s.pos1 + (s.pos2 - s.pos1) * f, act) end
MOVELINEAR.input.setspeed = function(e, s, p) s.speed = tonumber(p) or s.speed if s.mv then s.mv.speed = s.speed end end
MOVELINEAR.blocked = function(e, s, o) if s.dmg ~= 0 and isvalid(o) then hurt(o, s.dmg, DMG_CRUSH, e, e) end end
MC.func_movelinear = MOVELINEAR
MC.func_water_analog = MOVELINEAR

local BRUSH = { input = {} }
BRUSH.init = function(e, s, kv)
	s.solidity = kn(kv, "solidity", 0)
	s.enabled = not kb(kv, "startdisabled", false)
	if not s.enabled then BRUSH.input.disable(e, s) end
end
BRUSH.input.enable = function(e, s)
	s.enabled = true
	remfx(e, EF_NODRAW)
	if s.solidity ~= 1 then brush_solid(e, true) end
end
BRUSH.input.disable = function(e, s)
	s.enabled = false
	addfx(e, EF_NODRAW)
	if s.solidity ~= 2 then brush_solid(e, false) end
end
BRUSH.input.toggle = function(e, s) if s.enabled then BRUSH.input.disable(e, s) else BRUSH.input.enable(e, s) end end
BRUSH.input.setexcluded = function(e, s, p) s.excluded = p end
BRUSH.input.setinvert = function(e, s, p) s.invert = tonumber(p) ~= 0 end
MC.func_brush = BRUSH
MC.func_reflective_glass = inherit(BRUSH)

local WALLTOGGLE = { input = {} }
WALLTOGGLE.init = function(e, s) s.on = not hasf(s, 1) if not s.on then addfx(e, EF_NODRAW) brush_solid(e, false) end end
WALLTOGGLE.input.turnon = function(e, s) s.on = true remfx(e, EF_NODRAW) brush_solid(e, true) end
WALLTOGGLE.input.turnoff = function(e, s) s.on = false addfx(e, EF_NODRAW) brush_solid(e, false) end
WALLTOGGLE.input.toggle = function(e, s) if s.on then WALLTOGGLE.input.turnoff(e, s) else WALLTOGGLE.input.turnon(e, s) end end
MC.func_wall_toggle = WALLTOGGLE

MC.func_illusionary = { brushphys = false }
MC.func_clip_vphysics = { init = function(e, s) addsf(e, FSOLID_NOT_SOLID) addfx(e, EF_NODRAW) end, input = {
	enable = function(e) E.setint(IDX[e], "physinit_map", 1) end,
	disable = function(e) E.setint(IDX[e], "physremove", 1) end,
} }

local LOD = { init = function(e, s, kv)
	local mn = kn(kv, "disappearmindist", kn(kv, "disappeardist", 2000))
	local mx = kn(kv, "disappearmaxdist", 0)
	setfloat(e, "m_fDisappearMinDist", mn)
	setfloat(e, "m_fDisappearMaxDist", mx)
	if kb(kv, "solid", false) then addsf(e, FSOLID_NOT_SOLID) end
end }
MC.func_lod = LOD

local DUST = { input = {} }
DUST.init = function(e, s, kv)
	local r, g, b = cparse(kv.color or "255 255 255")
	local a = kn(kv, "alpha", 30)
	setprop(e, "m_Color", r + g * 256 + b * 65536 + floor(a) * 16777216)
	setprop(e, "m_SpawnRate", floor(kn(kv, "spawnrate", 40)))
	setprop(e, "m_SpeedMax", floor(kn(kv, "speedmax", 13)))
	setfloat(e, "m_flSizeMin", kn(kv, "sizemin", 10))
	setfloat(e, "m_flSizeMax", kn(kv, "sizemax", 20))
	setprop(e, "m_DistMax", floor(kn(kv, "distmax", 1024)))
	setprop(e, "m_LifetimeMin", floor(kn(kv, "lifetimemin", 3)))
	setprop(e, "m_LifetimeMax", floor(kn(kv, "lifetimemax", 5)))
	setfloat(e, "m_FallSpeed", kn(kv, "fallspeed", 0))
	setprop(e, "m_bAffectedByWind", kb(kv, "affectedbywind", true) and 1 or 0)
	local fl = 0
	if not kb(kv, "startdisabled", false) then fl = bor(fl, 1) end
	if CLASSES[e] == "func_dustmotes" then fl = bor(fl, 2) end
	if kb(kv, "frozen", false) then fl = bor(fl, 4) end
	setprop(e, "m_DustFlags", fl)
	addfx(e, EF_NODRAW)
	remfx(e, EF_NODRAW)
end
DUST.input.turnon = function(e) setprop(e, "m_DustFlags", bor(getprop(e, "m_DustFlags", 0), 1)) end
DUST.input.turnoff = function(e) setprop(e, "m_DustFlags", band(getprop(e, "m_DustFlags", 0), bnot(1))) end
DUST.input.enable = DUST.input.turnon
DUST.input.disable = DUST.input.turnoff
DUST.brushphys = false
MC.func_dustmotes = DUST
MC.func_dustcloud = DUST

MC.func_precipitation = { brushphys = false, init = function(e, s, kv)
	setprop(e, "m_nPrecipType", floor(kn(kv, "preciptype", 0)))
	local mn, mx = e:OBBMins(), e:OBBMaxs()
	setfloat(e, "m_flParticleDist", kn(kv, "minspeed", 0))
end }
MC.func_smokevolume = { brushphys = false, init = function(e, s, kv)
	local r1, g1, b1 = cparse(kv.color1 or "255 255 255")
	local r2, g2, b2 = cparse(kv.color2 or "255 255 255")
	setprop(e, "m_Color1", r1 + g1 * 256 + b1 * 65536)
	setprop(e, "m_Color2", r2 + g2 * 256 + b2 * 65536)
	setprop(e, "m_MaterialName", ks(kv, "material", "particle/particle_smokegrenade"))
	setfloat(e, "m_ParticleDrawWidth", kn(kv, "particledrawwidth", 120))
	setfloat(e, "m_ParticleSpacingDistance", kn(kv, "particlespacingdistance", 80))
	setfloat(e, "m_DensityRampSpeed", kn(kv, "densityrampspeed", 1))
	setfloat(e, "m_RotationSpeed", kn(kv, "rotationspeed", 10))
	setfloat(e, "m_MovementSpeed", kn(kv, "movementspeed", 10))
	setfloat(e, "m_Density", kn(kv, "density", 1))
end }

MC.func_conveyor = { input = {}, init = function(e, s, kv)
	s.dir = movedir_of(kv)
	s.speed = kn(kv, "speed", 100)
	if s.speed == 0 then s.speed = 100 end
	setfloat(e, "m_flConveyorSpeed", s.speed)
	if not hasf(s, 1) then M.CONT[e] = true end
end, cont = function(e, s)
	if s.speed == 0 then return end
	local pos = e:GetPos()
	for _, p in ipairs(player.GetAll()) do
		if p:Alive() and p:IsOnGround() then
			local pp = p:GetPos()
			local tr = util.TraceHull({ start = pp + Vector(0, 0, 2), endpos = pp - Vector(0, 0, 4), mins = Vector(-16, -16, 0), maxs = Vector(16, 16, 4), filter = p })
			if tr.Entity == e then
				local i = IDX[p]
				local bx, by, bz = E.get(i, "prop:m_vecBaseVelocity")
				local bv = Vector(bx or 0, by or 0, bz or 0) + s.dir * s.speed
				E.setvec(i, "basevelocity", bv.x, bv.y, bv.z)
			end
		end
	end
end }
MC.func_conveyor.input.toggledirection = function(e, s) s.speed = -s.speed setfloat(e, "m_flConveyorSpeed", s.speed) end
MC.func_conveyor.input.setspeed = function(e, s, p) s.speed = tonumber(p) or 0 setfloat(e, "m_flConveyorSpeed", s.speed) end

local BREAK_SOUNDS = { [0] = "Breakable.MatGlass", [1] = "Breakable.MatWood", [2] = "Breakable.MatMetal", [3] = "Breakable.MatFlesh", [4] = "Breakable.MatConcrete", [5] = "Breakable.Ceiling", [6] = "Breakable.Computer", [8] = "Breakable.MatConcrete" }
local function do_break(e, s, att)
	if s.broken then return end
	s.broken = true
	local mat = s.brkmat or 0
	local pos = e:WorldSpaceCenter()
	local snd = BREAK_SOUNDS[mat]
	if snd then E.sound({ name = snd, origin = { pos.x, pos.y, pos.z }, entity = 0, level = 75, pitch = 100, volume = 1, channel = 0, flags = 0, dsp = 0 }) end
	local d = EffectData()
	d:SetOrigin(pos)
	d:SetEntity(e)
	d:SetMagnitude(mat)
	if mat == 0 then util.Effect("GlassImpact", d) end
	fire(e, "OnBreak", att)
	local mag = kn(s.lkv, "explodemagnitude", 0)
	if mag > 0 then
		local ed = EffectData()
		ed:SetOrigin(pos)
		util.Effect("Explosion", ed)
		util.BlastDamage(e, isvalid(att) and att or e, pos, mag * 2.5, mag)
	end
	local obj = s.lkv.spawnobject
	if obj and obj ~= "" and obj ~= "0" then
		local cls = ({ "item_battery", "item_healthkit", "item_ammo_pistol", "item_ammo_pistol_large", "item_ammo_smg1", "item_ammo_smg1_large", "item_ammo_ar2", "item_ammo_ar2_large", "item_box_buckshot", "item_flare_round", "item_box_flare_rounds", "item_rpg_round", "unused", "item_box_sniper_rounds", "unused", "weapon_stunstick", "unused", "weapon_ar2", "unused", "weapon_rpg", "weapon_smg1", "unused", "unused", "weapon_slam", "weapon_shotgun", "unused", "weapon_crossbow" })[tonumber(obj) or 0]
		if cls and cls ~= "unused" then local it = ents.Create(cls) if isvalid(it) then it:SetPos(pos) it:Spawn() end end
	end
	e:Remove()
end
local BREAKABLE = { input = {} }
BREAKABLE.init = function(e, s, kv)
	s.brkmat = kn(kv, "material", 0)
	local hp = kn(kv, "health", 0)
	s.unbreakable = s.brkmat == 7 or (hp <= 0 and CLASSES[e] ~= "func_breakable_surf")
	if CLASSES[e] == "func_breakable_surf" and hp <= 0 then hp = 1 end
	e:SetHealth(hp)
	setprop(e, "m_iMaxHealth", hp)
	if not s.unbreakable and not hasf(s, 1) then setprop(e, "m_takedamage", 2) end
end
BREAKABLE.damage = function(e, s, dmg)
	if s.unbreakable or hasf(s, 1) then return true end
	local amt = dmg:GetDamage()
	if band(dmg:GetDamageType(), DMG_CRUSH) ~= 0 and hasf(s, 512) then return true end
	local hp = e:Health() - amt
	e:SetHealth(hp)
	local maxhp = max(getprop(e, "m_iMaxHealth", 1), 1)
	fire(e, "OnHealthChanged", dmg:GetAttacker(), math.Clamp(hp / maxhp, 0, 1))
	if hp <= 0 then do_break(e, s, dmg:GetAttacker()) end
	return true
end
BREAKABLE.start = function(e, s, o)
	if hasf(s, 2) and not s.unbreakable then
		local v = o:GetVelocity():Length()
		if v > 0 or o:IsPlayer() then do_break(e, s, o) end
	end
end
BREAKABLE.input["break"] = function(e, s, p, act) do_break(e, s, act) end
BREAKABLE.input.sethealth = function(e, s, p) e:SetHealth(tonumber(p) or 0) if e:Health() <= 0 then do_break(e, s) end end
BREAKABLE.input.addhealth = function(e, s, p) e:SetHealth(e:Health() + (tonumber(p) or 0)) end
BREAKABLE.input.removehealth = function(e, s, p, act) e:SetHealth(e:Health() - (tonumber(p) or 0)) if e:Health() <= 0 then do_break(e, s, act) end end
BREAKABLE.input.shatter = BREAKABLE.input["break"]
BREAKABLE.wantstouch = function(e, s) return hasf(s, 2) end
MC.func_breakable = BREAKABLE
MC.func_breakable_surf = BREAKABLE

local PHYSBOX = inherit(BREAKABLE, { input = {} })
PHYSBOX.init = function(e, s, kv)
	BREAKABLE.init(e, s, kv)
	if IsValid(e:GetPhysicsObject()) then
		if e:GetSolid() == 0 then e:SetSolid(SOLID_VPHYSICS or 6) end
		if e:GetMoveType() == 0 then e:SetMoveType(MOVETYPE_VPHYSICS or 6) end
	end
	if e:GetMaxHealth() <= 0 then e:SetMaxHealth(1) end
	timer.Simple(0, function()
		if not isvalid(e) then return end
		local ph = e:GetPhysicsObject()
		if IsValid(ph) then
			if hasf(s, 32768) then ph:EnableMotion(false) end
			if hasf(s, 4096) then ph:Sleep() end
			local m = kn(kv, "massscale", 0)
			if m > 0 then ph:SetMass(ph:GetMass() * m) end
		end
	end)
end
PHYSBOX.input.wake = function(e) local ph = e:GetPhysicsObject() if IsValid(ph) then ph:Wake() end end
PHYSBOX.input.sleep = function(e) local ph = e:GetPhysicsObject() if IsValid(ph) then ph:Sleep() end end
PHYSBOX.input.enablemotion = function(e) local ph = e:GetPhysicsObject() if IsValid(ph) then ph:EnableMotion(true) ph:Wake() end end
PHYSBOX.input.disablemotion = function(e) local ph = e:GetPhysicsObject() if IsValid(ph) then ph:EnableMotion(false) end end
PHYSBOX.input.forcedrop = function() end
MC.func_physbox = PHYSBOX
MC.func_physbox_multiplayer = PHYSBOX

local AREAPORTAL = { input = {} }
AREAPORTAL.setstate = function(e, s, open)
	s.open = open
	E.setint(0, "areaportal:" .. floor(kn(s.lkv, "portalnumber", -1)), open and 1 or 0)
end
AREAPORTAL.init = function(e, s, kv)
	if kn(kv, "portalnumber", -1) < 0 then return end
	AREAPORTAL.setstate(e, s, kn(kv, "startopen", 1) ~= 0)
end
AREAPORTAL.activate = function(e, s, kv)
	local t = kv.target
	if t and t ~= "" then
		local d = find_by_name(t)[1]
		if isvalid(d) then
			local ds = STATE[d]
			if ds and ds.ts ~= nil then AREAPORTAL.setstate(e, s, ds.ts ~= TS_AT_BOTTOM) end
			if ds and ds.doorstate ~= nil then AREAPORTAL.setstate(e, s, ds.doorstate ~= 0) end
		end
	end
end
AREAPORTAL.input.open = function(e, s) AREAPORTAL.setstate(e, s, true) end
AREAPORTAL.input.close = function(e, s) AREAPORTAL.setstate(e, s, false) end
AREAPORTAL.input.toggle = function(e, s) AREAPORTAL.setstate(e, s, not s.open) end
AREAPORTAL.input.turnon = AREAPORTAL.input.close
AREAPORTAL.input.turnoff = AREAPORTAL.input.open
MC.func_areaportal = AREAPORTAL

local APWINDOW = { input = {}, brushphys = false }
APWINDOW.init = function(e, s, kv)
	s.fade = kn(kv, "fadedist", 512)
	s.fadestart = kn(kv, "fadestartdist", 128)
	setfloat(e, "m_flFadeDist", s.fade)
	setfloat(e, "m_flFadeStartDist", s.fadestart)
	setfloat(e, "m_flTranslucencyLimit", kn(kv, "translucencylimit", 0.2))
	E.setnum(0, "areawindow:" .. floor(kn(kv, "portalnumber", -1)), s.fade)
end
APWINDOW.activate = function(e, s, kv)
	local t = kv.target and find_by_name(kv.target)[1]
	if isvalid(t) then
		local m = t:GetModel()
		if m then e:SetModel(m) local mn, mx = t:OBBMins(), t:OBBMaxs() setprop(e, "m_vecMins", mn) setprop(e, "m_vecMaxs", mx) setprop(e, "m_vecMinsPreScaled", mn) setprop(e, "m_vecMaxsPreScaled", mx) end
		e:SetPos(t:GetPos())
		addfx(t, EF_NODRAW)
	end
	local bg = kv.backgroundbmodel and find_by_name(kv.backgroundbmodel)[1]
	if isvalid(bg) then
		local m = bg:GetModel()
		if m then setprop(e, "m_iBackgroundModelIndex", E.precache_model(m) or 0) end
		addfx(bg, EF_NODRAW)
	end
end
APWINDOW.input.setfadestartdistance = function(e, s, p) setfloat(e, "m_flFadeStartDist", tonumber(p) or 0) end
APWINDOW.input.setfadeenddistance = function(e, s, p) s.fade = tonumber(p) or 0 setfloat(e, "m_flFadeDist", s.fade) E.setnum(0, "areawindow:" .. floor(kn(s.lkv, "portalnumber", -1)), s.fade) end
MC.func_areaportalwindow = APWINDOW

local function path_next(n, reverse)
	if not isvalid(n) then return nil end
	local s = STATE[n]
	if not s then return nil end
	if reverse then
		local p = s.prev
		if s.altprev and s.altenabled then p = s.altprev end
		if isvalid(p) then local ps = STATE[p] if ps and ps.disabled then return nil end return p end
		return nil
	end
	local nx
	if s.altenabled and s.lkv.altpath and s.lkv.altpath ~= "" then nx = find_by_name(s.lkv.altpath)[1] end
	if not isvalid(nx) then nx = find_by_name(s.lkv.target or "")[1] end
	if isvalid(nx) then local ns = STATE[nx] if ns and ns.disabled then return nil end end
	return isvalid(nx) and nx or nil
end

local PATH = { input = {} }
PATH.init = function(e, s, kv) s.disabled = hasf(s, 1) end
PATH.activate = function(e, s, kv)
	local nx = find_by_name(kv.target or "")[1]
	if isvalid(nx) then local ns = state(nx) if not ns.prev then ns.prev = e end end
	local alt = kv.altpath and kv.altpath ~= "" and find_by_name(kv.altpath)[1]
	if isvalid(alt) then local as = state(alt) as.altprev = as.altprev or e end
end
PATH.input.togglealternatepath = function(e, s) s.altenabled = not s.altenabled end
PATH.input.enablealternatepath = function(e, s) s.altenabled = true end
PATH.input.disablealternatepath = function(e, s) s.altenabled = false end
PATH.input.togglepath = function(e, s) s.disabled = not s.disabled end
PATH.input.enablepath = function(e, s) s.disabled = false end
PATH.input.disablepath = function(e, s) s.disabled = true end
PATH.input.inpass = function(e, s, p, act) fire(e, "OnPass", act) end
MC.path_track = PATH
MC.path_corner = PATH

local TRAIN = { input = {} }
TRAIN.init = function(e, s, kv)
	s.speed = kn(kv, "speed", 100)
	if s.speed == 0 then s.speed = 100 end
	s.dmg = kn(kv, "dmg", 2)
	s.snd_move = ks(kv, "movesound", ks(kv, "noise1", nil))
	s.snd_stop = ks(kv, "stopsound", ks(kv, "noise2", nil))
end
local train_next
local function train_wait_done(e, s)
	estop(e, s.snd_move)
	esound(e, s.snd_stop)
	local c = s.cur
	local cs = c and STATE[c]
	if cs then
		fire(c, "OnPass", e)
		local w = kn(cs.lkv, "wait", 0)
		if hasf(cs, 1) then s.waiting = true return end
		if w == -1 then s.waiting = true return end
		local nsp = kn(cs.lkv, "speed", 0)
		if nsp > 0 then s.speed = nsp end
		if w > 0 then s.resumeat = now() + w set_think(e, s, s.resumeat) return end
	end
	train_next(e, s)
end
train_next = function(e, s)
	local nx = path_next(s.cur, false)
	if not nx then s.waiting = true return end
	s.cur = nx
	s.waiting = false
	local ns = STATE[nx]
	if ns and hasf(ns, 2) then
		e:SetPos(nx:GetPos())
		train_wait_done(e, s)
		return
	end
	esound(e, s.snd_move)
	move_linear(e, s, nx:GetPos(), s.speed, train_wait_done)
end
TRAIN.activate = function(e, s, kv)
	local first = kv.target and find_by_name(kv.target)[1]
	if not isvalid(first) then return end
	s.cur = first
	e:SetPos(first:GetPos())
	if e:GetName() == "" then
		s.resumeat = now() + 0.1
		set_think(e, s, s.resumeat)
	else
		s.waiting = true
	end
end
TRAIN.think = function(e, s, t) if s.resumeat and t >= s.resumeat then s.resumeat = nil train_next(e, s) end end
TRAIN.blocked = function(e, s, o) if s.dmg ~= 0 and isvalid(o) then hurt(o, s.dmg, DMG_CRUSH, e, e) end end
TRAIN.input.start = function(e, s) if s.waiting and not s.mv then train_next(e, s) end end
TRAIN.input.stop = function(e, s) stop_move(e, s) s.waiting = true s.resumeat = nil estop(e, s.snd_move) end
TRAIN.input.toggle = function(e, s) if s.mv or s.resumeat then TRAIN.input.stop(e, s) else s.waiting = true TRAIN.input.start(e, s) end end
TRAIN.input.setspeed = function(e, s, p) s.speed = tonumber(p) or s.speed if s.mv then s.mv.speed = s.speed end end
MC.func_train = TRAIN

local TT = { input = {} }
TT.init = function(e, s, kv)
	s.maxspeed = kn(kv, "speed", 100)
	s.startspeed = kn(kv, "startspeed", 0)
	s.height = kn(kv, "height", 4)
	s.dmg = kn(kv, "dmg", 0)
	s.spd = 0
	s.snd_move = ks(kv, "movesound", nil)
	s.snd_start = ks(kv, "startsound", nil)
	s.snd_stop = ks(kv, "stopsound", nil)
	s.volume = math.Clamp(kn(kv, "volume", 10) / 10, 0, 1)
	s.fixed = hasf(s, 16)
	s.nopitch = hasf(s, 1)
	s.fixang = lang(e)
end
local function tt_set_speed(e, s, sp)
	local was = s.spd
	s.spd = math.Clamp(sp, -abs(s.maxspeed), abs(s.maxspeed))
	if was == 0 and s.spd ~= 0 then
		esound(e, s.snd_start)
		esound(e, s.snd_move, s.volume, 75, 100, 0, 6)
		fire(e, "OnStart", s.activator)
	elseif was ~= 0 and s.spd == 0 then
		estop(e, s.snd_move)
		esound(e, s.snd_stop)
	end
	if s.spd ~= 0 then M.CONT[e] = true end
end
TT.activate = function(e, s, kv)
	local first = kv.target and find_by_name(kv.target)[1]
	if not isvalid(first) then return end
	s.node = first
	local nx = path_next(first, false)
	local pos = first:GetPos() + Vector(0, 0, s.height)
	local ang = lang(e)
	if not s.fixed and nx then
		local d = (nx:GetPos() + Vector(0, 0, s.height)) - pos
		local a = d:Angle()
		ang = Angle(s.nopitch and 0 or a.p, a.y, 0)
	end
	M.push_to(e, pos, ang)
	s.target = nx
	fire(first, "OnPass", e)
	local fs = STATE[first]
	local nsp = fs and kn(fs.lkv, "speed", 0) or 0
	if s.startspeed ~= 0 then tt_set_speed(e, s, s.startspeed) end
	if nsp ~= 0 then tt_set_speed(e, s, nsp) end
end
local function tt_pass(e, s, node, reverse)
	local ns = STATE[node]
	if not ns then return end
	fire(node, "OnPass", e)
	fire(e, "OnNext", node)
	local nsp = kn(ns.lkv, "speed", 0)
	if nsp ~= 0 then tt_set_speed(e, s, (s.spd < 0) and -nsp or nsp) end
	if hasf(ns, 2) then ns.outputs = ns.outputs and ns.outputs or nil end
	if hasf(ns, 8) then tt_set_speed(e, s, 0) end
	if hasf(ns, 16) then
		local nx = path_next(node, false)
		if nx then e:SetPos(nx:GetPos() + Vector(0, 0, s.height)) fire(nx, "OnTeleport", e) end
	end
end
TT.cont = function(e, s, t, dt)
	if s.spd == 0 then M.CONT[e] = nil return end
	local reverse = s.spd < 0
	local remaining = abs(s.spd) * dt
	local pos = lpos(e)
	local ang = lang(e)
	local guard = 0
	while remaining > 0 and guard < 16 do
		guard = guard + 1
		local tgt = reverse and path_next(s.node, true) or s.target
		if not isvalid(tgt) then
			tt_set_speed(e, s, 0)
			fire(e, "OnArrivedAtDestinationNode", s.activator)
			break
		end
		local tp = tgt:GetPos() + Vector(0, 0, s.height)
		local d = tp - pos
		local dist = d:Length()
		if not s.fixed and dist > 0.01 then
			local a = (reverse and -d or d):Angle()
			ang = Angle(s.nopitch and 0 or a.p, a.y, 0)
		end
		if dist <= remaining then
			pos = tp
			remaining = remaining - dist
			if reverse then s.target = s.node s.node = tgt else s.node = tgt s.target = path_next(tgt, false) end
			tt_pass(e, s, tgt, reverse)
			if s.spd == 0 then break end
			reverse = s.spd < 0
		else
			pos = pos + d * (remaining / dist)
			remaining = 0
		end
	end
	local blocker = M.push_to(e, pos, ang)
	if blocker and isvalid(blocker) then
		if s.dmg ~= 0 then hurt(blocker, s.dmg, DMG_CRUSH, e, e) end
		if not hasf(s, 512) then end
	end
end
TT.input.setspeed = function(e, s, p, act) s.activator = act tt_set_speed(e, s, abs(s.maxspeed) * math.Clamp(tonumber(p) or 0, 0, 1) * ((s.spd < 0) and -1 or 1)) end
TT.input.setspeedreal = function(e, s, p, act) s.activator = act tt_set_speed(e, s, tonumber(p) or 0) end
TT.input.setspeeddir = function(e, s, p, act) s.activator = act tt_set_speed(e, s, abs(s.maxspeed) * math.Clamp(tonumber(p) or 0, -1, 1)) end
TT.input.setspeeddiraccel = TT.input.setspeeddir
TT.input.setspeedforwardmodifier = function() end
TT.input.stop = function(e, s) s.lastspd = s.spd tt_set_speed(e, s, 0) end
TT.input.startforward = function(e, s, p, act) s.activator = act tt_set_speed(e, s, abs(s.maxspeed)) end
TT.input.startbackward = function(e, s, p, act) s.activator = act tt_set_speed(e, s, -abs(s.maxspeed)) end
TT.input.resume = function(e, s, p, act) s.activator = act tt_set_speed(e, s, (s.lastspd and s.lastspd ~= 0) and s.lastspd or abs(s.maxspeed)) end
TT.input.toggle = function(e, s, p, act) if s.spd ~= 0 then TT.input.stop(e, s) else TT.input.resume(e, s, p, act) end end
TT.input.reverse = function(e, s) tt_set_speed(e, s, -s.spd) end
TT.input.teleporttopathtrack = function(e, s, p)
	local n = find_by_name(p)[1]
	if not isvalid(n) then return end
	s.node = n
	s.target = path_next(n, false)
	e:SetPos(n:GetPos() + Vector(0, 0, s.height))
end
TT.input.movetopathnode = function(e, s, p, act)
	local n = find_by_name(p)[1]
	if not isvalid(n) then return end
	s.goal = n
	tt_set_speed(e, s, abs(s.maxspeed))
end
TT.blocked = function(e, s, o) if s.dmg ~= 0 and isvalid(o) then hurt(o, s.dmg, DMG_CRUSH, e, e) end end
MC.func_tracktrain = TT

local function trig_passes(e, s, o)
	if not isvalid(o) then return false end
	local f = s.sf or 0
	local ok = band(f, 64) ~= 0 or (band(f, 1) ~= 0 and o:IsPlayer()) or (band(f, 2) ~= 0 and (o:IsNPC() or (o.IsNextBot and o:IsNextBot()))) or (band(f, 4) ~= 0 and o:GetClass() == "func_pushable") or (band(f, 8) ~= 0 and o:GetMoveType() == MOVETYPE_VPHYSICS)
	if not ok then return false end
	if o:IsPlayer() then
		if band(f, 32) ~= 0 and not o:InVehicle() then return false end
		if band(f, 512) ~= 0 and o:InVehicle() then return false end
		if band(f, 4096) ~= 0 and o:IsBot() then return false end
	end
	local fn = s.lkv.filtername
	if fn and fn ~= "" then return M.passes_filter(fn, e, o) end
	return true
end
__lemni_trigger_passes = trig_passes

local TRIG = { input = {} }
local function trig_enable(e, s, on)
	s.disabled = not on
	if on then addsf(e, FSOLID_TRIGGER) else remsf(e, FSOLID_TRIGGER) end
end
TRIG.init = function(e, s, kv)
	addsf(e, FSOLID_NOT_SOLID)
	addfx(e, EF_NODRAW)
	s.touching = setmetatable({}, { __mode = "k" })
	trig_enable(e, s, not kb(kv, "startdisabled", false))
	s.wait = kn(kv, "wait", 0.2)
end
local function touch_count(s) local n = 0 for o in pairs(s.touching) do if isvalid(o) then n = n + 1 else s.touching[o] = nil end end return n end
TRIG.start = function(e, s, o)
	if s.disabled or not trig_passes(e, s, o) then return end
	s.touching[o] = true
	if touch_count(s) == 1 then fire(e, "OnStartTouchAll", o) end
	fire(e, "OnStartTouch", o)
	if s.def.onstart then s.def.onstart(e, s, o) end
end
TRIG.stop = function(e, s, o)
	if not s.touching[o] then return end
	s.touching[o] = nil
	fire(e, "OnEndTouch", o)
	if touch_count(s) == 0 then fire(e, "OnEndTouchAll", o) end
	if s.def.onstop then s.def.onstop(e, s, o) end
end
TRIG.purge = function(e, s)
	local before = 0
	for o in pairs(s.touching) do before = before + 1 end
	if before > 0 and touch_count(s) == 0 then fire(e, "OnEndTouchAll", nil) end
end
TRIG.input.enable = function(e, s) trig_enable(e, s, true) end
TRIG.input.disable = function(e, s)
	trig_enable(e, s, false)
	for o in pairs(s.touching) do if isvalid(o) then TRIG.stop(e, s, o) end end
end
TRIG.input.toggle = function(e, s) if s.disabled then TRIG.input.enable(e, s) else TRIG.input.disable(e, s) end end
TRIG.input.touchtest = function(e, s) if touch_count(s) > 0 then fire(e, "OnTouching", nil) else fire(e, "OnNotTouching", nil) end end
TRIG.input.starttouch = function(e, s, p, act) if isvalid(act) then TRIG.start(e, s, act) end end
TRIG.input.endtouch = function(e, s, p, act) if isvalid(act) then TRIG.stop(e, s, act) end end
MC.trigger = TRIG
local function trigger(t) return inherit(TRIG, t) end

local MULTI = trigger({})
local function multi_touch(e, s, o)
	if s.disabled or s.dead or not trig_passes(e, s, o) then return end
	if s.waitend and now() < s.waitend then return end
	s.activator = o
	fire(e, "OnTrigger", o)
	if s.wait > 0 then
		s.waitend = now() + s.wait
	else
		s.dead = true
		timer.Simple(0, function() if isvalid(e) then e:Remove() end end)
	end
end
MULTI.touch = multi_touch
MULTI.init = function(e, s, kv)
	TRIG.init(e, s, kv)
	if CLASSES[e] == "trigger_once" then s.wait = -1 else s.wait = kn(kv, "wait", 0) if s.wait == 0 then s.wait = 0.2 end end
end
MC.trigger_multiple = MULTI
MC.trigger_once = MULTI

local HURT = trigger({})
HURT.init = function(e, s, kv)
	TRIG.init(e, s, kv)
	s.dmg = kn(kv, "damage", 10)
	s.dmgcap = kn(kv, "damagecap", 20)
	s.dmgtype = floor(kn(kv, "damagetype", 0))
	s.model = kn(kv, "damagemodel", 0)
	s.nodmgforce = kb(kv, "nodmgforce", false)
	s.cur = s.dmg
end
HURT.onstart = function(e, s, o)
	if not s.nt then set_think(e, s, now()) end
end
local function hurt_one(e, s, o, amount)
	if not isvalid(o) then return false end
	if o:IsPlayer() and not o:Alive() then return false end
	if amount < 0 then
		if o:Health() < o:GetMaxHealth() then o:SetHealth(min(o:GetMaxHealth(), o:Health() - amount)) end
	else
		local d = __lemni_newdmg()
		d:SetDamage(amount)
		d:SetDamageType(s.dmgtype)
		d:SetAttacker(e)
		d:SetInflictor(e)
		d:SetDamagePosition(o:GetPos())
		if s.nodmgforce then d:SetDamageForce(Vector(0, 0, 0)) end
		o:TakeDamageInfo(d)
	end
	fire(e, "OnHurt", o)
	if o:IsPlayer() then fire(e, "OnHurtPlayer", o) end
	return true
end
HURT.think = function(e, s, t)
	if s.disabled then return end
	local n = 0
	local amount = s.cur * 0.5
	for o in pairs(s.touching) do
		if isvalid(o) and trig_passes(e, s, o) and hurt_one(e, s, o, amount) then n = n + 1 end
	end
	if n > 0 then
		if s.model == 1 then s.cur = min(s.cur * 2, s.dmgcap) end
		s.lasthurt = t
		set_think(e, s, t + 0.5)
	else
		if s.lasthurt and t - s.lasthurt > 3 then s.cur = s.dmg end
	end
end
HURT.input.setdamage = function(e, s, p) s.dmg = tonumber(p) or s.dmg s.cur = s.dmg end
MC.trigger_hurt = HURT

local PUSH = trigger({})
PUSH.init = function(e, s, kv)
	TRIG.init(e, s, kv)
	s.speed = kn(kv, "speed", 40)
	s.pushdir = aparse(kv.pushdir or "0 0 0"):Forward()
end
PUSH.touch = function(e, s, o)
	if s.disabled or not trig_passes(e, s, o) then return end
	local dir = s.pushdir
	local a = e:GetAngles()
	if a.p ~= 0 or a.y ~= 0 or a.r ~= 0 then dir = LocalToWorld(dir, Angle(0, 0, 0), Vector(0, 0, 0), a) end
	local mt = o:GetMoveType()
	if o:IsPlayer() then
		if mt == MOVETYPE_NOCLIP or mt == 10 or mt == MOVETYPE_NONE then return end
		if mt == MOVETYPE_LADDER and not hasf(s, 256) then return end
		local push = dir * s.speed
		if hasf(s, 128) then
			o:SetVelocity(o:GetVelocity() + push)
			if push.z > 0 then E.setint(IDX[o], "groundentity_clear", 1) end
			e:Remove()
			return
		end
		local i = IDX[o]
		local bx, by, bz = E.get(i, "prop:m_vecBaseVelocity")
		local bv = Vector(bx or 0, by or 0, bz or 0) + push
		if push.z > 0 and o:IsOnGround() then
			E.setint(i, "groundentity_clear", 1)
			local p = o:GetPos()
			o:SetPos(p + Vector(0, 0, 1))
		end
		E.setvec(i, "basevelocity", bv.x, bv.y, bv.z)
	elseif mt == MOVETYPE_VPHYSICS then
		local ph = o:GetPhysicsObject()
		if IsValid(ph) then
			ph:ApplyForceCenter(dir * s.speed * 100 * engine.TickInterval())
			ph:Wake()
		end
	else
		o:SetVelocity(o:GetVelocity() + dir * s.speed * engine.TickInterval())
	end
end
PUSH.input.setspeed = function(e, s, p) s.speed = tonumber(p) or s.speed end
PUSH.input.setpushdirection = function(e, s, p) s.pushdir = aparse(p):Forward() end
MC.trigger_push = PUSH

local TELE = trigger({})
TELE.touch = function(e, s, o)
	if s.disabled or not trig_passes(e, s, o) then return end
	local target = resolve(s.lkv.target or "", o, o, e)[1]
	if not isvalid(target) then return end
	local lm = s.lkv.landmark and s.lkv.landmark ~= "" and find_by_name(s.lkv.landmark)[1]
	local off = Vector(0, 0, 0)
	if isvalid(lm) then off = o:GetPos() - lm:GetPos() end
	local dest = target:GetPos() + off
	if o:IsPlayer() then E.setint(IDX[o], "groundentity_clear", 1) end
	o:SetPos(dest)
	if not isvalid(lm) and not hasf(s, 32) then
		local a = target:GetAngles()
		if o:IsPlayer() then o:SetEyeAngles(Angle(a.p, a.y, 0)) else o:SetAngles(a) end
	end
	fire(e, "OnTrigger", o)
end
MC.trigger_teleport = TELE
MC.trigger_teleport_relative = trigger({ touch = function(e, s, o)
	if s.disabled or not trig_passes(e, s, o) then return end
	o:SetPos(o:GetPos() + vparse(s.lkv.teleportoffset))
end })

local LOOK = trigger({})
LOOK.init = function(e, s, kv)
	TRIG.init(e, s, kv)
	s.looktime = kn(kv, "looktime", 0.5)
	s.fov = kn(kv, "fieldofview", 0.9)
	s.timeout = kn(kv, "timeout", 0)
end
LOOK.onstart = function(e, s, o) if o:IsPlayer() then s.starttime = s.starttime or now() end end
LOOK.touch = function(e, s, o)
	if s.disabled or not o:IsPlayer() or not s.touching[o] then return end
	local tg = find_by_name(s.lkv.target or "")[1]
	if not isvalid(tg) then return end
	if s.timeout > 0 and s.starttime and now() - s.starttime > s.timeout then
		fire(e, "OnTimeout", o)
		s.starttime = nil
		if hasf(s, 128) then trig_enable(e, s, false) end
		return
	end
	local dir = (tg:GetPos() - o:EyePos()):GetNormalized()
	if dir:Dot(o:GetAimVector()) >= s.fov then
		s.looking = s.looking or now()
		if now() - s.looking >= s.looktime then
			s.looking = nil
			fire(e, "OnTrigger", o)
			if not hasf(s, 128) then
				s.dead = true
				timer.Simple(0, function() if isvalid(e) then e:Remove() end end)
			end
		end
	else
		s.looking = nil
	end
end
MC.trigger_look = LOOK

MC.trigger_gravity = trigger({ onstart = function(e, s, o) o:SetGravity(kn(s.lkv, "gravity", 1)) end })
MC.trigger_remove = trigger({ onstart = function(e, s, o)
	if o:IsPlayer() then return end
	fire(e, "OnRemove", o)
	timer.Simple(0, function() if isvalid(o) then o:Remove() end end)
end })
MC.trigger_weapon_strip = trigger({ onstart = function(e, s, o) if o:IsPlayer() then o:StripWeapons() end end })
MC.trigger_weapon_dissolve = trigger({})
MC.trigger_soundscape = trigger({
	onstart = function(e, s, o) if o:IsPlayer() and __lemni_soundscape_trigger then __lemni_soundscape_trigger(o, s.lkv.soundscape, true) end end,
	onstop = function(e, s, o) if o:IsPlayer() and __lemni_soundscape_trigger then __lemni_soundscape_trigger(o, s.lkv.soundscape, false) end end,
})
MC.trigger_changelevel = trigger({ init = function(e, s, kv) TRIG.init(e, s, kv) trig_enable(e, s, false) end })
MC.trigger_transition = MC.trigger_changelevel
MC.trigger_autosave = MC.trigger_changelevel
MC.trigger_playermovement = trigger({})
MC.trigger_wind = trigger({ touch = function(e, s, o)
	if s.disabled or not trig_passes(e, s, o) then return end
	local dir = Angle(0, kn(s.lkv, "directionnoise", 0) + aparse(s.lkv.angles or "0 0 0").y, 0):Forward()
	local sp = kn(s.lkv, "speed", 200)
	if o:GetMoveType() == MOVETYPE_VPHYSICS then local ph = o:GetPhysicsObject() if IsValid(ph) then ph:ApplyForceCenter(dir * sp * ph:GetMass() * engine.TickInterval() * 0.5) end end
end })
MC.trigger_vphysics_motion = trigger({
	init = function(e, s, kv)
		TRIG.init(e, s, kv)
		s.sf = bor(s.sf or 0, 8)
		s.grav = kn(kv, "setgravityscale", 1)
		s.vlimit = kn(kv, "setvelocitylimit", -1)
		s.force = kn(kv, "setlinearforce", 0)
		s.forcedir = aparse(kv.setlinearforceangles or "0 0 0"):Forward()
	end,
	onstart = function(e, s, o) local ph = o:GetPhysicsObject() if IsValid(ph) and ph.EnableGravity and s.grav == 0 then ph:EnableGravity(false) end end,
	onstop = function(e, s, o) local ph = o:GetPhysicsObject() if IsValid(ph) and ph.EnableGravity then ph:EnableGravity(true) end end,
	touch = function(e, s, o)
		if s.disabled or not s.touching[o] then return end
		local ph = o:GetPhysicsObject()
		if not IsValid(ph) then return end
		local dt = engine.TickInterval()
		if s.grav ~= 1 and s.grav ~= 0 then ph:ApplyForceCenter(Vector(0, 0, (1 - s.grav) * GetConVarNumber("sv_gravity") * ph:GetMass() * dt)) end
		if s.force ~= 0 then ph:ApplyForceCenter(s.forcedir * s.force * ph:GetMass() * dt) end
		if s.vlimit >= 0 then local v = ph:GetVelocity() local l = v:Length() if l > s.vlimit and l > 0 then ph:SetVelocity(v * (s.vlimit / l)) end end
		ph:Wake()
	end,
})
MC.trigger_proximity = trigger({})
MC.trigger_impact = trigger({})
MC.trigger_serverragdoll = trigger({})
MC.func_ladder = { init = function(e, s) addsf(e, FSOLID_NOT_SOLID) end }

local FILTER = { input = {} }
FILTER.input.testactivator = function(e, s, p, act, caller)
	local ok = s.def.passes(e, s, caller, act)
	if kb(s.lkv, "negated", false) then ok = not ok end
	if ok then fire(e, "OnPass", act) else fire(e, "OnFail", act) end
end
local function filter(fn) return inherit(FILTER, { passes = fn }) end
MC.filter_activator_name = filter(function(e, s, caller, o) return isvalid(o) and lower(o:GetName()) == lower(s.lkv.filtername or "") end)
MC.filter_activator_class = filter(function(e, s, caller, o) return isvalid(o) and lower(o:GetClass()) == lower(s.lkv.filterclass or "") end)
MC.filter_activator_team = filter(function(e, s, caller, o) return isvalid(o) and __lemni_eteam(o) == kn(s.lkv, "filterteam", 0) end)
MC.filter_activator_model = filter(function(e, s, caller, o) return isvalid(o) and lower(o:GetModel() or "") == lower(s.lkv.model or "") end)
MC.filter_activator_mass_greater = filter(function(e, s, caller, o)
	if not isvalid(o) then return false end
	local ph = o:GetPhysicsObject()
	return IsValid(ph) and ph:GetMass() > kn(s.lkv, "filtermass", 0)
end)
MC.filter_activator_context = filter(function() return false end)
MC.filter_damage_type = filter(function(e, s, caller, o) return true end)
MC.filter_enemy = filter(function(e, s, caller, o) return isvalid(o) and o:IsPlayer() end)
MC.filter_multi = filter(function(e, s, caller, o)
	local andmode = kn(s.lkv, "filtertype", 0) == 0
	local any = false
	for n = 1, 10 do
		local fname = s.lkv[format("filter%02d", n)]
		if fname and fname ~= "" then
			any = true
			local r = M.passes_filter(fname, caller, o)
			if andmode and not r then return false end
			if not andmode and r then return true end
		end
	end
	if not any then return true end
	return andmode
end)
