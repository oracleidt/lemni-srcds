local I = __lemni_int
local IDX, E, wrap, num, state, STATE, PH = I.IDX, I.E, I.wrap, I.num, I.state, I.STATE, I.PH
local EntityMeta = FindMetaTable("Entity")
local PlayerMeta = FindMetaTable("Player")
local NPCMeta = FindMetaTable("NPC")
local PhysMeta = FindMetaTable("PhysObj")

local function israg_i(i) return i ~= nil and i > 0 and E.get(i, "physrag_is") == true end
local function israg(e) return IsValid(e) and israg_i(IDX[e]) end
local CLS = I.CLASSES
local function pinfo(p)
	local d = PH[p]
	if not d then return nil end
	local e = d.ent
	local b = d.bone or 0
	if b <= 0 and CLS[e] ~= "prop_ragdoll" then return nil end
	if not IsValid(e) then return nil end
	local i = IDX[e]
	if b <= 0 and not israg_i(i) then return nil end
	return e, i, b
end
local function key(b, op) if b > 0 then return "physb" .. b .. "_" .. op end return "phys_" .. op end
local function vget(i, k) local x, y, z = E.get(i, k) return Vector(x or 0, y or 0, z or 0) end
local function aget(i, k) local x, y, z = E.get(i, k) return Angle(x or 0, y or 0, z or 0) end

__lemni_ragdoll = { israg = israg }

local function override(name, fn)
	local base = PhysMeta[name]
	PhysMeta[name] = function(self, x, y, z, w)
		local e, i, b = pinfo(self)
		if e then return fn(self, e, i, b, x, y, z, w) end
		if base then return base(self, x, y, z, w) end
	end
end

override("GetPos", function(self, e, i, b) return vget(i, key(b, "pos")) end)
override("GetAngles", function(self, e, i, b) return aget(i, key(b, "ang")) end)
override("SetPos", function(self, e, i, b, v) if v then E.setvec(i, key(b, "pos"), v.x, v.y, v.z) end end)
override("SetAngles", function(self, e, i, b, a) if a then E.setvec(i, key(b, "ang"), a.p, a.y, a.r) end end)
override("GetMass", function(self, e, i, b) return E.get(i, key(b, "mass")) or 0 end)
override("GetInertia", function(self, e, i, b) return vget(i, key(b, "inertia")) end)
override("GetInvInertia", function(self, e, i, b) local v = vget(i, key(b, "inertia")) return Vector(v.x > 0 and 1 / v.x or 0, v.y > 0 and 1 / v.y or 0, v.z > 0 and 1 / v.z or 0) end)
override("GetDamping", function(self, e, i, b) local l, a = E.get(i, key(b, "damping")) return l or 0, a or 0 end)
override("GetSpeedDamping", function(self, e, i, b) local l = E.get(i, key(b, "damping")) return l or 0 end)
override("GetRotDamping", function(self, e, i, b) local _, a = E.get(i, key(b, "damping")) return a or 0 end)
override("GetMaterial", function(self, e, i, b) return E.get(i, key(b, "surfaceprop")) or "default" end)
override("GetMassCenter", function(self, e, i, b) return vget(i, key(b, "masscenter")) end)
override("GetVolume", function(self, e, i, b) return E.get(i, key(b, "volume")) or 0 end)
override("IsMotionEnabled", function(self, e, i, b) return E.get(i, key(b, "motion")) == true end)
override("IsMoveable", function(self, e, i, b) return E.get(i, key(b, "motion")) == true end)
override("IsAsleep", function(self, e, i, b) return E.get(i, key(b, "asleep")) == true end)
override("GetAABB", function(self, e, i, b)
	local mn, mx = vget(i, key(b, "aabb_min")), vget(i, key(b, "aabb_max"))
	local p = vget(i, key(b, "pos"))
	return mn - p, mx - p
end)
override("LocalToWorld", function(self, e, i, b, v) local p, a = vget(i, key(b, "pos")), aget(i, key(b, "ang")) local w = LocalToWorld(v, Angle(0, 0, 0), p, a) return w end)
override("WorldToLocal", function(self, e, i, b, v) local p, a = vget(i, key(b, "pos")), aget(i, key(b, "ang")) local l = WorldToLocal(v, Angle(0, 0, 0), p, a) return l end)
override("LocalToWorldVector", function(self, e, i, b, v) local r = Vector(v.x, v.y, v.z) r:Rotate(aget(i, key(b, "ang"))) return r end)
override("WorldToLocalVector", function(self, e, i, b, v) local l = WorldToLocal(v, Angle(0, 0, 0), Vector(0, 0, 0), aget(i, key(b, "ang"))) return l end)
override("GetShadowPos", function(self, e, i, b) return vget(i, key(b, "pos")) end)
override("GetShadowAngles", function(self, e, i, b) return aget(i, key(b, "ang")) end)
override("GetPositionMatrix", function(self, e, i, b) local m = Matrix() m:SetTranslation(vget(i, key(b, "pos"))) m:SetAngles(aget(i, key(b, "ang"))) return m end)
override("SetVelocityInstantaneous", function(self, e, i, b, v) if v then E.setvec(i, key(b, "vel"), v.x, v.y, v.z) end end)

