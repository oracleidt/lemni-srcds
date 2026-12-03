local I = __lemni_int
local IDX, E, wrap = I.IDX, I.E, I.wrap
local PlayerMeta = I.PlayerMeta
local EntityMeta = __lemni_metas.Entity
local floor = math.floor
local band = bit.band

local GESTURE_SLOT_COUNT = 7
local MAX_OVERLAYS = 15
local ACT_INVALID_ = -1
local ACT_MP_VCD_ = ACT_MP_VCD or 1185
local FL_DUCKING_ = 2

local AS = setmetatable({}, { __mode = "k" })

local function pidx(ply) return IDX[ply] end
local function aget(i, k) return E.get(i, k) end
local function aset(i, k, v) return E.setnum(i, k, v) end

local function new_state(ply)
	local s = {
		ply = ply,
		jumping = false, jumpstart = 0, firstjump = false,
		inswim = false, firstswim = true, dying = false, firstdying = true,
		curact = ACT_INVALID_, specseq = -1, forceaim = false,
		lastclear = 0, curfeetinit = false,
		slots = {},
	}
	for k = 0, GESTURE_SLOT_COUNT - 1 do s.slots[k] = { slot = -1, act = -1, autokill = false, active = false } end
	AS[ply] = s
	local i = pidx(ply)
	if i then
		aset(i, "anim:numlayers", GESTURE_SLOT_COUNT)
		for k = 0, GESTURE_SLOT_COUNT - 1 do E.setnum(i, "anim:layer:" .. k .. ":order:raw", MAX_OVERLAYS) end
	end
	return s
end
local function st(ply) return AS[ply] or new_state(ply) end

local function verify_slot(s, slot)
	if slot < 0 or slot >= GESTURE_SLOT_COUNT then return false end
	local i = pidx(s.ply)
	if not i then return false end
	return (aget(i, "anim:numlayers") or 0) >= slot + 1
end

local function reset_slot(s, slot)
	if not verify_slot(s, slot) then return end
	local g = s.slots[slot]
	g.slot, g.act, g.autokill, g.active = -1, -1, false, false
	E.setnum(pidx(s.ply), "anim:layer:" .. slot .. ":order:raw", MAX_OVERLAYS)
end

local function clear_state(s)
	s.jumping = false
	s.dying = false
	s.curfeetinit = false
	s.lastclear = CurTime()
	s.specseq = -1
	for k = 0, GESTURE_SLOT_COUNT - 1 do reset_slot(s, k) end
end

local function restart_main(s)
	local i = pidx(s.ply)
	if not i then return end
	aset(i, "anim:restartmain", 0)
end

local function translate(s, act)
	local r = hook.Run("TranslateActivity", s.ply, act)
	if r ~= nil then return tonumber(r) or act end
	return PlayerMeta.TranslateWeaponActivity(s.ply, act)
end

local function slot_active(s, slot) return s.slots[slot] and s.slots[slot].active end
local function slot_playing(s, slot, act)
	if slot < 0 or slot >= GESTURE_SLOT_COUNT or not verify_slot(s, slot) then return false end
	if not slot_active(s, slot) then return false end
	return s.slots[slot].act == act
end

local function add_to_slot(s, slot, act, autokill)
	local i = pidx(s.ply)
	if not i or slot < 0 or slot >= GESTURE_SLOT_COUNT then return end
	if not verify_slot(s, slot) then return end
	local seq = s.ply:SelectWeightedSequence(act)
	if not seq or seq <= 0 then return end
	local g = s.slots[slot]
	g.slot, g.act, g.autokill, g.active = slot, act, autokill and true or false, true
	E.animop(i, 3, slot, act, seq, 0, autokill and 1 or 0, CurTime())
end

local function restart_gesture(s, slot, act, autokill)
	if autokill == nil then autokill = true end
	if slot < 0 or slot >= GESTURE_SLOT_COUNT or not verify_slot(s, slot) then return end
	if not slot_playing(s, slot, act) then
		add_to_slot(s, slot, translate(s, act), autokill)
		return
	end
	local i = pidx(s.ply)
	E.setnum(i, "anim:layer:" .. slot .. ":cycle:raw", 0)
	E.setnum(i, "anim:layer:" .. slot .. ":prevcycle:raw", 0)
