local I = __lemni_int
local IDX, E, state, STATE, wrap, num, call_ent = I.IDX, I.E, I.state, I.STATE, I.wrap, I.num, I.call_ent
local TABLES, valid, ix = I.TABLES, I.valid, I.ix
local metas = __lemni_metas
local EntityMeta, PlayerMeta = metas.Entity, metas.Player
local V, A = Vector, Angle
local floor, min, max, abs = math.floor, math.min, math.max, math.abs
local band, bor, bnot = bit.band, bit.bor, bit.bnot
local um = __lemni_um_raw
__lemni_um_raw = nil
I.um = um

local function pix(p) local i = IDX[p] if i and i > 0 and valid(p) then return i end end
local function handle_ent(v)
	if v == nil then return NULL end
	local h = band(v, 0x7fffff)
	if h == 0x7fffff then return NULL end
	local i = band(h, 0x1fff)
	if i == 0 then return game.GetWorld() end
	return wrap(i)
end
local function pvec(p, name, dx, dy, dz)
	local i = pix(p)
	if not i then return V(dx or 0, dy or 0, dz or 0) end
	local a, b, c = E.get(i, "prop:" .. name)
	if c == nil then return V(dx or 0, dy or 0, dz or 0) end
	return V(a, b, c)
end
local function pang(p, name)
	local v = pvec(p, name)
	return A(v.x, v.y, v.z)
end

function __lemni_fire_event(name, data)
	if __lemni_netevent then __lemni_netevent(name, data) end
	if not E.event_listened(name) then return end
	if hook and hook.Call then
		local ok, err = pcall(__lemni_hc3, name, nil, data)
		if not ok then ErrorNoHalt(tostring(err) .. "\n") end
	end
end
local fire = __lemni_fire_event

local function cur_fov(p)
	local i = pix(p)
	if not i then return 90 end
	local fov = math.floor((E.get(i, "prop:m_iFOV") or 0) + 0.5)
	local def = math.floor((E.get(i, "prop:m_iDefaultFOV") or 0) + 0.5)
	if def <= 0 then def = p:GetInfoNum("fov_desired", 75) end
	if fov <= 0 then fov = def end
	local start = math.floor((E.get(i, "prop:m_iFOVStart") or fov) + 0.5)
	local t0 = E.get(i, "prop:m_flFOVTime") or 0
	local rate = E.get(i, "prop:m_flFOVRate") or 0
	if start <= 0 then start = def end
	if rate > 0 then
		local f = (CurTime() - t0) / rate
		if f < 1 then
			if f < 0 then f = 0 end
			local sp = f * f * (3 - 2 * f)
			return start + (fov - start) * sp
		end
	end
	return fov
end
function PlayerMeta:GetFOV() return cur_fov(self) end
function PlayerMeta:SetFOV(fov, rate, requester)
	local i = pix(self)
	if not i then return end
	local start = cur_fov(self)
	E.setint(i, "prop:m_iFOVStart", floor(start))
	E.setnum(i, "prop:m_flFOVTime", CurTime())
	E.setint(i, "prop:m_iFOV", floor(tonumber(fov) or 0))
	E.setnum(i, "prop:m_flFOVRate", tonumber(rate) or 0)
	E.setint(i, "handle:m_hZoomOwner", IsValid(requester) and IDX[requester] or -1)
end
function PlayerMeta:StopZooming()
	local i = pix(self)
	if not i then return end
	self:SetFOV(0, 0.2)
	E.setint(i, "prop:m_bZooming", 0)
end
function PlayerMeta:SetCanZoom(b) local i = pix(self) if i then E.setint(i, "prop:m_bCanZoom", b and 1 or 0) end end
function PlayerMeta:GetCanZoom() return num(self, "prop:m_bCanZoom", 1) ~= 0 end
function PlayerMeta:SetCanWalk(b) local i = pix(self) if i then E.setint(i, "prop:m_bCanWalk", b and 1 or 0) end end
function PlayerMeta:GetCanWalk() return num(self, "prop:m_bCanWalk", 1) ~= 0 end

function PlayerMeta:SetViewEntity(e)
	local i = pix(self)
	if not i then return end
	if IsValid(e) and e ~= self then
		E.setint(i, "handle:m_hViewEntity", IDX[e])
		state(self).viewent = e
	else
		E.setint(i, "handle:m_hViewEntity", -1)
		state(self).viewent = nil
	end
end
function PlayerMeta:GetViewEntity()
	local s = STATE[self]
	if s and IsValid(s.viewent) then return s.viewent end
	local e = handle_ent(num(self, "prop:m_hViewEntity", 0x7fffff))
	if IsValid(e) then return e end
	return self
end

PlayerMeta.GetPunchAngle = PlayerMeta.GetViewPunchAngles

function PlayerMeta:SetDSP(dsp, fast)
	local i = pix(self)
	if not i then return end
	state(self).dsp = floor(tonumber(dsp) or 0)
	E.clientcmd(i, "dsp_player " .. state(self).dsp)
end

function PlayerMeta:SetObserverMode(mode) local i = pix(self) if i then E.setint(i, "obsmode", floor(tonumber(mode) or 0)) end end

function PlayerMeta:SetViewOffset(v) local i = pix(self) if i and v then E.setvec(i, "prop:m_ViewOffset", v.x, v.y, v.z) if not self:Crouching() then E.setnum(i, "prop:m_vecViewOffset[2]", v.z) end end end
function PlayerMeta:GetViewOffset() return pvec(self, "m_ViewOffset", 0, 0, 64) end
function PlayerMeta:SetViewOffsetDucked(v) local i = pix(self) if i and v then E.setvec(i, "prop:m_ViewOffsetDucked", v.x, v.y, v.z) if self:Crouching() then E.setnum(i, "prop:m_vecViewOffset[2]", v.z) end end end
function PlayerMeta:GetViewOffsetDucked() return pvec(self, "m_ViewOffsetDucked", 0, 0, 28) end
function PlayerMeta:SetCurrentViewOffset(v)
	local i = pix(self)
	if not i or not v then return end
	E.setnum(i, "prop:m_vecViewOffset[0]", v.x)
	E.setnum(i, "prop:m_vecViewOffset[1]", v.y)
	E.setnum(i, "prop:m_vecViewOffset[2]", v.z)
end
function PlayerMeta:GetCurrentViewOffset()
	local i = pix(self)
	if not i then return V(0, 0, 64) end
	return V(E.get(i, "prop:m_vecViewOffset[0]") or 0, E.get(i, "prop:m_vecViewOffset[1]") or 0, E.get(i, "viewoffset_z") or 64)
end

local DEF_HULL = { V(-16, -16, 0), V(16, 16, 72) }
local DEF_DUCK = { V(-16, -16, 0), V(16, 16, 36) }
function __lemni_player_hull(ply)
	local i = pix(ply)
	if not i then return end
	local s = STATE[ply]
	local h = s and s.hull or DEF_HULL
	local d = s and s.hullduck or DEF_DUCK
	local k = ply:GetModelScale() or 1
	E.setvec(i, "hull:0", h[1].x * k, h[1].y * k, h[1].z * k)
	E.setvec(i, "hull:1", h[2].x * k, h[2].y * k, h[2].z * k)
	E.setvec(i, "hull:2", d[1].x * k, d[1].y * k, d[1].z * k)
	E.setvec(i, "hull:3", d[2].x * k, d[2].y * k, d[2].z * k)
	local c = ply:Crouching() and d or h
	ply:SetCollisionBounds(V(c[1].x * k, c[1].y * k, c[1].z * k), V(c[2].x * k, c[2].y * k, c[2].z * k))
end
function PlayerMeta:SetHull(mn, mx)
	if not mn or not mx then return end
	state(self).hull = { V(mn.x, mn.y, mn.z), V(mx.x, mx.y, mx.z) }
	__lemni_player_hull(self)
end
function PlayerMeta:SetHullDuck(mn, mx)
	if not mn or not mx then return end
	state(self).hullduck = { V(mn.x, mn.y, mn.z), V(mx.x, mx.y, mx.z) }
	__lemni_player_hull(self)
end
function PlayerMeta:GetHull() local s = STATE[self] local h = s and s.hull or DEF_HULL return V(h[1].x, h[1].y, h[1].z), V(h[2].x, h[2].y, h[2].z) end
function PlayerMeta:GetHullDuck() local s = STATE[self] local h = s and s.hullduck or DEF_DUCK return V(h[1].x, h[1].y, h[1].z), V(h[2].x, h[2].y, h[2].z) end
function PlayerMeta:ResetHull()
	local s = state(self)
	s.hull, s.hullduck = nil, nil
	__lemni_player_hull(self)
end

function PlayerMeta:SprintEnable() local i = pix(self) if i then E.setint(i, "prop:m_bSprintEnabled", 1) end end
function PlayerMeta:SprintDisable() local i = pix(self) if i then E.setint(i, "prop:m_bSprintEnabled", 0) end end
function PlayerMeta:StartSprinting() local i = pix(self) if i then E.setint(i, "prop:m_fIsSprinting", 1) end end
function PlayerMeta:StopSprinting() local i = pix(self) if i then E.setint(i, "prop:m_fIsSprinting", 0) end end
function PlayerMeta:IsSprinting() return num(self, "prop:m_fIsSprinting", 0) ~= 0 end
function PlayerMeta:StartWalking() local i = pix(self) if i then E.setint(i, "prop:m_fIsWalking", 1) end end
function PlayerMeta:StopWalking() local i = pix(self) if i then E.setint(i, "prop:m_fIsWalking", 0) end end
function PlayerMeta:IsWalking()
	if num(self, "prop:m_fIsWalking", 0) ~= 0 then return true end
	return self:GetCanWalk() and self:KeyDown(IN_WALK or 262144) and self:GetVelocity():Length2DSqr() > 1
