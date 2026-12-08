local I = __lemni_int
local IDX, E, wrap, CLASSES, STATE = I.IDX, I.E, I.wrap, I.CLASSES, I.STATE
local metas = __lemni_metas
local EntityMeta = metas.Entity
local sqrt, abs, max, min = math.sqrt, math.abs, math.max, math.min

local DMG_CRUSH, DMG_SLASH, DMG_VEHICLE = 1, 4, 16
local NPC_SHADOW_MASS = 85
local VPHYSICS_LARGE_OBJECT_MASS = 500

local NPC_TABLE = {
	linear = { { 150 * 150, 5 }, { 250 * 250, 10 }, { 350 * 350, 50 }, { 500 * 500, 100 }, { 1000 * 1000, 500 } },
	angular = { { 100 * 100, 10 }, { 150 * 150, 25 }, { 200 * 200, 50 }, { 250 * 250, 500 } },
	minSpeedSqr = 24 * 24, minRotSpeedSqr = 360 * 360, minMass = 2,
	smallMassMax = 5, smallMassCap = 5, smallMassMinSpeedSqr = 36 * 36,
	largeMassMin = VPHYSICS_LARGE_OBJECT_MASS, largeMassScale = 4, largeMassFallingScale = 5, myMinVelocity = 0,
}

local PLAYER_TABLE = {
	linear = { { 150 * 150, 5 }, { 250 * 250, 10 }, { 450 * 450, 20 }, { 550 * 550, 50 }, { 700 * 700, 100 }, { 1000 * 1000, 500 } },
	angular = { { 100 * 100, 10 }, { 150 * 150, 20 }, { 200 * 200, 50 }, { 300 * 300, 500 } },
	minSpeedSqr = 24 * 24, minRotSpeedSqr = 360 * 360, minMass = 2,
	smallMassMax = 5, smallMassCap = 5, smallMassMinSpeedSqr = 36 * 36,
	largeMassMin = VPHYSICS_LARGE_OBJECT_MASS, largeMassScale = 4, largeMassFallingScale = 5, myMinVelocity = 0,
}
local PROP_TABLE = NPC_TABLE
local PLAYER_MASS = 85
local PLAYER_IMPACT_SCALE = 1.3
local HELD = setmetatable({}, { __mode = "k" })
local ATTACKER = setmetatable({}, { __mode = "k" })
local SHADOWED = {}

local function valid(e) return e ~= nil and e ~= NULL and IsValid(e) end

local function read_table(t, impulse)
	local i = 0
	for k = 1, #t do
		if impulse < t[k][1] then break end
		i = k
	end
	if i > 0 then return t[i][2] end
	return 0
end

local function len(x, y, z) return sqrt(x * x + y * y + z * z) end

local function physics_attacker(ent, dt)
	local a = ATTACKER[ent]
	if not a or not valid(a.ply) then return nil end
	if CurTime() - dt <= a.time then return a.ply end
	return nil
end

local function energy_scale(npc)
	local s = STATE[npc]
	local v = s and s.lkv and tonumber(s.lkv.physdamagescale)
	if v == nil and s and s.kv then v = tonumber(s.kv.physdamagescale) end
	return v or 1
end

local function is_floating(npc)
	local mt = npc:GetMoveType()
	return mt == (MOVETYPE_FLY or 4) or mt == (MOVETYPE_FLYGRAVITY or 5)
end

