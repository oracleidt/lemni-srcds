local I = __lemni_int
if not I then return end
local IDX, E, state, wrap, SCRIPTED, CLASSES, call_ent, others_filter, vm_send, emdl = I.IDX, I.E, I.state, I.wrap, I.SCRIPTED, I.CLASSES, I.call_ent, I.others_filter, I.vm_send, I.emdl
local explode_base = I.explode
local PlayerMeta, WeaponMeta = I.PlayerMeta, I.WeaponMeta
local band, bor, bnot, bxor, rshift, tobit = bit.band, bit.bor, bit.bnot, bit.bxor, bit.rshift, bit.tobit
local floor, min, max, abs, sqrt = math.floor, math.min, math.max, math.abs, math.sqrt
local frexp, ldexp = math.frexp, math.ldexp
local IN_ATTACK, IN_DUCK, IN_ATTACK2, IN_RELOAD = 1, 4, 2048, 8192
local FLT_MAX = 3.4028234663852886e38
local MAX_TRACE = 56755.84
local MASK_SHOT_HULL_ = 100679691
local MASK_SHOT_ = 1174421507
local MASK_SOLID_ = 33570827
local DMG_BULLET_, DMG_CLUB_, DMG_DISSOLVE_, DMG_NEVERGIB_ = 2, 128, 67108864, 4096
local PLAYER_ATTACK1_, PLAYER_RELOAD_ = 5, 7
local IN_CMD = false

local function tick() return engine.TickInterval and engine.TickInterval() or 0.015 end

local f32 = __lemni_f32

local function clamp(v, lo, hi) if v < lo then return lo elseif v > hi then return hi end return v end

local CRCT = {}
for i = 0, 255 do
	local c = i
	for _ = 1, 8 do
		if band(c, 1) ~= 0 then c = bxor(rshift(c, 1), 0xEDB88320) else c = rshift(c, 1) end
	end
	CRCT[i] = c
end
local function crc_byte(c, b) return bxor(CRCT[band(bxor(c, b), 255)], rshift(c, 8)) end
local function crc_int(c, v)
	v = tobit(v)
	c = crc_byte(c, band(v, 255))
	c = crc_byte(c, band(rshift(v, 8), 255))
	c = crc_byte(c, band(rshift(v, 16), 255))
	return crc_byte(c, band(rshift(v, 24), 255))
end
local function crc_str(c, s)
	for k = 1, #s do c = crc_byte(c, s:byte(k)) end
	return c
end

local IA, IM, IQ, IR, NTAB = 16807, 2147483647, 127773, 2836, 32
local NDIV = 1 + floor((IM - 1) / NTAB)
local AM = 1.0 / IM
local RNMX = 1.0 - 1.2e-7
local R = { idum = 0, iy = 0, iv = {} }
local function rseed(s)
	s = tobit(s)
	R.idum = s < 0 and s or -s
	R.iy = 0
end
local function rgen()
	local idum, iy, iv = R.idum, R.iy, R.iv
	if idum <= 0 or iy == 0 then
		if idum == -2147483648 or -idum < 1 then idum = 1 else idum = -idum end
		for j = NTAB + 7, 0, -1 do
			local k = floor(idum / IQ)
			idum = IA * (idum - k * IQ) - IR * k
			if idum < 0 then idum = idum + IM end
			if j < NTAB then iv[j] = idum end
		end
		iy = iv[0]
	end
	local k = floor(idum / IQ)
	idum = IA * (idum - k * IQ) - IR * k
	if idum < 0 then idum = idum + IM end
	local j = floor(iy / NDIV)
	if j >= NTAB or j < 0 then j = j % NTAB end
	iy = iv[j]
	iv[j] = idum
	R.idum, R.iy = idum, iy
	return iy
end
local function rfloat(lo, hi)
	local fl = f32(AM * rgen())
	if fl > RNMX then fl = f32(RNMX) end
	return f32(f32(fl * f32(hi - lo)) + lo)
end
local function rint(lo, hi)
	local x = hi - lo + 1
	if x <= 1 or x - 1 > 2147483647 then return lo end
	local maxok = 2147483647 - (2147483648 % x)
	local n
	repeat n = rgen() until n <= maxok
	return lo + n % x
end
local function pseed() local s = __lemni_pred_seed if type(s) == "number" and s >= 0 then return s end return -1 end
local function shared_seed(name, add)
	local c = -1
	c = crc_int(c, pseed())
	c = crc_int(c, add or 0)
	c = crc_str(c, name)
	return bxor(c, -1)
end
local function shared_float(name, lo, hi, add)
	rseed(shared_seed(name, add))
	return rfloat(f32(lo), f32(hi))
end
local function shared_int(name, lo, hi, add)
	rseed(shared_seed(name, add))
	return rint(lo, hi)
end
__lemni_shared = { float = shared_float, int = shared_int, seed = rseed, rfloat = rfloat, rint = rint, f32 = f32 }

local function vector_vectors(f)
	if f.x == 0 and f.y == 0 then
		return Vector(0, -1, 0), Vector(-f.z, 0, 0)
	end
	local r = Vector(f.y, -f.x, 0)
	r:Normalize()
	local u = Vector(r.y * f.z - r.z * f.y, r.z * f.x - r.x * f.z, r.x * f.y - r.y * f.x)
	u:Normalize()
	return r, u
end
local function spread_xy()
	local x, y
	repeat
		x = f32(f32(rfloat(-1, 1) * 0.5) + f32(rfloat(-1, 1) * 0.5))
		y = f32(f32(rfloat(-1, 1) * 0.5) + f32(rfloat(-1, 1) * 0.5))
	until x * x + y * y <= 1
	return x, y
end
function __lemni_shot_spread(ent, dir, spread, shot)
	if not ent.IsPlayer or not ent:IsPlayer() then return nil end
	rseed(band(pseed(), 255) + (shot or 1) - 1)
	local r, u = vector_vectors(dir)
	local x, y = spread_xy()
	return dir + r * (x * spread.x) + u * (y * spread.y)
end

local ACTN = {}
local function act(name)
	local v = ACTN[name]
	if v == nil then
		v = rawget(_G, name)
		if type(v) ~= "number" then v = util.GetActivityIDByName and util.GetActivityIDByName(name) or -1 end
		if name == "ACT_RESET" then v = 0 elseif name == "ACT_INVALID" then v = -1 elseif name == "ACT_TRANSITION" then v = 2 end
		ACTN[name] = v
	end
	return v
end
local function act_name(id)
	for k, v in pairs(ACTN) do if v == id then return k end end
	local n = util.GetActivityNameByID and util.GetActivityNameByID(id)
	if n then ACTN[n] = id end
	return n
end

local FALLBACK = {
	weapon_pistol = { vm = "models/weapons/c_pistol.mdl", clip1 = 18, ammo1 = "Pistol", damage = 12, weight = 2, snd = { reload = "Weapon_Pistol.Reload", empty = "Weapon_Pistol.Empty", single_shot = "Weapon_Pistol.Single", special1 = "Weapon_Pistol.Special1", special2 = "Weapon_Pistol.Special2", burst = "Weapon_Pistol.Burst" } },
	weapon_357 = { vm = "models/weapons/c_357.mdl", clip1 = 6, def1 = 6, ammo1 = "357", damage = 75, weight = 7, snd = { empty = "Weapon_Pistol.Empty", single_shot = "Weapon_357.Single" } },
	weapon_smg1 = { vm = "models/weapons/c_smg1.mdl", clip1 = 45, def1 = 45, ammo1 = "SMG1", ammo2 = "SMG1_Grenade", damage = 12, weight = 3, snd = { reload = "Weapon_SMG1.Reload", empty = "Weapon_SMG1.Empty", single_shot = "Weapon_SMG1.Single", special1 = "Weapon_SMG1.Special1", special2 = "Weapon_SMG1.Special2", double_shot = "Weapon_SMG1.Double", burst = "Weapon_SMG1.Burst" } },
	weapon_ar2 = { vm = "models/weapons/c_irifle.mdl", clip1 = 30, def1 = 30, ammo1 = "AR2", ammo2 = "AR2AltFire", damage = 11, weight = 5, snd = { special1 = "Weapon_CombineGuard.Special1", empty = "Weapon_IRifle.Empty", double_shot = "Weapon_IRifle.Single", reload = "Weapon_AR2.Reload", single_shot = "Weapon_AR2.Single" } },
	weapon_shotgun = { vm = "models/weapons/c_shotgun.mdl", clip1 = 6, ammo1 = "Buckshot", damage = 4, weight = 4, snd = { empty = "Weapon_Shotgun.Empty", reload = "Weapon_Shotgun.Reload", special1 = "Weapon_Shotgun.Special1", single_shot = "Weapon_Shotgun.Single", double_shot = "Weapon_Shotgun.Double" } },
	weapon_crossbow = { vm = "models/weapons/c_crossbow.mdl", clip1 = 1, def1 = 5, ammo1 = "XBowBolt", damage = 100, weight = 6, snd = { single_shot = "Weapon_Crossbow.Single", reload = "Weapon_Crossbow.Reload", special1 = "Weapon_Crossbow.BoltElectrify", special2 = "Weapon_Crossbow.BoltFly" } },
	weapon_rpg = { vm = "models/weapons/c_rpg.mdl", clip1 = -1, def1 = 3, ammo1 = "RPG_Round", damage = 150, weight = 0, asfrom = true, snd = { single_shot = "Weapon_RPG.Single", special1 = "Weapon_RPG.LaserOn", special2 = "Weapon_RPG.LaserOff", empty = "Weapon_SMG1.Empty" } },
	weapon_frag = { vm = "models/weapons/c_grenade.mdl", clip1 = -1, def1 = 1, ammo1 = "Grenade", damage = 150, weight = 1, flags = 18, snd = { special1 = "WeaponFrag.Roll", double_shot = "", single_shot = "" } },
	weapon_crowbar = { vm = "models/weapons/c_crowbar.mdl", clip1 = -1, weight = 0, snd = { single_shot = "Weapon_Crowbar.Single", melee_hit = "Weapon_Crowbar.Melee_Hit", melee_hit_world = "Weapon_Crowbar.Melee_HitWorld" } },
	weapon_stunstick = { vm = "models/weapons/c_stunstick.mdl", clip1 = -1, weight = 0, snd = { single_shot = "Weapon_StunStick.Swing", melee_miss = "Weapon_StunStick.Melee_Miss", melee_hit = "Weapon_StunStick.Melee_Hit", melee_hit_world = "Weapon_StunStick.Melee_HitWorld" } },
	weapon_bugbait = { vm = "models/weapons/c_bugbait.mdl", clip1 = -1, weight = 0, asto = false, asfrom = false, snd = {} },
	weapon_slam = { vm = "models/weapons/c_slam.mdl", clip1 = -1, def1 = 3, ammo1 = "slam", weight = 1, flags = 2, snd = {} },
}
local DEF = {}
local function load_def(cls, fb)
	local D = { vm = fb.vm, clip1 = fb.clip1 or -1, clip2 = fb.clip2 or -1, ammo1 = fb.ammo1 or "None", ammo2 = fb.ammo2 or "None", damage = fb.damage or 0, weight = fb.weight or 0, flags = fb.flags or 0, snd = {}, asto = fb.asto ~= false, asfrom = fb.asfrom ~= false }
	for k, v in pairs(fb.snd) do D.snd[k] = v end
	D.def1 = fb.def1 or D.clip1
	D.def2 = fb.def2 or D.clip2
	D.print, D.slot, D.slotpos, D.wm = cls, 0, 0, ""
	local ok, txt = pcall(file.Read, "scripts/weapons/" .. cls .. ".txt", "GAME")
	local t = nil
	if ok and type(txt) == "string" and txt ~= "" and util.KeyValuesToTable then
		local ok2, r = pcall(util.KeyValuesToTable, txt)
		if ok2 then t = r end
	end
	if type(t) == "table" then
		local function n(k, d) local v = tonumber(t[k]) if v == nil then return d end return v end
		D.vm = t.viewmodel or D.vm
		D.clip1 = n("clip_size", -1)
		D.clip2 = n("clip2_size", -1)
		D.def1 = n("default_clip", D.clip1)
		D.def2 = n("default_clip2", D.clip2)
		D.ammo1 = t.primary_ammo or "None"
		D.ammo2 = t.secondary_ammo or "None"
		D.flags = n("item_flags", 0)
		D.damage = n("damage", 0)
		D.weight = n("weight", 0)
		D.asto = n("autoswitchto", 1) ~= 0
		D.asfrom = n("autoswitchfrom", 1) ~= 0
		D.print = t.printname or D.print
		D.slot = n("bucket", 0)
		D.slotpos = n("bucket_position", 0)
		D.wm = t.playermodel or ""
		if type(t.sounddata) == "table" then
			D.snd = {}
			for k, v in pairs(t.sounddata) do D.snd[string.lower(k)] = tostring(v) end
		end
	end
	if cls == "weapon_slam" and string.lower(D.ammo1) == "none" then D.ammo1 = D.ammo2 end
	return D
end
for cls, fb in pairs(FALLBACK) do DEF[cls] = load_def(cls, fb) end
local DEFS_FROM_FILES = false
local INFO = {}
local INFO_FB = {
	weapon_physcannon = { vm = "models/weapons/c_physcannon.mdl", weight = 0, asto = false, asfrom = false, snd = {}, print = "#HL2_GravityGun", slot = 0, slotpos = 2, wm = "models/weapons/w_Physics.mdl" },
	weapon_physgun = { vm = "models/weapons/c_superphyscannon.mdl", weight = 2, snd = {}, print = "#GMOD_Physgun", slot = 0, slotpos = 5, wm = "models/weapons/w_Physics.mdl" },
}
local function ensure_defs()
	if DEFS_FROM_FILES then return end
	DEFS_FROM_FILES = true
	for cls, fb in pairs(FALLBACK) do DEF[cls] = load_def(cls, fb) end
	for cls, fb in pairs(INFO_FB) do
		local D = load_def(cls, fb)
		if D.print == cls then D.print, D.slot, D.slotpos, D.wm = fb.print, fb.slot, fb.slotpos, fb.wm end
		INFO[cls] = D
	end
end
local function wdef(w)
	local i = IDX[w]
	if not i or SCRIPTED[i] then return nil end
	ensure_defs()
	local c = CLASSES[w]
	return DEF[c] or INFO[c]
end

local CL = {}
local function engine_w(w) local i = IDX[w] return i and not SCRIPTED[i] and DEF[CLASSES[w]] ~= nil end

local PS = setmetatable({}, { __mode = "k" })
local function pst(ply)
	local P = PS[ply]
	if not P then
		P = { last = 0, buttons = 0, pressed = 0, released = 0, pa = { 0, 0, 0 }, pv = { 0, 0, 0 }, na = 0, anim = { seq = -1, cycle = 0, lastev = 0, finished = true, animtime = 0 } }
		PS[ply] = P
	end
	return P
end
local function punch_net(ply, P)
	local i = IDX[ply]
	if not i then return end
	local a, v = P.pa, P.pv
	if P.n1 ~= a[1] or P.n2 ~= a[2] or P.n3 ~= a[3] then
		P.n1, P.n2, P.n3 = a[1], a[2], a[3]
		E.setvec(i, "prop:m_vecPunchAngle", a[1], a[2], a[3])
	end
	if P.m1 ~= v[1] or P.m2 ~= v[2] or P.m3 ~= v[3] then
		P.m1, P.m2, P.m3 = v[1], v[2], v[3]
		E.setvec(i, "prop:m_vecPunchAngleVel", v[1], v[2], v[3])
	end
end
local function view_punch(ply, x, y, z)
	if ply:InVehicle() then return end
	local cv = GetConVar and GetConVar("sv_suppress_viewpunch")
	if cv and cv:GetBool() then return end
	local P = pst(ply)
	P.pv[1] = f32(P.pv[1] + f32(x * 20))
	P.pv[2] = f32(P.pv[2] + f32(y * 20))
	P.pv[3] = f32(P.pv[3] + f32(z * 20))
	punch_net(ply, P)