end

local function add_vcd(s, slot, seq, cycle, autokill)
	local i = pidx(s.ply)
	if not i or slot < 0 or slot >= GESTURE_SLOT_COUNT or not verify_slot(s, slot) then return end
	local g = s.slots[slot]
	g.slot, g.act, g.autokill, g.active = slot, ACT_MP_VCD_, autokill and true or false, true
	E.animop(i, 3, slot, ACT_MP_VCD_, seq, cycle or 0, autokill and 1 or 0, CurTime())
end

local function flinch(s, act)
	if not slot_active(s, 4) then
		if act ~= ACT_MP_GESTURE_FLINCH_CHEST and s.ply:SelectWeightedSequence(act) == -1 then
			restart_gesture(s, 4, ACT_MP_GESTURE_FLINCH_CHEST)
		else
			restart_gesture(s, 4, act)
		end
	end
end

local function ducking(s) return band(s.ply:GetFlags(), FL_DUCKING_) ~= 0 end

local function base_event(s, ev, data)
	local i = pidx(s.ply)
	if ev == PLAYERANIMEVENT_ATTACK_PRIMARY then restart_gesture(s, 0, ACT_MP_ATTACK_STAND_PRIMARYFIRE)
	elseif ev == PLAYERANIMEVENT_ATTACK_SECONDARY then restart_gesture(s, 0, ACT_MP_ATTACK_STAND_SECONDARYFIRE)
	elseif ev == PLAYERANIMEVENT_ATTACK_GRENADE then restart_gesture(s, 1, ACT_MP_ATTACK_STAND_GRENADE)
	elseif ev == PLAYERANIMEVENT_RELOAD or ev == PLAYERANIMEVENT_RELOAD_LOOP or ev == PLAYERANIMEVENT_RELOAD_END then
		local a
		if ev == PLAYERANIMEVENT_RELOAD then
			a = ducking(s) and ACT_MP_RELOAD_CROUCH or (s.inswim and ACT_MP_RELOAD_SWIM or ACT_MP_RELOAD_STAND)
		elseif ev == PLAYERANIMEVENT_RELOAD_LOOP then
			a = ducking(s) and ACT_MP_RELOAD_CROUCH_LOOP or (s.inswim and ACT_MP_RELOAD_SWIM_LOOP or ACT_MP_RELOAD_STAND_LOOP)
		else
			a = ducking(s) and ACT_MP_RELOAD_CROUCH_END or (s.inswim and ACT_MP_RELOAD_SWIM_END or ACT_MP_RELOAD_STAND_END)
		end
		restart_gesture(s, 0, a)
		if i then E.setnum(i, "anim:layer:0:rate:raw", 1) end
	elseif ev == PLAYERANIMEVENT_JUMP then
		s.jumping = true
		s.firstjump = true
		s.jumpstart = CurTime()
		restart_main(s)
	elseif ev == PLAYERANIMEVENT_DIE then
		s.dying = true
		restart_main(s)
	elseif ev == PLAYERANIMEVENT_SPAWN then
		clear_state(s)
	elseif ev == PLAYERANIMEVENT_SNAP_YAW then
		if i then E.animop(i, 2) end
	elseif ev == PLAYERANIMEVENT_CUSTOM then
		local ideal = translate(s, data)
		s.specseq = s.ply:SelectWeightedSequence(ideal)
		restart_main(s)
	elseif ev == PLAYERANIMEVENT_CUSTOM_GESTURE then
		restart_gesture(s, 6, data)
	elseif ev == PLAYERANIMEVENT_CUSTOM_SEQUENCE then
		s.specseq = data
		restart_main(s)
	elseif ev == PLAYERANIMEVENT_FLINCH_CHEST then flinch(s, ACT_MP_GESTURE_FLINCH_CHEST)
	elseif ev == PLAYERANIMEVENT_FLINCH_HEAD then flinch(s, ACT_MP_GESTURE_FLINCH_HEAD)
	elseif ev == PLAYERANIMEVENT_FLINCH_LEFTARM then flinch(s, ACT_MP_GESTURE_FLINCH_LEFTARM)
	elseif ev == PLAYERANIMEVENT_FLINCH_RIGHTARM then flinch(s, ACT_MP_GESTURE_FLINCH_RIGHTARM)
	elseif ev == PLAYERANIMEVENT_FLINCH_LEFTLEG then flinch(s, ACT_MP_GESTURE_FLINCH_LEFTLEG)
	elseif ev == PLAYERANIMEVENT_FLINCH_RIGHTLEG then flinch(s, ACT_MP_GESTURE_FLINCH_RIGHTLEG)
	end