local function impact_damage(npc, other, pre_my, post_my, pre_ot, post_ot, angvel_ot)
	if npc == other then return 0, DMG_CRUSH end
	local dtype = DMG_CRUSH
	local po = other:GetPhysicsObject()
	if not valid(po) then return 0, dtype end
	if HELD[other] then return 0, dtype end
	if not po:IsMotionEnabled() then return 0, dtype end
	local scale = energy_scale(npc)
	if scale <= 0 then return 0, dtype end
	local t = NPC_TABLE
	local otherSpeedSqr = pre_ot[1] * pre_ot[1] + pre_ot[2] * pre_ot[2] + pre_ot[3] * pre_ot[3]
	local otherAngSqr = 0
	local otherMass = po:GetMass()
	if otherMass < t.minMass then return 0, dtype end
	if otherMass < t.smallMassMax and otherSpeedSqr < t.smallMassMinSpeedSqr then return 0, dtype end
	if otherSpeedSqr < t.minSpeedSqr and otherAngSqr < t.minRotSpeedSqr then return 0, dtype end
	if is_floating(npc) and not other:IsWorld() and scale < 3 then scale = 3 end
	local damage = 0
	local dv = len(pre_my[1], pre_my[2], pre_my[3]) - len(post_my[1], post_my[2], post_my[3])
	if dv > 0 and dv < t.myMinVelocity then dv = 0 end
	local eliminated = dv * dv * NPC_SHADOW_MASS
	dv = len(pre_ot[1], pre_ot[2], pre_ot[3]) - len(post_ot[1], post_ot[2], post_ot[3])
	local otherElim = dv * dv * otherMass
	if otherMass >= t.largeMassMin then
		otherElim = otherElim * t.largeMassScale
		local dz = pre_ot[3] - post_ot[3]
		if dv > 0 and dz < 0 and pre_ot[3] < 0 then
			local factor = abs(dz / dv)
			otherElim = otherElim * (1 + factor * (t.largeMassFallingScale - 1))
		end
	end
	eliminated = eliminated + otherElim
	eliminated = eliminated * (1 / NPC_SHADOW_MASS) * scale
	damage = damage + read_table(t.linear, eliminated)
	if otherMass < t.smallMassMax and t.smallMassCap > 0 then damage = math.Clamp(damage, 0, t.smallMassCap) end
	return damage, dtype
end

local function calc_impact(t, my_mass, my_held, other, other_static, pre_my, post_my, pre_ot, post_ot, scale, allow_static)
	if scale <= 0 then return 0 end
	local other_mass = 0
	if not other_static then
		local po = other:GetPhysicsObject()
		if not valid(po) then return 0 end
		if HELD[other] then return 0 end
		other_mass = po:GetMass()
		local n = other.GetPhysicsObjectCount and other:GetPhysicsObjectCount() or 1
		if n > 1 then
			other_mass = 0
			for k = 0, n - 1 do
				local p2 = other:GetPhysicsObjectNum(k)
				if valid(p2) then other_mass = other_mass + p2:GetMass() end
			end
		end
	end
	if my_held then
		if valid(other) and other:IsPlayer() then return 0 end
		allow_static = false
	end
	local osq = pre_ot[1] * pre_ot[1] + pre_ot[2] * pre_ot[2] + pre_ot[3] * pre_ot[3]
	if not allow_static then
		if other_mass < t.minMass then return 0 end
		if other_mass < t.smallMassMax and osq < t.smallMassMinSpeedSqr then return 0 end
		if osq < t.minSpeedSqr then return 0 end
	end
	local dv = len(pre_my[1], pre_my[2], pre_my[3]) - len(post_my[1], post_my[2], post_my[3])
	if dv > 0 and dv < t.myMinVelocity then dv = 0 end
	local e = dv * dv * my_mass
	dv = len(pre_ot[1], pre_ot[2], pre_ot[3]) - len(post_ot[1], post_ot[2], post_ot[3])
	local oe = dv * dv * other_mass
	if other_mass >= t.largeMassMin then
		oe = oe * t.largeMassScale
		local dz = pre_ot[3] - post_ot[3]
		if dv > 0 and dz < 0 and pre_ot[3] < 0 then oe = oe * (1 + abs(dz / dv) * (t.largeMassFallingScale - 1)) end
	end
	e = (e + oe) / math.max(my_mass, 0.001) * scale
	local damage = read_table(t.linear, e)
	if not other_static and other_mass < t.smallMassMax and t.smallMassCap > 0 then damage = math.Clamp(damage, 0, t.smallMassCap) end
	return damage