end
local function view_punch_reset(ply, tol)
	local P = pst(ply)
	tol = tonumber(tol) or 0
	if tol ~= 0 then
		tol = tol * tol
		local a, v = P.pa, P.pv
		local check = v[1] * v[1] + v[2] * v[2] + v[3] * v[3] + a[1] * a[1] + a[2] * a[2] + a[3] * a[3]
		if check > tol then return end
	end
	P.pa[1], P.pa[2], P.pa[3] = 0, 0, 0
	P.pv[1], P.pv[2], P.pv[3] = 0, 0, 0
	punch_net(ply, P)
end
local function decay_punch(P, ft)
	local a, v = P.pa, P.pv
	if a[1] * a[1] + a[2] * a[2] + a[3] * a[3] > 0.001 or v[1] * v[1] + v[2] * v[2] + v[3] * v[3] > 0.001 then
		for k = 1, 3 do a[k] = f32(a[k] + f32(v[k] * ft)) end
		local damping = f32(1 - f32(9 * ft))
		if damping < 0 then damping = 0 end
		for k = 1, 3 do v[k] = f32(v[k] * damping) end
		local spring = clamp(f32(65 * ft), 0, 2)
		for k = 1, 3 do v[k] = f32(v[k] - f32(a[k] * spring)) end
		a[1] = clamp(a[1], -89, 89)
		a[2] = clamp(a[2], -179, 179)
		a[3] = clamp(a[3], -89, 89)
	else
		a[1], a[2], a[3] = 0, 0, 0
		v[1], v[2], v[3] = 0, 0, 0
	end
end
function PlayerMeta:ViewPunch(a) if a then view_punch(self, a.p or a[1] or 0, a.y or a[2] or 0, a.r or a[3] or 0) end end
function PlayerMeta:ViewPunchReset(tol) view_punch_reset(self, tol) end
function PlayerMeta:GetViewPunchAngles() local P = pst(self) return Angle(P.pa[1], P.pa[2], P.pa[3]) end
function PlayerMeta:SetViewPunchAngles(a) local P = pst(self) P.pa[1], P.pa[2], P.pa[3] = f32(a.p), f32(a.y), f32(a.r) punch_net(self, P) end
function PlayerMeta:GetViewPunchVelocity() local P = pst(self) return Angle(P.pv[1], P.pv[2], P.pv[3]) end
function PlayerMeta:SetViewPunchVelocity(a) local P = pst(self) P.pv[1], P.pv[2], P.pv[3] = f32(a.p), f32(a.y), f32(a.r) punch_net(self, P) end
local base_aim = PlayerMeta.GetAimVector
function PlayerMeta:GetAimVector()
	local P = PS[self]
	if not P or (P.pa[1] == 0 and P.pa[2] == 0 and P.pa[3] == 0) then return base_aim(self) end
	local a = self:EyeAngles()
	return Angle(a.p + P.pa[1], a.y + P.pa[2], a.r + P.pa[3]):Forward()
end

local LIVE = {}
local TIMEPROPS = { np = "m_flNextPrimaryAttack", ns = "m_flNextSecondaryAttack", idle = "m_flTimeWeaponIdle" }
local function wstate(w)
	local st = state(w)
	local S = st.hl2
	if not S then
		S = { inReload = false, fireOnEmpty = false, nextEmpty = 0, fireDur = 0, act = "ACT_RESET", ideal = "ACT_RESET", idealSeq = 0, seq = 0, holsterTime = 0, raiseTime = 0, net = {}, np = 0, ns = 0, idle = 0, created = CurTime() }
		st.hl2 = S
	end
	return S
end
local function build(ply, w)
	local i = IDX[w]
	local cls = CLASSES[w] or w:GetClass()
	local S = wstate(w)
	local hp = E.HOTP
	local m = (hp and i and i >= 0 and i < 8192 and not SCRIPTED[i]) and hp[i * 32] or 0
	local W = { e = w, i = i, s = S, cls = cls, D = DEF[cls], C = CL[cls] or {}, ply = ply, P = pst(ply), t = CurTime() }
	if m ~= 0 then
		local b, net = i * 32, S.net
		local dm, hd, o = hp[b + 19], E.HOTD, i * 16 + 10
		if band(dm, 1) ~= 0 then local v = hd[o] if v ~= net.m_flNextPrimaryAttack then S.np = v net.m_flNextPrimaryAttack = v end end
		if band(dm, 2) ~= 0 then local v = hd[o + 1] if v ~= net.m_flNextSecondaryAttack then S.ns = v net.m_flNextSecondaryAttack = v end end
		if band(dm, 4) ~= 0 then local v = hd[o + 2] if v ~= net.m_flTimeWeaponIdle then S.idle = v net.m_flTimeWeaponIdle = v end end
		W.clip1 = band(m, 512) ~= 0 and hp[b + 9] - 1 or -1
		W.clip2 = band(m, 1024) ~= 0 and hp[b + 10] - 1 or -1
		W.a1 = band(m, 2048) ~= 0 and hp[b + 11] or -1
		W.a2 = band(m, 4096) ~= 0 and hp[b + 12] or -1
	else
		for f, k in pairs(TIMEPROPS) do
			local v = __lemni_hprop(i, k)
			if type(v) == "number" and v ~= S.net[k] then S[f] = v S.net[k] = v end
		end
		W.clip1 = w:Clip1()
		W.clip2 = w:Clip2()
		W.a1 = w:GetPrimaryAmmoType() or -1
		W.a2 = w:GetSecondaryAmmoType() or -1
	end
	W.c1, W.c2 = W.clip1, W.clip2
	if W.a1 == 0 then W.a1 = -1 end
	if W.a2 == 0 then W.a2 = -1 end
	if W.a1 < 0 and W.D.ammo1 and string.lower(W.D.ammo1) ~= "none" then W.a1 = game.GetAmmoID(W.D.ammo1) or -1 if W.a1 <= 0 then W.a1 = -1 end end
	if W.a2 < 0 and W.D.ammo2 and string.lower(W.D.ammo2) ~= "none" then W.a2 = game.GetAmmoID(W.D.ammo2) or -1 if W.a2 <= 0 then W.a2 = -1 end end
	if W.C.init and not S.inited then S.inited = true W.C.init(W) end
	return W
end
local function flush(W)
	local S, i = W.s, W.i
	local net = S.net
	local v = S.np
	if v ~= net.m_flNextPrimaryAttack then net.m_flNextPrimaryAttack = v E.setnum(i, "prop:m_flNextPrimaryAttack", v) end
	v = S.ns
	if v ~= net.m_flNextSecondaryAttack then net.m_flNextSecondaryAttack = v E.setnum(i, "prop:m_flNextSecondaryAttack", v) end
	v = S.idle
	if v ~= net.m_flTimeWeaponIdle then net.m_flTimeWeaponIdle = v E.setnum(i, "prop:m_flTimeWeaponIdle", v) end
	if W.clip1 ~= W.c1 then W.e:SetClip1(W.clip1) W.c1 = W.clip1 end
	if W.clip2 ~= W.c2 then W.e:SetClip2(W.clip2) W.c2 = W.clip2 end
	local kv = state(W.e).kv
	if kv then
		kv.m_bInReload = S.inReload
		kv.m_Activity = act(S.act)
		kv.m_fFireDuration = S.fireDur
		kv.m_bFireOnEmpty = S.fireOnEmpty
	end
end
local function enter(ply, w)
	local W = LIVE[w]
	if W then W.t = CurTime() return W, false end
	W = build(ply, w)
	LIVE[w] = W
	return W, true
end
local function leave(W, owned)
	if not owned then return end
	LIVE[W.e] = nil
	if IsValid(W.e) then flush(W) end
end
local function nv(W, k, v, isfloat)
	local S = W.s
	if S.net[k] == v then return end
	S.net[k] = v
	if type(v) == "boolean" then E.setint(W.i, "prop:" .. k, v and 1 or 0)
	elseif isfloat then E.setnum(W.i, "prop:" .. k, v)
	else E.setint(W.i, "prop:" .. k, v) end
	local kv = state(W.e).kv
	if kv then kv[k] = v end
end
local function nvh(W, k, ent)
	local S = W.s
	local v = IsValid(ent) and IDX[ent] or -1
	if S.net[k] == v then return end
	S.net[k] = v
	E.setint(W.i, "handle:" .. k, v)
end
local function set_na(W, t)
	W.P.na = t
	local i = IDX[W.ply]
	if i then E.setnum(i, "prop:m_flNextAttack", t) end
end

local function count(W, id) if not id or id < 0 then return 0 end return W.ply:GetAmmoCount(id) end
local function take(W, n, id) if n <= 0 or not id or id < 0 then return end W.ply:RemoveAmmo(n, id) end
local function uc1(W) return W.D.clip1 ~= -1 end
local function uc2(W) return W.D.clip2 ~= -1 end

local function wsound(W, key, all)
	local name = W.D.snd[key]
	if not name or name == "" then return end
	local ply = W.ply
	if not IsValid(ply) then return end
	if all then ply:EmitSound(name) else ply:EmitSound(name, nil, nil, nil, nil, nil, nil, others_filter(ply)) end
end
local function esound(ply, name, all)
	if not IsValid(ply) then return end
	if all then ply:EmitSound(name) else ply:EmitSound(name, nil, nil, nil, nil, nil, nil, others_filter(ply)) end
end

local function model_of(W) return __lemni_model_info(W.D.vm) or emdl(W.e) end
local function seq_dur(W, seq)
	local m = model_of(W)
	local s = m and seq and seq >= 0 and m.sequences[seq + 1]
	if not s then return 0.1 end
	return s.duration