end

local function do_event(s, ev, data)
	local r = hook.Run("DoAnimationEvent", s.ply, ev, data)
	if r ~= nil then return tonumber(r) end
	local duck = ducking(s)
	if ev == 0 then restart_gesture(s, 0, duck and 1015 or 1011, true)
	elseif ev == 1 then restart_gesture(s, 0, duck and 1017 or 1013, true)
	elseif ev == 3 then restart_gesture(s, 0, duck and 1028 or 1025, true)
	elseif ev == 4 then restart_gesture(s, 0, duck and 1029 or 1026, true)
	elseif ev == 5 then restart_gesture(s, 0, duck and 1030 or 1027, true)
	elseif ev == 24 then restart_gesture(s, 0, duck and 1040 or 1037, false)
	elseif ev == 25 then restart_gesture(s, 0, 1038, true)
	elseif ev == 30 then
		if slot_active(s, 0) then return end
		restart_gesture(s, 0, data, true)
	else
		base_event(s, ev, data)
	end
end

local function outer_vel(s) return s.ply:GetVelocity() end

local function calc_main_activity(s)
	local vel = outer_vel(s)
	local a, seq = hook.Run("CalcMainActivity", s.ply, vel)
	if a ~= nil and seq ~= nil then
		s.specseq = tonumber(seq) or -1
		return tonumber(a) or 0
	end
	return 0
end

local emdl = I.emdl
local function seq_act(ply, seq)
	local m = emdl(ply)
	if not m then return ply:GetSequenceActivity(seq) end
	local c = m._sa
	if not c then c = {} m._sa = c end
	local v = c[seq]
	if v == nil then v = ply:GetSequenceActivity(seq) c[seq] = v end
	return v
end

local function compute_main_sequence(s)
	local ply = s.ply
	local i = pidx(ply)
	local ideal = calc_main_activity(s)
	s.curact = ideal
	local cur = __lemni_hprop(i, "m_nSequence")
	if cur == nil then
		local hp = E.HOTP
		if hp and i < 8192 and hp[i * 32] ~= 0 and bit.band(hp[i * 32 + 30], 64) ~= 0 then cur = hp[i * 32 + 16] else cur = aget(i, "anim:seq") or 0 end
	end
	if s.specseq < 0 then
		local tact = translate(s, ideal)
		local cact = seq_act(ply, cur)
		if cact == tact and cact ~= nil and cact >= 0 then return end
		local desired = ply:SelectWeightedSequence(tact)
		if cact ~= seq_act(ply, desired) then
			if desired < 0 then desired = 0 end
			aset(i, "anim:resetseq", desired)
		end
	elseif s.specseq ~= cur then
		aset(i, "anim:resetseq", s.specseq)
	end
end

local LAYER_ACT_KEY = {}
for k = 0, 15 do LAYER_ACT_KEY[k] = "anim:layer:" .. k .. ":activity" end
local function compute_gestures(s)
	local i = pidx(s.ply)
	for k = 0, GESTURE_SLOT_COUNT - 1 do
		local g = s.slots[k]
		if g.active and verify_slot(s, k) then
			if g.act ~= -1 and (aget(i, LAYER_ACT_KEY[k]) or -1) == -1 then reset_slot(s, g.slot) end
		end
	end