end

local function player_shadow_collision(ply, other, px, py, pz, pre_my, post_my, pre_ot, post_ot)
	if not ply:Alive() or ply:InVehicle() then return end
	if not valid(other) or other:IsWorld() then return end
	if other:GetMoveType() ~= (MOVETYPE_VPHYSICS or 6) then return end
	if ply:GetGroundEntity() == other then return end
	if ply == physics_attacker(other, 0) then return end
	local po = other:GetPhysicsObject()
	if not valid(po) or not po:IsMotionEnabled() then return end
	local pl = len(pre_ot[1], pre_ot[2], pre_ot[3])
	if pl > 0 then
		local dx, dy, dz = pre_ot[1] / pl, pre_ot[2] / pl, pre_ot[3] / pl
		local f = post_ot[1] * dx + post_ot[2] * dy + post_ot[3] * dz
		if f > 0 then post_ot = { post_ot[1] - dx * f, post_ot[2] - dy * f, post_ot[3] - dz * f } end
	end
	local damage = calc_impact(PLAYER_TABLE, PLAYER_MASS, false, other, false, pre_my, post_my, pre_ot, post_ot, PLAYER_IMPACT_SCALE, false)
	if damage <= 0 then return end
	local fs = (GetConVarNumber and GetConVarNumber("phys_impactforcescale")) or 1
	local force = Vector(post_my[1], post_my[2], post_my[3]) * PLAYER_MASS * fs
	if force:LengthSqr() == 0 then force = Vector(pre_my[1], pre_my[2], pre_my[3]) * PLAYER_MASS * fs end
	local dtype = DMG_CRUSH
	if other:IsVehicle() and valid(other:GetDriver()) then
		dtype = bit.bor(dtype, DMG_VEHICLE)
		local l = force:Length()
		force.z = force.z + l * ((GetConVarNumber and GetConVarNumber("phys_upimpactforcescale")) or 0.375)
	end
	local dmg = __lemni_newdmg()
	dmg:SetInflictor(other)
	local att = physics_attacker(other, 1)
	if not att and other:IsVehicle() and valid(other:GetDriver()) then att = other:GetDriver() end
	dmg:SetAttacker(att or other)
	dmg:SetDamageForce(force)
	dmg:SetDamagePosition(Vector(px, py, pz))
	dmg:SetDamage(damage)
	dmg:SetDamageType(dtype)
	ply:TakeDamageInfo(dmg)
end

local BREAKABLE_PROPS = { prop_physics = true, prop_physics_multiplayer = true, prop_physics_override = true, prop_physics_respawnable = true }
local function prop_collision(prop, other, other_idx, px, py, pz, pre_my, post_my, pre_ot, post_ot)
	if prop:Health() <= 0 then return end
	if prop:GetInternalVariable("m_takedamage") == 0 then return end
	local po = prop:GetPhysicsObject()
	if not valid(po) then return end
	local s = STATE[prop]
	local scale = s and s.kv and tonumber(s.kv.physdamagescale)
	if not scale or scale == 0 then scale = 0.1 end
	local other_static = other_idx == 0 or not valid(other)
	if not other_static then
		local op = other:GetPhysicsObject()
		other_static = not valid(op) or not op:IsMotionEnabled()
	end
	local damage = calc_impact(PROP_TABLE, po:GetMass(), HELD[prop] ~= nil, other, other_static, pre_my, post_my, pre_ot, post_ot, scale, true)
	if damage <= 0 then return end
	local hit = valid(other) and other or game.GetWorld()
	local force = Vector(post_my[1], post_my[2], post_my[3]) * po:GetMass()
	if force:LengthSqr() == 0 then force = Vector(pre_my[1], pre_my[2], pre_my[3]) * po:GetMass() end
	local dmg = __lemni_newdmg()
	dmg:SetInflictor(hit)
	dmg:SetAttacker(physics_attacker(prop, 1) or (valid(other) and physics_attacker(other, 1)) or hit)
	dmg:SetDamageForce(force)
	dmg:SetDamagePosition(Vector(px, py, pz))
	dmg:SetDamage(damage)
	dmg:SetDamageType(DMG_CRUSH)
	timer.Simple(0, function() if valid(prop) then prop:TakeDamageInfo(dmg) end end)
