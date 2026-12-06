local I = __lemni_int
local IDX, E, state, wrap, STATE, CLASSES = I.IDX, I.E, I.state, I.wrap, I.STATE, I.CLASSES
local metas = __lemni_metas
local EntityMeta, PlayerMeta, VehicleMeta = metas.Entity, metas.Player, metas.Vehicle

local MOVETYPE_WALK, MOVETYPE_NOCLIP = 2, 8
local COLLISION_GROUP_PLAYER, COLLISION_GROUP_IN_VEHICLE = 5, 10
local HIDEHUD_WEAPONSELECTION, HIDEHUD_INVEHICLE = 1, 1024
local MASK_SOLID_N, MASK_PLAYERSOLID_N = 33570827, 33636363
local DMG_CRUSH_N, DMG_BLAST_N, DMG_SHOCK_N, DMG_VEHICLE_N = 1, 64, 256, 16
local IN_ATTACK_N, IN_ATTACK2_N = 1, 2048
local HULL_MIN, HULL_MAX = Vector(-16, -16, 0), Vector(16, 16, 72)

local DRIVER = setmetatable({}, { __mode = "k" })
local SAVED_WEP = setmetatable({}, { __mode = "k" })
local VEH = {}
local PENDING = {}

local DEFAULT_SCRIPTS = {
	prop_vehicle_jeep_old = "scripts/vehicles/jeep_test.txt",
	prop_vehicle_jeep = "scripts/vehicles/jalopy.txt",
	prop_vehicle_airboat = "scripts/vehicles/airboat.txt",
	prop_vehicle_prisoner_pod = "scripts/vehicles/prisoner_pod.txt",
	prop_vehicle_apc = "scripts/vehicles/apc_gmod.txt",
}

local function eidx(e)
	local i = IDX[e]
	if i and i >= 0 then return i end
end

local function kv_get(e, key)
	local s = STATE[e]
	if not s or not s.kv then return nil end
	local lk = string.lower(key)
	for k, v in pairs(s.kv) do
		if string.lower(k) == lk then return v end
	end
end