end

local slam_cv
local function update(s, eyeyaw, eyepitch)
	local ply = s.ply
	local i = pidx(ply)
	compute_main_sequence(s)
	compute_gestures(s)
	if not slam_cv then slam_cv = GetConVar("mp_slammoveyaw") end
	local maxspeed = E.animop(i, 1, eyeyaw, eyepitch, ply:InVehicle() and 1 or 0, FrameTime(), CurTime(), slam_cv and slam_cv:GetBool() and 1 or 0) or 0
	hook.Run("UpdateAnimation", ply, outer_vel(s), maxspeed)
end

function __lemni_player_postthink(ply)
	local i = pidx(ply)
	if not i then return end
	local s = st(ply)
	local r = E.animop(i, 0, s.dying and 1 or 0)
	if r == 0 then return end
	if r == 1 then clear_state(s) return end
	local ea = ply:EyeAngles()
	update(s, ea.y, ea.p)
end

local base_post = __lemni_cmd_post
function __lemni_cmd_post(idx)
	local r = base_post(idx)
	local ply = wrap(idx)
	if IsValid(ply) then __lemni_player_postthink(ply) end
	return r
end

function __lemni_anim_event(ply, ev, data)
	local s = st(ply)
	do_event(s, ev, data or 0)
	local i = pidx(ply)
	if i then E.animevent(i, floor(tonumber(ev) or 0), floor(tonumber(data) or 0)) end
end

local ANIM_TO_EVENT = { [5] = 0, [7] = 3, [2] = 6, [4] = 8 }
function PlayerMeta:SetAnimation(anim)
	local ev = ANIM_TO_EVENT[tonumber(anim) or -1]
	if ev == nil then return end
	__lemni_anim_event(self, ev, 0)
end
function PlayerMeta:DoAnimationEvent(data)
	__lemni_anim_event(self, 20, floor(tonumber(data) or 0))
end
function PlayerMeta:DoCustomAnimEvent(ev, data)
	__lemni_anim_event(self, floor(tonumber(ev) or 0), floor(tonumber(data) or 0))
end
function PlayerMeta:AnimRestartGesture(slot, act, autokill)
	if autokill == nil then autokill = true end
	restart_gesture(st(self), floor(tonumber(slot) or 0), floor(tonumber(act) or 0), autokill and true or false)
end
function PlayerMeta:AnimRestartMainSequence() restart_main(st(self)) end
function PlayerMeta:AnimResetGestureSlot(slot) reset_slot(st(self), floor(tonumber(slot) or 0)) end
function PlayerMeta:AnimSetGestureSequence(slot, seq)
	local i = pidx(self)
	slot = floor(tonumber(slot) or 0)
	if not i or slot < 0 or slot >= GESTURE_SLOT_COUNT then return end
	st(self)
	E.setnum(i, "anim:layer:" .. slot .. ":seq:raw", floor(tonumber(seq) or 0))
end
function PlayerMeta:AnimSetGestureWeight(slot, w)
	local i = pidx(self)
	slot = floor(tonumber(slot) or 0)
	if not i or slot < 0 or slot >= GESTURE_SLOT_COUNT then return end
	st(self)
	E.setnum(i, "anim:layer:" .. slot .. ":weight:raw", tonumber(w) or 0)
end
function PlayerMeta:AddVCDSequenceToGestureSlot(slot, seq, cycle, autokill)
	if autokill == nil then autokill = true end
	add_vcd(st(self), floor(tonumber(slot) or 0), floor(tonumber(seq) or 0), tonumber(cycle) or 0, autokill)
end
EntityMeta.AddVCDSequenceToGestureSlot = function(self, slot, seq, cycle, autokill)
	if self:IsPlayer() then return PlayerMeta.AddVCDSequenceToGestureSlot(self, slot, seq, cycle, autokill) end