end

local function is_combat_char(e)
	return valid(e) and (e:IsNPC() or (e.IsNextBot and e:IsNextBot())) and SHADOWED[IDX[e] or -1] == e
end

local function shadow_collision(npc, other, px, py, pz, pre_my, post_my, pre_ot, post_ot, angvel_ot)
	if not valid(other) or other:IsWorld() then return end
	if npc:Health() <= 0 then return end
	if other:GetMoveType() ~= (MOVETYPE_VPHYSICS or 6) then return end
	if npc:GetGroundEntity() == other then return end
	if npc == physics_attacker(other, 0) then return end
	local damage, dtype = impact_damage(npc, other, pre_my, post_my, pre_ot, post_ot, angvel_ot)
	if damage <= 0 then return end
	local force = Vector(post_my[1], post_my[2], post_my[3]) * NPC_SHADOW_MASS * ((GetConVarNumber and GetConVarNumber("phys_impactforcescale")) or 1)
	if other:IsVehicle() and valid(other:GetDriver()) then
		dtype = bit.bor(dtype, DMG_VEHICLE)
		local l = force:Length()
		force.z = force.z + l * ((GetConVarNumber and GetConVarNumber("phys_upimpactforcescale")) or 0.375)
	end
	local dmg = __lemni_newdmg()
	dmg:SetInflictor(other)
	dmg:SetAttacker(physics_attacker(other, 1) or other)
	dmg:SetDamageForce(force)
	dmg:SetDamagePosition(Vector(px, py, pz))
	dmg:SetDamage(damage)
	dmg:SetDamageType(dtype)
	npc:TakeDamageInfo(dmg)
end

local base_collide = __lemni_phys_collide
local function phys_extra(a, b, dt, px, py, pz, va, vb, pa, pb)
	if a == b then return end
	local maxp = game.MaxPlayers()
	local ea = a > 0 and wrap(a) or nil
	local eb = b > 0 and wrap(b) or nil
	if a > 0 and a <= maxp and valid(ea) and ea:IsPlayer() then
		pcall(player_shadow_collision, ea, eb, px, py, pz, va, pa, vb, pb)
	elseif valid(ea) and BREAKABLE_PROPS[CLASSES[ea] or ""] and dt > 0.05 then
		pcall(prop_collision, ea, eb, b, px, py, pz, va, pa, vb, pb)
	end
	if b > 0 and b <= maxp and valid(eb) and eb:IsPlayer() then
		pcall(player_shadow_collision, eb, ea, px, py, pz, vb, pb, va, pa)
	elseif valid(eb) and BREAKABLE_PROPS[CLASSES[eb] or ""] and dt > 0.05 then
		pcall(prop_collision, eb, ea, a, px, py, pz, vb, pb, va, pa)
	end