local function parse_sounds(text)
	local out = { gears = {}, states = {}, crash = {}, kv = {} }
	if not text then return out end
	for line in string.gmatch(text, "[^\n]+") do
		local f = {}
		for part in string.gmatch(line .. "\t", "([^\t]*)\t") do f[#f + 1] = part end
		local t = f[1]
		if t == "gear" then
			out.gears[(tonumber(f[2]) or 0) + 1] = { max_speed = tonumber(f[3]) or 1, approach = tonumber(f[4]) or 1, kv = {} }
		elseif t == "gearkv" then
			local g = out.gears[(tonumber(f[2]) or 0) + 1]
			if g then g.kv[string.lower(f[3] or "")] = f[4] end
		elseif t == "state" then
			out.states[f[2] or ""] = { sound = f[3] or "", min_time = tonumber(f[4]) or 0 }
		elseif t == "crash" then
			out.crash[#out.crash + 1] = { min_speed = tonumber(f[2]) or 0, min_change = tonumber(f[3]) or 0, sound = f[4] or "", gear_limit = tonumber(f[5]) or -1 }
		elseif t == "kv" then
			out.kv[string.lower(f[2] or "")] = f[3]
		end
	end
	return out
end

function E.pod_view_limit(i, value)
	local raw = value and tostring(value):match("^%s*[-+]?%d+")
	local limited = value == nil or (tonumber(raw) or 0) ~= 0
	E.setint(i, "prop:m_bLimitView", limited and 1 or 0)
end

local function init_vehicle(e)
	local i = eidx(e)
	if not i then return false end
	if E.get(i, "veh_valid") == true then
		if not VEH[i] or VEH[i].ent ~= e then VEH[i] = { ent = e, sounds = parse_sounds(E.get(i, "veh_sounds")), patches = {} } end
		return true
	end
	local cls = CLASSES[e] or e:GetClass()
	local script = kv_get(e, "vehiclescript") or DEFAULT_SCRIPTS[cls] or ""
	if not E.setstr(i, "veh_init", script) then return false end
	if (E.get(i, "prop:m_nSolidType") or 0) ~= 6 then e:SetSolid(6) end
	if e:GetMoveType() ~= 6 then e:SetMoveType(6) end
	if e:GetCollisionGroup() == 0 then e:SetCollisionGroup(COLLISION_GROUP_VEHICLE or 7) end
	local s = state(e)
	if cls == "prop_vehicle_prisoner_pod" then
		E.pod_view_limit(i, kv_get(e, "limitview"))
	end
	local gun = kv_get(e, "enablegun")
	if gun and (tonumber(gun) or 0) ~= 0 then s.veh_gun = true end
	E.setint(i, "prop:m_bHasGun", s.veh_gun and 1 or 0)
	if cls == "prop_vehicle_jeep_old" or cls == "prop_vehicle_jeep" then
		if e.SetBodygroup then e:SetBodygroup(1, s.veh_gun and 1 or 0) end
	end
	E.setint(i, "prop:m_bLocked", s.veh_locked and 1 or 0)
	VEH[i] = { ent = e, sounds = parse_sounds(E.get(i, "veh_sounds")), patches = {} }
	return true
end
__lemni_vehicle_init = init_vehicle

local base_spawn = EntityMeta.Spawn
function EntityMeta:Spawn()
	base_spawn(self)
	if __lemni_isveh(self) then init_vehicle(self) end
end

local base_created = __lemni_map_ent_created
function __lemni_map_ent_created(idx, kv)
	base_created(idx, kv)
	local e = wrap(idx)
	if IsValid(e) and __lemni_isveh(e) then PENDING[#PENDING + 1] = e end
end

local function hidehud(ply, on)
	local i = eidx(ply)
	if not i then return end
	local cur = E.get(i, "prop:m_iHideHUD") or 0
	local bits = HIDEHUD_WEAPONSELECTION + HIDEHUD_INVEHICLE
	if on then cur = bit.bor(cur, bits) else cur = bit.band(cur, bit.bnot(bits)) end
	E.setint(i, "prop:m_iHideHUD", cur)
end

local function stop_patches(d)
	if not d or not d.patches then return end
	for _, p in pairs(d.patches) do if p:IsPlaying() then p:Stop() end end
	d.patches = {}
	if d.loopfade then d.loopfade:Stop() d.loopfade = nil end
	if d.loop then d.loop:Stop() d.loop, d.loopname = nil, nil end
	if d.skidname and IsValid(d.ent) then d.ent:StopSound(d.skidname) end
	d.skidname, d.lastskid = nil, false
	d.cur_state = nil
end

local function snd_ok(name)
	return name and name ~= "" and not string.find(string.lower(name), "nosound", 1, true)
end

local function engine_start_sound(veh, d)
	if not d then return end
	stop_patches(d)
	local cls = CLASSES[veh]
	if cls == "prop_vehicle_airboat" then
		veh:EmitSound("Airboat_engine_start")
		d.state_until = CurTime() + 1.5
		d.cur_state = "start"
		return
	end
	local st = d.sounds.states.SS_START_IDLE
	local name = st and st.sound or d.sounds.kv.engine_start
	if snd_ok(name) then
		local p = CreateSound(veh, name)
		p:Play()
		d.patches.engine = p
	end
	d.cur_state = "SS_START_IDLE"
	d.state_until = CurTime() + (st and st.min_time or 1)
end

local function engine_stop_sound(veh, d)
	if not d then return end
	stop_patches(d)
	if not IsValid(veh) then return end
	local cls = CLASSES[veh]
	if cls == "prop_vehicle_airboat" then veh:EmitSound("Airboat_engine_stop") return end
	local st = d.sounds.states.SS_SHUTDOWN
	local name = st and st.sound or d.sounds.kv.engine_stop
	if snd_ok(name) then veh:EmitSound(name) end
end

local function airboat_sound_think(veh, d)
	local i = eidx(veh)
	if not i or not d then return end
	local started = E.get(i, "veh_engine") == true
	if started ~= (d.was_started == true) then
		d.was_started = started
		if started then engine_start_sound(veh, d) else engine_stop_sound(veh, d) end
	end
	local now = CurTime()
	local speed = E.get(i, "veh_hlspeed") or 0
	if d.last_speed and #d.sounds.crash > 0 then
		local delta = d.last_speed - speed
		local best
		for _, c in ipairs(d.sounds.crash) do
			if d.last_speed >= c.min_speed and delta >= c.min_change then best = c end
		end
		if best and snd_ok(best.sound) and (d.next_crash or 0) <= now then
			veh:EmitSound(best.sound)
			d.next_crash = now + 0.5
		end
	end
	d.last_speed = speed
	if not started then return end
	local throttle = E.get(i, "veh_throttle") or 0
	if (d.state_until or 0) > now and not (d.cur_state == "SS_START_IDLE" and math.abs(throttle) > 0.01) then return end
	local cls = CLASSES[veh]
	local maxs = E.get(i, "veh_maxspeed") or 1
	local frac = maxs > 0 and speed / maxs or 0
	if cls == "prop_vehicle_airboat" then
		if not d.patches.idle then
			d.patches.idle = CreateSound(veh, "Airboat_engine_idle")
			d.patches.idle:Play()
			d.patches.fan = CreateSound(veh, "Airboat_fan_idle")
			d.patches.fan:Play()
		end
		local full = math.abs(throttle) > 0.01
		if full and not d.patches.full then
			d.patches.full = CreateSound(veh, "Airboat_engine_fullthrottle")
			d.patches.full:Play()
			d.patches.fanfull = CreateSound(veh, "Airboat_fan_fullthrottle")
			d.patches.fanfull:Play()
		elseif not full and d.patches.full then
			d.patches.full:Stop()
			d.patches.fanfull:Stop()
			d.patches.full, d.patches.fanfull = nil, nil
		end
		if d.patches.full then
			local pitch = math.floor(80 + 50 * math.Clamp(frac, 0, 1))
			if pitch ~= d.last_pitch then d.patches.full:ChangePitch(pitch, 0.1) d.last_pitch = pitch end
		end
		local wet = E.get(i, "veh_inwater") == true
		if wet and speed > 50 and not d.patches.water then
			d.patches.water = CreateSound(veh, "Airboat_water_fast")
			d.patches.water:Play()
		elseif (not wet or speed <= 50) and d.patches.water then
			d.patches.water:Stop()
			d.patches.water = nil
		end
	end
end

local function vs_state(d, st) local x = d.sounds.states[st] return x and x.sound end
local function vs_min_time(d, st) local x = d.sounds.states[st] return x and x.min_time or 0 end

local function vs_stop_loop(d, fade)
	fade = fade or 0.25
	if d.loopfade then d.loopfade:Stop() d.loopfade = nil end
	if d.loop then
		d.loopfade = d.loop
		d.loop, d.loopname = nil, nil
		if fade > 0 then d.loopfade:FadeOut(fade) else d.loopfade:Stop() d.loopfade = nil end
	end
end

local function vs_play_loop(veh, d, name)
	local new = snd_ok(name) and name or nil
	if d.loop and new and d.loopname == new then
		local keep = d.loop
		d.loop, d.loopname = nil, nil
		keep:ChangeVolume(1, 0)
		vs_stop_loop(d)
		d.loop, d.loopname = keep, new
		return
	end
	vs_stop_loop(d)
	if new then
		local ptch = CreateSound(veh, new)
		ptch:PlayEx(1, 100)
		d.loop, d.loopname = ptch, new
	end
end

local function vs_play_once(veh, name)
	if snd_ok(name) then veh:EmitSound(name) end
end

local function vs_crash(veh, d, speed)
	local last = d.lastspeed or 0
	local delta = 0
	if math.abs(last) > math.abs(speed) then delta = math.abs(last - speed) end
	local abslast = math.abs(last)
	local list = d.sounds.crash
	for _, c in ipairs(list) do
		local gl = c.gear_limit or 0
		if gl > 0 and (d.gear or 0) <= gl and delta > c.min_change and abslast > c.min_speed then
			vs_play_once(veh, c.sound)
			return true
		end
	end
	for k = #list, 1, -1 do
		local c = list[k]
		if delta > c.min_change and abslast > c.min_speed then
			vs_play_once(veh, c.sound)
			return true
		end
	end
	return false
end

local function vs_check_crash(veh, d, p)
	if p.water then return false end
	local crashed = vs_crash(veh, d, p.speed)
	d.lastspeed = p.speed
	return crashed
end

local function vs_gear_state(p, gear)
	if gear == 0 then return p.reverse and "SS_REVERSE" or "SS_GEAR_0" end
	if gear >= 4 then return "SS_GEAR_4" end
	return "SS_GEAR_" .. gear
end

local function vs_gear_mid(p, gear)
	if gear == 0 then return p.reverse and "SS_REVERSE" or "SS_GEAR_0_RESUME" end
	if gear >= 4 then return "SS_GEAR_4_RESUME" end
	return "SS_GEAR_" .. gear .. "_RESUME"
end

local VS_DRIVING = { SS_REVERSE = true, SS_GEAR_0 = true, SS_GEAR_1 = true, SS_GEAR_2 = true, SS_GEAR_3 = true, SS_GEAR_4 = true, SS_SLOWDOWN = true, SS_SLOWDOWN_HIGHSPEED = true, SS_GEAR_0_RESUME = true, SS_GEAR_1_RESUME = true, SS_GEAR_2_RESUME = true, SS_GEAR_3_RESUME = true, SS_GEAR_4_RESUME = true }

local function vs_choose(veh, d, p)
	local st = d.ss or "SS_NONE"
	local mintime = (CurTime() - (d.ss_t or 0)) > vs_min_time(d, st)
	local gear = d.gear or 0
	if p.exit then
		if st == "SS_NONE" or st == "SS_SHUTDOWN" or st == "SS_SHUTDOWN_WATER" then return st end
		return "SS_SHUTDOWN"
	end
	if st == "SS_START_WATER" or st == "SS_SHUTDOWN_WATER" then
		if not p.water then return "SS_START_IDLE" end
	elseif st == "SS_TURBO" then
		if p.water then return "SS_SHUTDOWN_WATER" end
		if vs_check_crash(veh, d, p) then return "SS_IDLE" end
	elseif st == "SS_IDLE" then
		if p.water then return "SS_SHUTDOWN_WATER" end
	elseif VS_DRIVING[st] then
		if p.water then return "SS_SHUTDOWN_WATER" end
		if p.turbo then return "SS_TURBO" end
		if vs_check_crash(veh, d, p) then return "SS_IDLE" end
	end
	if st == "SS_START_IDLE" then
		if mintime or p.throttle then return "SS_IDLE" end
	elseif st == "SS_IDLE" then
		if mintime and p.throttle then
			if p.turbo then return "SS_TURBO" end
			return p.reverse and "SS_REVERSE" or "SS_GEAR_0"
		end
	elseif st == "SS_GEAR_0" or st == "SS_GEAR_0_RESUME" then
		if (mintime and not p.throttle) or p.reverse then return "SS_IDLE" end
		if gear > 0 then return "SS_GEAR_1" end
	elseif st == "SS_GEAR_1" or st == "SS_GEAR_1_RESUME" then
		if mintime and not p.throttle then return "SS_SLOWDOWN" end
		if gear ~= 1 then return vs_gear_state(p, gear) end
	elseif st == "SS_GEAR_2" or st == "SS_GEAR_2_RESUME" then
		if mintime then
			if not p.throttle then return "SS_SLOWDOWN" end
			if gear ~= 2 then return vs_gear_state(p, gear) end
		end
	elseif st == "SS_GEAR_3" or st == "SS_GEAR_3_RESUME" then
		if mintime then
			if not p.throttle then return "SS_SLOWDOWN" end
			if gear ~= 3 then return vs_gear_state(p, gear) end
		end
	elseif st == "SS_GEAR_4" or st == "SS_GEAR_4_RESUME" then
		if mintime and not p.throttle then return "SS_SLOWDOWN" end
		if gear ~= 4 then return vs_gear_mid(p, gear) end
	elseif st == "SS_REVERSE" then
		if mintime and not p.reverse then return "SS_SLOWDOWN" end
	elseif st == "SS_SLOWDOWN" or st == "SS_SLOWDOWN_HIGHSPEED" then
		if p.throttle then return vs_gear_mid(p, gear) end
		if gear == 0 then return "SS_IDLE" end
	elseif st == "SS_NONE" then
		return p.water and "SS_START_WATER" or "SS_START_IDLE"
	elseif st == "SS_TURBO" then
		if mintime and not p.turbo then return vs_gear_mid(p, gear) end
	end
	return st
end

local function vs_on_new_state(veh, d)
	local st = d.ss
	if st == "SS_SHUTDOWN" or st == "SS_SHUTDOWN_WATER" or st == "SS_START_WATER" then
		vs_stop_loop(d)
		vs_play_once(veh, vs_state(d, st))
	elseif st == "SS_IDLE" then
		d.lastspeed = -1
		vs_play_loop(veh, d, vs_state(d, st))
	elseif st == "SS_SLOWDOWN" or st == "SS_SLOWDOWN_HIGHSPEED" then
		if (d.gear or 0) < 2 then vs_play_loop(veh, d, vs_state(d, "SS_SLOWDOWN")) else vs_play_loop(veh, d, vs_state(d, "SS_SLOWDOWN_HIGHSPEED")) end
	elseif st ~= "SS_NONE" then
		vs_play_loop(veh, d, vs_state(d, st))
	end
	d.ss_t = CurTime()
end

local function vs_state_update(veh, d, p)
	local new = vs_choose(veh, d, p)
	if new ~= (d.ss or "SS_NONE") then
		d.ss = new
		vs_on_new_state(veh, d)
	end
end

local function vs_params(i, d)
	local speed = E.get(i, "veh_speedsigned") or 0
	local maxmph = E.get(i, "veh_maxspeedmph") or 0
	local mph = math.floor(math.abs(speed) / 17.6)
	return {
		frac = maxmph > 0 and math.Clamp(mph / maxmph, 0, 1) or 0,
		speed = speed,
		throttle = E.get(i, "veh_sndthrottle") == true,
		reverse = (E.get(i, "veh_ctlthrottle") or 0) < 0,
		turbo = E.get(i, "veh_boosting") == true,
		water = E.get(i, "veh_inwater") == true,
		exit = false,
	}
end

local function vs_sound_start(veh, d)
	d.ss, d.spd, d.gear, d.lastspeed = "SS_NONE", 0, 0, 0
	vs_state_update(veh, d, { frac = 0, speed = 0, throttle = false, reverse = false, turbo = false, water = E.get(eidx(veh), "veh_inwater") == true, exit = false })
end

local function vs_sound_shutdown(veh, d)
	if d.skidname and IsValid(veh) then veh:StopSound(d.skidname) end
	d.skidname, d.lastskid = nil, false
	if d.loopfade then d.loopfade:Stop() d.loopfade = nil end
	if d.loop then d.loop:Stop() d.loop, d.loopname = nil, nil end
end

local function vs_skid(veh, d, i, started)
	local op = E.get(i, "veh_opparams") or ""
	local skid = tonumber(string.match(op, "skidSpeed=([%d%.%-e]+)")) or 0
	local speed = E.get(i, "veh_speedsigned") or 0
	local thr = d.lastskid and 10 or (speed * 0.15)
	if thr < 10 then thr = math.Remap(math.Clamp(math.abs(speed), 0, 10 / 0.15), 0, 10 / 0.15, 80, 10) end
	if skid > thr and started then
		if not d.lastskid then
			d.lastskid = true
			local name = d.sounds.kv.skid_normalfriction
			if snd_ok(name) then
				veh:EmitSound(name, 75, 100, 1, CHAN_VOICE)
				d.skidname = name
			end
		end
	elseif d.lastskid then
		d.lastskid = false
		if d.skidname then veh:StopSound(d.skidname) d.skidname = nil end
	end
end

local function sound_think(veh, d)
	if CLASSES[veh] == "prop_vehicle_airboat" then return airboat_sound_think(veh, d) end
	local i = eidx(veh)
	if not i or not d then return end
	local started = E.get(i, "veh_engine") == true
	if started ~= (d.was_started == true) then
		d.was_started = started
		if started then
			vs_sound_start(veh, d)
		else
			local p = vs_params(i, d)
			p.exit = true
			vs_state_update(veh, d, p)
			vs_sound_shutdown(veh, d)
		end
	end
	vs_skid(veh, d, i, started)
	if not started then return end
	local drv = veh.GetDriver and veh:GetDriver()
	if not IsValid(drv) then return end
	local p = vs_params(i, d)
	local cur = p.frac
	local gears = d.sounds.gears
	if #gears > 0 and cur > (d.spd or 0) then
		if not p.throttle then cur = d.spd or 0 end
		local g = gears[(d.gear or 0) + 1] or gears[1]
		cur = math.Approach(d.spd or 0, cur, engine.TickInterval() * (g.approach or 1))
	end
	d.spd = math.Clamp(cur, 0, 1)
	for k = #gears, 1, -1 do
		local minspeed = k > 1 and (gears[k - 1].max_speed or 0) or 0
		if d.spd > minspeed then d.gear = k - 1 break end
	end
	if p.reverse then d.gear = 0 end
	vs_state_update(veh, d, p)
end

local function seat_pos(veh)
	local i = eidx(veh)
	local p = i and { E.get(i, "veh_seat") }
	if p and p[1] then return Vector(p[1], p[2], p[3]) end
	local a = veh:GetAttachment(veh:LookupAttachment("vehicle_feet_passenger0"))
	if a then return a.Pos, a.Ang end
	return veh:GetPos(), veh:GetAngles()
end

local function do_enter(ply, veh)
	local pi, vi = eidx(ply), eidx(veh)
	if not pi or not vi then return false end
	init_vehicle(veh)
	local allow = ply:GetAllowWeaponsInVehicle()
	if not allow then
		local w = ply:GetActiveWeapon()
		if IsValid(w) then
			SAVED_WEP[ply] = w
			if w.Holster then pcall(w.Holster, w, NULL) end
			w:AddEffects(EF_NODRAW or 32)
			local vm = ply:GetViewModel(0)
			if IsValid(vm) then vm:AddEffects(EF_NODRAW or 32) end
		end
		hidehud(ply, true)
	end
	E.setint(pi, "prop:m_bUseWeaponsInVehicle", allow and 1 or 0)
	DRIVER[ply] = veh
	state(veh).driver = ply
	E.setvec(pi, "velocity", 0, 0, 0)
	ply:SetMoveType(MOVETYPE_NOCLIP)
	ply:SetPos(seat_pos(veh))
	E.setint(pi, "parent", vi)
	local seat_att = veh:LookupAttachment("vehicle_feet_passenger0")
	E.setint(pi, "prop:m_iParentAttachment", (seat_att and seat_att > 0) and seat_att or 0)
	E.setint(vi, "veh_driver", pi)
	E.setint(pi, "handle:m_hVehicle", vi)
	ply:SetCollisionGroup(COLLISION_GROUP_IN_VEHICLE)
	local view = Angle(0, 90, 0)
	local m = __lemni_model_info(veh:GetModel() or "")
	local ai = m and m.attbyname["vehicle_driver_eyes"]
	local att = ai and m.attachments[ai]
	if att and att.ang then view = Angle(att.ang[1], att.ang[2], 0) end
	ply:SetEyeAngles(view)
	E.setbool(vi, "veh_engine", true)
	hook.Run("PlayerEnteredVehicle", ply, veh, 0)
	return true
end

local function check_exit(veh, yaw, dist, ply)
	local ang = veh:GetAngles()
	ang.y = ang.y + yaw
	local start = veh:GetPos() + Vector(0, 0, 12)
	local dir = -ang:Right()
	local endp = start + dir * dist
	local tr = util.TraceHull({ start = start, endpos = endp, mins = HULL_MIN, maxs = HULL_MAX, mask = MASK_SOLID_N, filter = { veh, ply } })
	if tr.Fraction < 1 or tr.StartSolid then return nil end
	return endp
end

local function exit_point(ply, veh)
	local att = veh:LookupAttachment("vehicle_driver_exit")
	if att and att > 0 then
		local a = veh:GetAttachment(att)
		if a then
			local tr = util.TraceHull({ start = a.Pos + Vector(0, 0, 12), endpos = a.Pos, mins = HULL_MIN, maxs = HULL_MAX, mask = MASK_SOLID_N, filter = { veh, ply } })
			if not tr.StartSolid then return tr.HitPos, a.Ang end
		end
	end
	for _, c in ipairs({ { 90, 90 }, { -90, 90 }, { 0, 100 }, { 180, 170 } }) do
		local p = check_exit(veh, c[1], c[2], ply)
		if p then return p end
	end
	local mn, mx = veh:WorldSpaceAABB()
	local top = Vector((mn.x + mx.x) * 0.5, (mn.y + mx.y) * 0.5, mx.z + 50)
	local tr = util.TraceHull({ start = (mn + mx) * 0.5, endpos = top, mins = HULL_MIN, maxs = HULL_MAX, mask = MASK_SOLID_N, filter = { veh, ply } })
	if not tr.StartSolid then return top end
	return top, nil, true
end

local function do_leave(ply, veh, pos, ang)
	local pi = eidx(ply)
	DRIVER[ply] = nil
	local d
	if IsValid(veh) then
		local vi = eidx(veh)
		state(veh).driver = nil
		if vi then
			E.setint(vi, "veh_driver", -1)
			E.setbool(vi, "veh_engine", false)
			d = VEH[vi]
		end
	end
	if not pi then return end
	local view
	if IsValid(veh) then view = veh:LocalToWorldAngles(PlayerMeta.LocalEyeAngles(ply)) end
	E.setint(pi, "parent", -1)
	E.setint(pi, "prop:m_iParentAttachment", 0)
	E.setint(pi, "handle:m_hVehicle", -1)
	ply:SetMoveType(MOVETYPE_WALK)
	ply:SetCollisionGroup(COLLISION_GROUP_PLAYER)
	if pos then ply:SetPos(pos) end
	E.setvec(pi, "velocity", 0, 0, 0)
	local a = ang or view or Angle(0, 0, 0)
	ply:SetEyeAngles(Angle(ang and a.p or 0, a.y, 0))
	hidehud(ply, false)
	E.setint(pi, "prop:m_bUseWeaponsInVehicle", 0)
	local w = SAVED_WEP[ply]
	SAVED_WEP[ply] = nil
	if IsValid(w) then
		w:RemoveEffects(EF_NODRAW or 32)
		local vm = ply:GetViewModel(0)
		if IsValid(vm) then vm:RemoveEffects(EF_NODRAW or 32) end
		if w:GetOwner() == ply and ply:Alive() and ply:GetActiveWeapon() == w and w.Deploy then pcall(w.Deploy, w) end
	end
	if IsValid(veh) then hook.Run("PlayerLeaveVehicle", ply, veh) end
end

local function can_exit(veh, ply)
	if not IsValid(veh) then return true end
	local s = STATE[veh]
	if s and s.veh_locked then return false end
	local i = eidx(veh)
	local spd = i and E.get(i, "veh_speed") or 0
	local lim = GetConVarNumber and GetConVarNumber("g_jeepexitspeed") or 0
	if lim and lim > 0 and spd > lim then return false end
	return hook.Run("CanExitVehicle", veh, ply) ~= false
end

function PlayerMeta:InVehicle() return IsValid(DRIVER[self]) end
local base_crouching = PlayerMeta.Crouching
function PlayerMeta:Crouching() if IsValid(DRIVER[self]) then return false end return base_crouching(self) end
function PlayerMeta:GetVehicle() local v = DRIVER[self] if IsValid(v) then return v end return NULL end
function PlayerMeta:SetAllowWeaponsInVehicle(b)
	state(self).vehweapons = b and true or false
	local i = eidx(self)
	if i and self:InVehicle() then E.setint(i, "prop:m_bUseWeaponsInVehicle", b and 1 or 0) end
end
function PlayerMeta:GetAllowWeaponsInVehicle() local s = STATE[self] return s ~= nil and s.vehweapons == true end

function PlayerMeta:EnterVehicle(veh)
	if not IsValid(veh) or not veh:IsVehicle() or not self:Alive() then return end
	if self:InVehicle() then
		if DRIVER[self] == veh then return end
		self:ExitVehicle()
	end
	init_vehicle(veh)
	local d = veh:GetDriver()
	if IsValid(d) then return end
	if hook.Run("CanPlayerEnterVehicle", self, veh, 0) == false then return end
	do_enter(self, veh)
end

function PlayerMeta:ExitVehicle()
	local veh = DRIVER[self]
	if not veh then return end
	local pos, ang
	if IsValid(veh) then pos, ang = exit_point(self, veh) end
	do_leave(self, veh, pos, ang)
end

local base_eyeang = PlayerMeta.EyeAngles
function PlayerMeta:LocalEyeAngles() return base_eyeang(self) end
function PlayerMeta:EyeAngles()
	local a = base_eyeang(self)
	local v = DRIVER[self]
	if IsValid(v) then return v:LocalToWorldAngles(a) end
	return a
end
local eye_py, fwd_py = E.eye_py, E.fwd_py
function PlayerMeta:GetAimVector()
	if DRIVER[self] == nil then
		local p, y = eye_py(self)
		if p then return fwd_py(p, y) end
	end
	return self:EyeAngles():Forward()
end
local base_eyepos = PlayerMeta.EyePos
function PlayerMeta:EyePos()
	local v = DRIVER[self]
	if v == nil then return base_eyepos(self) end
	if IsValid(v) then
		local a = v:GetAttachment(v:LookupAttachment("vehicle_driver_eyes"))
		if a then return a.Pos end
	end
	return base_eyepos(self)
end

local function vnum(e, k, d)
	local i = eidx(e)
	if not i then return d end
	local v = E.get(i, k)
	if v == nil then return d end
	return v
end

function VehicleMeta:GetDriver()
	local i = eidx(self)
	if not i then return NULL end
	local d = E.get(i, "veh_driver")
	if d and d > 0 then
		local p = wrap(d)
		if IsValid(p) and DRIVER[p] == self then return p end
	end
	local s = STATE[self]
	local p = s and s.driver
	if IsValid(p) and DRIVER[p] == self then return p end
	return NULL
end
function VehicleMeta:GetPassenger(n) if (tonumber(n) or 0) == 0 then return self:GetDriver() end return NULL end
function VehicleMeta:IsVehicle() return true end
function VehicleMeta:IsValidVehicle() return IsValid(self) and vnum(self, "veh_valid", false) == true end
function VehicleMeta:SetVehicleEntryAnim(b) state(self).entryanim = b and true or false end
function VehicleMeta:GetVehicleEntryAnim() local s = STATE[self] return s ~= nil and s.entryanim == true end
function VehicleMeta:GetSpeed() if not vnum(self, "veh_drivable", false) then return 0 end return math.floor(vnum(self, "veh_speed", 0)) end
function VehicleMeta:GetHLSpeed() if not vnum(self, "veh_drivable", false) then return 0 end return vnum(self, "veh_speedsigned", 0) end
function VehicleMeta:GetMaxSpeed() return vnum(self, "veh_maxspeed", 0) end
function VehicleMeta:GetRPM() return vnum(self, "veh_rpm", 0) end
function VehicleMeta:GetThrottle() return vnum(self, "veh_throttle", 0) end
function VehicleMeta:GetSteering() return vnum(self, "veh_steering", 0) end
function VehicleMeta:GetSteeringDegrees()
	local p = self:GetVehicleParams()
	return p.steering and p.steering.degreesSlow or 0
end
function VehicleMeta:IsBoosting() return vnum(self, "veh_boosting", false) == true end
function VehicleMeta:HasBoost() return vnum(self, "veh_hasboost", false) == true end
function VehicleMeta:BoostTimeLeft() return (vnum(self, "prop:m_nBoostTimeLeft", 100) or 100) / 100 end
function VehicleMeta:IsEngineStarted() return vnum(self, "veh_engine", false) == true end
function VehicleMeta:StartEngine(b) local i = eidx(self) if i then E.setbool(i, "veh_engine", b and true or false) end end
function VehicleMeta:EnableEngine(b) local i = eidx(self) if i then E.setbool(i, "veh_engine_enabled", b and true or false) end end
function VehicleMeta:IsEngineEnabled() if not vnum(self, "veh_drivable", false) then return false end return vnum(self, "veh_engine_enabled", true) ~= false end
function VehicleMeta:SetHandbrake(b) local i = eidx(self) if i then E.setbool(i, "veh_handbrake", b and true or false) end end
function VehicleMeta:ReleaseHandbrake() local i = eidx(self) if i then E.setbool(i, "veh_release_handbrake", true) end end
function VehicleMeta:SetThrottle(t) local i = eidx(self) if i then E.setnum(i, "veh_throttle", tonumber(t) or 0) end end
function VehicleMeta:SetSteering(front, rear) local i = eidx(self) if i then E.setnum(i, "veh_steering", tonumber(front) or 0) end end
function VehicleMeta:SetBoost(b) local i = eidx(self) if i then E.setnum(i, "veh_boost", tonumber(b) or 0) end end
function VehicleMeta:SetMaxThrottle(t) local i = eidx(self) if i then E.setnum(i, "veh_maxthrottle", tonumber(t) or 1) end end
function VehicleMeta:SetMaxReverseThrottle(t) local i = eidx(self) if i then E.setnum(i, "veh_maxreversethrottle", tonumber(t) or -1) end end
function VehicleMeta:HasBrakePedal() local v = vnum(self, "veh_hasbrakepedal", true) return v ~= false and v ~= 0 end
function VehicleMeta:SetSteeringDegrees(deg)
	local d = tonumber(deg)
	if not d then return end
	self:SetVehicleParams({ steering = { degreesSlow = d, degreesFast = d, degreesBoost = d } })
end
function VehicleMeta:SetHasBrakePedal(b) local i = eidx(self) if i then E.setbool(i, "veh_hasbrakepedal", b and true or false) end end
function VehicleMeta:SetSpringLength(w, l) local i = eidx(self) if i then E.setnum(i, "veh_springlength:" .. math.floor(tonumber(w) or 0), tonumber(l) or 0) end end
function VehicleMeta:SetWheelFriction(w, f) local i = eidx(self) if i then E.setnum(i, "veh_wheelfriction:" .. math.floor(tonumber(w) or 0), tonumber(f) or 0) end end
function VehicleMeta:IsVehicleBodyInWater() return vnum(self, "veh_inwater", false) == true or self:WaterLevel() > 0 end
function VehicleMeta:GetWheelCount() return vnum(self, "veh_wheelcount", 0) end

local function wheel_info(self, n)
	local s = vnum(self, "veh_wheel:" .. math.floor(tonumber(n) or 0), nil)
	if not s then return nil end
	local x, y, z, contact, h, total, mat = string.match(s, "^(%S+) (%S+) (%S+)|(%d+)|([^|]*)|([^|]*)|([^|]*)")
	if not x then return nil end
	return { pos = Vector(tonumber(x) or 0, tonumber(y) or 0, tonumber(z) or 0), contact = contact == "1", height = tonumber(h) or 0, total = tonumber(total) or 0, mat = mat }
end
function VehicleMeta:GetWheel(n)
	n = math.floor(tonumber(n) or -1)
	if n < 0 or n >= self:GetWheelCount() or not wheel_info(self, n) then return nil end
	return __lemni_bonephys(self, n + 1)
end
function VehicleMeta:GetWheelContactPoint(n)
	local w = wheel_info(self, n)
	if not w then return Vector(0, 0, 0), 0, false end
	local sp = tonumber(w.mat) or (util.GetSurfaceIndex and util.GetSurfaceIndex(w.mat or "")) or 0
	if not w.contact then sp = 0 end
	return w.pos, sp, w.contact
end
function VehicleMeta:GetWheelBaseHeight(n) local w = wheel_info(self, n) return w and w.height or 0 end
function VehicleMeta:GetWheelTotalHeight(n) local w = wheel_info(self, n) return w and w.total or 0 end
function VehicleMeta:GetOperatingParams()
	local s = vnum(self, "veh_opparams", "")
	local out = { RPM = 0, gear = 0, isTorqueBoosting = false, speed = 0, steeringAngle = 0, wheelsInContact = 0, boostDelay = 0, boostTimeLeft = 0, skidSpeed = 0, skidMaterial = 0 }
	for k, v in string.gmatch(s or "", "([^=\n]+)=([^\n]*)") do
		if k == "isTorqueBoosting" then out[k] = v ~= "0"
		elseif k == "skidMaterial" then out[k] = util.GetSurfaceIndex and util.GetSurfaceIndex(v) or 0
		else out[k] = tonumber(v) or 0 end
	end
	return out
end

local VECKEYS = { offset = true, wheelOffset = true, raytraceCenterOffset = true, raytraceOffset = true, massCenterOverride = true }
local BOOLKEYS = { isSkidAllowed = true, dustCloud = true, torqueBoost = true, isAutoTransmission = true }
local MATKEYS = { wheels_material = "wheels_materialIndex", wheels_brakeMaterial = "wheels_brakeMaterialIndex", wheels_skidMaterial = "wheels_skidMaterialIndex" }
function VehicleMeta:GetVehicleParams()
	local s = vnum(self, "veh_params", "")
	local out = {}
	if not s or s == "" then return out end
	for line in string.gmatch(s, "[^\n]+") do
		local k, v = string.match(line, "^([^=]+)=(.*)$")
		if k then
			local parts = {}
			for p in string.gmatch(k, "[^%.]+") do parts[#parts + 1] = tonumber(p) or p end
			local t = out
			for j = 1, #parts - 1 do
				t[parts[j]] = t[parts[j]] or {}
				t = t[parts[j]]
			end
			local last = parts[#parts]
			if VECKEYS[last] then
				local x, y, z = string.match(v, "(%S+)%s+(%S+)%s+(%S+)")
				t[last] = Vector(tonumber(x) or 0, tonumber(y) or 0, tonumber(z) or 0)
			elseif BOOLKEYS[last] then
				t[last] = v ~= "0"
			elseif MATKEYS[last] then
				t[MATKEYS[last]] = util.GetSurfaceIndex and util.GetSurfaceIndex(v) or 0
			else
				t[last] = tonumber(v) or v
			end
		end
	end
	return out
end
function VehicleMeta:SetVehicleParams(p)
	if type(p) ~= "table" then return end
	local i = eidx(self)
	if not i then return end
	local lines = {}
	local function put(k, v)
		if isvector(v) then v = v.x .. " " .. v.y .. " " .. v.z
		elseif isbool(v) then v = v and 1 or 0 end
		lines[#lines + 1] = k .. "=" .. tostring(v)
	end
	if p.wheelsPerAxle then put("wheelsPerAxle", p.wheelsPerAxle) end
	for _, sec in ipairs({ "body", "engine", "steering" }) do
		if type(p[sec]) == "table" then
			for k, v in pairs(p[sec]) do
				if k == "gearRatio" and type(v) == "table" then
					for gi, g in ipairs(v) do put("engine.gearRatio." .. gi, g) end
				elseif type(v) ~= "table" then
					put(sec .. "." .. k, v)
				end
			end
		end
	end
	if type(p.axles) == "table" then
		for ai, a in ipairs(p.axles) do
			for k, v in pairs(a) do
				local mk
				for name, idxk in pairs(MATKEYS) do if idxk == k then mk = name end end
				if mk then
					local n = util.GetSurfacePropName and util.GetSurfacePropName(v) or nil
					if n and n ~= "" then put("axles." .. ai .. "." .. mk, n) end
				else
					put("axles." .. ai .. "." .. k, v)
				end
			end
		end
	end
	E.setstr(i, "veh_params", table.concat(lines, "\n"))
end
function VehicleMeta:GetPassengerSeatPoint(role)
	local a = self:GetAttachment(self:LookupAttachment("vehicle_feet_passenger0"))
	if a then return a.Pos, a.Ang end
	return self:GetPos(), self:GetAngles()
end
function VehicleMeta:GetVehicleViewPosition(role)
	local a = self:GetAttachment(self:LookupAttachment("vehicle_driver_eyes"))
	local d = self:GetDriver()
	local fov = 75
	if IsValid(d) and d.GetFOV then fov = d:GetFOV() or 75 end
	if a then
		if IsValid(d) then return a.Pos, self:LocalToWorldAngles(PlayerMeta.LocalEyeAngles(d)), fov end
		return a.Pos, a.Ang, fov
	end
	return self:GetPos() + Vector(0, 0, 32), self:GetAngles(), fov
end
function VehicleMeta:CheckExitPoint(yaw, dist)
	return check_exit(self, tonumber(yaw) or 0, tonumber(dist) or 0, self:GetDriver())
end
local base_vel = EntityMeta.GetVelocity
function VehicleMeta:GetVelocity()
	local i = eidx(self)
	if i and E.get(i, "phys_valid") == true then
		local x, y, z = E.get(i, "phys_vel")
		if x then return Vector(x, y, z) end
	end
	return base_vel(self)
end

local base_spp = EntityMeta.SetPoseParameter
function EntityMeta:SetPoseParameter(name, v)
	base_spp(self, name, v)
	if self:IsPlayer() then return end
	local i = eidx(self)
	if not i then return end
	local idx = type(name) == "number" and name or self:LookupPoseParameter(name)
	if not idx or idx < 0 or idx > 23 then return end
	local lo, hi = self:GetPoseParameterRange(idx)
	if not lo or hi == lo then return end
	E.setnum(i, string.format("prop:m_flPoseParameter.%03d", idx), math.Clamp(((tonumber(v) or 0) - lo) / (hi - lo), 0, 1))
	E.setint(i, "animtime", 1)
end

local function find_seq(veh, names)
	for _, n in ipairs(names) do
		local q = veh:LookupSequence(n)
		if q and q >= 0 then return q end
	end
	return -1
end
local ANIMS = {}
local function veh_anims(veh)
	local mdl = string.lower(veh:GetModel() or "")
	local c = ANIMS[mdl]
	if c then return c end
	c = { entries = {}, exits = {} }
	ANIMS[mdl] = c
	local m = __lemni_model_info and __lemni_model_info(mdl)
	local text = m and m.keyvalues
	if not text or text == "" or not I.kv_parse then return c end
	local function walk(list)
		for _, kv in ipairs(list) do
			local k = string.lower(tostring(kv[1]))
			if type(kv[2]) == "table" then
				if k == "vehicle_entry" then
					for _, e in ipairs(kv[2]) do if type(e[2]) == "string" then c.entries[#c.entries + 1] = { name = e[1], group = tonumber(e[2]) or 0 } end end
				elseif k == "vehicle_exit" or k == "vehicle_escape_exit" then
					for _, e in ipairs(kv[2]) do if type(e[2]) == "string" then c.exits[#c.exits + 1] = { name = e[1], upright = string.lower(e[2]) == "upright", escape = k == "vehicle_escape_exit" } end end
				else
					walk(kv[2])
				end
			end
		end
	end
	walk(I.kv_parse(text))
	return c
end
local function veh_anim_ok(veh)
	if veh:GetClass() == "prop_vehicle_prisoner_pod" then return false end
	local st = STATE[veh]
	return not (st and st.entryanim == false)
end
local function entry_anim_for_point(veh, eye)
	local c = veh_anims(veh)
	if #c.entries == 0 then return 0 end
	local m = __lemni_model_info and __lemni_model_info(string.lower(veh:GetModel() or ""))
	local set
	for _, hs in ipairs(m and m.hitboxsets or {}) do if string.lower(hs.name or "") == "entryboxes" then set = hs break end end
	if not set or #set.boxes == 0 then return 0 end
	for _, bx in ipairs(set.boxes) do
		local bp, ba = veh:GetBonePosition(bx.bone)
		if bp then
			local lp = WorldToLocal(eye, Angle(0, 0, 0), bp, ba or veh:GetAngles())
			local mn = Vector(bx.min.x or bx.min[1] or 0, bx.min.y or bx.min[2] or 0, bx.min.z or bx.min[3] or 0)
			local mx = Vector(bx.max.x or bx.max[1] or 0, bx.max.y or bx.max[2] or 0, bx.max.z or bx.max[3] or 0)
			if lp.x >= mn.x and lp.x <= mx.x and lp.y >= mn.y and lp.y <= mx.y and lp.z >= mn.z and lp.z <= mx.z then
				for _, e in ipairs(c.entries) do
					if e.group == bx.group then return veh:LookupSequence(e.name) end
				end
			end
		end
	end
	return -1
end
local function eyes_at_seq_end(veh, seq)
	if not seq or seq < 0 then return nil end
	local vi = eidx(veh)
	local m = __lemni_model_info and __lemni_model_info(string.lower(veh:GetModel() or ""))
	if not vi or not m then return nil end
	local at
	for _, a in ipairs(m.attachments or {}) do if a.name == "vehicle_driver_eyes" then at = a break end end
	if not at then return nil end
	local key = string.format("%d:1:%d", seq, at.bone)
	local x, y, z = E.get(vi, "bone:atseqpos:" .. key)
	if not x then return nil end
	local ap, ay, ar = E.get(vi, "bone:atseqang:" .. key)
	local lp = at.pos and Vector(at.pos.x or at.pos[1] or 0, at.pos.y or at.pos[2] or 0, at.pos.z or at.pos[3] or 0) or Vector(0, 0, 0)
	local la = at.ang and Angle(at.ang.p or at.ang[1] or 0, at.ang.y or at.ang[2] or 0, at.ang.r or at.ang[3] or 0) or Angle(0, 0, 0)
	local wp = LocalToWorld(lp, la, Vector(x, y, z), Angle(ap, ay, ar))
	return { Pos = wp }
end
local function exit_anim_to_use(veh, ply)
	local c = veh_anims(veh)
	if #c.exits == 0 then return -1, nil, false end
	local upright = veh:GetUp().z > 0
	local eye = ply:EyePos()
	local view = ply:GetAimVector()
	view.z = 0
	view:Normalize()
	local best, best_escape, best_pos, best_cos = nil, true, nil, -2
	for _, e in ipairs(c.exits) do
		if e.upright == upright and not (not best_escape and e.escape) then
			local ai = veh:LookupAttachment(e.name)
			local att = ai and ai > 0 and veh:GetAttachment(ai)
			if not att then att = eyes_at_seq_end(veh, veh:LookupSequence(e.name)) end
			if att then
				local o = att.Pos
				local tr = util.TraceHull({ start = o + Vector(0, 0, 12), endpos = o, mins = HULL_MIN, maxs = HULL_MAX, mask = MASK_PLAYERSOLID_N, filter = { veh, ply } })
				if not tr.StartSolid then
					local d = o - eye
					d.z = 0
					d:Normalize()
					local cs = d:Dot(view)
					if cs > best_cos or (best_escape and not e.escape) then
						best_cos, best, best_escape, best_pos = cs, e, e.escape, o
					end
				end
			end
		end
	end
	if not best then return -1, nil, true end
	return veh:LookupSequence(best.name), best_pos, false
end
local function ground_exit(veh, ply, pos)
	if not pos then return pos end
	local tr = util.TraceHull({ start = pos + Vector(0, 0, 36), endpos = pos - Vector(0, 0, 48), mins = HULL_MIN, maxs = HULL_MAX, mask = MASK_SOLID_N, filter = { veh, ply } })
	if tr.StartSolid or tr.AllSolid then return pos end
	if tr.Hit then return tr.HitPos end
	return pos
end
local function veh_anim_start(veh, kind, seq, ply, pos, ang)
	local vi = eidx(veh)
	if not vi then return false end
	local d = VEH[vi]
	if not d then return false end
	local dur = veh:SequenceDuration(seq)
	if not dur or dur <= 0 then return false end
	veh:ResetSequence(seq)
	veh:SetCycle(0)
	veh:SetPlaybackRate(1)
	d.anim = { kind = kind, t0 = CurTime(), dur = dur, ply = ply, pos = pos, ang = ang }
	if kind == "enter" then
		E.setint(vi, "prop:m_bEnterAnimOn", 1)
		E.setbool(vi, "veh_engine", false)
	else
		pos = ground_exit(veh, ply, pos)
		d.anim.pos = pos
		E.setint(vi, "prop:m_bExitAnimOn", 1)
		local ep = (pos or veh:GetPos()) + Vector(0, 0, 64)
		E.setvec(vi, "prop:m_vecEyeExitEndpoint", ep.x, ep.y, ep.z)
		local pi = IsValid(ply) and eidx(ply)
		if pi and pos then
			E.setint(pi, "parent", -1)
			E.setint(pi, "prop:m_iParentAttachment", 0)
			ply:SetPos(pos)
		end
	end
	return true
end
local function airboat_prop(veh, d)
	if veh:GetClass() ~= "prop_vehicle_airboat" then return end
	local dt = engine.TickInterval()
	if not d.anim then
		local throttle = veh:GetThrottle()
		local target = throttle
		if target == 0 and IsValid(veh:GetDriver()) then target = 0.2 end
		local prev = d.spin or 0
		local sp = prev
		if sp < target then
			sp = sp + dt * (target > 0 and 1.0 or 0.4)
			if sp > target then sp = target end
		elseif sp > target then
			sp = sp - dt * 0.4
			if sp < target then sp = target end
		end
		d.spin = sp
		local seq = veh:LookupSequence("propeller_spin1")
		if math.abs(sp) > 0.6 then
			if math.abs(prev) <= 0.6 then veh:SetBodygroup(2, 0) veh:SetBodygroup(3, 1) if seq >= 0 then veh:SetSequence(seq) end end
		elseif math.abs(sp) > 0.2 then
			if math.abs(prev) <= 0.2 or math.abs(prev) > 0.6 then veh:SetBodygroup(2, 1) veh:SetBodygroup(3, 1) if seq >= 0 then veh:SetSequence(seq) end end
		elseif math.abs(prev) > 0.2 then
			veh:SetBodygroup(2, 1) veh:SetBodygroup(3, 0) if seq >= 0 then veh:SetSequence(seq) end
		end
		veh:SetPlaybackRate(sp)
	end
	local cs = veh:GetSequence()
	local dur = cs and cs >= 0 and veh:SequenceDuration(cs) or 0
	if dur > 0 and not d.anim then
		local rate = veh:GetPlaybackRate()
		veh:SetCycle(((veh:GetCycle() or 0) + dt * rate / dur) % 1)
	end
end
local function veh_anim_think(veh, d)
	airboat_prop(veh, d)
	local a = d.anim
	if not a then return end
	local f = (CurTime() - a.t0) / a.dur
	veh:SetCycle(math.min(f, 1))
	if f < 1 then return end
	d.anim = nil
	local vi = eidx(veh)
	local idle = find_seq(veh, veh:GetClass() == "prop_vehicle_airboat" and { "propeller_spin1", "idle" } or { "idle" })
	if idle >= 0 then veh:ResetSequence(idle) end
	if a.kind == "enter" then
		if vi then
			E.setint(vi, "prop:m_bEnterAnimOn", 0)
			if IsValid(a.ply) and DRIVER[a.ply] == veh then E.setbool(vi, "veh_engine", true) end
		end
	else
		if vi then E.setint(vi, "prop:m_bExitAnimOn", 0) end
		if IsValid(a.ply) and DRIVER[a.ply] == veh then do_leave(a.ply, veh, a.pos, a.ang) end
	end
end
function __lemni_vehicle_use(ply, ent)
	if ply:InVehicle() then
		local veh = ply:GetVehicle()
		local vd = IsValid(veh) and VEH[eidx(veh) or -1]
		if vd and vd.anim then return true end
		if not can_exit(veh, ply) then return true end
		if IsValid(veh) and veh_anim_ok(veh) then
			local seq, eyepos = exit_anim_to_use(veh, ply)
			if seq and seq >= 0 and eyepos then
				local feet = eyepos - Vector(0, 0, 64)
				if veh_anim_start(veh, "exit", seq, ply, feet, Angle(0, ply:EyeAngles().y, 0)) then return true end
			end
		end
		ply:ExitVehicle()
		return true
	end
	if IsValid(ent) and string.sub(CLASSES[ent] or "", 1, 13) == "prop_vehicle_" then
		init_vehicle(ent)
		local s = STATE[ent]
		if s and s.veh_locked then return true end
		if IsValid(ent:GetDriver()) then return true end
		local seq = 0
		if veh_anim_ok(ent) then
			seq = entry_anim_for_point(ent, ply:EyePos())
			if seq == -1 then return true end
		end
		if hook.Run("CanPlayerEnterVehicle", ply, ent, 0) == false then return true end
		if do_enter(ply, ent) and seq > 0 then veh_anim_start(ent, "enter", seq, ply) end
		return true
	end
	return false
end

function __lemni_vehicle_move(ply, mv)
	local veh = DRIVER[ply]
	if not IsValid(veh) then return false end
	hook.Run("VehicleMove", ply, veh, mv)
	return true
end

local AIRBOAT_MAX_RIGHT_YAW, AIRBOAT_MAX_LEFT_YAW, AIRBOAT_MAX_UP, AIRBOAT_MAX_DOWN = 165, 75, 60, 30
local function airboat_recharge(veh, d, i)
	local maxa = GetConVarNumber("sk_airboat_max_ammo")
	if not maxa or maxa <= 0 then maxa = 100 end
	d.ammo = d.ammo or maxa
	if d.ammo >= maxa then E.setint(i, "prop:m_nAmmoCount", d.ammo) return end
	local rate = GetConVarNumber("sk_airboat_recharge_rate")
	if not rate or rate <= 0 then rate = 15 end
	local amt = rate * engine.TickInterval()
	d.drain = d.drain or 0
	if d.drain ~= 0 then
		if d.drain >= amt then d.drain = d.drain - amt return end
		amt = amt - d.drain
		d.drain = 0
	end
	d.charge = (d.charge or 0) + amt
	local add = math.floor(d.charge)
	d.charge = d.charge - add
	d.ammo = math.min(maxa, d.ammo + add)
	if d.ammo >= maxa then d.charge = 0 end
	E.setint(i, "prop:m_nAmmoCount", d.ammo)
end
local function airboat_gun(veh, d)
	local s = STATE[veh]
	local i = eidx(veh)
	if not i then return end
	if not s or not s.veh_gun then E.setint(i, "prop:m_nAmmoCount", -1) return end
	airboat_recharge(veh, d, i)
	local ply = veh:GetDriver()
	if not IsValid(ply) then return end
	local ref = veh:GetAttachment(veh:LookupAttachment("gun_ref"))
	local eye = ply:EyePos()
	local aimv = ply:GetAimVector()
	local tr = util.TraceLine({ start = eye, endpos = eye + aimv * 16384, filter = { veh, ply }, mask = MASK_SOLID_N })
	d.aimyaw, d.aimpitch = d.aimyaw or 0, d.aimpitch or 0
	local unable = false
	if ref then
		local lp = WorldToLocal(tr.HitPos, Angle(0, 0, 0), ref.Pos, ref.Ang)
		local la = lp:GetNormalized():Angle()
		local ty = d.aimyaw + math.NormalizeAngle(la.y)
		local tp = d.aimpitch + math.NormalizeAngle(la.p)
		local ny = math.Clamp(ty, -AIRBOAT_MAX_RIGHT_YAW, AIRBOAT_MAX_LEFT_YAW)
		local np = math.Clamp(tp, -AIRBOAT_MAX_UP, AIRBOAT_MAX_DOWN)
		unable = ny ~= ty or np ~= tp
		d.aimyaw, d.aimpitch = ny, np
		veh:SetPoseParameter("vehicle_weapon_yaw", ny)
		veh:SetPoseParameter("vehicle_weapon_pitch", np)
	end
	E.setint(i, "prop:m_bUnableToFire", unable and 1 or 0)
	E.setvec(i, "prop:m_vecGunCrosshair", tr.HitPos.x, tr.HitPos.y, tr.HitPos.z)
	local now = CurTime()
	if ply:KeyDown(IN_ATTACK_N) then
		d.gunstate = 1
		if d.ammo > 0 then
			d.drain = (d.drain or 0) + 1 / 3
			local take = math.floor(d.drain)
			d.drain = d.drain - take
			d.ammo = d.ammo - take
			if d.ammo < 0 then d.ammo = 0 d.drain = 0 end
			E.setint(i, "prop:m_nAmmoCount", d.ammo)
			local muzzle = veh:GetAttachment(veh:LookupAttachment("muzzle"))
			local src = muzzle and muzzle.Pos or eye
			local fwd = muzzle and muzzle.Ang:Forward() or aimv
			local aimp = unable and (src + fwd * 1000) or tr.HitPos
			local dir = (aimp - src):GetNormalized()
			local heavy = now >= (d.nextheavy or 0)
			local dmg = GetConVarNumber("sk_plr_dmg_airboat")
			if not dmg or dmg <= 0 then dmg = 3 end
			veh:FireBullets({ Src = src, Dir = dir, Num = heavy and 1 or 2, Spread = heavy and Vector(0, 0, 0) or Vector(0.04362, 0.04362, 0.04362), Distance = 4096, Tracer = 1, TracerName = heavy and "AirboatGunHeavyTracer" or "AirboatGunTracer", Force = heavy and dmg * 1000 or dmg, Damage = dmg, AmmoType = "AirboatGun", Attacker = ply, IgnoreEntity = veh })
			local ed = EffectData()
			ed:SetEntity(veh)
			ed:SetAttachment(veh:LookupAttachment("muzzle"))
			ed:SetScale(1)
			util.Effect("AirboatMuzzleFlash", ed)
			if heavy then d.nextheavy = now + 0.2 end
			if now >= (d.nextshake or 0) then
				util.ScreenShake(veh:WorldSpaceCenter(), 0.2, 250, 1, 250)
				d.nextshake = now + 0.5
			end
			if not d.gunloop then veh:EmitSound("Airboat.FireGunLoop") d.gunloop = true end
			if d.ammo == 0 then veh:StopSound("Airboat.FireGunLoop") d.gunloop = false veh:EmitSound("Airboat.FireGunRevDown") end
		end
	elseif d.gunstate == 1 then
		if d.ammo ~= 0 then veh:EmitSound("Airboat.FireGunRevDown") end
		if d.gunloop then veh:StopSound("Airboat.FireGunLoop") d.gunloop = false end
		d.gunstate = 0
	end
end
local function gun_think(veh, d)
	if veh:GetClass() == "prop_vehicle_airboat" then return airboat_gun(veh, d) end
	local s = STATE[veh]
	if not s or not s.veh_gun then return end
	local ply = veh:GetDriver()
	local i = eidx(veh)
	if not IsValid(ply) or not i then return end
	local eye = ply:EyePos()
	local aim = ply:GetAimVector()
	local tr = util.TraceLine({ start = eye, endpos = eye + aim * 16384, filter = { veh, ply }, mask = MASK_SOLID_N })
	E.setvec(i, "prop:m_vecGunCrosshair", tr.HitPos.x, tr.HitPos.y, tr.HitPos.z)
	local la = veh:WorldToLocalAngles(aim:Angle())
	veh:SetPoseParameter("vehicle_weapon_yaw", math.NormalizeAngle(la.y + 90))
	veh:SetPoseParameter("vehicle_weapon_pitch", -math.NormalizeAngle(la.p))
	local now = CurTime()
	local buttons = ply:KeyDown(IN_ATTACK_N) and IN_ATTACK_N or 0
	if ply:KeyDown(IN_ATTACK2_N) then buttons = buttons + IN_ATTACK2_N end
	local muzzle = veh:GetAttachment(veh:LookupAttachment("muzzle")) or veh:GetAttachment(veh:LookupAttachment("gun_ref"))
	local src = muzzle and muzzle.Pos or eye
	local function fire(dmg, snd)
		veh:FireBullets({ Src = src, Dir = (tr.HitPos - src):GetNormalized(), Num = 1, Spread = Vector(0, 0, 0), Tracer = 1, TracerName = "GaussTracer", Force = dmg * 0.5, Damage = dmg, Attacker = ply, IgnoreEntity = veh })
		veh:EmitSound(snd)
	end
	if bit.band(buttons, IN_ATTACK2_N) ~= 0 then
		if not d.charge_start then d.charge_start = now veh:EmitSound("Jeep.GaussCharge") end
	elseif d.charge_start then
		local t = math.Clamp(now - d.charge_start, 0, 3)
		d.charge_start = nil
		fire(15 + t / 3 * 135, "PropJeep.FireChargedCannon")
		d.next_fire = now + 0.5
	elseif bit.band(buttons, IN_ATTACK_N) ~= 0 and (d.next_fire or 0) <= now then
		fire(15, "PropJeep.FireCannon")
		d.next_fire = now + 0.2
	end
end

function __lemni_vehicles_think()
	if #PENDING > 0 then
		local p = PENDING
		PENDING = {}
		for _, e in ipairs(p) do if IsValid(e) then init_vehicle(e) end end
	end
	for ply, veh in pairs(DRIVER) do
		if IsValid(ply) and (not IsValid(veh) or not ply:Alive()) then
			if IsValid(veh) then ply:ExitVehicle() else do_leave(ply, veh, nil, nil) end
		end
	end
	for i, d in pairs(VEH) do
		local e = d.ent
		if not IsValid(e) or eidx(e) ~= i then
			stop_patches(d)
			VEH[i] = nil
		else
			local ok, err = pcall(sound_think, e, d)
			if not ok then ErrorNoHalt(tostring(err) .. "\n") VEH[i] = nil end
			ok, err = pcall(gun_think, e, d)
			if not ok then ErrorNoHalt(tostring(err) .. "\n") end
			ok, err = pcall(veh_anim_think, e, d)
			if not ok then ErrorNoHalt(tostring(err) .. "\n") d.anim = nil end
		end
	end
end

function __lemni_vehicle_impact(victim, vehicle, damage, fx, fy, fz)
	local v, veh = wrap(victim), wrap(vehicle)
	if not IsValid(v) or not IsValid(veh) then return end
	local vi = eidx(v)
	if v:IsPlayer() then
		local vel = v:GetVelocity()
		E.setvec(vi, "velocity", vel.x + fx, vel.y + fy, math.max(vel.z, 0) + fz)
	end
	if damage <= 0 then return end
	local d = __lemni_newdmg()
	d:SetDamage(damage)
	d:SetDamageType(DMG_VEHICLE_N + DMG_CRUSH_N)
	d:SetAttacker(veh)
	d:SetInflictor(veh)
	d:SetDamageForce(Vector(fx, fy, fz) * 100)
	d:SetDamagePosition(v:WorldSpaceCenter())
	v:TakeDamageInfo(d)
end

local base_tdi = EntityMeta.TakeDamageInfo
function EntityMeta:TakeDamageInfo(dmg)
	if not IsValid(self) or not __lemni_isveh(self) then return base_tdi(self, dmg) end
	local i = eidx(self)
	local force = dmg:GetDamageForce()
	if i and force and E.get(i, "phys_valid") == true then
		local mul = bit.band(dmg:GetDamageType(), DMG_BLAST_N) ~= 0 and 10 or 1
		local f = force * mul * 0.01
		local pos = dmg:GetDamagePosition()
		E.setvec(i, "phys_offset", pos.x, pos.y, pos.z)
		E.setvec(i, "phys_impulse_offset", f.x, f.y, f.z)
	end
	local cls = CLASSES[self]
	local amount = dmg:GetDamage()
	if bit.band(dmg:GetDamageType(), DMG_SHOCK_N) ~= 0 and amount <= 10 and cls ~= "prop_vehicle_prisoner_pod" then
		dmg:ScaleDamage(0.1)
	end
	local hp = self:Health()
	if hp > 0 and self:GetMaxHealth() > 0 then
		self:SetHealth(hp - math.floor(amount))
	end
	local driver = self:GetDriver()
	if IsValid(driver) then
		if bit.band(dmg:GetDamageType(), DMG_CRUSH_N) ~= 0 then return true end
		local copy = __lemni_newdmg()
		copy:SetDamage(dmg:GetDamage())
		copy:SetDamageType(bit.band(dmg:GetDamageType(), bit.bnot(DMG_BLAST_N)))
		copy:SetAttacker(dmg:GetAttacker())
		copy:SetInflictor(dmg:GetInflictor())
		copy:SetDamageForce(dmg:GetDamageForce())
		copy:SetDamagePosition(dmg:GetDamagePosition())
		driver:TakeDamageInfo(copy)
	end
	return true
end

local base_accept = __lemni_accept_input
function __lemni_accept_input(idx, input, param, activator, caller, direct)
	local e = wrap(idx)
	if IsValid(e) and __lemni_isveh(e) then
		local l = string.lower(tostring(input))
		local s = state(e)
		local i = eidx(e)
		if l == "lock" or l == "unlock" then
			s.veh_locked = l == "lock"
			E.setint(i, "prop:m_bLocked", s.veh_locked and 1 or 0)
			return true
		elseif l == "turnon" or l == "turnoff" then
			e:EnableEngine(l == "turnon")
			if l == "turnon" and IsValid(e:GetDriver()) then e:StartEngine(true) end
			return true
		elseif l == "enablegun" then
			s.veh_gun = (tonumber(param) or 0) ~= 0
			E.setint(i, "prop:m_bHasGun", s.veh_gun and 1 or 0)
			if e.SetBodygroup then e:SetBodygroup(1, s.veh_gun and 1 or 0) end
			return true
		elseif l == "exitvehicle" then
			local d = e:GetDriver()
			if IsValid(d) then d:ExitVehicle() end
			return true
		elseif (l == "entervehicle" or l == "entervehicleimmediate") and IsValid(activator) and activator:IsPlayer() then
			activator:EnterVehicle(e)
			return true
		elseif l == "handbrakeon" or l == "handbrakeoff" then
			e:SetHandbrake(l == "handbrakeon")
			return true
		elseif l == "throttle" then
			e:SetThrottle(tonumber(param) or 0)
			return true
		elseif l == "steer" then
			e:SetSteering(tonumber(param) or 0, 0)
			return true
		end
	end
	return base_accept(idx, input, param, activator, caller, direct)
end

local SMOOTHCAM = "if __lemni_smoothcam then return end __lemni_smoothcam = true\nlocal P, A, active, t_in, freeP, freeA\nlocal function ishl2(v) return IsValid(v) and string.sub(v:GetClass(), 1, 13) == \"prop_vehicle_\" end\nhook.Add(\"CalcView\", \"__lemni_smoothcam_free\", function(ply, origin, angles) if not ply:InVehicle() then freeP, freeA, active = origin, angles, false end end)\nlocal function wrap()\n	local GM = GAMEMODE\n	if not GM or GM.__lemni_smoothcam or not GM.CalcVehicleView then return end\n	GM.__lemni_smoothcam = true\n	local orig = GM.CalcVehicleView\n	GM.CalcVehicleView = function(self, veh, ply, view)\n		local v = orig(self, veh, ply, view)\n		if not istable(v) or not ishl2(veh) or not v.origin or not v.angles then return v end\n		local ft = math.Clamp(FrameTime(), 0, 0.1)\n		local third = veh.GetThirdPersonMode and veh:GetThirdPersonMode()\n		if not active then\n			active = true\n			t_in = RealTime()\n			P = freeP or v.origin\n			A = freeA or v.angles\n		end\n		local entering = RealTime() - t_in < 0.6\n		local tp = third and (entering and 0.15 or 0.09) or 0.03\n		local ta = third and (entering and 0.15 or 0.07) or 0\n		P = LerpVector(1 - math.exp(-ft / tp), P, v.origin)\n		if ta > 0 then A = LerpAngle(1 - math.exp(-ft / ta), A, v.angles) else A = v.angles end\n		v.origin = P\n		v.angles = A\n		return v\n	end\nend\nhook.Add(\"Think\", \"__lemni_smoothcam_wrap\", function() if GAMEMODE then wrap() hook.Remove(\"Think\", \"__lemni_smoothcam_wrap\") end end)"
local function send_smoothcam(p)
	if not IsValid(p) or p:IsBot() then return end
	p:SendLua("__lemni_sc=''")
	for i = 1, #SMOOTHCAM, 180 do
		p:SendLua("__lemni_sc=__lemni_sc.." .. string.format("%q", string.sub(SMOOTHCAM, i, i + 179)))
	end
	p:SendLua("RunString(__lemni_sc,'lemni_smoothcam') __lemni_sc=nil")
end
if __lemni_ihook_add then
	__lemni_ihook_add("PlayerInitialSpawn", function(p)
		if not __lemni_smooth_vehicles then return end
		timer.Simple(2, function() send_smoothcam(p) end)
	end)
end