end
function PlayerMeta:EquipSuit() local i = pix(self) if i then E.setint(i, "prop:m_bWearingSuit", 1) end end
function PlayerMeta:RemoveSuit() local i = pix(self) if i then E.setint(i, "prop:m_bWearingSuit", 0) end end
function PlayerMeta:IsSuitEquipped() return num(self, "prop:m_bWearingSuit", 0) ~= 0 end
function PlayerMeta:SetSuitPower(v) local i = pix(self) if i then E.setnum(i, "prop:m_flSuitPower", math.Clamp(tonumber(v) or 0, 0, 100)) end end
function PlayerMeta:GetSuitPower() return num(self, "prop:m_flSuitPower", 100) end
function PlayerMeta:DisableWorldClicking(b) local i = pix(self) if i then E.setint(i, "prop:m_bDisableWorldClicking", b and 1 or 0) end end
function PlayerMeta:IsWorldClickingDisabled() return num(self, "prop:m_bDisableWorldClicking", 0) ~= 0 end
function PlayerMeta:IsWorldClicking() local s = STATE[self] return s ~= nil and s.worldclicking == true and not self:IsWorldClickingDisabled() end
function PlayerMeta:DrawViewModel(b, vm)
	local i = pix(self)
	if not i then return end
	E.setint(i, "prop:m_bDrawViewmodel", b and 1 or 0)
	local v = self:GetViewModel(tonumber(vm) or 0)
	if IsValid(v) then if b then v:RemoveEffects(EF_NODRAW or 32) else v:AddEffects(EF_NODRAW or 32) end end
end
function PlayerMeta:DrawWorldModel(b)
	state(self).hideworldmodel = not b
	for _, w in ipairs(self:GetWeapons()) do
		if w == self:GetActiveWeapon() then
			if b then w:RemoveEffects(EF_NODRAW or 32) else w:AddEffects(EF_NODRAW or 32) end
		end
	end
end
function PlayerMeta:GetActivity() local s = STATE[self] return s and s.activity or (ACT_IDLE or 1) end
function PlayerMeta:SetActivity(a) state(self).activity = floor(tonumber(a) or 0) end
function PlayerMeta:SetAllowFullRotation(b) state(self).fullrot = b and true or false end
function PlayerMeta:GetAllowFullRotation() local s = STATE[self] return s ~= nil and s.fullrot == true end
function PlayerMeta:SetDrivingEntity(e, mode)
	local i = pix(self)
	if not i then return end
	if IsValid(e) then
		E.setint(i, "handle:m_Driving", IDX[e])
		E.setint(i, "prop:m_DrivingMode", floor(tonumber(mode) or 0))
		state(self).driving = e
	else
		E.setint(i, "handle:m_Driving", -1)
		E.setint(i, "prop:m_DrivingMode", 0)
		state(self).driving = nil
	end
end
function PlayerMeta:GetDrivingEntity()
	local s = STATE[self]
	if s and IsValid(s.driving) then return s.driving end
	local i, hp = IDX[self], E.HOTP
	if hp and i and i >= 0 and i < 8192 then
		local m = hp[i * 32]
		if m ~= 0 then
			if band(m, 256) == 0 then return handle_ent(0x7fffff) end
			return handle_ent(hp[i * 32 + 8])
		end
	end
	return handle_ent(num(self, "prop:m_Driving", 0x7fffff))
end
function PlayerMeta:GetDrivingMode() return num(self, "prop:m_DrivingMode", 0) end
function PlayerMeta:IsDrivingEntity() return IsValid(self:GetDrivingEntity()) end
function PlayerMeta:GetUseEntity() return handle_ent(num(self, "prop:m_hUseEntity", 0x7fffff)) end
function PlayerMeta:GetEntityInUse()
	local s = STATE[self]
	if s and IsValid(s.carry and s.carry.ent) then return s.carry.ent end
	local h = I.HELD and I.HELD[self]
	if type(h) == "table" and IsValid(h.ent) then return h.ent end
	return self:GetUseEntity()
end
function PlayerMeta:SetHoveredWidget(e) local i = pix(self) if i then E.setint(i, "handle:m_HoveredWidget", IsValid(e) and IDX[e] or -1) end end
function PlayerMeta:GetHoveredWidget() return handle_ent(num(self, "prop:m_HoveredWidget", 0x7fffff)) end
function PlayerMeta:SetPressedWidget(e) local i = pix(self) if i then E.setint(i, "handle:m_PressedWidget", IsValid(e) and IDX[e] or -1) end end
function PlayerMeta:GetPressedWidget() return handle_ent(num(self, "prop:m_PressedWidget", 0x7fffff)) end
function PlayerMeta:GetPlayerInfo()
	return { customfiles = { "00000000", "00000000", "00000000", "00000000" }, fakeplayer = self:IsBot(), filesdownloaded = 0, friendid = tonumber(self:AccountID() or 0) or 0, friendname = "", guid = self:SteamID(), name = self:Nick(), userid = self:UserID() }
end
function PlayerMeta:GetPreferredCarryAngles(ent)
	if not IsValid(ent) then return nil end
	local r = __lemni_prun("GetPreferredCarryAngles", ent, self)
	if r ~= nil then return r end
	local t = TABLES[ent]
	local f = t and rawget(t, "GetPreferredCarryAngles")
	if type(f) == "function" then local ok, a = pcall(f, ent, self) if ok then return a end end
	return nil
end
function PlayerMeta:GetPreviousWeapon()
	local s = STATE[self]
	if s and IsValid(s.prevweapon) then return s.prevweapon end
	return handle_ent(num(self, "prop:m_hLastWeapon", 0x7fffff))
end
function PlayerMeta:GetRenderAngles() local s = STATE[self] local a = s and s.renderang return a and A(a.p, a.y, a.r) or A(0, self:EyeAngles().y, 0) end
function PlayerMeta:SetRenderAngles(a) if a then state(self).renderang = A(a.p, a.y, a.r) end end
local function idle_of(p) local i = pix(p) if not i or p:IsBot() then return 0 end local _, _, t = E.netstats(i) return t or 0 end
function PlayerMeta:IsTimingOut() return idle_of(self) >= 4 end
function PlayerMeta:GetTimeoutSeconds() local t = idle_of(self) if t >= 4 then return t end return 0 end
function PlayerMeta:IsPlayingTaunt() local s = STATE[self] return s ~= nil and s.taunt_until ~= nil and CurTime() < s.taunt_until end
function PlayerMeta:LagCompensation(b) state(self).lagcomp_active = b and true or false end
function PlayerMeta:MotionSensorPos() return V(0, 0, 0) end
function PlayerMeta:OwnerSteamID64() return self:SteamID64() or "0" end
function PlayerMeta:IsTyping() local i = IDX[self] if not i or i < 0 then return false end return (__lemni_hprop(i, "m_bIsTyping") or 0) ~= 0 end
do local busy = false function PlayerMeta:IsListenServerHost() if busy then return false end local c = GetConVar("lemni_superadmin_host") if not (c and c:GetBool()) then return false end busy = true local ok, r = pcall(self.IsSuperAdmin, self) busy = false return ok and r == true end end
function PlayerMeta:IsFullyAuthenticated() if self:IsBot() then return false end return self:SteamID() ~= "STEAM_ID_LAN" end
function PlayerMeta:IsMuted() return false end
function PlayerMeta:IsSpeaking()
	local i = pix(self)
	local t = i and E.voice_last(i)
	return t ~= nil and CurTime() - t < 0.35
end
function PlayerMeta:PacketLoss() local i = pix(self) if not i or self:IsBot() then return 0 end local _, l = E.netstats(i) return math.Clamp(floor((l or 0) + 0.5), 0, 100) end
local LASTHIT = setmetatable({}, { __mode = "k" })
function PlayerMeta:SetLastHitGroup(g) LASTHIT[self] = floor(tonumber(g) or 0) end
function PlayerMeta:LastHitGroup() return LASTHIT[self] or 0 end
function PlayerMeta:SetNoTarget(b) if b then self:AddFlags(FL_NOTARGET or 65536) else self:RemoveFlags(FL_NOTARGET or 65536) end end
function PlayerMeta:SetSuppressPickupNotices(b) state(self).nopickupnotices = b and true or false end
function PlayerMeta:GetSuppressPickupNotices() local s = STATE[self] return s ~= nil and s.nopickupnotices == true end
function PlayerMeta:AllowImmediateDecalPainting() state(self).nextspray = 0 end
function PlayerMeta:SprayDecal(startpos, endpos)
	local i = pix(self)
	if not i then return end
	local tr = util.TraceLine({ start = startpos, endpos = endpos, filter = self, mask = MASK_SOLID_BRUSHONLY or 16395 })
	if not tr.Hit or tr.HitSky then return end
	local ent = (IsValid(tr.Entity) and not tr.HitWorld) and tr.Entity:EntIndex() or 0
	E.tempent("CTEPlayerDecal", { m_vecOrigin = { tr.HitPos.x, tr.HitPos.y, tr.HitPos.z }, m_nEntity = ent, m_nPlayer = i }, { tr.HitPos.x, tr.HitPos.y, tr.HitPos.z }, nil)
	self:EmitSound("SprayCan.Paint")
end
function PlayerMeta:PlayStepSound(vol) self:EmitStepSound(vol) end
function PlayerMeta:RemoveAllItems()
	self:StripWeapons()
	self:RemoveAllAmmo()
	self:RemoveSuit()