end
function __lemni_phys_collide(a, b, speed, dt, sa, sb, px, py, pz, nx, ny, nz, avx, avy, avz, bvx, bvy, bvz, aax, aay, aaz, bax, bay, baz, apx, apy, apz, bpx, bpy, bpz, cx, cy, cz)
	phys_extra(a, b, dt, px, py, pz, { avx, avy, avz }, { bvx, bvy, bvz }, { apx, apy, apz }, { bpx, bpy, bpz })
	local ea = a > 0 and SHADOWED[a]
	local eb = b > 0 and SHADOWED[b]
	if ea and valid(ea) and IDX[ea] == a and a ~= b then
		local o = wrap(b)
		pcall(shadow_collision, ea, o, px, py, pz, { avx, avy, avz }, { apx, apy, apz }, { bvx, bvy, bvz }, { bpx, bpy, bpz }, { bax, bay, baz })
		return 1
	end
	if eb and valid(eb) and IDX[eb] == b and a ~= b then
		local o = wrap(a)
		pcall(shadow_collision, eb, o, px, py, pz, { bvx, bvy, bvz }, { bpx, bpy, bpz }, { avx, avy, avz }, { apx, apy, apz }, { aax, aay, aaz })
		return base_collide(a, b, speed, dt, sa, sb, px, py, pz, nx, ny, nz, avx, avy, avz, bvx, bvy, bvz, aax, aay, aaz, bax, bay, baz, apx, apy, apz, bpx, bpy, bpz, cx, cy, cz) + 2
	end
	return base_collide(a, b, speed, dt, sa, sb, px, py, pz, nx, ny, nz, avx, avy, avz, bvx, bvy, bvz, aax, aay, aaz, bax, bay, baz, apx, apy, apz, bpx, bpy, bpz, cx, cy, cz)
end

local function make_shadow(e)
	local i = IDX[e]
	if not i or i <= 0 or not valid(e) then return end
	if E.setint(i, "physinit_shadow", 1) then SHADOWED[i] = e end
end
__lemni_make_shadow = make_shadow

local HOOKED = false
local function add_hooks()
if HOOKED or not hook or not hook.Add then return end
HOOKED = true
__lemni_ihook_add("OnPhysgunPickup", function(ply, ent) HELD[ent] = ply end)
__lemni_ihook_add("PhysgunDrop", function(ply, ent) HELD[ent] = nil ATTACKER[ent] = { ply = ply, time = CurTime() } end)
__lemni_ihook_add("GravGunOnPickedUp", function(ply, ent) HELD[ent] = ply end)
__lemni_ihook_add("GravGunOnDropped", function(ply, ent) HELD[ent] = nil ATTACKER[ent] = { ply = ply, time = CurTime() } end)
__lemni_ihook_add("GravGunPunt", function(ply, ent) HELD[ent] = nil ATTACKER[ent] = { ply = ply, time = CurTime() } end)
__lemni_ihook_add("OnPlayerPhysicsPickup", function(ply, ent) HELD[ent] = ply end)
__lemni_ihook_add("OnPlayerPhysicsDrop", function(ply, ent, thrown) HELD[ent] = nil ATTACKER[ent] = { ply = ply, time = CurTime() } end)
end

local base_spawn = EntityMeta.Spawn
function EntityMeta:Spawn()
	local first = not (STATE[self] and STATE[self].spawned)
	base_spawn(self)
	if first and valid(self) and (self:IsNPC() or (self.IsNextBot and self:IsNextBot())) then
		local i = IDX[self]
		timer.Simple(0, function()
			if valid(self) and IDX[self] == i and self:Health() > 0 and self:GetMoveType() ~= (MOVETYPE_VPHYSICS or 6) then
				local mn, mx = self:OBBMins(), self:OBBMaxs()
				if mx.x > mn.x and mx.z > mn.z then make_shadow(self) end
			end
		end)
	end
end

do
	local base_think = __lemni_ent_think
	function __lemni_ent_think(now)
		base_think(now)
		add_hooks()
		for i, e in pairs(SHADOWED) do
			if not valid(e) or IDX[e] ~= i then SHADOWED[i] = nil
			elseif e:Health() <= 0 then
				SHADOWED[i] = nil
				E.setint(i, "physshadow_remove", 1)
			end
		end
	end
end

__lemni_npcfx = { impact_damage = impact_damage, table = NPC_TABLE, shadows = SHADOWED }