local base_tp2b = EntityMeta.TranslatePhysBoneToBone
function EntityMeta:TranslatePhysBoneToBone(n)
	local i = IDX[self]
	n = math.floor(tonumber(n) or 0)
	if israg_i(i) then
		local b = E.get(i, key(n, "ragbone"))
		return b or -1
	end
	if base_tp2b then return base_tp2b(self, n) end
	return 0
end
local base_b2tp = EntityMeta.TranslateBoneToPhysBone
function EntityMeta:TranslateBoneToPhysBone(bone)
	local i = IDX[self]
	if israg_i(i) then
		local cur = math.floor(tonumber(bone) or 0)
		local guard = 0
		while cur >= 0 and guard < 256 do
			local p = E.get(i, "physrag_tophys_" .. cur)
			if p and p >= 0 then return p end
			cur = self.GetBoneParent and self:GetBoneParent(cur) or -1
			guard = guard + 1
		end
		return -1
	end
	if base_b2tp then return base_b2tp(self, bone) end
	return 0
end

local function copy_visuals(src, dst)
	local si, di = IDX[src], IDX[dst]
	if not si or not di then return end
	dst:SetSkin(src:GetSkin())
	E.setint(di, "prop:m_nBody", num(src, "prop:m_nBody"))
	local c = src:GetColor()
	if c then dst:SetColor(c) end
	local m = src:GetMaterial()
	if m and m ~= "" then dst:SetMaterial(m) end
	if src.GetRenderMode then dst:SetRenderMode(src:GetRenderMode()) end
	if not src:IsNPC() then E.setnum(di, "prop:m_flModelScale", src:GetModelScale()) end
	E.setint(di, "prop:m_nSequence", num(src, "prop:m_nSequence"))
	E.setnum(di, "prop:m_flCycle", num(src, "prop:m_flCycle"))
end

function __lemni_ragdoll_from(ent, force, forcepos, opts)
	if not IsValid(ent) then return NULL end
	opts = opts or {}
	local mdl = ent:GetModel()
	if not mdl or not util.IsValidRagdoll(mdl) then return NULL end
	local r = ents.Create("prop_ragdoll")
	if not IsValid(r) then return NULL end
	r:SetModel(mdl)
	r:SetPos(ent:GetPos())
	r:SetAngles(ent:GetAngles())
	copy_visuals(ent, r)
	r:SetOwner(ent)
	state(r).ragowner = ent
	r:Spawn()
	r:Activate()
	local ri = IDX[r]
	local si = IDX[ent]
	if ri and si then
		E.setint(ri, "prop:m_nOverlaySequence", 0)
		E.setnum(ri, "prop:m_flPlaybackRate", num(ent, "prop:m_flPlaybackRate"))
		E.setint(ri, "prop:m_nNewSequenceParity", num(ent, "prop:m_nNewSequenceParity"))
		E.setint(ri, "prop:m_nResetEventsParity", num(ent, "prop:m_nResetEventsParity"))
		E.setint(ri, "prop:m_nSequence", 0)
		E.setnum(ri, "prop:m_flCycle", 0)
		for k = 0, 23 do E.setnum(ri, string.format("prop:m_flPoseParameter.%03d", k), 0) end
	end
	if israg_i(ri) then
		local v = opts.velocity or ent:GetVelocity()
		if v and v:LengthSqr() > 0 then E.setvec(ri, "physrag_velocity", v.x, v.y, v.z) end
		if force and force:LengthSqr() > 0 then
			local p = forcepos or ent:WorldSpaceCenter()
			E.setvec(ri, "physrag_forcepos", p.x, p.y, p.z)
			E.setnum(ri, "physrag_forcebone", tonumber(opts.forcebone) or -1)
			E.setvec(ri, "physrag_force", force.x, force.y, force.z)
		end
	end
	if opts.collisiongroup then r:SetCollisionGroup(opts.collisiongroup) end
	return r