end
function PlayerMeta:TranslateWeaponActivity(act)
	local w = self:GetActiveWeapon()
	local et = IsValid(w) and __lemni_engine_translate(w, act)
	if et then return et end
	if IsValid(w) and w.TranslateActivity then
		local ok, v = pcall(w.TranslateActivity, w, act)
		if ok and v ~= nil then return v end
	end
	return act
end

local base_getseq, base_setseq, base_resetseq = EntityMeta.GetSequence, EntityMeta.SetSequence, EntityMeta.ResetSequence
local base_getcycle, base_setcycle = EntityMeta.GetCycle, EntityMeta.SetCycle
local base_getrate, base_setrate = EntityMeta.GetPlaybackRate, EntityMeta.SetPlaybackRate
local base_getpose, base_setpose = EntityMeta.GetPoseParameter, EntityMeta.SetPoseParameter
local POSEKEY = {}
E.ATT = setmetatable({}, { __mode = "k" })
for k = 0, 23 do POSEKEY[k] = string.format("prop:m_flPoseParameter.%03d", k) end
local base_seqdur = EntityMeta.SequenceDuration
local base_bonepos = EntityMeta.GetBonePosition

local function pose_index(self, name)
	if type(name) == "number" then return floor(name) end
	return self:LookupPoseParameter(name)
end

function EntityMeta:GetSequence()
	if self:IsPlayer() then
		local i = pidx(self)
		if not i then return 0 end
		local v = __lemni_hprop(i, "m_nSequence")
		if v ~= nil then return v end
		local hp = E.HOTP
		if hp and i < 8192 and hp[i * 32] ~= 0 and bit.band(hp[i * 32 + 30], 64) ~= 0 then return hp[i * 32 + 16] end
		return aget(i, "anim:seq") or 0
	end
	return base_getseq(self)
end
function EntityMeta:SetSequence(seq)
	if self:IsPlayer() then
		local i = pidx(self)
		if not i then return end
		if type(seq) == "string" then seq = self:LookupSequence(seq) end
		seq = floor(tonumber(seq) or 0)
		if seq >= 0 then aset(i, "anim:seq", seq) end
		return
	end
	return base_setseq(self, seq)
end
function EntityMeta:ResetSequence(seq)
	if self:IsPlayer() then
		local i = pidx(self)
		if not i then return end
		if type(seq) == "string" then seq = self:LookupSequence(seq) end
		seq = floor(tonumber(seq) or 0)
		if seq >= 0 then aset(i, "anim:resetseq", seq) end
		return
	end
	return base_resetseq(self, seq)
end
local VMC = setmetatable({}, { __mode = "k" })
local function is_vm(self)
	local v = VMC[self]
	if v == nil then
		local c = self:GetClass()
		v = c == "predicted_viewmodel" or c == "viewmodel"
		VMC[self] = v
	end
	return v
end
function EntityMeta:GetCycle()
	if self:IsPlayer() then local i = pidx(self) return i and aget(i, "anim:cycle") or 0 end
	if is_vm(self) then local i = self:EntIndex() return i > 0 and aget(i, "anim:cycle") or 0 end
	return base_getcycle(self)
end
function EntityMeta:SetCycle(c)
	if self:IsPlayer() then local i = pidx(self) if i then aset(i, "anim:cycle", tonumber(c) or 0) end return end
	if is_vm(self) then local i = self:EntIndex() if i > 0 then aset(i, "anim:cycle", math.Clamp(tonumber(c) or 0, 0, 1)) end return end
	return base_setcycle(self, c)
end
function EntityMeta:GetPlaybackRate()
	if self:IsPlayer() then
		local i = pidx(self)
		if not i then return 1 end
		local hp = E.HOTP
		if hp and i < 8192 and hp[i * 32] ~= 0 then
			local fm = hp[i * 32 + 30]
			if bit.band(fm, 32) ~= 0 then return E.HOTF[i * 8 + 5] end
			if bit.band(fm, 64) ~= 0 then return E.HOTF[i * 8 + 6] end
		end
		return aget(i, "anim:rate") or 1
	end
	return base_getrate(self)