end
local function cur_dur(W) return seq_dur(W, W.s.seq) end
local function pick_seq(m, name, cur)
	if not m then return -1 end
	local ln = string.lower(name)
	if cur and cur >= 0 then
		local cs = m.sequences[cur + 1]
		if cs and string.lower(cs.act) == ln and cs.weight < 0 then return cur end
	end
	local list = m.seqbyact[ln]
	if not list or #list == 0 then return -1 end
	local total = 0
	for _, idx in ipairs(list) do total = total + abs(m.sequences[idx + 1].weight) end
	local r
	if IN_CMD then r = shared_int("SelectWeightedSequence", 0, total - 1) else r = total > 1 and math.random(0, total - 1) or 0 end
	for _, idx in ipairs(list) do
		local wgt = abs(m.sequences[idx + 1].weight)
		if wgt == 0 then wgt = 1 end
		if r < wgt then return idx end
		r = r - wgt
	end
	return list[#list]
end
local function vm_anim(W, seq)
	local vm = W.ply:GetViewModel(0)
	if not IsValid(vm) then return end
	vm_send(vm, seq)
	local A = W.P.anim
	A.seq, A.cycle, A.lastev, A.finished, A.m, A.w = seq, 0, 0, false, model_of(W), W.e
	A.speed = 1
	A.reset = true
end
local function find_transition(m, cur, goal)
	local nn = m and m.numnodes or 0
	if nn == 0 or not cur or cur < 0 then return goal end
	local cs, gs = m.sequences[cur + 1], m.sequences[goal + 1]
	if not cs or not gs then return goal end
	if (cs.entry or 0) == 0 or (gs.entry or 0) == 0 then return goal end
	local endn = cs.exit
	if endn == gs.entry then return goal end
	local inter = m.transitions and m.transitions[(endn - 1) * nn + gs.entry] or 0
	if inter == 0 then return goal end
	local en, ex, nf = m.seqentry, m.seqexit, m.seqnodeflags
	for i = 1, m.seqcount do
		if en[i] == endn and ex[i] == inter then return i - 1 end
		if (nf[i] or 0) ~= 0 and ex[i] == endn and en[i] == inter then return -1 end
	end
	return goal
end
local function set_ideal(W, name)
	local m = model_of(W)
	local seq = pick_seq(m, name, W.s.seq)
	if seq < 0 then return false end
	local S = W.s
	S.ideal, S.idealSeq = name, seq
	local nxt = find_transition(m, S.seq, seq)
	if name ~= "ACT_VM_DRAW" and W.P.vmvis ~= false and nxt ~= seq then
		S.act = "ACT_TRANSITION"
		S.seq = nxt
		if nxt >= 0 then
			nv(W, "m_nSequence", nxt)
			vm_anim(W, nxt)
		end
	else
		S.act, S.seq = name, seq
		nv(W, "m_nSequence", seq)
		vm_anim(W, seq)
	end
	state(W.e).activity = act(S.act)
	S.idle = W.t + seq_dur(W, S.seq)
	return true
end
local function send(W, name)
	if W.C.anim_filter then name = W.C.anim_filter(W, name) end
	return set_ideal(W, name)
end
local function vm_finished(W)
	local a = W.s.act
	if a == "ACT_RESET" or a == "ACT_INVALID" then return true end
	return W.P.anim.finished
end
local function maintain_ideal(W)
	local S = W.s
	if S.act ~= "ACT_TRANSITION" then return end
	if S.act == S.ideal and S.seq == S.idealSeq then return end
	if not vm_finished(W) then return end
	send(W, S.ideal)
end

local function event_server(ev)
	if band(ev.type, 1024) ~= 0 then return band(ev.type, 1) ~= 0 end
	return ev.event < 5000
end
local function frame_update(W, t)
	local A = W.P.anim
	local interval = t - (A.animtime or 0)
	if interval > 0.2 then interval = 0.2 end
	if interval <= 0.001 then return end
	A.animtime = t
	local m = A.m
	if not m or not A.seq or A.seq < 0 then return end
	local sq = m.sequences[A.seq + 1]
	if not sq then return end
	local rate = sq.duration > 0 and (A.speed or 1) / sq.duration or 0
	local loops = band(sq.flags or 0, 1) ~= 0
	local nc = A.cycle + interval * rate
	if nc < 0 or nc >= 1 then
		if loops then nc = nc - floor(nc) else nc = nc < 0 and 0 or 1 end
		A.finished = true
	elseif not loops and nc > 1 - (sq.fadeout or 0) * rate then
		A.finished = true
	end
	A.cycle = nc
	local fs, fe = A.lastev, nc
	if not loops and A.finished then fe = 1.01 end
	A.lastev = fe
	if sq.events and W.C.event and A.w == W.e then
		A.reset = false
		for _, ev in ipairs(sq.events) do
			if event_server(ev) then
				local c = ev.cycle
				if (c >= fs and c < fe) or (loops and fe < fs and (c >= fs or c < fe)) then
					W.C.event(W, ev.event, ev)
					if A.reset then break end
				end
			end
		end
	end
end

local function aim(W) return W.ply:GetAimVector() end
local function eye_vectors(ply)
	local a = ply:EyeAngles()
	return a:Forward(), a:Right(), a:Up()
end

local TRACER_COUNT = 0
local function impact_effect(tr, dmgtype, others, name)
	if not tr.Hit or tr.HitSky or tr.Fraction >= 1 then return end
	local ed = EffectData()
	ed:SetOrigin(tr.HitPos)
	if tr.StartPos then ed:SetStart(tr.StartPos) end
	ed:SetSurfaceProp(tr.SurfaceProps or 0)
	ed:SetDamageType(dmgtype)
	ed:SetHitBox(tr.HitBox or 0)
	if IsValid(tr.Entity) then ed:SetEntity(tr.Entity) end
	util.Effect(name or "Impact", ed, true, others)
end
local FB_STACK, FB_DEPTH = {}, 0
local function fb_callback(att, tr, dmg)
	local C = FB_STACK[FB_DEPTH]
	if not C then return end
	local pd, others, impact, freq, we, tracer, src = C.pd, C.others, C.impact, C.freq, C.we, C.tracer, C.src
	local ent = tr.Entity
	if pd > 0 and IsValid(ent) and ent:IsPlayer() then dmg:SetDamage(pd) end
	if #others > 0 then
		if impact then impact(tr, others) end
		impact_effect(tr, DMG_BULLET_, others)
		if freq and freq > 0 then
			local c = TRACER_COUNT
			TRACER_COUNT = c + 1
			if c % freq == 0 and IsValid(we) then
				local ed = EffectData()
				ed:SetStart(src)
				ed:SetOrigin(tr.HitPos)
				ed:SetEntity(we)
				ed:SetAttachment(1)
				ed:SetScale(0)
				ed:SetFlags(3)
				util.Effect(tracer, ed, true, others)
			end
		end
	end
end
local function fire_bullets(W, shots, src, dir, spread, freq)
	if shots <= 0 then return end
	local ply, D = W.ply, W.D
	local aname = (W.a1 >= 0 and game.GetAmmoName(W.a1)) or D.ammo1
	local tracer = W.C.tracer or "Tracer"
	local depth = FB_DEPTH + 1
	local C = FB_STACK[depth]
	if not C then C = {} FB_STACK[depth] = C end
	C.pd, C.others, C.impact, C.freq, C.we, C.tracer, C.src = D.damage or 0, others_filter(ply), W.C.impact, freq, W.e, tracer, src
	FB_DEPTH = depth
	ply:FireBullets({
		Attacker = ply, Inflictor = ply, Num = shots, Src = src, Dir = dir, Spread = Vector(spread[1], spread[2], 0), Distance = MAX_TRACE,
		AmmoType = aname, Tracer = freq or 4, TracerName = tracer, Force = 1, Damage = 0,
		Callback = fb_callback,
	})
	FB_DEPTH = depth - 1
	C.others, C.we, C.src, C.impact = nil, nil, nil, nil
end

local function has_primary(W)
	if uc1(W) and W.clip1 > 0 then return true end
	return count(W, W.a1) > 0
end
local function has_secondary(W)
	if uc2(W) and W.clip2 > 0 then return true end
	return count(W, W.a2) > 0
end
local function has_any(W)
	if W.C.has_any then local r = W.C.has_any(W) if r ~= nil then return r end end
	if W.a1 < 0 and W.a2 < 0 then return true end
	return has_primary(W) or has_secondary(W)
end

local function weight_of(w)
	local D = engine_w(w) and DEF[CLASSES[w]]
	if D then return D.weight end
	return tonumber(w:GetWeight()) or 0
end
local function allows_to(w) local D = engine_w(w) and DEF[CLASSES[w]] if D then return D.asto end return w:AllowsAutoSwitchTo() ~= false end
local function allows_from(w) local D = engine_w(w) and DEF[CLASSES[w]] if D then return D.asfrom end return w:AllowsAutoSwitchFrom() ~= false end

function __lemni_should_autoswitch(cur, w)
	if not IsValid(w) or not allows_to(w) or not allows_from(cur) then return false end
	local o = w:GetOwner()
	if IsValid(o) and o:IsPlayer() and not o:IsBot() and (tonumber(o:GetInfo("cl_autowepswitch")) or 1) <= 0 then return false end
	return weight_of(w) > weight_of(cur)
end
local can_holster, can_switch_to
local function next_best(ply, cur)
	local cw = -1
	if IsValid(cur) then
		if not allows_from(cur) or not can_holster(ply, cur) then return nil end
		cw = weight_of(cur)
	end
	local best, bw = nil, -1
	for _, w in ipairs(ply:GetWeapons()) do
		if IsValid(w) and not (IsValid(cur) and not allows_to(w)) then
			local wt = weight_of(w)
			if wt > -1 and wt == cw and w ~= cur then
				if can_switch_to(ply, w) then return w end
			elseif wt > bw and w ~= cur then
				if can_switch_to(ply, w) then bw = wt best = w end
			end
		end
	end
	return best
end
local function switch_best(W)
	local ply = W.ply
	local best = next_best(ply, W.e)
	if not IsValid(best) then return false end
	__lemni_select_weapon_raw(ply, best)
	return ply:GetActiveWeapon() == best
end

local function finish_reload(W)
	if W.C.finish_reload then return W.C.finish_reload(W) end
	if uc1(W) then
		local p = min(W.D.clip1 - W.clip1, count(W, W.a1))
		W.clip1 = W.clip1 + p
		take(W, p, W.a1)
	end
	if uc2(W) then
		local p = min(W.D.clip2 - W.clip2, count(W, W.a2))
		W.clip2 = W.clip2 + p
		take(W, p, W.a2)
	end
	if W.C.singly then W.s.inReload = false end
end
local function default_reload(W, cs1, cs2, actname)
	if count(W, W.a1) <= 0 then return false end
	local ok = false
	if uc1(W) and min(cs1 - W.clip1, count(W, W.a1)) ~= 0 then ok = true end
	if uc2(W) and min(cs2 - W.clip2, count(W, W.a2)) ~= 0 then ok = true end
	if not ok then return false end
	send(W, actname)
	W.ply:SetAnimation(PLAYER_RELOAD_)
	local t = W.t + cur_dur(W)
	set_na(W, t)
	W.s.np, W.s.ns = t, t
	W.s.inReload = true
	return true
end
local function reload(W)
	if W.C.reload then return W.C.reload(W) end
	return default_reload(W, W.D.clip1, W.D.clip2, "ACT_VM_RELOAD")
end
local function check_reload(W)
	local S, t = W.s, W.t
	if W.C.singly then
		if S.inReload and S.np <= t then
			if band(W.P.buttons, IN_ATTACK + IN_ATTACK2) ~= 0 and W.clip1 > 0 then S.inReload = false return end
			if count(W, W.a1) <= 0 then finish_reload(W) return
			elseif W.clip1 < W.D.clip1 then
				W.clip1 = W.clip1 + 1
				take(W, 1, W.a1)
				reload(W)
				return
			else
				finish_reload(W)
				S.np, S.ns = t, t
				return
			end
		end
	else
		if S.inReload and S.np <= t then
			finish_reload(W)
			S.np, S.ns = t, t
			S.inReload = false
		end
	end
end
local function reload_or_switch(W)
	local S, t = W.s, W.t
	S.fireOnEmpty = false
	if not has_any(W) and S.np < t and S.ns < t then
		if band(W.D.flags, 4) == 0 and switch_best(W) then
			S.np = t + 0.3
			return true
		end
	else
		if uc1(W) and W.clip1 == 0 and band(W.D.flags, 2) == 0 and S.np < t and S.ns < t then
			if reload(W) then return true end
		end
	end
	return false
end
local function fire_on_empty(W)
	local S = W.s
	if S.fireOnEmpty then
		reload_or_switch(W)
		S.fireDur = 0
	else
		if S.nextEmpty < W.t then
			wsound(W, "empty")
			S.nextEmpty = W.t + 0.5
		end
		S.fireOnEmpty = true
	end
end

local LOWER_IDEAL = { ACT_VM_IDLE_LOWERED = true, ACT_VM_IDLE = true, ACT_VM_IDLE_TO_LOWERED = true, ACT_VM_LOWERED_TO_IDLE = true }
local function should_lower(W)
	if W.C.lower_check then local r = W.C.lower_check(W) if r ~= nil then return r end end
	if not LOWER_IDEAL[W.s.ideal] then return false end
	return W.s.lowered == true
end
local function idle_elapsed(W) return W.t > W.s.idle end
local function hl2mp_idle(W)
	local S = W.s
	if should_lower(W) then
		if S.act ~= "ACT_VM_IDLE_LOWERED" and S.act ~= "ACT_VM_IDLE_TO_LOWERED" and S.act ~= "ACT_TRANSITION" then send(W, "ACT_VM_IDLE_LOWERED")
		elseif idle_elapsed(W) then send(W, "ACT_VM_IDLE_LOWERED") end
	else
		if (S.raiseTime or 0) < W.t and S.act == "ACT_VM_IDLE_LOWERED" then send(W, "ACT_VM_IDLE")
		elseif idle_elapsed(W) then send(W, "ACT_VM_IDLE") end
	end
end
local function weapon_idle(W) return (W.C.idle or hl2mp_idle)(W) end
local function primary(W) if W.C.primary then W.C.primary(W) end end
local function secondary(W) if W.C.secondary then W.C.secondary(W) end end

local function base_post(W)
	local S, P, t, ply = W.s, W.P, W.t, W.ply
	S.fireDur = band(P.buttons, IN_ATTACK) ~= 0 and (S.fireDur + tick()) or 0
	if uc1(W) then check_reload(W) end
	local fired = false
	if band(P.buttons, IN_ATTACK2) ~= 0 then
		if W.a2 >= 0 and count(W, W.a2) <= 0 then
			if S.nextEmpty < t then
				wsound(W, "empty")
				S.ns = t + 0.5
				S.nextEmpty = S.ns
			end
		elseif ply:WaterLevel() == 3 and not W.C.alt_uw then
			wsound(W, "empty")
			S.ns = t + 0.2
			return
		elseif S.ns <= t then
			fired = W.C.block_primary == true
			secondary(W)
			if uc2(W) and W.clip2 < 1 then
				take(W, 1, W.a2)
				W.clip2 = W.clip2 + 1
			end
		end
	end
	if not fired and band(P.buttons, IN_ATTACK) ~= 0 and S.np <= t then
		if not W.C.melee and ((uc1(W) and W.clip1 <= 0) or (not uc1(W) and count(W, W.a1) <= 0)) then
			fire_on_empty(W)
		elseif ply:WaterLevel() == 3 and not W.C.fires_uw then
			wsound(W, "empty")
			S.np = t + 0.2
			return
		else
			if band(P.pressed, IN_ATTACK) ~= 0 or band(P.released, IN_ATTACK2) ~= 0 then S.np = t end
			primary(W)
		end
	end
	if band(P.buttons, IN_RELOAD) ~= 0 and S.np <= t and uc1(W) and not S.inReload then
		reload(W)
		S.fireDur = 0
	end
	if band(P.buttons, IN_ATTACK + IN_ATTACK2 + IN_RELOAD) == 0 then
		if not reload_or_switch(W) and not S.inReload then weapon_idle(W) end
	end
end

local function default_deploy(W, actname)
	if not has_any(W) and W.D.asfrom then return false end
	local ply = W.ply
	if not ply:Alive() then return false end
	send(W, actname)
	W.P.vmvis = true
	local speed = W.e:GetDeploySpeed()
	local vm = ply:GetViewModel(0)
	if IsValid(vm) and IDX[vm] then E.setnum(IDX[vm], "prop:m_flPlaybackRate", speed) end
	W.P.anim.speed = speed
	local d = cur_dur(W) / speed
	W.s.idle = W.t + d
	set_na(W, W.t + d)
	W.s.np = W.t + d
	W.s.ns = W.t + d
	wsound(W, "deploy")
	return true
end
local function hl2mp_deploy(W)
	W.s.lowered = false
	return default_deploy(W, "ACT_VM_DRAW")
end
local function deploy(W) return (W.C.deploy or hl2mp_deploy)(W) end
local function base_holster(W)
	local S = W.s
	S.inReload = false
	send(W, "ACT_VM_HOLSTER")
	local d = 0
	if S.act == "ACT_VM_HOLSTER" then d = cur_dur(W) end
	set_na(W, W.t + d)
	return true
end
local function hl2mp_holster(W)
	if base_holster(W) then
		W.P.vmvis = false
		W.s.holsterTime = W.t
		return true
	end
	return false
end
local function holster(W, to) return (W.C.holster or hl2mp_holster)(W, to) end
function __lemni_engine_holster(ply, w)
	if not engine_w(w) then return nil end
	ensure_defs()
	local W, own = enter(ply, w)
	local r = holster(W, nil)
	leave(W, own)
	return r ~= false
end
function __lemni_engine_deploy(ply, w)
	if not engine_w(w) then return nil end
	ensure_defs()
	local W, own = enter(ply, w)
	local r = deploy(W)
	leave(W, own)
	return r ~= false
end
local ART_CV
local function auto_reload_time()
	if not ART_CV then ART_CV = GetConVar and GetConVar("sk_auto_reload_time") end
	return ART_CV and ART_CV:GetFloat() or 3
end
local function hl2mp_holster_frame(W)
	if (W.t - (W.s.holsterTime or 0)) > auto_reload_time() then
		finish_reload(W)
		W.s.holsterTime = W.t
	end
end

can_holster = function(ply, w)
	if CLASSES[w] == "weapon_physcannon" and __lemni_gravgun_can_holster then return __lemni_gravgun_can_holster(ply, w) end
	if not engine_w(w) then return true end
	local C = CL[CLASSES[w]]
	if not C or not C.can_holster then return true end
	local W, own = enter(ply, w)
	local r = C.can_holster(W)
	leave(W, own)
	return r ~= false
end
can_switch_to = function(ply, w)
	if engine_w(w) then
		local W, own = enter(ply, w)
		local ok = has_any(W) or count(W, W.a1) > 0
		leave(W, own)
		if not ok then return false end
	end
	local cur = ply:GetActiveWeapon()
	if IsValid(cur) and cur ~= w and not can_holster(ply, cur) then return false end
	return true
end

local function mg_post(W)
	if band(W.P.buttons, IN_ATTACK) == 0 then W.s.shots = 0 nv(W, "m_nShotsFired", 0) end
	base_post(W)
end
local function mg_deploy(W)
	W.s.shots = 0
	nv(W, "m_nShotsFired", 0)
	return hl2mp_deploy(W)
end
local function mg_primary(W)
	local S, ply = W.s, W.ply
	if (uc1(W) and W.clip1 == 0) or (not uc1(W) and count(W, W.a1) == 0) then return end
	S.shots = (S.shots or 0) + 1
	nv(W, "m_nShotsFired", S.shots)
	ply:MuzzleFlash()
	local n, rate = 0, W.C.rate(W)
	while S.np <= W.t do
		wsound(W, "single_shot")
		S.np = S.np + rate
		n = n + 1
	end
	if uc1(W) then
		if n > W.clip1 then n = W.clip1 end
		W.clip1 = W.clip1 - n
	end
	fire_bullets(W, n, ply:GetShootPos(), aim(W), W.C.spread(W), 2)
	if W.C.kick then W.C.kick(W) end
	send(W, W.C.pact(W))
	ply:SetAnimation(PLAYER_ATTACK1_)
end
local function clip_punch(sx, sy, sz, pa)
	local s = { sx, sy, sz }
	local c = { 24, 3, 1 }
	for k = 1, 3 do
		local fin = f32(s[k] + pa[k])
		if fin > c[k] then fin = c[k] elseif fin < -c[k] then fin = -c[k] end
		s[k] = f32(fin - pa[k])
	end
	return s[1], s[2], s[3]
end
local function mg_kick(W, damp, maxv, dur, slide)
	local ply = W.ply
	local iseed = band(pseed(), 255)
	local d = dur > slide and slide or dur
	local perc = f32(d / slide)
	view_punch_reset(ply, 10)
	local x = -f32(0.2 + f32(maxv * perc))
	local y = f32(-f32(0.2 + f32(maxv * perc)) / 3)
	local z = f32(0.1 + f32(f32(maxv * perc) / 8))
	rseed(iseed)
	if rint(-1, 1) >= 0 then y = -y end
	if rint(-1, 1) >= 0 then z = -z end
	local P = W.P
	x, y, z = clip_punch(x, y, z, P.pa)
	view_punch(ply, f32(x * 0.5), f32(y * 0.5), f32(z * 0.5))
end
local function recoil_act(n, a, b, c)
	if n < a then return "ACT_VM_PRIMARYATTACK" end
	if n < b then return "ACT_VM_RECOIL1" end
	if n < c then return "ACT_VM_RECOIL2" end
	return "ACT_VM_RECOIL3"
end

local C1, C3, C5, C6, C10 = f32(0.00873), f32(0.02618), f32(0.04362), f32(0.05234), f32(0.08716)

do
local function pistol_penalty(W)
	local S = W.s
	if band(W.P.buttons, IN_ATTACK) == 0 and (S.soonest or 0) < W.t then
		S.pen = clamp(f32((S.pen or 0) - f32(tick())), 0, 1.5)
		nv(W, "m_flAccuracyPenalty", S.pen, true)
	end
end
local function pistol_dryfire(W)
	local S = W.s
	wsound(W, "empty")
	send(W, "ACT_VM_DRYFIRE")
	S.soonest = W.t + 0.2
	nv(W, "m_flSoonestPrimaryAttack", S.soonest, true)
	S.np = W.t + cur_dur(W)
end
CL.weapon_pistol = {
	fires_uw = true,
	init = function(W) W.s.soonest = W.s.created W.s.last = 0 W.s.pen = 0 W.s.nshots = 0 nv(W, "m_flSoonestPrimaryAttack", W.s.soonest, true) end,
	rate = function() return 0.5 end,
	spread = function(W)
		local ramp = clamp(f32((W.s.pen or 0) / 1.5), 0, 1)
		local c = f32(C1 + f32(f32(C6 - C1) * ramp))
		return { c, c }
	end,
	pact = function(W) local n = W.s.nshots or 0 return recoil_act(n, 1, 2, 3) end,
	kick = function(W)
		local x = shared_float("pistolpax", 0.25, 0.5)
		local y = shared_float("pistolpay", -0.6, 0.6)
		view_punch(W.ply, x, y, 0)
	end,
	pre = pistol_penalty,
	busy = pistol_penalty,
	post = function(W)
		local S, t = W.s, W.t
		mg_post(W)
		if S.inReload then return end
		local b = W.P.buttons
		if band(b, IN_ATTACK2) ~= 0 then
			S.last = t + 0.1
			S.soonest = t + 0.1
			S.np = t + 0.1
			nv(W, "m_flLastAttackTime", S.last, true)
			nv(W, "m_flSoonestPrimaryAttack", S.soonest, true)
		end
		if band(b, IN_ATTACK) == 0 and S.soonest < t then
			local x = t - f32(0.1)
			if x < S.np then S.np = x end
		elseif band(b, IN_ATTACK) ~= 0 and S.np < t and W.clip1 <= 0 then
			pistol_dryfire(W)
		end
	end,
	primary = function(W)
		local S, t = W.s, W.t
		if (t - (S.last or 0)) > 0.5 then S.nshots = 0 else S.nshots = (S.nshots or 0) + 1 end
		nv(W, "m_nNumShotsFired", S.nshots)
		S.last = t
		nv(W, "m_flLastAttackTime", S.last, true)
		S.soonest = t + 0.1
		nv(W, "m_flSoonestPrimaryAttack", S.soonest, true)
		view_punch_reset(W.ply, 0)
		mg_primary(W)
		S.pen = f32((S.pen or 0) + f32(0.2))
		nv(W, "m_flAccuracyPenalty", S.pen, true)
	end,
	reload = function(W)
		local ok = default_reload(W, W.D.clip1, W.D.clip2, "ACT_VM_RELOAD")
		if ok then
			wsound(W, "reload")
			W.s.pen = 0
			nv(W, "m_flAccuracyPenalty", 0, true)
		end
		return ok
	end,
	deploy = mg_deploy,
}

end
do
local function smg_grenade(W)
	local ply = W.ply
	local src = ply:GetShootPos()
	local a = ply:EyeAngles()
	local P = W.P
	local dir = Angle(a.p + P.pa[1], a.y + P.pa[2], a.r + P.pa[3]):Forward()
	local g = ents.Create("grenade_ar2")
	if not IsValid(g) then return end
	g:SetModel("models/Weapons/ar2_grenade.mdl")
	g:SetPos(src)
	g:SetAngles(Angle(0, 0, 0))
	g:SetOwner(ply)
	g:Spawn()
	g:SetMoveType(MOVETYPE_FLYGRAVITY or 5)
	__lemni_hl2_proj_add(g, { kind = "ar2grenade", vel = dir * 1000, ply = ply, grav = 400 / 600, dmg = 100, radius = 250, die = W.t + 10, born = W.t })
end
CL.weapon_smg1 = {
	rate = function() return f32(0.075) end,
	spread = function() return { C5, C5 } end,
	pact = function(W) return recoil_act(W.s.shots or 0, 2, 3, 3) end,
	kick = function(W) mg_kick(W, 0.5, 1.0, W.s.fireDur, 2.0) end,
	post = mg_post,
	primary = mg_primary,
	deploy = mg_deploy,
	reload = function(W)
		local cache = W.s.ns
		local ok = default_reload(W, W.D.clip1, W.D.clip2, "ACT_VM_RELOAD")
		if ok then
			W.s.ns = cache
			set_na(W, cache)
			wsound(W, "reload")
		end
		return ok
	end,
	secondary = function(W)
		local S, t, ply = W.s, W.t, W.ply
		if count(W, W.a2) <= 0 or ply:WaterLevel() == 3 then
			send(W, "ACT_VM_DRYFIRE")
			wsound(W, "empty")
			S.ns = t + 0.5
			S.nextEmpty = S.ns
			return
		end
		if S.inReload then S.inReload = false end
		wsound(W, "double_shot")
		smg_grenade(W)
		send(W, "ACT_VM_SECONDARYATTACK")
		ply:SetAnimation(PLAYER_ATTACK1_)
		take(W, 1, W.a2)
		S.np = t + 0.5
		S.ns = t + 1.0
		S.nextEmpty = t + 1.0
	end,
}

end
do
local function combine_ball(W, src, vel)
	local b = ents.Create("prop_combine_ball")
	if not IsValid(b) then return end
	b:SetModel("models/effects/combineball.mdl")
	b:SetPos(src)
	b:SetOwner(W.ply)
	b:Spawn()
	local i = IDX[b]
	if i then
		E.setint(i, "prop:m_bEmit", 1)
		E.setnum(i, "prop:m_flRadius", 10)
		E.setint(i, "prop:m_bHeld", 0)
		E.setint(i, "prop:m_bLaunched", 1)
	end
	b:EmitSound("NPC_CombineBall.Launch")
	__lemni_hl2_proj_add(b, { kind = "cball", vel = vel, ply = W.ply, die = W.t + 4, bounces = 0 })
end
local function ar2_delayed(W)
	local S, t, ply = W.s, W.t, W.ply
	S.shotDelayed = false
	send(W, "ACT_VM_SECONDARYATTACK")
	S.ns = t + cur_dur(W)
	set_na(W, S.ns)
	ply:MuzzleFlash()
	wsound(W, "double_shot")
	local src = ply:GetShootPos()
	combine_ball(W, src, aim(W) * 1000)
	if ply.ScreenFade then ply:ScreenFade(SCREENFADE and SCREENFADE.IN or 1, Color(255, 255, 255, 64), 0.1, 0) end
	view_punch(ply, shared_int("ar2pax", -8, -12), shared_int("ar2pay", 1, 2), 0)
	take(W, 1, W.a2)
	S.np = t + 1.0
	S.ns = t + 1.0
	S.nextEmpty = S.ns
end
CL.weapon_ar2 = {
	tracer = "AR2Tracer",
	impact = function(tr, others)
		if not tr.Hit or tr.HitSky then return end
		local ed = EffectData()
		ed:SetOrigin(tr.HitPos + tr.HitNormal)
		ed:SetNormal(tr.HitNormal)
		util.Effect("AR2Impact", ed, true, others)
	end,
	rate = function() return f32(0.1) end,
	spread = function() return { C3, C3 } end,
	pact = function(W) return recoil_act(W.s.shots or 0, 2, 3, 4) end,
	kick = function(W) mg_kick(W, 0.5, 8.0, W.s.fireDur, 5.0) end,
	primary = mg_primary,
	post = function(W)
		if W.s.shotDelayed and W.t > (W.s.delayedFire or 0) then ar2_delayed(W) end
		mg_post(W)
	end,
	secondary = function(W)
		local S, t, ply = W.s, W.t, W.ply
		if S.shotDelayed then return end
		if count(W, W.a2) <= 0 or ply:WaterLevel() == 3 then
			send(W, "ACT_VM_DRYFIRE")
			wsound(W, "empty")
			S.ns = t + 0.5
			S.nextEmpty = S.ns
			return
		end
		S.shotDelayed = true
		S.delayedFire = t + 0.5
		S.np, S.ns, S.nextEmpty = S.delayedFire, S.delayedFire, S.delayedFire
		send(W, "ACT_VM_FIDGET")
		wsound(W, "special1")
	end,
	can_holster = function(W) return not W.s.shotDelayed end,
	deploy = function(W) W.s.shotDelayed = false W.s.delayedFire = 0 return mg_deploy(W) end,
	reload = function(W) if W.s.shotDelayed then return false end return default_reload(W, W.D.clip1, W.D.clip2, "ACT_VM_RELOAD") end,
}

end
CL.weapon_357 = {
	primary = function(W)
		local S, t, ply = W.s, W.t, W.ply
		if W.clip1 <= 0 then
			if not S.fireOnEmpty then reload(W) else wsound(W, "empty") S.np = 0.15 end
			return
		end
		wsound(W, "single_shot")
		ply:MuzzleFlash()
		send(W, "ACT_VM_PRIMARYATTACK")
		ply:SetAnimation(PLAYER_ATTACK1_)
		S.np = t + f32(0.75)
		S.ns = t + f32(0.75)
		W.clip1 = W.clip1 - 1
		local src, dir = ply:GetShootPos(), aim(W)
		fire_bullets(W, 1, src, dir, { 0, 0 }, 4)
		view_punch(ply, -8, shared_float("357Punch", -2, 2), 0)
	end,
}

do
local function shotgun_body(W, v) if W.e.SetBodygroup then W.e:SetBodygroup(1, v) end end
local function sg_net(W)
	local S = W.s
	nv(W, "m_bNeedPump", S.needPump == true)
	nv(W, "m_bDelayedFire1", S.df1 == true)
	nv(W, "m_bDelayedFire2", S.df2 == true)
	nv(W, "m_bDelayedReload", S.dreload == true)
end
local function sg_start_reload(W)
	local S = W.s
	if S.needPump then return false end
	if count(W, W.a1) <= 0 then return false end
	if W.clip1 >= W.D.clip1 then return false end
	if min(1, count(W, W.a1)) <= 0 then return false end
	send(W, "ACT_SHOTGUN_RELOAD_START")
	shotgun_body(W, 0)
	set_na(W, W.t)
	S.np = W.t + cur_dur(W)
	S.inReload = true
	return true
end
local function sg_fill(W)
	if count(W, W.a1) > 0 and W.clip1 < W.D.clip1 then
		W.clip1 = W.clip1 + 1
		take(W, 1, W.a1)
	end
end
local function sg_reload(W)
	if count(W, W.a1) <= 0 then return false end
	if W.clip1 >= W.D.clip1 then return false end
	if min(1, count(W, W.a1)) <= 0 then return false end
	sg_fill(W)
	wsound(W, "reload")
	send(W, "ACT_VM_RELOAD")
	set_na(W, W.t)
	W.s.np = W.t + cur_dur(W)
	return true
end
local function sg_finish(W)
	shotgun_body(W, 1)
	W.s.inReload = false
	send(W, "ACT_SHOTGUN_RELOAD_FINISH")
	set_na(W, W.t)
	W.s.np = W.t + cur_dur(W)
end
local function sg_pump(W)
	local S = W.s
	S.needPump = false
	if S.dreload then
		S.dreload = false
		sg_start_reload(W)
	end
	wsound(W, "special1")
	send(W, "ACT_SHOTGUN_PUMP")
	set_na(W, W.t + cur_dur(W))
	S.np = W.t + cur_dur(W)
end
local function sg_dry(W)
	wsound(W, "empty")
	send(W, "ACT_VM_DRYFIRE")
	W.s.np = W.t + cur_dur(W)
end
local function sg_primary(W)
	local S, t, ply = W.s, W.t, W.ply
	wsound(W, "single_shot")
	ply:MuzzleFlash()
	send(W, "ACT_VM_PRIMARYATTACK")
	S.np = t + cur_dur(W)
	W.clip1 = W.clip1 - 1
	ply:SetAnimation(PLAYER_ATTACK1_)
	fire_bullets(W, 7, ply:GetShootPos(), aim(W), { C10, C10 }, 4)
	view_punch(ply, shared_float("shotgunpax", -2, -1), shared_float("shotgunpay", -2, 2), 0)
	S.needPump = true
end
local function sg_secondary(W)
	local S, t, ply = W.s, W.t, W.ply
	W.P.buttons = band(W.P.buttons, bnot(IN_ATTACK2))
	wsound(W, "double_shot")
	ply:MuzzleFlash()
	send(W, "ACT_VM_SECONDARYATTACK")
	S.np = t + cur_dur(W)
	W.clip1 = W.clip1 - 2
	ply:SetAnimation(PLAYER_ATTACK1_)
	fire_bullets(W, 12, ply:GetShootPos(), aim(W), { C10, C10 }, 4)
	view_punch(ply, shared_float("shotgunsax", -5, 5), 0, 0)
	S.needPump = true
end
CL.weapon_shotgun = {
	singly = true,
	reload = function(W)
		if not W.s.inReload then return sg_start_reload(W) end
		return sg_reload(W)
	end,
	post = function(W)
		local S, t, ply, P = W.s, W.t, W.ply, W.P
		local function done() sg_net(W) end
		if S.needPump and band(P.buttons, IN_RELOAD) ~= 0 then S.dreload = true end
		if S.inReload then
			if band(P.buttons, IN_ATTACK) ~= 0 and W.clip1 >= 1 and not S.needPump then
				S.inReload = false
				S.needPump = false
				S.df1 = true
			elseif band(P.buttons, IN_ATTACK2) ~= 0 and W.clip1 >= 2 and not S.needPump then
				S.inReload = false
				S.needPump = false
				S.df2 = true
			elseif S.np <= t then
				if count(W, W.a1) <= 0 then sg_finish(W) return done() end
				if W.clip1 < W.D.clip1 then sg_reload(W) return done() end
				sg_finish(W)
				return done()
			end
		else
			shotgun_body(W, 1)
		end
		if S.needPump and S.np <= t then
			sg_pump(W)
			return done()
		end
		if (S.df2 or band(P.buttons, IN_ATTACK2) ~= 0) and S.np <= t then
			S.df2 = false
			if W.clip1 <= 1 then
				if W.clip1 == 1 then sg_primary(W)
				elseif count(W, W.a1) == 0 then sg_dry(W)
				else sg_start_reload(W) end
			elseif ply:WaterLevel() == 3 then
				wsound(W, "empty")
				S.np = t + 0.2
				return done()
			else
				if band(P.pressed, IN_ATTACK) ~= 0 then S.np = t end
				sg_secondary(W)
			end
		elseif (S.df1 or band(P.buttons, IN_ATTACK) ~= 0) and S.np <= t then
			S.df1 = false
			if W.clip1 <= 0 then
				if count(W, W.a1) == 0 then sg_dry(W) else sg_start_reload(W) end
			elseif ply:WaterLevel() == 3 then
				wsound(W, "empty")
				S.np = t + 0.2
				return done()
			else
				if band(P.pressed, IN_ATTACK) ~= 0 then S.np = t end
				sg_primary(W)
			end
		end
		if band(P.buttons, IN_RELOAD) ~= 0 and not S.inReload then
			sg_start_reload(W)
		else
			S.fireOnEmpty = false
			if not has_any(W) and S.np < t then
				if band(W.D.flags, 4) == 0 and switch_best(W) then
					S.np = t + 0.3
					return done()
				end
			else
				if W.clip1 <= 0 and band(W.D.flags, 2) == 0 and S.np < t then
					if sg_start_reload(W) then return done() end
				end
			end
			weapon_idle(W)
		end
		done()
	end,
	holster_frame = function(W)
		local S = W.s
		if (W.t - (S.holsterTime or 0)) > auto_reload_time() then
			S.holsterTime = W.t
			if W.clip1 == W.D.clip1 then return end
			local fill = min(W.D.clip1 - W.clip1, count(W, W.a1))
			take(W, fill, W.a1)
			W.clip1 = W.clip1 + fill
		end
	end,
}

end
do
local function xbow_skin(W, n)
	local vm = W.ply:GetViewModel(0)
	if IsValid(vm) and IDX[vm] then E.setint(IDX[vm], "prop:m_nSkin", n) end
end
local function xbow_zoom(W)
	local ply, S = W.ply, W.s
	local i = IDX[ply]
	if not i then return end
	local function setfov(fov, rate)
		if fov == 0 then E.setint(i, "handle:m_hZoomOwner", -1) else E.setint(i, "handle:m_hZoomOwner", W.i) end
		local cur = E.get(i, "prop:m_iFOV") or 0
		E.setnum(i, "prop:m_iFOVStart", (cur ~= 0 and cur) or (E.get(i, "prop:m_iDefaultFOV") or 75))
		E.setnum(i, "prop:m_flFOVTime", W.t)
		E.setnum(i, "prop:m_iFOV", fov)
		E.setnum(i, "prop:m_flFOVRate", rate)
		return true
	end
	if S.zoom then
		if setfov(0, 0.2) then S.zoom = false end
	else
		if setfov(20, 0.1) then S.zoom = true end
	end
	nv(W, "m_bInZoom", S.zoom == true)
end
local function xbow_check_zoom(W) if band(W.P.pressed, IN_ATTACK2) ~= 0 then xbow_zoom(W) end end
local function xbow_charger(W, st)
	local S = W.s
	if S.charge == st then return end
	S.charge = st
	if st == "load" then
		wsound(W, "special1", true)
		xbow_skin(W, 1)
	elseif st == "discharge" or st == "off" then
		xbow_skin(W, 0)
	end
end
local function xbow_bolt(W, src, ang, vel)
	local b = ents.Create("crossbow_bolt")
	if not IsValid(b) then return end
	b:SetModel("models/crossbow_bolt.mdl")
	b:SetPos(src)
	b:SetAngles(ang)
	b:SetOwner(W.ply)
	b:Spawn()
	__lemni_hl2_proj_add(b, { kind = "bolt", vel = vel, ply = W.ply, dmg = W.D.damage > 0 and W.D.damage or 100, grav = 0.05, die = W.t + 10 })
end
local function xbow_fire(W)
	local S, t, ply = W.s, W.t, W.ply
	if W.clip1 <= 0 then
		if not S.fireOnEmpty then reload(W) else wsound(W, "empty") S.np = 0.15 end
		return
	end
	local dir = aim(W)
	local src = ply:GetShootPos()
	xbow_bolt(W, src, dir:Angle(), dir * (ply:WaterLevel() == 3 and 1500 or 3500))
	W.clip1 = W.clip1 - 1
	view_punch(ply, -2, 0, 0)
	wsound(W, "single_shot")
	wsound(W, "special2")
	send(W, "ACT_VM_PRIMARYATTACK")
	S.np = t + f32(0.75)
	S.ns = t + f32(0.75)
	xbow_skin(W, 1)
	local vm = ply:GetViewModel(0)
	if IsValid(vm) then
		local ed = EffectData()
		ed:SetEntity(vm)
		ed:SetAttachment(1)
		util.Effect("CrossbowLoad", ed, true, others_filter(ply))
	end
	xbow_charger(W, "discharge")
end
CL.weapon_crossbow = {
	singly = true,
	fires_uw = true,
	anim_filter = function(W, name)
		if name == "ACT_VM_IDLE" and W.clip1 <= 0 then return "ACT_VM_FIDGET" end
		return name
	end,
	busy = xbow_check_zoom,
	post = function(W)
		xbow_check_zoom(W)
		if W.s.mustReload and idle_elapsed(W) then reload(W) end
		base_post(W)
		nv(W, "m_bMustReload", W.s.mustReload == true)
	end,
	primary = function(W)
		xbow_fire(W)
		W.s.mustReload = true
		local m = model_of(W)
		local a = act("ACT_VM_PRIMARYATTACK")
		local s = m and a >= 0 and m.sequences[a + 1]
		W.s.idle = W.t + (s and s.duration or 0.1)
		nv(W, "m_bMustReload", true)
	end,
	reload = function(W)
		if default_reload(W, W.D.clip1, W.D.clip2, "ACT_VM_RELOAD") then
			W.s.mustReload = false
			nv(W, "m_bMustReload", false)
			return true
		end
		return false
	end,
	deploy = function(W)
		if W.clip1 <= 0 then return default_deploy(W, "ACT_CROSSBOW_DRAW_UNLOADED") end
		xbow_skin(W, 1)
		return hl2mp_deploy(W)
	end,
	holster = function(W, to)
		if W.s.zoom then xbow_zoom(W) end
		xbow_charger(W, "off")
		return hl2mp_holster(W, to)
	end,
	event = function(W, id)
		if id == 3005 then xbow_charger(W, "load")
		elseif id == 3013 then xbow_charger(W, "charge")
		elseif id == 3016 then xbow_charger(W, "ready") end
	end,
}

end
local rpg_missile_died
do
local function rpg_laser(W)
	local S, ply = W.s, W.ply
	if not S.guiding or S.hideGuiding then
		if IsValid(S.dot) then E.setint(IDX[S.dot], "prop:m_bIsOn", 0) end
		return
	end
	local src = ply:GetShootPos()
	local fwd = eye_vectors(ply)
	local tr = util.TraceLine({ start = src, endpos = src + fwd * MAX_TRACE, filter = ply, mask = band(MASK_SHOT_, bnot(2)) })
	S.laserPos = tr.HitPos
	E.setvec(W.i, "prop:m_vecLaserDot", tr.HitPos.x, tr.HitPos.y, tr.HitPos.z)
	if IsValid(S.dot) then
		S.dot:SetPos(tr.HitPos)
		E.setint(IDX[S.dot], "prop:m_bIsOn", 1)
	end
end
local function rpg_create_dot(W)
	local S = W.s
	if IsValid(S.dot) then return end
	if count(W, W.a1) <= 0 then return end
	local d = ents.Create("env_laserdot")
	if IsValid(d) then
		d:SetPos(W.ply:GetShootPos())
		d:SetOwner(W.ply)
		d:Spawn()
		S.dot = d
	end
end
local function rpg_start_guiding(W)
	local S = W.s
	if S.hideGuiding then return end
	S.guiding = true
	nv(W, "m_bGuiding", true)
	wsound(W, "special1")
	rpg_create_dot(W)
end
local function rpg_stop_guiding(W)
	local S = W.s
	local was = S.guiding or IsValid(S.dot)
	S.guiding = false
	nv(W, "m_bGuiding", false)
	if was then wsound(W, "special2") end
	if IsValid(S.dot) then S.dot:Remove() end
	S.dot = nil
end
local function rpg_suppress(W, st)
	local S = W.s
	S.hideGuiding = st
	nv(W, "m_bHideGuiding", st)
	if not IsValid(S.dot) then
		rpg_start_guiding(W)
		if not IsValid(S.dot) then return end
	end
	E.setint(IDX[S.dot], "prop:m_bIsOn", st and 0 or 1)
end
local function rpg_reload(W)
	if count(W, W.a1) <= 0 then return false end
	wsound(W, "reload")
	send(W, "ACT_VM_RELOAD")
	return true
end
CL.weapon_rpg = {
	singly = true,
	has_any = function(W) if IsValid(W.s.missile) then return true end end,
	lower_check = function(W) if not has_any(W) then return true end end,
	init = function(W) nv(W, "m_bInitialStateUpdate", false) end,
	primary = function(W)
		local S, t, ply = W.s, W.t, W.ply
		if IsValid(S.missile) then return end
		if S.act == "ACT_VM_RELOAD" then return end
		S.np = t + 0.5
		local f, r, u = eye_vectors(ply)
		local muzzle = ply:GetShootPos() + f * 12 + r * 6 + u * -3
		local m = ents.Create("rpg_missile")
		if IsValid(m) then
			m:SetModel("models/weapons/w_missile_launch.mdl")
			m:SetPos(muzzle)
			m:SetAngles(f:Angle())
			m:SetOwner(ply)
			m:Spawn()
			local eye = ply:EyePos()
			local tr = util.TraceLine({ start = eye, endpos = eye + f * 128, filter = W.e, mask = MASK_SHOT_ })
			local grace = tr.Fraction == 1 and 0.3 or 0
			S.missile = m
			nvh(W, "m_hMissile", m)
			__lemni_hl2_proj_add(m, { kind = "missile", vel = f * 300 + Vector(0, 0, 128), ply = ply, weapon = W.e, dmg = W.D.damage > 0 and W.D.damage or 150, ignite = t + 0.3, grace = t + grace, die = t + 20 })
		end
		take(W, 1, W.a1)
		send(W, "ACT_VM_PRIMARYATTACK")
		wsound(W, "single_shot")
		ply:SetAnimation(PLAYER_ATTACK1_)
	end,
	post = function(W)
		local S = W.s
		base_post(W)
		if S.initUpdate and S.act ~= "ACT_VM_DRAW" then
			rpg_start_guiding(W)
			S.initUpdate = false
			nv(W, "m_bInitialStateUpdate", false)
		end
		if S.ideal == "ACT_VM_IDLE_LOWERED" then rpg_suppress(W, true) else rpg_suppress(W, false) end
		rpg_laser(W)
		if count(W, W.a1) <= 0 and not IsValid(S.missile) then rpg_stop_guiding(W) end
	end,
	reload = rpg_reload,
	deploy = function(W)
		W.s.initUpdate = true
		nv(W, "m_bInitialStateUpdate", true)
		return hl2mp_deploy(W)
	end,
	can_holster = function(W) return not IsValid(W.s.missile) end,
	holster = function(W, to)
		rpg_stop_guiding(W)
		return hl2mp_holster(W, to)
	end,
}
rpg_missile_died = function(ply, w)
	if not IsValid(w) or not IsValid(ply) then return end
	local W, own = enter(ply, w)
	W.s.missile = nil
	nvh(W, "m_hMissile", nil)
	if W.s.act ~= "ACT_VM_RELOAD" and ply:GetActiveWeapon() == w then rpg_reload(W) end
	leave(W, own)
end

end
do
local function frag_net(W)
	local S = W.s
	nv(W, "m_bRedraw", S.redraw == true)
	nv(W, "m_fDrawbackFinished", S.drawback == true)
	nv(W, "m_AttackPaused", S.paused or 0)
end
local function check_throw_pos(ply, eye, src)
	local tr = util.TraceHull({ start = eye, endpos = src, mins = Vector(-6, -6, -6), maxs = Vector(6, 6, 6), filter = ply, mask = 33636363 })
	if tr.Hit then return tr.HitPos end
	return src
end
local function frag_create(W, src, ang, vel, angvel)
	local g = ents.Create("npc_grenade_frag")
	if not IsValid(g) then return end
	g:SetModel("models/weapons/w_grenade.mdl")
	g:SetPos(src)
	g:SetAngles(ang)
	g:SetOwner(W.ply)
	g:Spawn()
	if g.PhysicsInit then g:PhysicsInit(SOLID_VPHYSICS or 6) end
	local ph = g:GetPhysicsObject()
	if IsValid(ph) then
		ph:Wake()
		ph:SetVelocity(vel)
		ph:AddAngleVelocity(angvel)
	end
	__lemni_hl2_proj_add(g, { kind = "frag", ply = W.ply, weapon = W.e, fuse = W.t + 2.5, dmg = W.D.damage > 0 and W.D.damage or 150, radius = 250, phys = true })
end
local function frag_throw(W)
	local ply = W.ply
	local eye = ply:EyePos()
	local f, r = eye_vectors(ply)
	local src = check_throw_pos(ply, eye, eye + f * 18 + r * 8)
	f.z = f.z + 0.1
	frag_create(W, src, Angle(0, 0, 0), ply:GetVelocity() + f * 1200, Vector(600, math.random(-1200, 1200), 0))
	W.s.redraw = true
	wsound(W, "single_shot")
	ply:SetAnimation(PLAYER_ATTACK1_)
end
local function frag_lob(W)
	local ply = W.ply
	local eye = ply:EyePos()
	local f, r = eye_vectors(ply)
	local src = check_throw_pos(ply, eye, eye + f * 18 + r * 8 + Vector(0, 0, -8))
	frag_create(W, src, Angle(0, 0, 0), ply:GetVelocity() + f * 350 + Vector(0, 0, 50), Vector(200, math.random(-600, 600), 0))
	wsound(W, "double_shot")
	ply:SetAnimation(PLAYER_ATTACK1_)
	W.s.redraw = true
end
local function frag_roll(W)
	local ply = W.ply
	local mn, mx = ply:OBBMins(), ply:OBBMaxs()
	local base = ply:GetPos()
	local src = Vector(base.x + (mn.x + mx.x) * 0.5, base.y + (mn.y + mx.y) * 0.5, base.z + mn.z + 4)
	local a = ply:GetAngles()
	local facing = Angle(0, a.y, 0):Forward()
	local tr = util.TraceLine({ start = src, endpos = src - Vector(0, 0, 16), filter = ply, mask = 33636363 })
	if tr.Fraction ~= 1 then
		local n = tr.HitNormal
		local tangent = facing:Cross(n)
		facing = n:Cross(tangent)
	end
	src = src + facing * 18
	src = check_throw_pos(ply, ply:WorldSpaceCenter(), src)
	frag_create(W, src, Angle(0, a.y, -90), ply:GetVelocity() + facing * 700, Vector(0, 0, 720))
	wsound(W, "special1")
	ply:SetAnimation(PLAYER_ATTACK1_)
	W.s.redraw = true
end
local function frag_reload(W)
	local S, t = W.s, W.t
	if not has_primary(W) then return false end
	if S.redraw and S.np <= t and S.ns <= t then
		send(W, "ACT_VM_DRAW")
		S.np = t + cur_dur(W)
		S.ns = t + cur_dur(W)
		S.idle = t + cur_dur(W)
		S.redraw = false
	end
	return true
end
CL.weapon_frag = {
	reload = frag_reload,
	primary = function(W)
		local S = W.s
		if S.redraw then return end
		S.paused = 1
		send(W, "ACT_VM_PULLBACK_HIGH")
		S.idle = FLT_MAX
		S.np = FLT_MAX
		if not has_primary(W) then switch_best(W) end
		frag_net(W)
	end,
	secondary = function(W)
		local S = W.s
		if S.redraw then return end
		if not has_primary(W) then return end
		S.paused = 2
		send(W, "ACT_VM_PULLBACK_LOW")
		S.idle = FLT_MAX
		S.ns = FLT_MAX
		if not has_primary(W) then switch_best(W) end
		frag_net(W)
	end,
	post = function(W)
		local S, P = W.s, W.P
		if S.drawback then
			if S.paused == 1 then
				if band(P.buttons, IN_ATTACK) == 0 then
					send(W, "ACT_VM_THROW")
					S.drawback = false
				end
			elseif S.paused == 2 then
				if band(P.buttons, IN_ATTACK2) == 0 then
					if band(P.buttons, IN_DUCK) ~= 0 then send(W, "ACT_VM_SECONDARYATTACK") else send(W, "ACT_VM_HAULBACK") end
					S.drawback = false
				end
			end
		end
		base_post(W)
		if IsValid(W.e) and W.ply:GetActiveWeapon() == W.e and S.redraw and vm_finished(W) then frag_reload(W) end
		frag_net(W)
	end,
	deploy = function(W) W.s.redraw = false W.s.drawback = false frag_net(W) return hl2mp_deploy(W) end,
	holster = function(W, to) W.s.redraw = false W.s.drawback = false frag_net(W) return hl2mp_holster(W, to) end,
	event = function(W, id)
		local S = W.s
		local threw = false
		if id == 3900 then S.drawback = true
		elseif id == 3005 then frag_throw(W) take(W, 1, W.a1) threw = true
		elseif id == 3013 then frag_roll(W) take(W, 1, W.a1) threw = true
		elseif id == 3016 then frag_lob(W) take(W, 1, W.a1) threw = true end
		if threw then
			S.np = W.t + 0.5
			S.ns = W.t + 0.5
			S.idle = FLT_MAX
		end
		frag_net(W)
	end,
}

end
do
local function bb_net(W)
	nv(W, "m_bRedraw", W.s.redraw == true)
	nv(W, "m_bDrawBackFinished", W.s.drawback == true)
end
local function bb_reload(W)
	local S, t = W.s, W.t
	if S.redraw and S.np <= t then
		send(W, "ACT_VM_DRAW")
		S.np = t + cur_dur(W)
		S.redraw = false
	end
	return true
end
local function bb_throw(W)
	local ply = W.ply
	local f, r = eye_vectors(ply)
	local src = ply:EyePos() + f * 18 + r * 12
	local g = ents.Create("npc_grenade_bugbait")
	if IsValid(g) then
		g:SetModel("models/weapons/w_bugbait.mdl")
		g:SetPos(src)
		g:SetOwner(ply)
		g:Spawn()
		local eye = ply:EyePos()
		local tr = util.TraceLine({ start = eye, endpos = eye + f * 128, filter = W.e, mask = MASK_SHOT_ })
		__lemni_hl2_proj_add(g, { kind = "bugbait", vel = ply:GetVelocity() + f * 1000, ply = ply, grav = 1, die = W.t + 10, grace = W.t + (tr.Fraction == 1 and 0.1 or 0) })
	end
	W.s.redraw = true
end
CL.weapon_bugbait = {
	reload = bb_reload,
	primary = function(W)
		local S = W.s
		if S.redraw then return end
		send(W, "ACT_VM_HAULBACK")
		S.idle = FLT_MAX
		S.np = FLT_MAX
	end,
	secondary = function(W)
		esound(W.ply, "Weapon_Bugbait.Splat")
		send(W, "ACT_VM_SECONDARYATTACK")
		W.s.ns = W.t + cur_dur(W)
	end,
	post = function(W)
		local S, P, t = W.s, W.P, W.t
		if S.drawback then
			if band(P.buttons, IN_ATTACK) == 0 then
				send(W, "ACT_VM_THROW")
				S.np = t + cur_dur(W)
				S.drawback = false
			end
		else
			if band(P.buttons, IN_ATTACK) ~= 0 and S.np < t then CL.weapon_bugbait.primary(W)
			elseif band(P.buttons, IN_ATTACK2) ~= 0 and S.ns < t then CL.weapon_bugbait.secondary(W) end
		end
		if S.redraw and vm_finished(W) then bb_reload(W) end
		weapon_idle(W)
		bb_net(W)
	end,
	deploy = function(W) W.s.redraw = false W.s.drawback = false bb_net(W) return hl2mp_deploy(W) end,
	holster = function(W, to) W.s.redraw = false W.s.drawback = false bb_net(W) return hl2mp_holster(W, to) end,
	event = function(W, id)
		if id == 3900 then W.s.drawback = true
		elseif id == 3005 then bb_throw(W) end
		bb_net(W)
	end,
}

end
do
local BMINS, BMAXS = Vector(-16, -16, -16), Vector(16, 16, 16)
local function bludgeon_choose(tr, ply)
	local src = tr.StartPos
	local hullend = src + (tr.HitPos - src) * 2
	local tmp = util.TraceLine({ start = src, endpos = hullend, filter = ply, mask = MASK_SHOT_HULL_ })
	if tmp.Fraction == 1 then
		local best, dist = nil, 1e6
		local mm = { BMINS, BMAXS }
		for i = 1, 2 do
			for j = 1, 2 do
				for k = 1, 2 do
					local e = Vector(hullend.x + mm[i].x, hullend.y + mm[j].y, hullend.z + mm[k].z)
					local t2 = util.TraceLine({ start = src, endpos = e, filter = ply, mask = MASK_SHOT_HULL_ })
					if t2.Fraction < 1 then
						local d = (t2.HitPos - src):Length()
						if d < dist then best, dist = t2, d end
					end
				end
			end
		end
		if best then return best end
		return tr
	end
	return tmp
end
local function bludgeon_hit(W, tr, others)
	local ply = W.ply
	local ent = tr.Entity
	if tr.Hit and (IsValid(ent) or tr.HitWorld) then
		local dir = eye_vectors(ply)
		if IsValid(ent) then
			local dmg = W.C.damage or 25
			local d = __lemni_newdmg()
			d:SetDamage(dmg)
			d:SetAttacker(ply)
			d:SetInflictor(ply)
			d:SetDamageType(DMG_CLUB_)
			d:SetDamagePosition(tr.HitPos)
			d:SetDamageForce(dir * dmg * 300)
			ent:TakeDamageInfo(d)
			local ph = ent:GetPhysicsObject()
			if IsValid(ph) and not ent:IsPlayer() then ph:ApplyForceOffset(dir * dmg * 300 * 0.5, tr.HitPos) end
		end
		if W.C.fleshy then wsound(W, "melee_hit") end
	end
	if W.C.impact_fx then W.C.impact_fx(W, tr, others) else impact_effect(tr, DMG_CLUB_, others) end
end
local function swing(W, sec)
	local ply, S, t = W.ply, W.s, W.t
	local src = ply:GetShootPos()
	local fwd = eye_vectors(ply)
	local range = W.C.range or 75
	local fin = src + fwd * range
	local tr = util.TraceLine({ start = src, endpos = fin, filter = ply, mask = MASK_SHOT_HULL_ })
	local hitact = "ACT_VM_HITCENTER"
	local hit = tr.Fraction < 1
	if not hit then
		fin = fin - fwd * (1.732 * 16)
		tr = util.TraceHull({ start = src, endpos = fin, mins = BMINS, maxs = BMAXS, filter = ply, mask = MASK_SHOT_HULL_ })
		if tr.Fraction < 1 and (IsValid(tr.Entity) or tr.HitWorld) then
			local tp = IsValid(tr.Entity) and tr.Entity:GetPos() or Vector(0, 0, 0)
			local to = tp - src
			to:Normalize()
			if to:Dot(fwd) < 0.70721 then
				hit = false
			else
				tr = bludgeon_choose(tr, ply)
				hit = tr.Fraction < 1
			end
		else
			hit = false
		end
	end
	wsound(W, "single_shot")
	local others = others_filter(ply)
	if not hit then
		hitact = sec and "ACT_VM_MISSCENTER2" or "ACT_VM_MISSCENTER"
	else
		bludgeon_hit(W, tr, others)
	end
	send(W, hitact)
	ply:SetAnimation(PLAYER_ATTACK1_)
	S.np = t + W.C.rate
	S.ns = t + cur_dur(W)
end
local function lagcomp_swing(W)
	local ply = W.ply
	local i = IDX[ply]
	local comp = i and ply:IsPlayer() and not E.get(i, "lag:active") and E.get(i, "lag:hascmd")
	if comp then E.setnum(i, "lag:start", 1) end
	local ok, err = pcall(swing, W, false)
	if comp then E.setnum(i, "lag:finish", 0) end
	if not ok then error(err, 0) end
end

local function bludgeon_post(W)
	local P, S, t = W.P, W.s, W.t
	if band(P.buttons, IN_ATTACK) ~= 0 and S.np <= t then
		primary(W)
	elseif band(P.buttons, IN_ATTACK2) ~= 0 and S.ns <= t then
		secondary(W)
	else
		weapon_idle(W)
	end
end
CL.weapon_crowbar = {
	fires_uw = true,
	melee = true,
	range = 75,
	rate = f32(0.4),
	damage = 25,
	post = bludgeon_post,
	primary = function(W) lagcomp_swing(W) end,
	secondary = function() end,
}
local function stun_state(W, on)
	W.s.active = on
	nv(W, "m_bActive", on)
	if on then
		local ed = EffectData()
		ed:SetOrigin(W.ply:GetShootPos())
		util.Effect("Sparks", ed, true, others_filter(W.ply))
		esound(W.ply, "Weapon_StunStick.Activate")
	else
		esound(W.ply, "Weapon_StunStick.Deactivate")
	end
end
CL.weapon_stunstick = {
	fires_uw = true,
	melee = true,
	range = 75,
	rate = f32(0.8),
	damage = 40,
	fleshy = true,
	post = bludgeon_post,
	primary = function(W) lagcomp_swing(W) end,
	secondary = function() end,
	impact_fx = function(W, tr, others)
		if not tr.Hit or tr.HitSky then return end
		local ed = EffectData()
		ed:SetNormal(tr.HitNormal)
		ed:SetOrigin(tr.HitPos + tr.HitNormal * 4)
		util.Effect("StunstickImpact", ed, true, others)
		impact_effect(tr, DMG_CLUB_, others)
	end,
	deploy = function(W) stun_state(W, true) return hl2mp_deploy(W) end,
	holster = function(W, to)
		if not hl2mp_holster(W, to) then return false end
		stun_state(W, false)
		return true
	end,
}

end
local CHARGES = {}
do
local SLAM_TRIP, SLAM_THROW, SLAM_ATTACH = 0, 1, 2
local function slam_net(W)
	local S = W.s
	nv(W, "m_tSlamState", S.slam or SLAM_THROW)
	nv(W, "m_bDetonatorArmed", S.armed == true)
	nv(W, "m_bNeedDetonatorDraw", S.needDetDraw == true)
	nv(W, "m_bNeedDetonatorHolster", S.needDetHolster == true)
	nv(W, "m_bNeedReload", S.needReload == true)
	nv(W, "m_bClearReload", S.clearReload == true)
	nv(W, "m_bThrowSatchel", S.throwSatchel == true)
	nv(W, "m_bAttachSatchel", S.attachSatchel == true)
	nv(W, "m_bAttachTripmine", S.attachTrip == true)
end
local function slam_charges(ply, live)
	local out = {}
	for e, d in pairs(CHARGES) do
		if IsValid(e) and d.ply == ply and d.satchel and (not live or d.live) then out[#out + 1] = e else if not IsValid(e) then CHARGES[e] = nil end end
	end
	return out
end
local function slam_state(W, st) W.s.slam = st W.s.idle = W.t end
local function slam_can_attach(W)
	local ply = W.ply
	local src = ply:EyePos()
	local fwd = ply:EyeAngles():Forward()
	local tr = util.TraceLine({ start = src, endpos = src + fwd * 42, filter = ply, mask = MASK_SOLID_ })
	if tr.Fraction < 1 then
		local e = tr.Entity
		if IsValid(e) and (e:IsPlayer() or e:IsNPC()) then return false end
		return true
	end
	return false
end
local function slam_think(W)
	local S, t = W.s, W.t
	if (S.wallSwitch or 0) > t then return end
	if count(W, W.a1) > 0 then
		if slam_can_attach(W) then
			if S.slam == SLAM_THROW then
				slam_state(W, SLAM_TRIP)
				send(W, S.armed and "ACT_SLAM_THROW_TO_STICKWALL" or "ACT_SLAM_THROW_TO_TRIPMINE_ND")
				S.wallSwitch = t + cur_dur(W)
				S.needReload = false
			end
		else
			if S.slam == SLAM_TRIP then
				slam_state(W, SLAM_THROW)
				send(W, S.armed and "ACT_SLAM_STICKWALL_TO_THROW" or "ACT_SLAM_TRIPMINE_TO_THROW_ND")
				S.wallSwitch = t + cur_dur(W)
				S.needReload = false
			end
		end
	end
end
local function slam_detonate(W)
	for _, e in ipairs(slam_charges(W.ply, true)) do
		local d = CHARGES[e]
		d.detonate = W.t + 0.2
	end
	esound(W.ply, "Weapon_SLAM.SatchelDetonate", true)
	W.s.armed = false
end
local function slam_start_detonate(W)
	local S = W.s
	if S.act ~= "ACT_SLAM_DETONATOR_IDLE" and S.act ~= "ACT_SLAM_THROW_IDLE" then return end
	if S.needReload then send(W, "ACT_SLAM_DETONATOR_DETONATE")
	elseif S.slam == SLAM_ATTACH then send(W, "ACT_SLAM_STICKWALL_DETONATE")
	elseif S.slam == SLAM_THROW then send(W, "ACT_SLAM_THROW_DETONATE")
	else return end
	slam_detonate(W)
	S.np = W.t + cur_dur(W)
	S.ns = W.t + cur_dur(W)
end
local function slam_spawn(W, kind, pos, ang, vel)
	local e = ents.Create(kind)
	if not IsValid(e) then return end
	e:SetModel("models/weapons/w_slam.mdl")
	e:SetPos(pos)
	e:SetAngles(ang)
	e:SetOwner(W.ply)
	e:Spawn()
	if kind == "npc_satchel" then
		CHARGES[e] = { ply = W.ply, satchel = true, live = true }
		__lemni_hl2_proj_add(e, { kind = "satchel", vel = vel, ply = W.ply, grav = vel and 1 or nil, die = math.huge })
	else
		local fwd = ang:Up()
		CHARGES[e] = { ply = W.ply, trip = true }
		__lemni_hl2_proj_add(e, { kind = "tripmine", ply = W.ply, dir = fwd, arm = W.t + 2.0, die = math.huge })
		e:EmitSound("TripmineGrenade.Place")
	end
	return e
end
local function slam_trip_attach(W)
	local ply = W.ply
	W.s.attachTrip = false
	local src = ply:EyePos()
	local fwd = ply:EyeAngles():Forward()
	local tr = util.TraceLine({ start = src, endpos = src + fwd * 128, filter = ply, mask = MASK_SOLID_ })
	if tr.Fraction < 1 then
		local ang = tr.HitNormal:Angle()
		ang.p = ang.p + 90
		slam_spawn(W, "npc_tripmine", tr.HitPos + tr.HitNormal * 3, ang)
		take(W, 1, W.a1)
	end
end
local function slam_start_trip(W)
	local ply, S = W.ply, W.s
	local src = ply:EyePos()
	local fwd = ply:EyeAngles():Forward()
	local tr = util.TraceLine({ start = src, endpos = src + fwd * 128, filter = ply, mask = MASK_SOLID_ })
	if tr.Fraction < 1 then
		ply:SetAnimation(PLAYER_ATTACK1_)
		if S.armed then send(W, "ACT_SLAM_STICKWALL_ATTACH") else send(W, "ACT_SLAM_TRIPMINE_ATTACH") end
		S.needReload = true
		S.attachTrip = true
		S.needDetDraw = S.armed
	end
	S.np = W.t + cur_dur(W)
	S.ns = W.t + cur_dur(W)
end
local function slam_satchel_throw(W)
	local ply = W.ply
	W.s.throwSatchel = false
	local facing = ply:EyeAngles():Forward()
	local src = ply:WorldSpaceCenter() + facing * 18
	src.z = src.z + 24
	local vel = ply:GetVelocity() + facing * 500
	if slam_can_attach(W) then
		vel = facing
		src = ply:WorldSpaceCenter() + facing * 5
	end
	slam_spawn(W, "npc_satchel", src, Angle(0, 0, 0), vel)
	take(W, 1, W.a1)
	ply:SetAnimation(PLAYER_ATTACK1_)
	esound(ply, "Weapon_SLAM.SatchelThrow", true)
end
local function slam_start_throw(W)
	local S = W.s
	if S.armed then send(W, "ACT_SLAM_THROW_THROW")
	else
		send(W, "ACT_SLAM_THROW_THROW_ND")
		S.armed = true
		S.needDetDraw = true
	end
	S.needReload = true
	S.throwSatchel = true
	S.np = W.t + cur_dur(W)
	S.ns = W.t + cur_dur(W)
end
local function slam_satchel_attach(W)
	local ply = W.ply
	W.s.attachSatchel = false
	local src = ply:GetShootPos()
	local a = ply:GetAngles()
	local dir = Angle(0, a.y, 0):Forward()
	local tr = util.TraceLine({ start = src, endpos = src + dir * 128, filter = ply, mask = MASK_SOLID_ })
	if tr.Fraction < 1 then
		local ang = tr.HitNormal:Angle()
		ang.y = ang.y - 90
		ang.r = ang.r - 90
		local p = tr.HitPos
		p.z = p.z - 6
		slam_spawn(W, "npc_satchel", p + tr.HitNormal * 3, ang)
		take(W, 1, W.a1)
	end
end
local function slam_start_attach(W)
	local ply, S = W.ply, W.s
	local src = ply:GetShootPos()
	local a = ply:GetAngles()
	local dir = Angle(0, a.y, 0):Forward()
	local tr = util.TraceLine({ start = src, endpos = src + dir * 128, filter = ply, mask = MASK_SOLID_ })
	if tr.Fraction < 1 then
		ply:SetAnimation(PLAYER_ATTACK1_)
		if S.armed then send(W, "ACT_SLAM_STICKWALL_ATTACH")
		else
			send(W, "ACT_SLAM_STICKWALL_ND_ATTACH")
			S.armed = true
			S.needDetDraw = true
		end
		S.needReload = true
		S.attachSatchel = true
		S.np = W.t + cur_dur(W)
	end
end
local function slam_drop(W)
	local ply, w = W.ply, W.e
	timer.Simple(0, function()
		if not IsValid(ply) or not IsValid(w) then return end
		if ply:GetActiveWeapon() == w then
			local best = next_best(ply, nil)
			if IsValid(best) and best ~= w then __lemni_select_weapon_raw(ply, best) end
		end
		if IsValid(w) then ply:StripWeapon(w:GetClass()) end
	end)
end
local function slam_idle(W)
	local S = W.s
	if not idle_elapsed(W) then return end
	if S.clearReload then
		S.needReload = false
		S.clearReload = false
	end
	local a = nil
	local ammo = count(W, W.a1)
	if S.throwSatchel then
		slam_satchel_throw(W)
		a = (S.armed and not S.needDetDraw) and "ACT_SLAM_THROW_THROW2" or "ACT_SLAM_THROW_THROW_ND2"
	elseif S.attachSatchel then
		slam_satchel_attach(W)
		a = (S.armed and not S.needDetDraw) and "ACT_SLAM_STICKWALL_ATTACH2" or "ACT_SLAM_STICKWALL_ND_ATTACH2"
	elseif S.attachTrip then
		slam_trip_attach(W)
		a = S.needDetDraw and "ACT_SLAM_STICKWALL_ATTACH2" or "ACT_SLAM_TRIPMINE_ATTACH2"
	elseif S.needReload then
		if ammo > 0 then
			if S.slam == SLAM_TRIP then
				a = S.needDetDraw and "ACT_SLAM_STICKWALL_DRAW" or "ACT_SLAM_TRIPMINE_DRAW"
			elseif S.slam == SLAM_ATTACH then
				if S.needDetHolster then a = "ACT_SLAM_STICKWALL_DETONATOR_HOLSTER" S.needDetHolster = false
				elseif S.armed then a = S.needDetDraw and "ACT_SLAM_DETONATOR_STICKWALL_DRAW" or "ACT_SLAM_STICKWALL_DRAW" S.needDetDraw = false
				else a = "ACT_SLAM_STICKWALL_ND_DRAW" end
			elseif S.slam == SLAM_THROW then
				if S.needDetHolster then a = "ACT_SLAM_THROW_DETONATOR_HOLSTER" S.needDetHolster = false
				elseif S.armed then a = S.needDetDraw and "ACT_SLAM_DETONATOR_THROW_DRAW" or "ACT_SLAM_THROW_DRAW" S.needDetDraw = false
				else a = "ACT_SLAM_THROW_ND_DRAW" end
			end
			S.clearReload = true
		elseif S.armed then
			a = S.needDetDraw and "ACT_SLAM_DETONATOR_DRAW" or "ACT_SLAM_DETONATOR_IDLE"
			S.needDetDraw = false
		else
			slam_drop(W)
		end
	elseif ammo <= 0 then
		slam_drop(W)
	else
		if S.slam == SLAM_TRIP then
			a = S.armed and "ACT_SLAM_STICKWALL_IDLE" or "ACT_SLAM_TRIPMINE_IDLE"
			S.wallSwitch = 0
		elseif S.slam == SLAM_THROW then
			if S.needDetHolster then a = "ACT_SLAM_THROW_DETONATOR_HOLSTER" S.needDetHolster = false
			else a = S.armed and "ACT_SLAM_THROW_IDLE" or "ACT_SLAM_THROW_ND_IDLE" S.wallSwitch = 0 end
		elseif S.slam == SLAM_ATTACH then
			if S.needDetHolster then a = "ACT_SLAM_STICKWALL_DETONATOR_HOLSTER" S.needDetHolster = false
			else a = S.armed and "ACT_SLAM_STICKWALL_IDLE" or "ACT_SLAM_TRIPMINE_IDLE" S.wallSwitch = 0 end
		end
	end
	if a then send(W, a) else send(W, "ACT_RESET") end
end
CL.weapon_slam = {
	init = function(W) local S = W.s S.slam = SLAM_THROW S.needReload = true slam_net(W) end,
	idle = slam_idle,
	reload = function(W) slam_idle(W) return true end,
	has_any = function(W) if count(W, W.a1) > 0 or #slam_charges(W.ply, true) > 0 then return true end return false end,
	post = function(W)
		local S, P, t = W.s, W.P, W.t
		slam_think(W)
		if band(P.buttons, IN_ATTACK2) ~= 0 and S.ns <= t then
			if S.armed then slam_start_detonate(W) end
		elseif not S.needReload and band(P.buttons, IN_ATTACK) ~= 0 and S.np <= t then
			if count(W, W.a1) > 0 then
				if S.slam == SLAM_TRIP then
					if slam_can_attach(W) then slam_start_trip(W) end
				elseif S.slam == SLAM_THROW then slam_start_throw(W)
				elseif S.slam == SLAM_ATTACH then slam_start_attach(W) end
			end
		else
			slam_idle(W)
		end
		slam_net(W)
	end,
	deploy = function(W)
		local S = W.s
		S.armed = #slam_charges(W.ply, true) > 0
		S.slam = SLAM_THROW
		S.needReload = false
		local a
		if S.armed then
			if count(W, W.a1) <= 0 then a = "ACT_SLAM_DETONATOR_DRAW" S.needReload = true
			elseif slam_can_attach(W) then a = "ACT_SLAM_DETONATOR_STICKWALL_DRAW" slam_state(W, SLAM_TRIP)
			else a = "ACT_SLAM_DETONATOR_THROW_DRAW" slam_state(W, SLAM_THROW) end
		else
			if slam_can_attach(W) then a = "ACT_SLAM_TRIPMINE_DRAW" slam_state(W, SLAM_TRIP)
			else a = "ACT_SLAM_THROW_ND_DRAW" slam_state(W, SLAM_THROW) end
		end
		local ok = default_deploy(W, a)
		slam_net(W)
		return ok
	end,
	holster = function(W, to) local r = hl2mp_holster(W, to) slam_net(W) return r end,
}

end
local PROJ = {}
function __lemni_hl2_proj_add(e, d)
	d.e = e
	PROJ[#PROJ + 1] = d
end
local function proj_explode(p, pos, dmg, radius)
	local e = p.e
	if IsValid(e) then e:Remove() end
	explode_base(pos, p.ply, IsValid(e) and e or p.ply, dmg, radius)
end
local function proj_move(p, dt, filter, mask)
	local e = p.e
	local from = e:GetPos()
	if p.grav then p.vel = p.vel - Vector(0, 0, 600 * p.grav * dt) end
	local to = from + p.vel * dt
	local tr = util.TraceLine({ start = from, endpos = to, filter = filter, mask = mask or MASK_SHOT_ })
	return tr, to
end
local STEP = {}
STEP.bolt = function(p, dt, t)
	local e = p.e
	if p.stuck then return t < p.stuck end
	if t > p.die then return false end
	local tr, to = proj_move(p, dt, { e, p.ply })
	if tr.Hit then
		local ent = tr.Entity
		local dir = p.vel:GetNormalized()
		if IsValid(ent) and not tr.HitWorld then
			local d = __lemni_newdmg()
			d:SetDamage(p.dmg)
			d:SetAttacker(IsValid(p.ply) and p.ply or game.GetWorld())
			d:SetInflictor(e)
			d:SetDamageType(bor(DMG_BULLET_, DMG_NEVERGIB_))
			d:SetDamagePosition(tr.HitPos)
			d:SetDamageForce(dir * p.dmg * 300)
			ent:TakeDamageInfo(d)
			e:EmitSound("Weapon_Crossbow.BoltHitBody")
			return false
		end
		e:EmitSound("Weapon_Crossbow.BoltHitWorld")
		e:SetPos(tr.HitPos - dir * 4)
		local ed = EffectData()
		ed:SetOrigin(tr.HitPos)
		ed:SetNormal(dir)
		ed:SetEntity(e)
		util.Effect("BoltImpact", ed, true)
		impact_effect(tr, DMG_BULLET_, nil)
		p.stuck = t + 2.0
		return true
	end
	e:SetPos(to)
	e:SetAngles(p.vel:Angle())
	return true
end
STEP.missile = function(p, dt, t)
	local e = p.e
	if t > p.die then proj_explode(p, e:GetPos(), p.dmg, p.dmg * 2) return false end
	if not p.lit and t >= p.ignite then
		p.lit = true
		e:SetModel("models/weapons/w_missile.mdl")
		e:EmitSound("Missile.Ignite")
		p.vel = p.vel:GetNormalized() * 400
	end
	if p.lit then
		local spd = math.min(p.vel:Length() + 1500 * dt * 2, 1500)
		local dir = p.vel:GetNormalized()
		local W = IsValid(p.weapon) and state(p.weapon).hl2
		if W and W.guiding and not W.hideGuiding and W.laserPos then
			local want = (W.laserPos - e:GetPos()):GetNormalized()
			dir = (dir + want * 0.25):GetNormalized()
		end
		p.vel = dir * spd
	else
		p.vel = p.vel - Vector(0, 0, 600 * 0.4 * dt)
	end
	local tr, to = proj_move(p, dt, { e, p.ply })
	if tr.Hit and not (tr.HitSky) and (t >= p.grace or not (IsValid(tr.Entity) and tr.Entity == p.ply)) then
		proj_explode(p, tr.HitPos + tr.HitNormal * 4, p.dmg, p.dmg * 2)
		return false
	end
	if tr.HitSky then e:Remove() return false end
	e:SetPos(to)
	e:SetAngles(p.vel:Angle())
	return true
end
STEP.frag = function(p, dt, t)
	if t >= p.fuse then
		proj_explode(p, p.e:GetPos(), p.dmg, p.radius)
		return false
	end
	return true
end
STEP.ar2grenade = function(p, dt, t)
	local e = p.e
	if t > p.die then proj_explode(p, e:GetPos(), p.dmg, p.radius) return false end
	local tr, to = proj_move(p, dt, { e, p.ply })
	if tr.Hit then
		if tr.HitSky then e:Remove() return false end
		proj_explode(p, tr.HitPos + tr.HitNormal * 4, p.dmg, p.radius)
		return false
	end
	e:SetPos(to)
	e:SetAngles(p.vel:Angle())
	return true
end
STEP.cball = function(p, dt, t)
	local e = p.e
	local function boom()
		local ed = EffectData()
		ed:SetOrigin(e:GetPos())
		util.Effect("cball_explode", ed, true)
		e:EmitSound("NPC_CombineBall.Explosion")
		e:Remove()
	end
	if t > p.die then boom() return false end
	local from = e:GetPos()
	local to = from + p.vel * dt
	local tr = util.TraceHull({ start = from, endpos = to, mins = Vector(-10, -10, -10), maxs = Vector(10, 10, 10), filter = { e, p.ply }, mask = MASK_SHOT_ })
	if tr.Hit then
		local ent = tr.Entity
		if IsValid(ent) and (ent:IsPlayer() or ent:IsNPC()) then
			local d = __lemni_newdmg()
			d:SetDamage(ent:IsPlayer() and 1000 or 1000)
			d:SetAttacker(IsValid(p.ply) and p.ply or game.GetWorld())
			d:SetInflictor(e)
			d:SetDamageType(bor(DMG_DISSOLVE_, 1))
			d:SetDamagePosition(tr.HitPos)
			d:SetDamageForce(p.vel * 100)
			ent:TakeDamageInfo(d)
			e:SetPos(tr.HitPos)
			return true
		end
		if IsValid(ent) then
			local ph = ent:GetPhysicsObject()
			if IsValid(ph) then ph:ApplyForceOffset(p.vel * 150, tr.HitPos) end
		end
		local n = tr.HitNormal
		p.vel = p.vel - n * (2 * p.vel:Dot(n))
		p.bounces = p.bounces + 1
		e:EmitSound("NPC_CombineBall.Impact")
		e:SetPos(tr.HitPos + n)
		return true
	end
	e:SetPos(to)
	return true
end
STEP.bugbait = function(p, dt, t)
	local e = p.e
	if t > p.die then e:Remove() return false end
	local tr, to = proj_move(p, dt, { e, p.ply })
	if tr.Hit and (t >= p.grace or tr.Entity ~= p.ply) then
		e:EmitSound("GrenadeBugBait.Splat")
		e:Remove()
		return false
	end
	e:SetPos(to)
	return true
end
STEP.satchel = function(p, dt, t)
	local e = p.e
	local d = CHARGES[e]
	if d and d.detonate and t >= d.detonate then
		CHARGES[e] = nil
		proj_explode(p, e:GetPos(), 150, 250)
		return false
	end
	if p.vel and p.grav then
		local tr, to = proj_move(p, dt, { e, p.ply }, MASK_SOLID_)
		if tr.Hit then
			e:SetPos(tr.HitPos + tr.HitNormal * 2)
			if tr.HitNormal.z > 0.7 then p.vel = nil else p.vel = (p.vel - tr.HitNormal * (2 * p.vel:Dot(tr.HitNormal))) * 0.3 end
		else
			e:SetPos(to)
		end
	end
	return true
end
STEP.tripmine = function(p, dt, t)
	local e = p.e
	if t < p.arm then return true end
	local src = e:GetPos()
	local tr = util.TraceLine({ start = src, endpos = src + p.dir * 2048, filter = e, mask = MASK_SHOT_ })
	if not p.armed then
		p.armed = true
		p.len = tr.Fraction
		e:EmitSound("TripmineGrenade.Activate")
		return true
	end
	local hitlive = IsValid(tr.Entity) and (tr.Entity:IsPlayer() or tr.Entity:IsNPC())
	if hitlive or abs(tr.Fraction - p.len) > 0.001 then
		CHARGES[e] = nil
		proj_explode(p, src + p.dir * 8, 150, 200)
		return false
	end
	return true
end
local function proj_step()
	if #PROJ == 0 then return end
	local dt = tick()
	local t = CurTime()
	local k = 1
	while k <= #PROJ do
		local p = PROJ[k]
		local ok = false
		if IsValid(p.e) then
			local f = STEP[p.kind]
			if f then
				local s, r = pcall(f, p, dt, t)
				if s then ok = r else ErrorNoHalt("hl2weapons projectile: " .. tostring(r) .. "\n") end
			end
		end
		if ok and IsValid(p.e) then
			k = k + 1
		else
			if p.kind == "missile" then rpg_missile_died(p.ply, p.weapon) end
			table.remove(PROJ, k)
		end
	end
end
local base_pthink = __lemni_players_think
function __lemni_players_think()
	if base_pthink then base_pthink() end
	proj_step()
end

local function generic_holster_anim(ply)
	local vm = ply:GetViewModel(0)
	if not IsValid(vm) then return end
	local seq = pick_seq(emdl(vm), "ACT_VM_HOLSTER", nil)
	if seq >= 0 then vm_send(vm, seq) end
	local A = pst(ply).anim
	A.seq = -1
end

function __lemni_can_switch(ply, old, w)
	if not IsValid(w) then return false end
	if IsValid(old) and not can_holster(ply, old) then return false end
	if engine_w(w) then
		local W, own = enter(ply, w)
		local ok = has_any(W) or count(W, W.a1) > 0
		leave(W, own)
		if not ok then return false end
	end
	return true
end
function __lemni_holster(ply, old, new)
	if engine_w(old) then
		local W, own = enter(ply, old)
		local ok = holster(W, new)
		leave(W, own)
		return ok ~= false
	end
	if SCRIPTED[IDX[old]] then
		local r = call_ent(old, "Holster", new)
		if r == false then return false end
	end
	generic_holster_anim(ply)
	return true
end
function __lemni_engine_deploy(ply, w, before)
	ensure_defs()
	if not engine_w(w) then
		pst(ply).anim.seq = -1
		return false
	end
	local W, own = enter(ply, w)
	deploy(W)
	W.P.vmvis = true
	leave(W, own)
	local vm = ply:GetViewModel(0)
	if IsValid(vm) and hook and hook.Run then hook.Run("OnViewModelChanged", vm, nil, vm:GetModel()) end
	return true
end

local WMASK = IN_ATTACK + IN_ATTACK2 + IN_RELOAD
local SKIP_ACT = { ACT_TRANSITION = true, ACT_VM_IDLE_LOWERED = true, ACT_VM_IDLE_TO_LOWERED = true }
local function skip_state(W, ply, P, t, buttons, active)
	local wb = band(buttons, WMASK)
	local atk = wb == IN_ATTACK
	if wb ~= 0 and not atk then return nil end
	local C, S = W.C, W.s
	if C.pre or C.busy or C.idle or C.lower_check or C.singly then return nil end
	if C.post and C.post ~= mg_post then return nil end
	if S.inReload or S.lowered == true or SKIP_ACT[S.act] then return nil end
	if not ply:Alive() or ply:InVehicle() then return nil end
	if not has_any(W) or (uc1(W) and W.clip1 == 0) then return nil end
	local A = P.anim
	local wake = S.idle
	if atk then
		if not uc1(W) or W.clip1 <= 0 or S.fireOnEmpty then return nil end
		if S.np < wake then wake = S.np end
	end
	local H = P.hol
	if H then local hw = H.minht + H.art if hw < wake then wake = hw end end
	local m = A.m
	local sq = m and A.seq and A.seq >= 0 and m.sequences[A.seq + 1]
	if sq then
		local loops = band(sq.flags or 0, 1) ~= 0
		if loops or not A.finished then
			if sq.events and C.event and A.w == W.e then return nil end
			local aw = (A.animtime or t) + 0.18
			if aw < wake then wake = aw end
		end
	end
	if wake <= t then return nil end
	local hp, hd = E.HOTP, E.HOTD
	local pi, wi = IDX[ply], W.i
	if not hp or not pi or pi > 255 or not wi or wi >= 8192 or hp[wi * 32] == 0 then return nil end
	if atk and (S.np ~= hd[wi * 16 + 10] or band(hp[wi * 32 + 19], 1) == 0) then return nil end
	return { wake = wake, act = hp[pi * 32 + 17], wgen = hp[pi * 32 + 18], wi = wi, clip = hp[wi * 32 + 9], idle = hd[wi * 16 + 12], na = hd[pi * 16 + 13], atk = atk, np = S.np, S = S, kv = state(W.e).kv }
end
local function weapon_cmd_body(ply, P, t, buttons, wsel)
	if wsel and wsel ~= 0 then
		local w = wrap(wsel)
		if IsValid(w) and w:IsWeapon() and w:GetOwner() == ply and ply:GetActiveWeapon() ~= w and ply:Alive() then __lemni_select_weapon_raw(ply, w) end
	end
	P.buttons = buttons
	P.pressed = band(buttons, bnot(P.last))
	P.released = band(P.last, bnot(buttons))
	decay_punch(P, tick())
	punch_net(ply, P)
	local pi = IDX[ply]
	local na = pi and __lemni_hprop(pi, "m_flNextAttack")
	P.na = type(na) == "number" and na or 0
	local active = ply:GetActiveWeapon()
	local art = auto_reload_time()
	local hp = E.HOTP
	local ws = pi and (hp and pi <= 255 and hp[pi * 32 + 18] or E.get(pi, "weapons")) or ""
	local H = P.hol
	if game.SinglePlayer() and (not H or H.ws ~= ws or H.active ~= active or H.art ~= art or (t - H.minht) > art) then
		local minht = math.huge
		for _, w in ipairs(ply:GetWeapons()) do
			if w ~= active and engine_w(w) then
				local S = state(w).hl2
				if not S or (t - (S.holsterTime or 0)) > art then
					local W, own = enter(ply, w)
					local f = W.C.holster_frame or hl2mp_holster_frame
					f(W)
					leave(W, own)
					S = state(w).hl2
				end
				local ht = S and S.holsterTime or 0
				if ht < minht then minht = ht end
			end
		end
		if not H then H = {} P.hol = H end
		H.ws, H.active, H.art, H.minht = ws, active, art, minht
	end
	local handled = false
	if IsValid(active) and engine_w(active) then
		handled = true
		local W, own = enter(ply, active)
		local C = W.C
		if t >= P.na then
			if C.pre then C.pre(W) end
			maintain_ideal(W)
		end
		if ply:Alive() and not ply:InVehicle() then
			if t < P.na then
				if C.busy then C.busy(W) end
			else
				(C.post or base_post)(W)
			end
		end
		if IsValid(active) and ply:GetActiveWeapon() == active then frame_update(W, t) end
		leave(W, own)
		P.skip = skip_state(W, ply, P, t, buttons, active)
	else
		P.anim.animtime = t
	end
	P.last = P.buttons
	return handled
end
function __lemni_weapon_cmd(ply, idx, buttons, old, wsel)
	ensure_defs()
	local t = CurTime()
	local P = pst(ply)
	local K = P.skip
	if K then
		P.skip = nil
		if K.atk then
			if (wsel == nil or wsel == 0) and band(buttons, WMASK) == IN_ATTACK and band(P.last, IN_ATTACK) ~= 0 and t < K.wake then
				local hp, hd = E.HOTP, E.HOTD
				local pi, wi = IDX[ply], K.wi
				if pi and hp[pi * 32 + 17] == K.act and hp[pi * 32 + 18] == K.wgen and hp[wi * 32 + 9] == K.clip and hd[wi * 16 + 12] == K.idle and hd[pi * 16 + 13] == K.na and hd[wi * 16 + 10] == K.np then
					P.buttons = buttons
					P.pressed = band(buttons, bnot(P.last))
					P.released = band(P.last, bnot(buttons))
					decay_punch(P, tick())
					punch_net(ply, P)
					local S = K.S
					if t >= K.na then
						S.fireDur = S.fireDur + tick()
						local kv = K.kv
						if kv then kv.m_fFireDuration = S.fireDur end
					end
					P.last = buttons
					P.skip = K
					return true
				end
			end
		elseif (wsel == nil or wsel == 0) and band(buttons, WMASK) == 0 and t <= K.wake then
			local hp, hd = E.HOTP, E.HOTD
			local pi, wi = IDX[ply], K.wi
			if pi and hp[pi * 32 + 17] == K.act and hp[pi * 32 + 18] == K.wgen and hp[wi * 32 + 9] == K.clip and hd[wi * 16 + 12] == K.idle and hd[pi * 16 + 13] == K.na then
				P.buttons = buttons
				P.pressed = band(buttons, bnot(P.last))
				P.released = band(P.last, bnot(buttons))
				decay_punch(P, tick())
				punch_net(ply, P)
				P.last = buttons
				P.skip = K
				return true
			end
		end
	end
	IN_CMD = true
	local ok, res = pcall(weapon_cmd_body, ply, P, t, buttons, wsel)
	IN_CMD = false
	if not ok then
		for w in pairs(LIVE) do LIVE[w] = nil end
		ErrorNoHalt("hl2weapons: " .. tostring(res) .. "\n")
		P.last = buttons
		return false
	end
	return res
end

local base_send = WeaponMeta.SendWeaponAnim
function WeaponMeta:SendWeaponAnim(a)
	if engine_w(self) then
		local o = self:GetOwner()
		if IsValid(o) and o:IsPlayer() then
			local name = type(a) == "string" and a or act_name(tonumber(a) or -1)
			if name then
				local W, own = enter(o, self)
				local r = send(W, name)
				leave(W, own)
				return r
			end
		end
	end
	return base_send(self, a)
end
local base_max1, base_max2 = WeaponMeta.GetMaxClip1, WeaponMeta.GetMaxClip2
function WeaponMeta:GetMaxClip1() if engine_w(self) then return DEF[CLASSES[self]].clip1 end return base_max1(self) end
function WeaponMeta:GetMaxClip2() if engine_w(self) then return DEF[CLASSES[self]].clip2 end return base_max2(self) end
local HOLD_BASE = { revolver = 1663, pistol = 1787, smg = 1797, ar2 = 1807, shotgun = 1817, rpg = 1827, grenade = 1837, physgun = 1857, crossbow = 1867, melee = 1877, slam = 1887 }
local HOLD_OFS = { [990] = 0, [997] = 1, [996] = 2, [991] = 3, [999] = 4, [1011] = 5, [1015] = 5, [1025] = 6, [1028] = 6, [1001] = 7, [1010] = 8, [1006] = 9 }
local HOLD_CLASS = { weapon_357 = "revolver", weapon_pistol = "pistol", weapon_smg1 = "smg", weapon_ar2 = "ar2", weapon_shotgun = "shotgun", weapon_crossbow = "crossbow", weapon_rpg = "rpg", weapon_frag = "grenade", weapon_crowbar = "melee", weapon_stunstick = "melee", weapon_physcannon = "physgun", weapon_physgun = "physgun", weapon_bugbait = "grenade", weapon_slam = "slam", weapon_annabelle = "shotgun", weapon_alyxgun = "pistol", weapon_citizenpackage = "normal", weapon_citizensuitcase = "normal" }
local HOLD_NPC = {
	weapon_annabelle = { [1] = 320, [6] = 358, [7] = 359, [8] = 360, [9] = 361, [10] = 362, [11] = 363, [12] = 364, [13] = 365, [16] = 287, [18] = 288, [66] = 378, [69] = 379, [76] = 321, [77] = 339, [78] = 340, [79] = 341, [82] = 332, [83] = 334, [84] = 359, [86] = 333, [87] = 335, [88] = 363, [90] = 330, [91] = 336, [92] = 321, [94] = 332, [95] = 337, [96] = 359, [98] = 333, [99] = 338, [100] = 363, [102] = 1800, [103] = 298, [104] = 298, [137] = 311, [382] = 384 },
	weapon_alyxgun = { [1] = 322, [5] = 301, [7] = 371, [11] = 372, [16] = 289, [18] = 290, [66] = 376, [69] = 377, [76] = 323, [77] = 322, [79] = 323, [80] = 325, [82] = 6, [84] = 371, [85] = 373, [86] = 10, [88] = 372, [89] = 366, [90] = 322, [91] = 323, [92] = 323, [93] = 325, [94] = 6, [95] = 371, [96] = 371, [97] = 374, [98] = 10, [99] = 372, [100] = 372, [101] = 375, [102] = 1790, [103] = 299, [104] = 299, [137] = 312, [297] = 299, [382] = 383, [418] = 422, [419] = 423, [420] = 424, [421] = 425 },
	weapon_citizenpackage = { [1] = 326, [6] = 327 },
	weapon_citizensuitcase = { [1] = 328, [6] = 329 },
}
local function engine_class(w)
	local i = IDX[w]
	if not i or SCRIPTED[i] then return nil end
	local c = CLASSES[w]
	if HOLD_CLASS[c] then return c end
	return nil
end
function __lemni_engine_translate(w, act)
	local c = engine_class(w)
	if not c then return nil end
	local n = HOLD_NPC[c]
	if n and n[act] then return n[act] end
	local base = HOLD_BASE[HOLD_CLASS[c]]
	if not base then return act end
	local o = HOLD_OFS[act]
	if not o then return act end
	if c == "weapon_stunstick" and (act == 1010 or act == 1006) then return act end
	if c == "weapon_crossbow" and (act == 1025 or act == 1028) then o = 5 end
	return base + o
end
local base_holdtype = WeaponMeta.GetHoldType
function WeaponMeta:GetHoldType()
	local c = engine_class(self)
	if c and not state(self).holdtype then return HOLD_CLASS[c] end
	return base_holdtype(self)
end
local base_weight = WeaponMeta.GetWeight
function WeaponMeta:GetWeight() local D = wdef(self) if D then return D.weight end return base_weight(self) end
local base_asto, base_asfrom = WeaponMeta.AllowsAutoSwitchTo, WeaponMeta.AllowsAutoSwitchFrom
function WeaponMeta:AllowsAutoSwitchTo() local D = wdef(self) if D then return D.asto end return base_asto(self) end
function WeaponMeta:AllowsAutoSwitchFrom() local D = wdef(self) if D then return D.asfrom end return base_asfrom(self) end
local base_print, base_slot, base_slotpos, base_wmodel = WeaponMeta.GetPrintName, WeaponMeta.GetSlot, WeaponMeta.GetSlotPos, WeaponMeta.GetWeaponWorldModel
function WeaponMeta:GetPrintName() local D = wdef(self) if D then return D.print end return base_print(self) end
function WeaponMeta:GetSlot() local D = wdef(self) if D then return D.slot end return base_slot(self) end
function WeaponMeta:GetSlotPos() local D = wdef(self) if D then return D.slotpos end return base_slotpos(self) end
function WeaponMeta:GetWeaponWorldModel() local D = wdef(self) if D then return D.wm end return base_wmodel(self) end
local base_vmodel = WeaponMeta.GetWeaponViewModel
function WeaponMeta:GetWeaponViewModel() local D = wdef(self) if D then return D.vm end return base_vmodel(self) end

function __lemni_engine_equip(w, ply, noammo)
	ensure_defs()
	if not IsValid(w) or not IsValid(ply) or not engine_w(w) then return end
	local st = state(w)
	if st.hl2equipped then return end
	st.hl2equipped = true
	local D = DEF[CLASSES[w]]
	local a1 = w:GetPrimaryAmmoType() or -1
	local a2 = w:GetSecondaryAmmoType() or -1
	if noammo then
		if D.clip1 ~= -1 then w:SetClip1(0) end
		if D.clip2 ~= -1 then w:SetClip2(0) end
		return
	end
	if D.clip1 == -1 then
		if D.def1 > 0 and a1 > 0 then ply:GiveAmmo(D.def1, a1, true) end
	elseif D.def1 > D.clip1 then
		w:SetClip1(D.clip1)
		if a1 > 0 then ply:GiveAmmo(D.def1 - D.clip1, a1, true) end
	else
		w:SetClip1(D.def1)
	end
	if D.clip2 == -1 then
		if D.def2 > 0 and a2 > 0 then ply:GiveAmmo(D.def2, a2, true) end
	elseif D.def2 > D.clip2 then
		w:SetClip2(D.clip2)
		if a2 > 0 then ply:GiveAmmo(D.def2 - D.clip2, a2, true) end
	else
		w:SetClip2(D.def2)
	end
end

__lemni_hl2w = { DEF = DEF, CL = CL, PS = PS, pick_seq = pick_seq, enter = enter, leave = leave, shared_float = shared_float, shared_int = shared_int, f32 = f32 }