end

function EntityMeta:BecomeRagdollOnClient()
	local i = IDX[self]
	if not i or i <= 0 or self:IsPlayer() then return false end
	local f = self.__lemni_ragforce or Vector(0, 0, 0)
	E.setvec(i, "prop:m_vecForce", f.x, f.y, f.z)
	E.setint(i, "prop:m_nForceBone", 0)
	if self.SetParent then self:SetParent(NULL) end
	if self.AddFlags then self:AddFlags(FL_TRANSRAGDOLL or 1073741824) end
	self:SetMoveType(MOVETYPE_NONE or 0)
	E.setint(i, "prop:m_nRenderFX", kRenderFxRagdoll or 23)
	E.setint(i, "prop:m_usSolidFlags", bit.bor(num(self, "prop:m_usSolidFlags"), FSOLID_NOT_SOLID or 4))
	local s = state(self)
	s.clientragdoll = true
	local me = self
	timer.Simple(2, function() if IsValid(me) then me:Remove() end end)
	return true
end

if not EntityMeta.SetShouldServerRagdoll then
	function EntityMeta:SetShouldServerRagdoll(b) state(self).serverrag = b and true or false end
end
function EntityMeta:GetShouldServerRagdoll() local s = STATE[self] return s ~= nil and s.serverrag == true end

function EntityMeta:GetRagdollOwner()
	local s = STATE[self]
	if s and IsValid(s.ragowner) then return s.ragowner end
	if self:GetClass() == "hl2mp_ragdoll" then
		for _, p in ipairs(player.GetAll()) do if p:GetRagdollEntity() == self then return p end end
	end
	return NULL
end

local function clamp_force(f)
	local l = f:Length()
	if l > 25000 then return f * (25000 / l) end
	return f
end

local function become_server_ragdoll(ent, dmg, opts)
	local force = clamp_force(dmg and dmg:GetDamageForce() or Vector(0, 0, 0))
	local pos = dmg and dmg:GetDamagePosition() or nil
	if pos and pos:LengthSqr() == 0 then pos = nil end
	local r = __lemni_ragdoll_from(ent, force, pos, opts)
	if IsValid(r) then
		hook.Run("CreateEntityRagdoll", ent, r)
		ent:Remove()
	end
	return r
end

__lemni_become_server_ragdoll = become_server_ragdoll
if NPCMeta and not NPCMeta.BecomeRagdoll then
	function NPCMeta:BecomeRagdoll(dmg) return become_server_ragdoll(self, dmg) end
end
if not EntityMeta.BecomeRagdoll then
	function EntityMeta:BecomeRagdoll(dmg) return become_server_ragdoll(self, dmg) end
end

function __lemni_npc_death_ragdoll(npc, dmg, opts)
	if not IsValid(npc) then return NULL end
	local f = clamp_force(dmg and dmg:GetDamageForce() or Vector(0, 0, 0))
	npc.__lemni_ragforce = f
	local server = GetConVarNumber("ai_serverragdolls") ~= 0 or GetConVarNumber("ai_force_serverside_ragdoll") ~= 0 or npc:GetShouldServerRagdoll()
	if server then
		local r = become_server_ragdoll(npc, dmg, opts)
		if not IsValid(r) and IsValid(npc) then __lemni_ehidden.BecomeRagdollOnClient(npc) end
		return r
	end
	__lemni_ehidden.BecomeRagdollOnClient(npc)
	return NULL
end

local base_tdi = EntityMeta.TakeDamageInfo
function EntityMeta:TakeDamageInfo(dmg)
	local took = base_tdi(self, dmg)
	if not IsValid(self) or not dmg then return took end
	local i = IDX[self]
	if israg_i(i) then
		local f = dmg:GetDamageForce()
		if f and f:LengthSqr() > 0 then
			local p = dmg:GetDamagePosition()
			if not p or p:LengthSqr() == 0 then p = self:GetPos() end
			E.setvec(i, "physrag_forcepos", p.x, p.y, p.z)
			E.setnum(i, "physrag_forcebone", -1)
			E.setvec(i, "physrag_force", f.x, f.y, f.z)
		end
	end
	return took
end

function game.RemoveRagdolls()
	for _, e in ipairs(ents.FindByClass("prop_ragdoll")) do
		local s = STATE[e]
		if IsValid(e) and s and s.ragowner ~= nil then e:Remove() end
	end
end