end
function EntityMeta:SetPlaybackRate(r)
	if self:IsPlayer() then
		local i = pidx(self)
		if i then
			local v = tonumber(r) or 1
			local hp = E.HOTP
			if hp and i < 8192 and hp[i * 32] ~= 0 then
				local fm = hp[i * 32 + 30]
				if bit.band(fm, 32) ~= 0 then
					if E.HOTF[i * 8 + 5] == __lemni_f32(v) then return end
				elseif bit.band(fm, 64) ~= 0 and E.HOTF[i * 8 + 6] == __lemni_f32(v) then
					return
				end
			end
			aset(i, "anim:rate", v)
		end
		return
	end
	return base_setrate(self, r)
end
function EntityMeta:GetPoseParameter(name)
	if self:IsPlayer() then
		local i = pidx(self)
		local p = pose_index(self, name)
		if not i or not p or p < 0 then return 0 end
		return aget(i, "anim:pose:" .. p) or 0
	end
	return base_getpose(self, name)
end
function EntityMeta:SetPoseParameter(name, v)
	if self:IsPlayer() then
		local i = pidx(self)
		local p = pose_index(self, name)
		if not i or not p or p < 0 then return end
		aset(i, "anim:pose:" .. p, tonumber(v) or 0)
		return
	end
	local i = IDX[self]
	local npcset = E.npc_setpose
	if not npcset or not i or i < 0 then return base_setpose(self, name, v) end
	local idx = type(name) == "number" and name or self:LookupPoseParameter(name)
	if not idx or idx < 0 then npcset(self, name, v) return end
	if idx > 23 then npcset(self, idx, v) return end
	local fv = tonumber(v) or 0
	local note = E.npc_posenote
	local n
	if note then n = note(self, idx, fv) else npcset(self, idx, v) end
	if not n then
		local m = emdl(self)
		local p = m and m.pose[idx + 1]
		if not p then return end
		if E.posecalc then
			n = E.posecalc(p, fv)
		else
			local lo, hi = p.start, p["end"]
			if hi == lo then E.setnum(i, POSEKEY[idx], 0) return end
			n = (fv - lo) / (hi - lo)
			if n < 0 then n = 0 elseif n > 1 then n = 1 end
		end
	end
	E.setnum(i, POSEKEY[idx], n)
	local tk = engine.TickCount()
	local att = E.ATT
	if att[self] ~= tk then att[self] = tk E.setint(i, "animtime", 1) end
end
function EntityMeta:GetPoseParameterRange(p)
	local i = pidx(self)
	if not i then return 0, 1 end
	local a, b = E.get(i, "anim:poserange:" .. floor(tonumber(p) or 0))
	if not a then return 0, 1 end
	return a, b
end
function EntityMeta:SequenceDuration(seq)
	local i = pidx(self)
	if i then
		if seq == nil then seq = self:GetSequence() end
		local d = aget(i, "anim:duration:" .. floor(tonumber(seq) or 0))
		if d and d > 0 then return d end
	end
	return base_seqdur(self, seq)
end
function EntityMeta:GetSequenceGroundSpeed(seq)
	local i = pidx(self)
	if not i then return 0 end
	if seq == nil then seq = self:GetSequence() end
	return aget(i, "anim:groundspeed:" .. floor(tonumber(seq) or 0)) or 0
end
function EntityMeta:GetSequenceMovement(seq, c0, c1)
	local i = pidx(self)
	if not i then return false, Vector(), Angle() end
	local x, y, z = E.get(i, string.format("anim:movement:%d:%s:%s", floor(tonumber(seq) or 0), tostring(tonumber(c0) or 0), tostring(tonumber(c1) or 1)))
	if not x then return false, Vector(), Angle() end
	return true, Vector(x, y, z), Angle()