end
function PlayerMeta:RunConsoleCommand(cmd, ...)
	local parts = { tostring(cmd) }
	for _, a in ipairs({ ... }) do parts[#parts + 1] = '"' .. tostring(a) .. '"' end
	self:ConCommand(table.concat(parts, " "))
end
function PlayerMeta:Say(text, teamonly)
	local i = pix(self)
	if not i then return end
	text = tostring(text or "")
	local out = text
	if hook and hook.Run then
		local r = __lemni_prun("PlayerSay", self, text, teamonly and true or false)
		if type(r) == "string" then out = r end
	end
	if out == "" then return end
	local targets
	if teamonly then
		targets = {}
		for _, p in ipairs(player.GetAll()) do if p:Team() == self:Team() then targets[#targets + 1] = p end end
	end
	um.start(3, targets, true)
	um.char(i)
	um.string(out)
	um.char(1)
	um.char(teamonly and 1 or 0)
	um.char(0)
	um.send()
	MsgN(self:Nick() .. ": " .. out)
	fire("player_say", { userid = self:UserID(), text = out, teamonly = teamonly and 1 or 0, priority = 1 })
end
function PlayerMeta:ExitLadder()
	if self:GetMoveType() == (MOVETYPE_LADDER or 9) then self:SetMoveType(MOVETYPE_WALK or 2) end
end
function PlayerMeta:DetonateTripmines()
	for _, cls in ipairs({ "npc_satchel", "npc_tripmine" }) do
		for _, e in ipairs(ents.FindByClass(cls)) do
			if IsValid(e) and (e:GetOwner() == self or e:GetInternalVariable("m_hThrower") == self) then
				e:Fire("Explode", "", 0, self, self)
				local d = __lemni_newdmg()
				d:SetDamage(150)
				d:SetDamageType(DMG_BLAST or 64)
				d:SetAttacker(self)
				d:SetInflictor(e)
				util.BlastDamageInfo(d, e:GetPos(), 200)
				local ed = EffectData()
				ed:SetOrigin(e:GetPos())
				util.Effect("Explosion", ed)
				e:Remove()
			end
		end
	end
end
function PlayerMeta:DoAttackEvent() self:DoAnimationEvent(PLAYERANIMEVENT_ATTACK_PRIMARY or 0, 0) end
function PlayerMeta:DoSecondaryAttack() self:DoAnimationEvent(PLAYERANIMEVENT_ATTACK_SECONDARY or 1, 0) end
function PlayerMeta:DoReloadEvent() self:DoAnimationEvent(PLAYERANIMEVENT_RELOAD or 3, 0) end
function PlayerMeta:DoCustomAnimEvent(ev, data) self:DoAnimationEvent(floor(tonumber(ev) or 0), floor(tonumber(data) or 0)) end
function PlayerMeta:TranslateWeaponActivity(act) return self:Weapon_TranslateActivity(act) end
function PlayerMeta:TraceHullAttack(startpos, endpos, mins, maxs, damage, dmgtype, force, allnpcs)
	local tr = util.TraceHull({ start = startpos, endpos = endpos, mins = mins, maxs = maxs, filter = self, mask = MASK_SHOT_HULL or 100679691 })
	local ent = tr.Entity
	if not IsValid(ent) then return NULL end
	local d = __lemni_newdmg()
	d:SetDamage(tonumber(damage) or 0)
	d:SetDamageType(floor(tonumber(dmgtype) or 0))
	d:SetAttacker(self)
	d:SetInflictor(self)
	d:SetDamagePosition(tr.HitPos)
	local dir = (endpos - startpos):GetNormalized()
	d:SetDamageForce(dir * (tonumber(force) or 0))
	ent:TakeDamageInfo(d)
	return ent
end

local GSLOT = setmetatable({}, { __mode = "k" })
local function gslot(p, slot) local t = GSLOT[p] if not t then t = {} GSLOT[p] = t end return t, floor(tonumber(slot) or 0) end
function PlayerMeta:AnimRestartGesture(slot, act, autokill)
	local t, s = gslot(self, slot)
	if t[s] and self:IsValidLayer(t[s]) then self:RemoveLayer(t[s]) end
	local seq = self:SelectWeightedSequence(act)
	if seq < 0 then t[s] = nil return end
	local layer = self:AddGestureSequence(seq, autokill ~= false)
	t[s] = layer >= 0 and layer or nil
	if s == (GESTURE_SLOT_VCD or 5) or s == (GESTURE_SLOT_CUSTOM or 6) then
		local dur = self:SequenceDuration(seq)
		state(self).taunt_until = CurTime() + dur
	end
end
function PlayerMeta:AnimSetGestureSequence(slot, seq)
	local t, s = gslot(self, slot)
	if t[s] and self:IsValidLayer(t[s]) then self:SetLayerSequence(t[s], seq) return end
	local layer = self:AddGestureSequence(floor(tonumber(seq) or -1), true)
	t[s] = layer >= 0 and layer or nil
end
function PlayerMeta:AnimSetGestureWeight(slot, w) local t, s = gslot(self, slot) if t[s] then self:SetLayerWeight(t[s], w) end end
function PlayerMeta:AnimResetGestureSlot(slot) local t, s = gslot(self, slot) if t[s] then self:RemoveLayer(t[s]) t[s] = nil end end
function PlayerMeta:AnimRestartMainSequence()
	local i = pix(self)
	if not i then return end
	E.setnum(i, "prop:m_flCycle", 0)
	E.setint(i, "prop:m_nNewSequenceParity", (num(self, "prop:m_nNewSequenceParity", 0) + 1) % 8)
end
function EntityMeta:AddVCDSequenceToGestureSlot(slot, seq, cycle, autokill)
	local layer = self:AddGestureSequence(floor(tonumber(seq) or -1), autokill ~= false)
	if layer >= 0 then
		self:SetLayerCycle(layer, tonumber(cycle) or 0)
		if self:IsPlayer() then local t, s = gslot(self, slot) t[s] = layer end
	end
end

local CARRY = setmetatable({}, { __mode = "k" })
local REDUCED_CARRY_MASS = 1
local PICKUP_CLASSES = { prop_physics = 1, prop_physics_multiplayer = 1, prop_physics_override = 1, prop_physics_respawnable = 1, func_physbox = 2, func_physbox_multiplayer = 2 }
local function phys_list(ent)
	local out = {}
	local n = ent.GetPhysicsObjectCount and ent:GetPhysicsObjectCount() or 0
	if n <= 0 then n = 1 end
	for k = 0, n - 1 do
		local po = ent:GetPhysicsObjectNum(k)
		if IsValid(po) then out[#out + 1] = po end
	end
	if #out == 0 then local po = ent:GetPhysicsObject() if IsValid(po) then out[1] = po end end
	return out
end
function __lemni_can_pickup(ply, ent, mass_limit, size_limit)
	if not IsValid(ent) then return false end
	if ent:GetMoveType() ~= MOVETYPE_VPHYSICS then return false end
	local list = phys_list(ent)
	if #list == 0 then return false end
	local mass, check_enable = 0, false
	for _, po in ipairs(list) do
		mass = mass + po:GetMass()
		if not po:IsMoveable() then check_enable = true end
		if po:HasGameFlag(FVPHYSICS_NO_PLAYER_PICKUP or 128) then return false end
	end
	if mass_limit > 0 and mass > mass_limit then return false end
	if check_enable then
		local kind = PICKUP_CLASSES[ent:GetClass()]
		if not kind then return false end
		if not ent:HasSpawnFlags(kind == 1 and 64 or 4096) then return false end
	end
	if size_limit > 0 then
		local sz = ent:OBBMaxs() - ent:OBBMins()
		if sz.x > size_limit or sz.y > size_limit or sz.z > size_limit then return false end
	end
	return true
end
local function player_space(ply)
	local a = ply:EyeAngles()
	return A(0, a.y, 0)
end
local function to_player_space(ang, ply)
	local _, la = WorldToLocal(V(0, 0, 0), ang, V(0, 0, 0), player_space(ply))
	return la
end
local function to_world_space(ang, ply)
	local _, wa = LocalToWorld(V(0, 0, 0), ang, V(0, 0, 0), player_space(ply))
	return wa
end
local function align_angles(ang, cos_tol)
	local m = Matrix()
	m:SetAngles(ang)
	local axes = { m:GetForward(), -m:GetRight(), m:GetUp() }
	local world = { V(1, 0, 0), V(0, 1, 0), V(0, 0, 1) }
	local out = {}
	for k = 1, 3 do
		local ax = axes[k]
		local best
		for j = 1, 3 do
			local d = ax:Dot(world[j])
			if d >= cos_tol then best = world[j] break end
			if -d >= cos_tol then best = -world[j] break end
		end
		out[k] = best or ax
	end
	local f, l, u = out[1], out[2], out[3]
	if f == axes[1] and l == axes[2] and u == axes[3] then return ang end
	local r = f:Cross(u)
	if r:LengthSqr() < 0.5 then return ang end
	local nm = Matrix()
	nm:SetForward(f)
	nm:SetRight(-l)
	nm:SetUp(u)
	return nm:GetAngles()
end
local function carry_hide_weapon(ply, hide)
	local w = ply:GetActiveWeapon()
	if not IsValid(w) then return true end
	if hide then
		local r = __lemni_engine_holster and __lemni_engine_holster(ply, w)
		if r == nil then
			local ok, rr = pcall(call_ent, w, "Holster", w)
			r = not (ok and rr == false)
		end
		if r == false then return false end
		w:AddEffects(EF_NODRAW or 32)
		local vm = ply:GetViewModel(0)
		if IsValid(vm) then vm:AddEffects(EF_NODRAW or 32) end
	else
		w:RemoveEffects(EF_NODRAW or 32)
		local vm = ply:GetViewModel(0)
		if IsValid(vm) then vm:RemoveEffects(EF_NODRAW or 32) end
		local r = __lemni_engine_deploy and __lemni_engine_deploy(ply, w)
		if r == nil then pcall(call_ent, w, "Deploy") end
	end
	return true
end
local function grab_detach(c, clear_velocity)
	local ent = c.ent
	if not IsValid(ent) then return end
	for k, po in ipairs(c.list) do
		if IsValid(po) then
			po:SetMass(c.mass[k] or po:GetMass())
			local l = po:GetDamping()
			po:SetDamping(l, c.rotdamp[k] or 0)
			po:EnableDrag(c.drag[k] ~= false)
		end
	end
	local phys = ent:GetPhysicsObject()
	local ei = ent:EntIndex()
	if ei and ei > 0 then E.setint(ei, "phys_shadow_off", 1) E.setint(ei, "phys_held", 0) end
	if IsValid(phys) then
		if clear_velocity then
			phys:SetVelocity(V(0, 0, 0))
			phys:AddAngleVelocity(-phys:GetAngleVelocity())
		else
			local v = phys:GetVelocity()
			local maxv = 190 * 1.5
			if v:Length() > maxv then phys:SetVelocity(v:GetNormalized() * maxv) end
			local av = phys:GetAngleVelocity()
			if av:Length() > 720 then phys:AddAngleVelocity(av:GetNormalized() * 720 - av) end
		end
		phys:Wake()
	end
end
local function pickup_shutdown(ply, thrown)
	local c = CARRY[ply]
	if not c then return end
	CARRY[ply] = nil
	state(ply).carry = nil
	local ent = c.ent
	local clear = false
	if not thrown and IsValid(ent) then
		local phys = ent:GetPhysicsObject()
		if IsValid(phys) and phys.GetContactPoint and phys:GetContactPoint() then clear = true end
	end
	grab_detach(c, clear)
	if IsValid(ent) then
		if ent.OnPhysgunDrop then pcall(ent.OnPhysgunDrop, ent, ply, thrown) end
		__lemni_hrun("OnPlayerPhysicsDrop", ply, ent, thrown and true or false)
	end
	if ply.SetUseEntity then ply:SetUseEntity(NULL) end
	carry_hide_weapon(ply, false)
end
function PlayerMeta:PickupObject(ent)
	if not IsValid(ent) or ent:IsPlayer() then return end
	if CARRY[self] then return end
	if self:InVehicle() then return end
	if self:GetGroundEntity() == ent then return end
	if not __lemni_can_pickup(self, ent, 35, 128) then return end
	if __lemni_prun("AllowPlayerPickup", self, ent) == false then return end
	local phys = ent:GetPhysicsObject()
	if not IsValid(phys) then return end
	if not carry_hide_weapon(self, true) then return end
	if ent:GetCollisionGroup() == COLLISION_GROUP_DEBRIS then ent:SetCollisionGroup(COLLISION_GROUP_INTERACTIVE_DEBRIS) end
	if not phys:IsMoveable() then phys:EnableMotion(true) end
	local list = phys_list(ent)
	local c = { ent = ent, list = list, mass = {}, rotdamp = {}, drag = {}, error = 0, errortime = -1, contact = 0 }
	local factor = 1
	for k, po in ipairs(list) do
		c.mass[k] = po:GetMass()
		local _, rd = po:GetDamping()
		c.rotdamp[k] = rd
		c.drag[k] = po:IsDragEnabled()
		po:SetMass(REDUCED_CARRY_MASS / factor)
		local l = po:GetDamping()
		po:SetDamping(l, 10)
	end
	phys:SetMass(REDUCED_CARRY_MASS)
	phys:EnableDrag(false)
	local ang = ent:GetAngles()
	c.angps = align_angles(to_player_space(ang, self), math.cos(math.rad(30)))
	if ent:GetClass() == "prop_ragdoll" then
		c.offset = V(0, 0, 0)
	else
		c.offset = ent:WorldToLocal(ent:WorldSpaceCenter())
	end
	c.radius = ent:BoundingRadius()
	c.target = ent:GetPos()
	c.tang = ang
	c.tta = engine.TickInterval()
	CARRY[self] = c
	state(self).carry = c
	E.setint(ent:EntIndex(), "phys_held", 1)
	ent:SetPhysicsAttacker(self)
	if ent.OnPhysgunPickup then pcall(ent.OnPhysgunPickup, ent, self) end
	__lemni_hrun("OnPlayerPhysicsPickup", self, ent)
end
function PlayerMeta:DropObject()
	pickup_shutdown(self, false)
end
function __lemni_carrying(ply) return CARRY[ply] ~= nil end
function __lemni_carry_use(ply)
	if CARRY[ply] then pickup_shutdown(ply, false) return true end
	return false
end
function PlayerMeta:SimulateGravGunPickup(ent, light)
	if not IsValid(ent) then return end
	ent:SetPhysicsAttacker(self)
	__lemni_hrun("GravGunOnPickedUp", self, ent)
end
function PlayerMeta:SimulateGravGunDrop(ent)
	if not IsValid(ent) then return end
	__lemni_hrun("GravGunOnDropped", self, ent)
end
local function grab_error(c)
	if c.errortime <= 0 then return 0 end
	local ent = c.ent
	local phys = IsValid(ent) and ent:GetPhysicsObject()
	if not IsValid(phys) then return 9999 end
	local err = (c.target - phys:GetPos()):Length()
	if c.errortime > 1 then c.errortime = 1 end
	local speed = err / c.errortime
	if speed > 1000 then err = err * 0.5 end
	c.error = (1 - c.errortime) * c.error + err * c.errortime
	c.errortime = 0
	return c.error
end
local function grab_update(p, c)
	local ent = c.ent
	if p:GetGroundEntity() == ent then return false end
	local phys = ent:GetPhysicsObject()
	if not IsValid(phys) or not phys:IsMoveable() then return false end
	local pa = p:EyeAngles()
	local pitch = math.AngleDifference(pa.p, 0)
	pa = A(math.Clamp(pitch, -75, 75), pa.y, pa.r)
	local forward, right, up = pa:Forward(), pa:Right(), pa:Up()
	local start = p:GetShootPos()
	local vo = p:GetViewOffset()
	if up.z < 0 then start = start + vo * up.z end
	if right.z < 0 then start = start + vo * right.z end
	local ea = ent:GetAngles()
	local ef, el, eu = ea:Forward(), -ea:Right(), ea:Up()
	local d = -forward
	local mn, mx = ent:OBBMins(), ent:OBBMaxs()
	local sx = d:Dot(ef) > 0 and mx.x or mn.x
	local sy = d:Dot(el) > 0 and mx.y or mn.y
	local sz = d:Dot(eu) > 0 and mx.z or mn.z
	local radial = ef * sx + el * sy + eu * sz
	local pm = p:OBBMaxs()
	local radius = math.sqrt(pm.x * pm.x + pm.y * pm.y) + math.abs(forward:Dot(radial))
	local dist = 24 + radius * 2
	local endp = start + forward * dist
	local tr = util.TraceLine({ start = start, endpos = endp, filter = { p, ent }, mask = MASK_SOLID_BRUSHONLY or 16395 })
	if tr.Fraction < 0.5 then
		endp = start + forward * (radius * 0.5)
	elseif tr.Fraction <= 1 then
		endp = start + forward * (dist - radius)
	end
	local mn, mx = p:WorldSpaceAABB()
	local center = p:WorldSpaceCenter()
	local la, lb = V(center.x, center.y, mn.z), V(center.x, center.y, mx.z)
	local seg = lb - la
	local t = seg:LengthSqr() > 0 and math.Clamp((endp - la):Dot(seg) / seg:LengthSqr(), 0, 1) or 0
	local nearest = la + seg * t
	local delta = endp - nearest
	local len = delta:Length()
	if len < radius then
		if len > 0 then delta = delta / len else delta = forward end
		endp = nearest + delta * radius
	end
	local ang = to_world_space(c.angps, p)
	local pref = p.GetPreferredCarryAngles and p:GetPreferredCarryAngles(ent) or nil
	if hook.Run then
		local hp = __lemni_prun("GetPreferredCarryAngles", ent, p)
		if hp then pref = hp end
	end
	if pref then ang = to_world_space(pref, p) end
	local m = Matrix()
	m:SetAngles(ang)
	local off = m * c.offset
	c.target = endp - off
	c.tang = ang
	c.tta = engine.TickInterval()
	phys:Wake()
	return true
end

do

local function grab_attach(ply, ent)
	local phys = ent:GetPhysicsObject()
	if not IsValid(phys) then return nil end
	local list = phys_list(ent)
	local c = { ent = ent, list = list, mass = {}, rotdamp = {}, drag = {}, error = 0, errortime = -1, contact = 0 }
	local factor = math.max(#list / 7.5, 1)
	for k, po in ipairs(list) do
		c.mass[k] = po:GetMass()
		local _, rd = po:GetDamping()
		c.rotdamp[k] = rd
		c.drag[k] = po:IsDragEnabled()
		po:SetMass(REDUCED_CARRY_MASS / factor)
		local l = po:GetDamping()
		po:SetDamping(l, 10)
	end
	phys:SetMass(REDUCED_CARRY_MASS)
	phys:EnableDrag(false)
	local ang = ent:GetAngles()
	c.angps = to_player_space(ang, ply)
	c.offset = ent:WorldToLocal(ent:WorldSpaceCenter())
	c.radius = ent:BoundingRadius()
	c.target = ent:GetPos()
	c.tang = ang
	c.tta = engine.TickInterval()
	E.setint(ent:EntIndex(), "phys_held", 1)
	phys:Wake()
	return c
end
local function grab_tick(ply, c)
	local ent = c.ent
	if not IsValid(ent) then return false end
	local tick = engine.TickCount()
	if c.last_tick == tick then return true end
	local dt = c.last_tick and (tick - c.last_tick) * engine.TickInterval() or engine.TickInterval()
	c.last_tick = tick
	c.errortime = c.errortime + dt
	if grab_error(c) > 12 then return false end
	if not grab_update(ply, c) then return false end
	local phys = ent:GetPhysicsObject()
	if not IsValid(phys) then return false end
	phys:ComputeShadowControl({ secondstoarrive = c.tta, pos = c.target, angle = c.tang, maxspeed = 1000, maxangular = 3600, maxspeeddamp = 2000, maxangulardamp = 3600, dampfactor = 1, teleportdistance = 0, deltatime = dt })
	return true
end
__lemni_grab = { attach = grab_attach, update = grab_tick, detach = grab_detach }
end
local function carry_think(p, c, dt)
	local ent = c.ent
	if not IsValid(ent) or not p:Alive() or p:InVehicle() then pickup_shutdown(p, false) return end
	local phys = ent:GetPhysicsObject()
	if not IsValid(phys) then pickup_shutdown(p, false) return end
	c.errortime = c.errortime + dt
	local buttons = p:KeyDown(IN_ATTACK2 or 2048)
	if buttons or grab_error(c) > 12 then pickup_shutdown(p, false) return end
	if not phys:IsMoveable() then pickup_shutdown(p, false) return end
	if p:KeyDown(IN_ATTACK or 1) then
		local mass = c.mass[1] or phys:GetMass()
		pickup_shutdown(p, true)
		if IsValid(phys) then
			local mf = math.Clamp(mass, 0.5, 15)
			mf = math.Remap(mf, 0.5, 15, 0.5, 4)
			local tf = GetConVarNumber and GetConVarNumber("player_throwforce") or 1000
			if tf == 0 then tf = 1000 end
			phys:ApplyForceCenter(p:GetAimVector() * tf * mf)
			phys:AddAngleVelocity(V(math.Rand(-10, 10), math.Rand(-10, 10), math.Rand(-10, 10)) * mf)
		end
		return
	end
	if not grab_update(p, c) then pickup_shutdown(p, false) return end
	phys:ComputeShadowControl({ secondstoarrive = c.tta, pos = c.target, angle = c.tang, maxspeed = 1000, maxangular = 3600, maxspeeddamp = 2000, maxangulardamp = 3600, dampfactor = 1, teleportdistance = 0, deltatime = dt })
end

local raw_impulse = __lemni_impulse
function __lemni_impulse(idx, imp)
	if imp == 201 then
		local ply = wrap(idx)
		if IsValid(ply) and ply:Alive() then
			local s = state(ply)
			local now = CurTime()
			if now >= (s.nextspray or 0) then
				local eye = ply:EyePos()
				local tr = util.TraceLine({ start = eye, endpos = eye + ply:GetAimVector() * 128, filter = ply, mask = MASK_SOLID_BRUSHONLY or 16395 })
				if tr.Hit and not tr.HitSky and __lemni_prun("PlayerSpray", ply) ~= true then
					s.nextspray = now + (GetConVarNumber and GetConVarNumber("decalfrequency") or 10)
					ply:SprayDecal(eye, eye + ply:GetAimVector() * 128)
				end
			end
		end
		return
	end
	if raw_impulse then return raw_impulse(idx, imp) end
end

local raw_take = EntityMeta.TakeDamageInfo
local function take_events(self, dmg)
	if not valid(self) then return false end
	local isply = self:IsPlayer()
	local hp0 = self:Health()
	local alive0 = isply and self:Alive() or hp0 > 0
	local cls0, model0, pos0, ang0, vel0, skin0, eff0, col0, sc0
	if not isply then
		cls0, model0, pos0, ang0, vel0, skin0, eff0 = I.CLASSES[self] or "", self:GetModel(), self:GetPos(), self:GetAngles(), self:GetVelocity(), self:GetSkin(), self:GetEffects()
		local c = self:GetColor()
		col0 = c.r + c.g * 256 + c.b * 65536 + c.a * 16777216
		if col0 >= 2147483648 then col0 = col0 - 4294967296 end
		sc0 = self:GetModelScale()
	end
	local took = raw_take(self, dmg)
	local attacker = dmg:GetAttacker()
	local inflictor = dmg:GetInflictor()
	if isply then
		local hp = self:Health()
		if hp < hp0 then
			fire("player_hurt", { userid = self:UserID(), health = math.max(hp, 0), priority = 50, attacker = (IsValid(attacker) and attacker:IsPlayer()) and attacker:UserID() or 0 })
		end
		if alive0 and not self:Alive() then
			fire("entity_killed", { entindex_killed = self:EntIndex(), entindex_attacker = IsValid(attacker) and attacker:EntIndex() or 0, entindex_inflictor = IsValid(inflictor) and inflictor:EntIndex() or 0, damagebits = dmg:GetDamageType() })
		end
	elseif alive0 then
		local gone = not valid(self) or self:IsMarkedForDeletion()
		local dead = gone or self:Health() <= 0
		if dead and (hp0 > 0) then
			local idx = IDX[self] or 0
			fire("entity_killed", { entindex_killed = idx, entindex_attacker = IsValid(attacker) and attacker:EntIndex() or 0, entindex_inflictor = IsValid(inflictor) and inflictor:EntIndex() or 0, damagebits = dmg:GetDamageType() })
			local c = I.CLASSES[self] or ""
			if c:sub(1, 5) == "prop_" or c:sub(1, 11) == "func_breaka" then
				if I.prop_broken and gone then I.prop_broken(cls0, model0, pos0, ang0, attacker, inflictor, vel0, skin0, eff0, col0, sc0) end
				fire("break_prop", { entindex = idx, userid = (IsValid(attacker) and attacker:IsPlayer()) and attacker:UserID() or 0 })
			end
		end
	end
	return took
end
function EntityMeta:TakeDamageInfo(dmg)
	if not IsValid(self) and self ~= game.GetWorld() then return end
	if __lemni_prun("EntityTakeDamage", self, dmg) == true then return end
	local took = take_events(self, dmg) == true
	__lemni_prun("PostEntityTakeDamage", self, dmg, took)
end

local raw_setteam = PlayerMeta.SetTeam
function PlayerMeta:SetTeam(t)
	local old = self:Team()
	raw_setteam(self, t)
	local new = self:Team()
	if old ~= new then fire("player_team", { userid = self:UserID(), team = new, oldteam = old, disconnect = false, autoteam = false, silent = false, name = self:Nick() }) end
end

local BOTACC = {}
local bot_acc = 0
local raw_sid64 = PlayerMeta.SteamID64
function PlayerMeta:SteamID64()
	if self:IsBot() then return "90071996842" .. string.format("%06d", 377216 + (BOTACC[self:UserID()] or 0)) end
	return raw_sid64(self)
end
local raw_accountid = PlayerMeta.AccountID
function PlayerMeta:AccountID()
	if self:IsBot() then return BOTACC[self:UserID()] or 0 end
	return raw_accountid(self)
end
local raw_ipaddress = PlayerMeta.IPAddress
function PlayerMeta:IPAddress()
	if self:IsBot() then return "Error!" end
	return raw_ipaddress(self)
end
local raw_uniqueid = PlayerMeta.UniqueID
local raw_engine_nick = PlayerMeta.Nick
local BOTUID = setmetatable({}, { __mode = "k" })
function PlayerMeta:UniqueID()
	if self:IsBot() then
		local n = raw_engine_nick(self)
		local c = BOTUID[self]
		if c and c[1] == n then return c[2] end
		local r = util.CRC(n)
		BOTUID[self] = { n, r }
		return r
	end
	return raw_uniqueid(self)
end

local ENGINE_BOT = false
function __lemni_create_engine_bot(name)
	ENGINE_BOT = true
	local ok, p = pcall(player.CreateNextBot, name)
	ENGINE_BOT = false
	if ok and IsValid(p) then E.setint(p:EntIndex(), "enginebot", 1) p.__lemni_engine_bot = true end
	return ok and p or nil
end
function __lemni_engine_bot_think(i)
	local p = Entity(i)
	if IsValid(p) and not p:Alive() then __lemni_prun("PlayerDeathThink", p) end
end
do
	local BOTDATA = setmetatable({}, { __mode = "k" })
	local function cvs(n) local c = GetConVar(n) return c and c:GetString() or "" end
	local function cvn(n) local c = GetConVar(n) return c and c:GetFloat() or 0 end
	local function wrap180(y) if y > 180 then return y - 360 elseif y < -180 then return y + 360 end return y end
	function __lemni_engine_bot_cmd(i)
		local p = Entity(i)
		if not IsValid(p) then return end
		local d = BOTDATA[p]
		if not d then
			d = { backwards = false, nextturntime = 0, lastturntoright = math.random(0, 1) == 0, nextstrafetime = 0, sidemove = 0, forward = Angle(0, 0, 0), last = Angle(0, 0, 0) }
			BOTDATA[p] = d
		end
		local send = cvs("bot_sendcmd")
		if send ~= "" then
			RunConsoleCommand("bot_sendcmd", "")
			p:ConCommand(send)
		end
		local fwd, side, up, buttons = 0, d.sidemove, 0, 0
		local ea = (p.LocalEyeAngles and p:InVehicle()) and p:LocalEyeAngles() or p:GetAngles()
		local ang = Angle(0, ea.y, 0)
		local now = CurTime()
		local frozen = p:IsEFlagSet(EFL_BOT_FROZEN or 256)
		if p:Alive() and p:GetSolid() == (SOLID_BBOX or 2) then
			if not frozen then
				if p:Health() == 100 then
					fwd = 600 * (d.backwards and -1 or 1)
					if d.sidemove ~= 0 then fwd = fwd * math.Rand(0.1, 1) end
				else
					fwd = 0
				end
			end
			if not frozen and p:Health() == 100 then
				local delta = 15
				if d.lastturntoright then delta = -delta end
				local a = Angle(ang.p, ang.y, ang.r)
				local sc = p:GetModelScale() or 1
				local mins, maxs = Vector(-16, -16, 0) * sc, Vector(16, 16, 72) * sc
				local tries = 24
				while true do
					tries = tries - 1
					if tries < 0 then break end
					local src = p:GetPos() + Vector(0, 0, 36)
					local tr = util.TraceHull({ start = src, endpos = src + a:Forward() * 10, mins = mins, maxs = maxs, mask = MASK_PLAYERSOLID, filter = p, collisiongroup = COLLISION_GROUP_NONE or 0 })
					if tr.Fraction == 1 and now < d.nextturntime then break end
					a.y = wrap180(a.y + delta)
					d.nextturntime = now + 2
					d.lastturntoright = math.random(0, 1) == 0
					d.forward = Angle(a.p, a.y, a.r)
					d.last = Angle(a.p, a.y, a.r)
				end
				if now >= d.nextstrafetime then
					d.nextstrafetime = now + 1
					if math.random(0, 5) == 0 then d.sidemove = -600 + 1200 * math.Rand(0, 2) else d.sidemove = 0 end
					side = d.sidemove
					d.backwards = math.random(0, 20) == 0
				end
				ang = a
			end
			local defend = cvn("bot_defend")
			if defend ~= 0 and defend == p:Team() then
				buttons = bit.bor(buttons, IN_ATTACK2)
			else
				local want = cvs("bot_forcefireweapon")
				local w = want ~= "" and p:GetWeapon(want) or NULL
				if IsValid(w) then
					if p:GetActiveWeapon() ~= w then
						p:SelectWeapon(want)
					elseif cvn("bot_forceattackon") ~= 0 or math.Rand(0, 1) > 0.5 then
						buttons = bit.bor(buttons, cvn("bot_forceattack2") ~= 0 and IN_ATTACK2 or IN_ATTACK)
					end
				end
			end
			if cvn("bot_flipout") ~= 0 and (cvn("bot_forceattackon") ~= 0 or math.Rand(0, 1) > 0.5) then
				buttons = bit.bor(buttons, cvn("bot_forceattack2") ~= 0 and IN_ATTACK2 or IN_ATTACK)
			end
		elseif not p:Alive() then
			if math.random(0, 100) > 80 then
				if math.random(0, 1) == 0 then buttons = bit.bor(buttons, IN_JUMP) else buttons = 0 end
			end
		end
		if cvn("bot_flipout") >= 2 then
			local l = d.last
			l.p = l.p + math.Rand(-1, 1)
			l.y = l.y + math.Rand(-1, 1)
			for _, k in ipairs({ "p", "y" }) do
				if math.abs(l[k] - d.forward[k]) > 15 then
					l[k] = l[k] > d.forward[k] and d.forward[k] + 15 or d.forward[k] - 15
				end
			end
			l.r = 0
			ang = Angle(l.p, l.y, 0)
		end
		return fwd, side, up, ang.p, ang.y, ang.r, buttons
	end
end

function player.CreateNextBot(name)
	name = tostring(name or "")
	local i = E.createbot(name)
	if not i then
		MsgN("CreatePlayerBot: Unable to create bot " .. name .. " - CreateFakeClient() returned NULL.")
		return nil
	end
	local p = wrap(i)
	if not IsValid(p) then return nil end
	BOTACC[p:UserID()] = bot_acc
	bot_acc = bot_acc + 1
	fire("player_connect", { name = name, index = i - 1, userid = p:UserID(), networkid = "BOT", address = "none", bot = 1 })
	fire("player_connect_client", { name = name, index = i - 1, userid = p:UserID(), networkid = "BOT", bot = 1 })
	if hook and hook.Run then
		__lemni_prun("PlayerConnect", name, "none")
		__lemni_hrun("OnEntityCreated", p)
		__lemni_fire_pending_created()
		__lemni_prun("PlayerAuthed", p, "BOT", p:UniqueID())
		__lemni_hrun("PlayerInitialSpawn", p, false)
	end
	p:Spawn()
	fire("player_activate", { userid = p:UserID() })
	return p
end


local raw_ban = PlayerMeta.Ban
function PlayerMeta:Ban(minutes, kick)
	minutes = tonumber(minutes) or 0
	local sid = self:SteamID()
	if sid and sid ~= "" and sid ~= "BOT" then
		game.ConsoleCommand("banid " .. minutes .. " " .. sid .. (kick and " kick" or "") .. "\n")
	end
	if kick then self:Kick("Banned" .. (minutes > 0 and (" for " .. minutes .. " minutes") or " permanently")) end
end

local last = 0
local raw_pthink = __lemni_players_think
function __lemni_players_think(...)
	if raw_pthink then raw_pthink(...) end
	local now = CurTime()
	local dt = last > 0 and (now - last) or engine.TickInterval()
	last = now
	for p, c in pairs(CARRY) do if IsValid(p) then carry_think(p, c, dt) else CARRY[p] = nil end end
	if __lemni_gravgun_think then __lemni_gravgun_think() end
end

do
local GG = setmetatable({}, { __mode = "k" })
local EF_CLOSED, EF_READY, EF_HOLDING, EF_LAUNCH = 1, 2, 3, 4
local ST_NONE, ST_OPEN, ST_CLOSED = 0, 1, 2
local IN_ATTACK_, IN_ATTACK2_ = IN_ATTACK or 1, IN_ATTACK2 or 2048
local SND = {
	single = "Weapon_PhysCannon.Launch",
	empty = "Weapon_PhysCannon.DryFire",
	special1 = "Weapon_PhysCannon.Pickup",
	special2 = "Weapon_PhysCannon.OpenClaws",
	special3 = "Weapon_PhysCannon.TooHeavy",
	melee_hit = "Weapon_PhysCannon.CloseClaws",
	melee_miss = "Weapon_PhysCannon.Drop",
}
local function cv(name, def)
	local v = GetConVarNumber and GetConVarNumber(name)
	if v == nil then return def end
	return v
end
local function gs(w)
	local s = GG[w]
	if not s then
		s = { active = false, open = false, change = ST_NONE, debounce = 0, suppress = 0, next1 = 0, next2 = 0, a2deb = 0, deny = false, last_punt = nil, repunt = 0, idle_at = 0, effect = 0, motor = nil }
		GG[w] = s
	end
	return s
end
local function others(ply)
	local out = {}
	for _, p in ipairs(player.GetHumans()) do if p ~= ply then out[#out + 1] = p end end
	return out
end
local function wsound(w, ply, key)
	local snd = SND[key]
	if not snd or not IsValid(ply) then return end
	ply:EmitSound(snd, 75, 100, 1, CHAN_WEAPON or 1)
end
local function anim(w, ply, act)
	w:SendWeaponAnim(act)
	local vm = ply:GetViewModel(0)
	local s = gs(w)
	s.idle_at = CurTime() + (IsValid(vm) and vm:SequenceDuration(vm:GetSequence()) or 0.5)
end
local function net(w)
	local s = gs(w)
	local i = w:EntIndex()
	if not i or i <= 0 then return end
	E.setint(i, "prop:m_EffectState", s.effect)
	E.setint(i, "prop:m_bOpen", s.open and 1 or 0)
	E.setint(i, "prop:m_bActive", s.active and 1 or 0)
	local held = s.c and s.c.ent
	E.setint(i, "handle:m_hAttachedObject", IsValid(held) and held:EntIndex() or -1)
	if s.c then
		local o = s.c.offset
		E.setvec(i, "prop:m_attachedPositionObjectSpace", o.x, o.y, o.z)
		E.setnum(i, "prop:m_attachedAnglesPlayerSpace[0]", s.c.angps.p)
		E.setnum(i, "prop:m_attachedAnglesPlayerSpace[1]", s.c.angps.y)
		E.setnum(i, "prop:m_attachedAnglesPlayerSpace[2]", s.c.angps.r)
	end
end
local function effect(w, e)
	local s = gs(w)
	s.effect = e
	net(w)
end
local function motor(ply, s, on)
	if on then
		if not s.motor then
			s.motor = CreateSound(ply, "Weapon_PhysCannon.HoldSound")
			if s.motor then s.motor:PlayEx(0, 50) end
		end
		if s.motor then
			s.motor:ChangeVolume(1, 0.1)
			s.motor:ChangePitch(100, 0.1)
		end
	elseif s.motor then
		s.motor:ChangeVolume(0, 1)
		s.motor:ChangePitch(50, 1)
	end
end
local function trace_line(ply, start, endp)
	return util.TraceLine({ start = start, endpos = endp, filter = ply, mask = bor(MASK_SHOT or 1174421507, CONTENTS_GRATE or 8) })
end
local function trace_hull(ply, start, endp, h)
	return util.TraceHull({ start = start, endpos = endp, mins = V(-h, -h, -h), maxs = V(h, h, h), filter = ply, mask = bor(MASK_SHOT or 1174421507, CONTENTS_GRATE or 8) })
end
local function is_flesh(ent)
	return ent:IsPlayer() or ent:IsNPC() or ent:GetClass() == "prop_ragdoll" and false
end
local function can_pickup(ply, ent)
	if not IsValid(ent) or ent:IsPlayer() or ent:IsNPC() then return false end
	if ent.IsDissolving and ent:IsDissolving() then return false end
	if ply:GetGroundEntity() == ent then return false end
	local p = ent:GetPhysicsObject()
	if IsValid(p) and p:HasGameFlag(FVPHYSICS_PLAYER_HELD or 4) then return false end
	if __lemni_prun("GravGunPickupAllowed", ply, ent) == false then return false end
	local maxmass = cv("physcannon_maxmass", 250)
	if ent:GetClass() == "prop_combine_ball" then maxmass = 0 end
	return __lemni_can_pickup(ply, ent, maxmass, 0)
end
local function open_elements(w, ply, s)
	if s.open then return end
	wsound(w, ply, "special2")
	anim(w, ply, ACT_VM_IDLE or 174)
	s.open = true
	effect(w, EF_READY)
end
local function close_elements(w, ply, s)
	if not s.open then return end
	wsound(w, ply, "melee_hit")
	anim(w, ply, ACT_VM_IDLE or 174)
	s.open = false
	motor(ply, s, false)
	effect(w, EF_CLOSED)
end
local function launch_effect(w, ply, pos)
	local ed = EffectData()
	ed:SetOrigin(pos)
	ed:SetEntity(w)
	util.Effect("PhyscannonImpact", ed, true, true)
end
local function primary_effect(w, ply)
	ply:ViewPunch(A(-6, math.random(-2, 2), 0))
	ply:ScreenFade(SCREENFADE and SCREENFADE.IN or 1, Color(245, 245, 255, 32), 0.1, 0)
	wsound(w, ply, "single")
end
local function dry_fire(w, ply)
	anim(w, ply, ACT_VM_PRIMARYATTACK or 181)
	wsound(w, ply, "empty")
end
local function velocity_force(ent, forward)
	local p = ent:GetPhysicsObject()
	if not IsValid(p) then return end
	local fmax = cv("physcannon_maxforce", 1500)
	local force = fmax
	local mass = p:GetMass()
	if mass > 100 then
		mass = math.min(mass, 1000)
		local t = math.Clamp((mass - 100) / 500, 0, 1)
		t = t * t * (3 - 2 * t)
		force = fmax + (cv("physcannon_minforce", 700) - fmax) * t
	end
	local av = V(math.Rand(-600, 600), math.Rand(-600, 600), math.Rand(-600, 600))
	p:AddVelocity(forward * force)
	p:AddAngleVelocity(av)
end
local function detach(w, ply, s, play, launched)
	if not s.active then return end
	local c = s.c
	s.active = false
	s.c = nil
	if c then
		__lemni_grab.detach(c, launched)
		local ent = c.ent
		if IsValid(ent) then
			local p = ent:GetPhysicsObject()
			if IsValid(p) then p:ClearGameFlag(FVPHYSICS_PLAYER_HELD or 4) end
			if s.reset_owner and ent:GetOwner() == ply then ent:SetOwner(NULL) end
			__lemni_hrun("GravGunOnDropped", ply, ent)
		end
	end
	if play then wsound(w, ply, "melee_miss") end
	motor(ply, s, false)
	net(w)
end
local function attach(w, ply, s, ent)
	if s.active then return false end
	if not can_pickup(ply, ent) then return false end
	local phys = ent:GetPhysicsObject()
	if not IsValid(phys) then return false end
	if ent:GetCollisionGroup() == COLLISION_GROUP_DEBRIS then ent:SetCollisionGroup(COLLISION_GROUP_INTERACTIVE_DEBRIS) end
	if not phys:IsMoveable() then phys:EnableMotion(true) end
	local c = __lemni_grab.attach(ply, ent)
	if not c then return false end
	phys:AddGameFlag(FVPHYSICS_PLAYER_HELD or 4)
	s.active = true
	s.c = c
	s.reset_owner = false
	if not IsValid(ent:GetOwner()) then
		ent:SetOwner(ply)
		s.reset_owner = true
	end
	ent:SetPhysicsAttacker(ply)
	__lemni_hrun("GravGunOnPickedUp", ply, ent)
	s.next2 = CurTime() + 0.4
	effect(w, EF_HOLDING)
	motor(ply, s, true)
	open_elements(w, ply, s)
	return true
end
local function launch(w, ply, s, forward)
	local ent = s.c and s.c.ent
	if not (s.last_punt == ent and CurTime() < s.repunt) and IsValid(ent) then
		detach(w, ply, s, false, true)
		s.last_punt = ent
		s.repunt = CurTime() + 0.5
		velocity_force(ent, forward)
		s.next1 = CurTime() + 0.5
		s.next2 = CurTime() + 0.5
		launch_effect(w, ply, ent:WorldSpaceCenter())
	end
	motor(ply, s, false)
	s.change = ST_CLOSED
	s.debounce = CurTime() + 0.1
	s.suppress = CurTime() + 0.25
end
local function punt_vphysics(w, ply, s, ent, forward, tr)
	if s.last_punt == ent and CurTime() < s.repunt then return end
	s.last_punt = ent
	s.repunt = CurTime() + 0.5
	local d = __lemni_newdmg()
	d:SetAttacker(ply)
	d:SetInflictor(w)
	d:SetDamage(0)
	d:SetDamageType(DMG_PHYSGUN or 8388608)
	d:SetDamagePosition(tr.HitPos)
	d:SetDamageForce(forward)
	ent:DispatchTraceAttack(d, tr, forward)
	if __lemni_hrun("GravGunPunt", ply, ent) ~= false then
		local list = {}
		for k = 0, math.max(ent:GetPhysicsObjectCount(), 1) - 1 do
			local p = ent:GetPhysicsObjectNum(k)
			if IsValid(p) then list[#list + 1] = p end
		end
		if #list == 0 then
			dry_fire(w, ply)
			return
		end
		local f = V(forward.x, forward.y, forward.z)
		if f.z < 0 then f.z = f.z * -0.65 end
		for _, p in ipairs(list) do if not p:IsMoveable() then p:EnableMotion(true) end p:Wake() end
		if ent:IsVehicle() and list[1]:HasGameFlag(FVPHYSICS_CONSTRAINT_STATIC or 1) then f = V(0, 0, 0) end
		local total = 0
		for _, p in ipairs(list) do total = total + p:GetMass() end
		local maxmass = ent:IsVehicle() and 625 or 250
		local mass = math.min(total, maxmass)
		local main = ent:GetPhysicsObject()
		for _, p in ipairs(list) do
			local ratio = p:GetMass() / math.max(total, 0.0001)
			if p == main then ratio = math.min(ratio + 0.5, 1) else ratio = ratio * 0.5 end
			p:ApplyForceCenter(f * 15000 * ratio)
			p:ApplyForceOffset(f * mass * 600 * ratio, tr.HitPos)
		end
		ent:SetPhysicsAttacker(ply)
	end
	ply:ViewPunch(A(math.Rand(1, 2), math.Rand(-1, 1), 0))
	launch_effect(w, ply, tr.HitPos)
	primary_effect(w, ply)
	anim(w, ply, ACT_VM_SECONDARYATTACK or 182)
	s.change = ST_CLOSED
	s.debounce = CurTime() + 0.5
	s.suppress = CurTime() + 0.25
	s.next1 = CurTime() + 0.5
	s.next2 = CurTime() + 0.5
end
local function punt_nonvphysics(w, ply, s, ent, forward, tr)
	if s.last_punt == ent and CurTime() < s.repunt then return end
	if __lemni_hrun("GravGunPunt", ply, ent) ~= false then
		local d = __lemni_newdmg()
		d:SetAttacker(ply)
		d:SetInflictor(w)
		d:SetDamage(1)
		d:SetDamageType(bor(DMG_CRUSH or 1, DMG_PHYSGUN or 8388608))
		d:SetDamageForce(forward)
		d:SetDamagePosition(tr.HitPos)
		s.last_punt = ent
		s.repunt = CurTime() + 0.5
		ent:DispatchTraceAttack(d, tr, forward)
		launch_effect(w, ply, tr.HitPos)
	end
	primary_effect(w, ply)
	anim(w, ply, ACT_VM_SECONDARYATTACK or 182)
	s.change = ST_CLOSED
	s.debounce = CurTime() + 0.5
	s.suppress = CurTime() + 0.25
end
local function primary(w, ply, s)
	if s.next1 > CurTime() then return end
	local forward = ply:GetAimVector()
	if s.active then
		local held = s.c and s.c.ent
		if IsValid(held) and (held:WorldSpaceCenter() - ply:WorldSpaceCenter()):Length() > cv("physcannon_tracelength", 250) then
			dry_fire(w, ply)
			return
		end
		launch(w, ply, s, forward)
		primary_effect(w, ply)
		anim(w, ply, ACT_VM_SECONDARYATTACK or 182)
		return
	end
	s.next1 = CurTime() + 0.5
	local start = ply:GetShootPos()
	local endp = start + forward * cv("physcannon_tracelength", 250)
	local tr = trace_hull(ply, start, endp, 8)
	local ent = tr.Entity
	local valid_hit = tr.Fraction < 1 and IsValid(ent)
	if valid_hit and ent:GetMoveType() ~= MOVETYPE_VPHYSICS and not (ent.GetInternalVariable and (ent:GetInternalVariable("m_takedamage") or 0) ~= 0) and not ent:IsNPC() and not ent:IsPlayer() then valid_hit = false end
	if not valid_hit then
		tr = trace_line(ply, start, endp)
		ent = tr.Entity
		if tr.Fraction >= 1 or not IsValid(ent) then
			dry_fire(w, ply)
			return
		end
	end
	if ent:GetMoveType() ~= MOVETYPE_VPHYSICS then
		if ent:IsPlayer() then dry_fire(w, ply) return end
		local td = ent.GetInternalVariable and ent:GetInternalVariable("m_takedamage")
		if td ~= nil and td == 0 and not ent:IsNPC() then dry_fire(w, ply) return end
		punt_nonvphysics(w, ply, s, ent, forward, tr)
	else
		if is_flesh(ent) then dry_fire(w, ply) return end
		punt_vphysics(w, ply, s, ent, forward, tr)
	end
end
local function find_in_cone(ply, origin, dir, cone)
	local nearest, best = nil, cv("physcannon_tracelength", 250) + 1
	for _, e in ipairs(ents.FindInBox(origin - V(best, best, best), origin + V(best, best, best))) do
		if IsValid(e) and IsValid(e:GetPhysicsObject()) and e ~= ply then
			local los = e:WorldSpaceCenter() - origin
			local dist = los:Length()
			if dist < best and dist > 0 then
				los = los / dist
				if los:Dot(dir) > cone then
					local tr = trace_line(ply, origin, e:WorldSpaceCenter())
					if tr.Entity == e then
						best = dist
						nearest = e
					end
				end
			end
		end
	end
	return nearest
end
local function find_object(w, ply, s)
	local forward = ply:GetAimVector()
	local start = ply:GetShootPos()
	local len = cv("physcannon_tracelength", 250) * 4
	local endp = start + forward * len
	local tr = trace_line(ply, start, endp)
	if tr.Fraction >= 1 or not IsValid(tr.Entity) then tr = trace_hull(ply, start, endp, 4) end
	local ent = IsValid(tr.Entity) and tr.Entity or nil
	if ent then
		local p = ent:GetParent()
		while IsValid(p) do ent = p p = ent:GetParent() end
	end
	local do_attach, do_pull = false, false
	if tr.Fraction < 1 and ent then
		if tr.Fraction <= 0.25 then do_attach = true else do_pull = true end
	end
	if not do_attach and not do_pull then
		local ce = find_in_cone(ply, start, forward, cv("physcannon_cone", 0.97))
		if ce then
			ent = ce
			if ent:WorldSpaceCenter():DistToSqr(start) <= len * len then do_attach = true else do_pull = true end
		end
	end
	if not can_pickup(ply, ent) then
		if not s.deny then s.deny = true wsound(w, ply, "special3") end
		return "notfound"
	end
	if do_attach then return attach(w, ply, s, ent) and "found" or "notfound" end
	if not do_pull then return "notfound" end
	local p = ent:GetPhysicsObject()
	if not IsValid(p) then return "notfound" end
	local pull = (start - ent:WorldSpaceCenter()):GetNormalized() * cv("physcannon_pullforce", 4000)
	local mass = p:GetMass()
	if mass < 50 then pull = pull * ((mass + 0.5) / 50) end
	p:ApplyForceCenter(pull)
	return "notfound"
end
local function secondary(w, ply, s, pressed)
	if s.next2 > CurTime() then return end
	if s.active and band(pressed, IN_ATTACK2_) ~= 0 then
		s.next1 = CurTime() + 0.5
		s.next2 = CurTime() + 0.5
		detach(w, ply, s, true, false)
		effect(w, EF_READY)
		anim(w, ply, ACT_VM_PRIMARYATTACK or 181)
		return
	end
	if s.active then return end
	local r = find_object(w, ply, s)
	if r == "found" then
		wsound(w, ply, "special1")
		anim(w, ply, ACT_VM_PRIMARYATTACK or 181)
		s.next2 = CurTime() + 0.5
		s.a2deb = bor(s.a2deb, IN_ATTACK2_)
	else
		s.next2 = CurTime() + 0.1
		close_elements(w, ply, s)
	end
	effect(w, EF_HOLDING)
end
local function check_target(w, ply, s)
	if s.suppress > CurTime() then return end
	if w:IsEffectActive(EF_NODRAW or 32) then return end
	if s.active then return end
	local start = ply:GetShootPos()
	local tr = trace_hull(ply, start, start + ply:GetAimVector() * cv("physcannon_tracelength", 250), 4)
	if tr.Fraction < 1 and IsValid(tr.Entity) and can_pickup(ply, tr.Entity) then
		s.change = ST_NONE
		open_elements(w, ply, s)
		return
	end
	if s.debounce < CurTime() and s.change == ST_NONE then
		s.change = ST_CLOSED
		s.debounce = CurTime() + 0.5
	end
end
local function idle(w, ply, s)
	if CurTime() < s.idle_at then return end
	anim(w, ply, s.active and (ACT_VM_RELOAD or 183) or (ACT_VM_IDLE or 174))
end
function __lemni_gravgun_preframe(ply, w)
	local s = gs(w)
	if s.active then
		local c = s.c
		if not c or not IsValid(c.ent) or not __lemni_grab.update(ply, c) then
			detach(w, ply, s, true, false)
		end
	end
	if not s.active then
		check_target(w, ply, s)
		if s.debounce < CurTime() and s.change ~= ST_NONE then
			if s.change == ST_OPEN then open_elements(w, ply, s) elseif s.change == ST_CLOSED then close_elements(w, ply, s) end
			s.change = ST_NONE
		end
	end
end
function __lemni_gravgun_frame(ply, w, buttons, pressed)
	local s = gs(w)
	local a2 = band(buttons, bnot(s.a2deb))
	if band(a2, IN_ATTACK2_) ~= 0 then
		secondary(w, ply, s, pressed)
	else
		s.deny = false
		if not s.active and s.effect ~= EF_READY then effect(w, EF_READY) end
	end
	if band(buttons, IN_ATTACK2_) == 0 then s.a2deb = 0 end
	if band(buttons, IN_ATTACK_) ~= 0 then primary(w, ply, s) else idle(w, ply, s) end
	local i = w:EntIndex()
	if i and i > 0 then
		if s.next1 ~= s.sent1 then
			if s.sent1 ~= nil then E.setnum(i, "prop:m_flNextPrimaryAttack", s.next1) end
			s.sent1 = s.next1
		end
		if s.next2 ~= s.sent2 then
			if s.sent2 ~= nil then E.setnum(i, "prop:m_flNextSecondaryAttack", s.next2) end
			s.sent2 = s.next2
		end
	end
end
function __lemni_gravgun_deploy(ply, w)
	local s = gs(w)
	s.open = false
	s.change = 0
	effect(w, EF_READY)
	s.next1 = CurTime()
	s.next2 = CurTime()
	w:SetNextPrimaryFire(s.next1)
	w:SetNextSecondaryFire(s.next2)
end
function __lemni_gravgun_can_holster(ply, w)
	local s = GG[w]
	return not (s and s.active)
end
function __lemni_gravgun_force_drop(ply, w)
	local s = GG[w]
	if not s then return end
	close_elements(w, ply, s)
	detach(w, ply, s, true, false)
end
function __lemni_gravgun_think()
	for w, s in pairs(GG) do
		if s.active then
			local ply = IsValid(w) and w:GetOwner() or NULL
			if not IsValid(w) or not IsValid(ply) or not ply:IsPlayer() or not ply:Alive() or ply:GetActiveWeapon() ~= w then
				local c = s.c
				s.active = false
				s.c = nil
				if c then
					__lemni_grab.detach(c, false)
					if IsValid(c.ent) then
						local p = c.ent:GetPhysicsObject()
						if IsValid(p) then p:ClearGameFlag(FVPHYSICS_PLAYER_HELD or 4) end
						if IsValid(ply) then __lemni_hrun("GravGunOnDropped", ply, c.ent) end
					end
				end
				if s.motor then s.motor:Stop() s.motor = nil end
				if IsValid(w) then net(w) end
			elseif s.c then
				if not __lemni_grab.update(ply, s.c) then detach(w, ply, s, true, false) end
			end
		end
	end
end
function __lemni_gravgun_held(ply, w)
	local s = GG[w]
	return s and s.active and s.c and s.c.ent or nil
end
end

GAME_DLL = true
do
	local em = FindMetaTable("Entity")
	local pm = FindMetaTable("Player")
	if pm then
		rawset(pm, "IsPlayer", function() return true end)
		local eteam = rawget(em, "Team")
		rawset(pm, "Team", function(self) return eteam(self) end)
	end
	local nm = FindMetaTable("NextBot")
	if nm then rawset(nm, "IsNextBot", function() return true end) end
	local vm = FindMetaTable("Vehicle")
	if vm then rawset(vm, "SetPos", function(self, v) return em.SetPos(self, v) end) end
	for _, n in ipairs({ "CNavArea", "CNavLadder", "CRecipientFilter", "CSoundPatch", "File", "IMaterial", "ITexture" }) do
		local m = FindMetaTable(n)
		if m and rawget(m, "__gc") == nil then rawset(m, "__gc", function() end) end
	end
	local mm = FindMetaTable("VMatrix")
	if mm and not rawget(mm, "__unm") then
		mm.__unm = function(m)
			local r = Matrix()
			for i = 1, 4 do
				for j = 1, 4 do r:SetField(i, j, -m:GetField(i, j)) end
			end
			return r
		end
	end
end