end
function EntityMeta:GetBonePosition(b)
	local i = pidx(self)
	b = floor(tonumber(b) or -1)
	local cb = E.c_bonexform
	if i and b >= 0 and cb then
		local o = E.cfbuf
		if cb(i, b, o) ~= 0 then return Vector(o[0], o[1], o[2]), Angle(o[3], o[4], o[5]) end
		return base_bonepos(self, b)
	end
	if i and b >= 0 then
		local x, y, z = E.get(i, "bone:pos:" .. b)
		if x then
			local ap, ay, ar = E.get(i, "bone:ang:" .. b)
			return Vector(x, y, z), Angle(ap, ay, ar)
		end
	end
	return base_bonepos(self, b)
end
function EntityMeta:GetBoneMatrix(b)
	local i = pidx(self)
	b = floor(tonumber(b) or -1)
	if not i or b < 0 then return nil end
	local x, y, z = E.get(i, "bone:pos:" .. b)
	if not x then return nil end
	local ap, ay, ar = E.get(i, "bone:ang:" .. b)
	local m = Matrix()
	m:SetTranslation(Vector(x, y, z))
	m:SetAngles(Angle(ap, ay, ar))
	return m
end
function EntityMeta:SetupBones() end
function EntityMeta:InvalidateBoneCache() local i = pidx(self) if i then aset(i, "anim:invalidatebones", 0) end end

local function layer_key(l, f) return "anim:layer:" .. floor(tonumber(l) or -1) .. ":" .. f end
function EntityMeta:AddLayeredSequence(seq, priority)
	local i = pidx(self)
	if not i then return -1 end
	E.setnum(i, "anim:addlayer:" .. floor(tonumber(priority) or 0), floor(tonumber(seq) or 0))
	return aget(i, "anim:lastlayer") or -1
end
function EntityMeta:AddGestureSequence(seq, autokill)
	if autokill == nil then autokill = true end
	local l = self:AddLayeredSequence(seq, 0)
	if l >= 0 then self:SetLayerAutokill(l, autokill) end
	return l
end
function EntityMeta:IsPlayingGesture(act) local i = pidx(self) return i ~= nil and (aget(i, "anim:findgesture:" .. floor(tonumber(act) or 0)) or -1) ~= -1 end
function EntityMeta:FindGestureLayer(act) local i = pidx(self) if not i then return -1 end return aget(i, "anim:findgesture:" .. floor(tonumber(act) or 0)) or -1 end
function EntityMeta:AddGesture(act, autokill)
	if autokill == nil then autokill = true end
	local i = pidx(self)
	if not i then return -1 end
	act = floor(tonumber(act) or 0)
	if self:IsPlayingGesture(act) then return self:FindGestureLayer(act) end
	local seq = self:SelectWeightedSequence(act)
	if not seq or seq <= 0 then return -1 end
	local l = self:AddGestureSequence(seq, autokill)
	if l ~= -1 then E.setnum(i, layer_key(l, "activity"), act) end
	return l
end
function EntityMeta:RestartGesture(act, addifmissing, autokill)
	if addifmissing == nil then addifmissing = true end
	if autokill == nil then autokill = true end
	local i = pidx(self)
	if not i then return end
	local l = self:FindGestureLayer(act)
	if l == -1 then
		if addifmissing then self:AddGesture(act, autokill) end
		return
	end
	E.setnum(i, layer_key(l, "cycle"), 0)
	E.setnum(i, layer_key(l, "prevcycle"), 0)
	E.setnum(i, layer_key(l, "lasteventcheck"), 0)
end
function EntityMeta:RemoveGesture(act) local l = self:FindGestureLayer(act) if l ~= -1 then self:RemoveLayer(l) end end
function EntityMeta:RemoveAllGestures() local i = pidx(self) if i then E.setnum(i, "anim:removeallgestures", 0) end end
function EntityMeta:RemoveLayer(l, rate, delay)
	local i = pidx(self)
	if not i then return end
	E.setnum(i, "anim:removelayer:" .. floor(tonumber(l) or -1) .. ":" .. tostring(tonumber(delay) or 0), tonumber(rate) or 0.2)
end
function EntityMeta:FastRemoveLayer(l) local i = pidx(self) if i then E.setnum(i, "anim:fastremovelayer", floor(tonumber(l) or -1)) end end
function EntityMeta:IsValidLayer(l) local i = pidx(self) return i ~= nil and aget(i, "anim:validlayer:" .. floor(tonumber(l) or -1)) == true end
function EntityMeta:GetNumAnimOverlays() local i = pidx(self) return i and aget(i, "anim:numlayers") or 0 end
function EntityMeta:SetNumAnimOverlays(n) local i = pidx(self) if i then E.setnum(i, "anim:numlayers", floor(tonumber(n) or 0)) end end
local function lget(field, def)
	return function(self, l)
		local i = pidx(self)
		if not i or not self:IsValidLayer(l) then return def end
		local v = aget(i, layer_key(l, field))
		if v == nil then return def end
		return v
	end
end
local function lset(field)
	return function(self, l, v)
		local i = pidx(self)
		if not i then return end
		if type(v) == "boolean" then v = v and 1 or 0 end
		E.setnum(i, layer_key(l, field), tonumber(v) or 0)
	end
end
EntityMeta.GetLayerCycle = lget("cycle", 0)
EntityMeta.SetLayerCycle = lset("cycle")
EntityMeta.GetLayerWeight = lget("weight", 0)
EntityMeta.SetLayerWeight = lset("weight")
EntityMeta.GetLayerPlaybackRate = lget("rate", 0)
EntityMeta.SetLayerPlaybackRate = lset("rate")
function EntityMeta:GetLayerSequence(l)
	local i = pidx(self)
	if not i then return -1 end
	local v = aget(i, layer_key(l, "seq"))
	if v == nil then return -1 end
	return v
end
EntityMeta.SetLayerSequence = lset("seq")
EntityMeta.SetLayerBlendIn = lset("blendin")
EntityMeta.SetLayerBlendOut = lset("blendout")
EntityMeta.SetLayerLooping = lset("looping")
EntityMeta.SetLayerAutokill = lset("autokill")
EntityMeta.SetLayerNoRestore = lset("norestore")
function EntityMeta:SetLayerPriority(l, p) local i = pidx(self) if i then E.setnum(i, "anim:layerpriority:" .. floor(tonumber(l) or -1), floor(tonumber(p) or 0)) end end
function EntityMeta:GetLayerDuration(l)
	local i = pidx(self)
	if not i or not self:IsValidLayer(l) then return 0 end
	local seq = aget(i, layer_key(l, "seq")) or 0
	local d = self:SequenceDuration(seq)
	local rate = aget(i, layer_key(l, "rate")) or 1
	if rate ~= 0 then return (1 - (aget(i, layer_key(l, "cycle")) or 0)) * d / rate end
	return d
end
function EntityMeta:SetLayerDuration(l, dur)
	local i = pidx(self)
	dur = tonumber(dur) or 0
	if not i or not self:IsValidLayer(l) or dur <= 0 then return end
	local seq = aget(i, layer_key(l, "seq")) or 0
	E.setnum(i, layer_key(l, "rate"), self:SequenceDuration(seq) / dur)
end
function EntityMeta:AddGestureSequenceDuration(seq, dur, autokill) local l = self:AddGestureSequence(seq, autokill) self:SetLayerDuration(l, dur) return l end

function PlayerMeta:LagCompensation(b)
	local i = pidx(self)
	if not i or not E.get(i, "lag:hascmd") then return end
	if b then E.setnum(i, "lag:start", 1) else E.setnum(i, "lag:finish", 0) end
end
function EntityMeta:SetLagCompensated(b)
	local i = pidx(self)
	if not i then return end
	E.setnum(i, "lag:additional", b and 1 or 0)
end
function EntityMeta:IsLagCompensated()
	local i = pidx(self)
	return i ~= nil and E.get(i, "lag:iscompensated") == true
end



local LASTHG = setmetatable({}, { __mode = "k" })
function PlayerMeta:LastHitGroup() return LASTHG[self] or 0 end
function PlayerMeta:SetLastHitGroup(hg) LASTHG[self] = floor(tonumber(hg) or 0) end
