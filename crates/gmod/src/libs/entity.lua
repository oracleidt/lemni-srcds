local E = __ge
__ge = nil
local V = __lemni_vec
local A = __lemni_ang
local metas = __lemni_metas
local rawtype = rawtype or type
local dsetmt = debug.setmetatable
local floor = math.floor

local EntityMeta = metas.Entity
local PlayerMeta = metas.Player
local WeaponMeta = metas.Weapon
local NPCMeta = metas.NPC
local VehicleMeta = metas.Vehicle
local NextBotMeta = metas.NextBot

local IDX = setmetatable({}, { __mode = "k" })
local SERIAL = setmetatable({}, { __mode = "k" })
local TABLES = setmetatable({}, { __mode = "k" })
local CLASSES = setmetatable({}, { __mode = "k" })
local cache = {}

local function kind_for(class)
	if class == "player" then return "Player" end
	if (class:sub(1, 7) == "weapon_" and class ~= "weapon_striderbuster") or class == "gmod_tool" or class == "gmod_camera" then return "Weapon" end
	if weapons and weapons.GetStored and weapons.GetStored(class) then return "Weapon" end
	if class:sub(1, 4) == "npc_" then return "NPC" end
	if class:sub(1, 13) == "prop_vehicle_" then return "Vehicle" end
	return "Entity"
end

local function lookup(meta, self, k)
	local v = rawget(meta, k)
	if v ~= nil then return v end
	if meta ~= EntityMeta then
		v = rawget(EntityMeta, k)
		if v ~= nil then return v end
	end
	local t = TABLES[self]
	if t then return t[k] end
end

local proxymt = {}
for _, name in ipairs({ "Entity", "Player", "Weapon", "NPC", "Vehicle", "NextBot" }) do
	local meta = metas[name]
	meta.MetaName = name
	meta.MetaID = 9
	if meta ~= EntityMeta then meta.MetaBaseClass = EntityMeta end
	meta.__index = function(self, k) return lookup(meta, self, k) end
	meta.__newindex = function(self, k, v)
		local t = TABLES[self]
		if t then t[k] = v end
	end
	if name == "Entity" then meta.__eq = function(a, b) return IDX[a] == IDX[b] and SERIAL[a] == SERIAL[b] end end
	meta.__tostring = function(self)
		local i = IDX[self]
		if not i or i < 0 then return "[NULL Entity]" end
		if name == "Player" then
			local n = E.pinfo(i)
			return "Player [" .. i .. "][" .. tostring(n) .. "]"
		end
		return name .. " [" .. ((i < 8192) and i or 0) .. "][" .. tostring(CLASSES[self]) .. "]"
	end
	if name == "Entity" then
		meta.__concat = function(...)
			local a, b = ...
			if type(a) ~= "string" then __lemni_argerr(1, "string", a, true, 2, "__concat") end
			__lemni_argerr(2, "string", b, select("#", ...) >= 2, 2, "__concat")
		end
	end
	proxymt[name] = meta
end

NULL = newproxy(false)
dsetmt(NULL, proxymt.Entity)
IDX[NULL] = -1
SERIAL[NULL] = -1
TABLES[NULL] = nil

E.u32ptr, E.i32ptr, E.f64ptr, E.f32ptr = __lemni_u32ptr, __lemni_i32ptr, __lemni_f64ptr, __lemni_f32ptr
if __lemni_cfunc and E.ffifn then
	local cf, ft = __lemni_cfunc, E.ffifn
	E.cfbuf = __lemni_cfbuf
	E.c_pc = cf(ft.pointcontents, "int(*)(float, float, float)")
	E.c_inworld = cf(ft.inworld, "int(*)(float, float, float)")
	E.c_decal = ft.decal and cf(ft.decal, "int(*)(const char*, size_t, float, float, float, float, float, float, int)") or nil
	E.UIGEN = ft.uigen and E.u32ptr and E.u32ptr(ft.uigen) or nil
	E.c_dynvel = cf(ft.dynvel, "int(*)(int, float*)")
	E.c_physvalid = cf(ft.physvalid, "int(*)(int)")
	E.c_physstate = ft.physstate and cf(ft.physstate, "int(*)(int)") or nil
	if ft.trace and ft.texname and E.trace_n then
		local ctr = cf(ft.trace, "int(*)(double*, const uint32_t*, int, int, int)")
		local ctn = cf(ft.texname, "int(*)(uint32_t, const uint8_t**)")
		local tb = __lemni_f64buf(33)
		local fhold, faddr = __lemni_f64buf(2048)
		local fb = faddr and cf(faddr, "uint32_t*")
		E.TRFHOLD = fhold
		local fstr, sp = __lemni_ffistring, __lemni_egetsp
		local raw_tn = E.trace_n
		local TEX = {}
		local rtype = type
		if tb and fb and fstr and sp then
			local RAWTEX = ""
			local function rawfill(...)
				local a, b, c, d, e2, f, g, h, i2, j2, k, l, m, n, o, q, fl = raw_tn(...)
				tb[16], tb[17], tb[18], tb[19], tb[20], tb[21], tb[22], tb[23] = a, b, c, d, e2, f, g, h
				tb[24], tb[25], tb[26], tb[27], tb[28], tb[29], tb[30], tb[31], tb[32] = i2, j2, k, -1, m, n, o, q, fl
				RAWTEX = l
				return a, h
			end
			E.TRB = tb
			E.trace_tex = function()
				local tid = tb[27]
				if tid < 0 then return RAWTEX end
				local tex = TEX[tid]
				if tex == nil then
					local n = ctn(tid, sp)
					tex = n >= 0 and fstr(sp[0], n) or ""
					TEX[tid] = tex
				end
				return tex
			end
			E.trace_fill = function(sx, sy, sz, ex, ey, ez, ax, ay, az, bx, by, bz, mask, list, flags)
				local nf = 0
				local lt = rtype(list)
				if lt == "number" then
					if list >= 0 then fb[0] = list nf = 1 end
				elseif lt == "table" then
					local cnt = #list
					if cnt <= 4 then
						if cnt >= 1 then
							local v = list[1]
							if rtype(v) ~= "number" then return rawfill(sx, sy, sz, ex, ey, ez, ax, ay, az, bx, by, bz, mask, list, flags) end
							if v >= 0 then fb[nf] = v nf = nf + 1 end
							if cnt >= 2 then
								v = list[2]
								if rtype(v) ~= "number" then return rawfill(sx, sy, sz, ex, ey, ez, ax, ay, az, bx, by, bz, mask, list, flags) end
								if v >= 0 then fb[nf] = v nf = nf + 1 end
								if cnt >= 3 then
									v = list[3]
									if rtype(v) ~= "number" then return rawfill(sx, sy, sz, ex, ey, ez, ax, ay, az, bx, by, bz, mask, list, flags) end
									if v >= 0 then fb[nf] = v nf = nf + 1 end
									if cnt >= 4 then
										v = list[4]
										if rtype(v) ~= "number" then return rawfill(sx, sy, sz, ex, ey, ez, ax, ay, az, bx, by, bz, mask, list, flags) end
										if v >= 0 then fb[nf] = v nf = nf + 1 end
									end
								end
							end
						end
					else
						for k = 1, cnt do
							local v = list[k]
							if rtype(v) ~= "number" then return rawfill(sx, sy, sz, ex, ey, ez, ax, ay, az, bx, by, bz, mask, list, flags) end
							if v >= 0 then fb[nf] = v nf = nf + 1 end
							if nf >= 4096 then break end
						end
					end
				elseif list ~= nil then
					return rawfill(sx, sy, sz, ex, ey, ez, ax, ay, az, bx, by, bz, mask, list, flags)
				end
				tb[0], tb[1], tb[2], tb[3], tb[4], tb[5] = sx, sy, sz, ex, ey, ez
				tb[6], tb[7], tb[8], tb[9], tb[10], tb[11] = ax, ay, az, bx, by, bz
				ctr(tb, fb, nf, mask, flags or 0)
				return tb[16], tb[23]
			end
			local tfill, ttex = E.trace_fill, E.trace_tex
			E.trace_n = function(sx, sy, sz, ex, ey, ez, ax, ay, az, bx, by, bz, mask, list, flags)
				tfill(sx, sy, sz, ex, ey, ez, ax, ay, az, bx, by, bz, mask, list, flags)
				return tb[16], tb[17], tb[18], tb[19], tb[20], tb[21], tb[22], tb[23], tb[24], tb[25], tb[26], ttex(), tb[28], tb[29], tb[30], tb[31]
			end
		end
	end
	if ft.effect then
		E.c_effect = cf(ft.effect, "int(*)(const char*, size_t, const double*, const uint32_t*, int)")
		E.EFB = __lemni_f64buf(24)
		local th, ta = __lemni_f64buf(32768)
		E.EFTHOLD = th
		E.EFT = ta and cf(ta, "uint32_t*")
	end
	E.c_findcone = ft.findcone and cf(ft.findcone, "int(*)(double, double, double, double, double, double, double, double, uint32_t*, int)") or nil
	E.c_physvel = cf(ft.physvel, "void(*)(int, int, float*)")
	E.c_bonexform = cf(ft.bonexform, "int(*)(int, int, float*)")
	E.c_entlist = cf(ft.entlist, "int(*)(uint32_t*, int)")
	if not E.propstat and ft.eget and __lemni_egetbuf and __lemni_ffistring then
		local c_eget = cf(ft.eget, "int(*)(uint32_t, uint32_t, double*, const uint8_t**)")
		local c_eset = cf(ft.eset, "int(*)(uint32_t, uint32_t, int, double, double, double)")
		local ob, sp, fstr = __lemni_egetbuf, __lemni_egetsp, __lemni_ffistring
		local raw_get, raw_setnum, raw_setint, raw_setbool, raw_setvec = E.get, E.setnum, E.setint, E.setbool, E.setvec
		local keyid = E.keyid
		local KID = {}
		local type = type
		local function kid(key)
			local k = KID[key]
			if k == nil then
				k = false
				if type(key) == "string" and #key <= 64 then
					local r = keyid(key)
					if r and r >= 0 then k = r KID[key] = r end
				end
			end
			return k
		end
		local function okidx(i) return type(i) == "number" and i >= 0 and i < 4294967296 and i % 1 == 0 end
		E.get = function(i, key)
			local k = okidx(i) and kid(key)
			if not k then return raw_get(i, key) end
			local t = c_eget(i, k, ob, sp)
			if t == 1 then return ob[0] end
			if t == 0 then return end
			if t == 2 then return ob[0] ~= 0 end
			if t == 3 then return ob[0], ob[1], ob[2] end
			if t == 4 then return fstr(sp[0], ob[0]) end
			return raw_get(i, key)
		end
		E.setnum = function(i, key, v)
			local k = okidx(i) and type(v) == "number" and kid(key)
			if not k then return raw_setnum(i, key, v) end
			return c_eset(i, k, 0, v, 0, 0) ~= 0
		end
		E.setint = function(i, key, v)
			local k = okidx(i) and type(v) == "number" and kid(key)
			if not k then return raw_setint(i, key, v) end
			return c_eset(i, k, 1, v, 0, 0) ~= 0
		end
		E.setbool = function(i, key, v)
			local k = okidx(i) and type(v) == "boolean" and kid(key)
			if not k then return raw_setbool(i, key, v) end
			return c_eset(i, k, 2, v and 1 or 0, 0, 0) ~= 0
		end
		E.setvec = function(i, key, x, y, z)
			local k = okidx(i) and type(x) == "number" and type(y) == "number" and type(z) == "number" and kid(key)
			if not k then return raw_setvec(i, key, x, y, z) end
			return c_eset(i, k, 3, x, y, z) ~= 0
		end
	end
	E.c_findents = cf(ft.findents, "int(*)(uint32_t, double, double, double, double, double, double, uint32_t*, int)")
	E.entbuf = __lemni_entbuf
	E.lbufs, E.lcur = __lemni_entbufs, 1
end
function __lemni_set_serp(addr) E.READY = true E.maxp = nil E.GENP = E.ents_gen_ptr and E.i32ptr(E.ents_gen_ptr()) or nil E.pcache, E.ecache = nil, nil E.SERP = E.u32ptr(addr) E.HOTP = E.i32ptr(E.hot_ptr()) E.HOTD = E.f64ptr(E.hot_ptr()) E.HOTF = E.f64ptr(E.hotf_ptr()) E.POSF = E.pos_ptr and E.f32ptr and E.f32ptr(E.pos_ptr()) or nil local ap = E.ang_ptr and E.ang_ptr() or 0 E.ANGF = ap ~= 0 and E.f32ptr and E.f32ptr(ap) or nil local ma, mb = 0, 0 if E.mptrs then ma, mb = E.mptrs() end E.MIR = ma ~= 0 and E.f64ptr and E.f64ptr(ma) or nil E.MV = mb ~= 0 and E.MIR and E.u32ptr(mb) or nil end
E.HSLOT = { m_fFlags = 1, movetype = 2, m_iHealth = 3, m_lifeState = 4, m_fEffects = 5, m_PlayerClass = 6, m_nModelIndex = 7, m_Driving = 8, m_iClip1 = 9, m_iClip2 = 10, m_iPrimaryAmmoType = 11, m_iSecondaryAmmoType = 12, m_nSequence = 13, m_iObserverMode = 14, m_bIsTyping = 15 }
E.HDSLOT = { m_flNextPrimaryAttack = 0, m_flNextSecondaryAttack = 1, m_flTimeWeaponIdle = 2, m_flNextAttack = 3 }
function __lemni_hprop(i, k)
	local hp, sl = E.HOTP, E.HSLOT[k]
	if hp and i >= 0 and i < 8192 then
		local m = hp[i * 32]
		if m ~= 0 then
			if sl then
				if bit.band(m, bit.lshift(1, sl)) == 0 then return nil end
				return hp[i * 32 + sl]
			end
			local d = E.HDSLOT[k]
			if d then
				if bit.band(hp[i * 32 + 19], bit.lshift(1, d)) == 0 then return nil end
				return E.HOTD[i * 16 + 10 + d]
			end
		end
	end
	return E.get(i, "prop:" .. k)
end
__lemni_set_serp(E.serial_ptr())
function E.alive_i(i)
	local hp = E.HOTP
	if hp and i >= 0 and i < 8192 then
		local m = hp[i * 32]
		if m ~= 0 then return bit.band(m, 16) == 0 or hp[i * 32 + 4] == 0 end
	end
	return E.get(i, "alive") == true
end
E.CSER = {}
local function wrap(idx, serial, class)
	if not idx or idx < 0 then return NULL end
	local p
	if not serial then
		local sp = E.SERP
		if sp then
			local s1 = sp[idx]
			if s1 == 0 then return NULL end
			serial = s1 - 1
			if E.CSER[idx] == serial then
				p = cache[idx]
				if p then return p end
			end
		else
			serial = E.serial(idx)
		end
		if not serial then return NULL end
	end
	p = cache[idx]
	if p and SERIAL[p] == serial then return p end
	class = class or select(2, E.info(idx)) or "unknown"
	p = newproxy(false)
	dsetmt(p, proxymt[kind_for(class)])
	IDX[p] = idx
	SERIAL[p] = serial
	CLASSES[p] = class
	TABLES[p] = {}
	cache[idx] = p
	E.CSER[idx] = serial
	return p
end

__lemni_ent = wrap

local function idx_of(e)
	return IDX[e]
end

local function valid(e)
	local i = IDX[e]
	if not i or i < 0 then return false end
	local sp = E.SERP
	if sp then
		local s1 = sp[i]
		return s1 ~= 0 and s1 == SERIAL[e] + 1
	end
	local s = E.serial(i)
	return s ~= nil and s == SERIAL[e]
end

local function vec(e, key)
	local i = IDX[e]
	if not i or i < 0 then return V(0, 0, 0) end
	local x, y, z = E.get(i, key)
	return V(x or 0, y or 0, z or 0)
end

local function ang(e, key)
	local i = IDX[e]
	if not i or i < 0 then return A(0, 0, 0) end
	local x, y, z = E.get(i, key)
	return A(x or 0, y or 0, z or 0)
end

E.MSLOT = {}
E.MPLAIN = { skin = "m_nSkin", collisiongroup = "m_CollisionGroup", maxhealth = "m_iMaxHealth", team = "m_iTeamNum", movetype = "movetype", flags = "m_fFlags", rendermode = "m_nRenderMode", effects = "m_fEffects", lifestate = "m_lifeState", modelscale = "m_flModelScale", health = "m_iHealth" }
E.mslot = function(key)
	local name
	if type(key) == "string" then
		local p = key:match("^prop:(.+)$")
		if p then
			if p ~= "m_angRotation" and p ~= "m_vecAbsOrigin" then name = p end
		else
			local t, n = key:match("^dt:(%a+):(%d+)$")
			if (t == "int" or t == "float") and tonumber(n) <= 31 then
				name = string.format("m_GMOD_%s.%03d", t, tonumber(n))
			else
				name = E.MPLAIN[key]
			end
		end
	end
	local s = false
	if name and E.mreg then
		local r = E.mreg(name)
		if r and r >= 0 then s = r end
	end
	E.MSLOT[key] = s
	return s
end
local function num(e, key, def)
	local i = IDX[e]
	if not i or i < 0 then return def or 0 end
	local mv = E.MV
	if mv and i < 8192 then
		local s = E.MSLOT[key]
		if s == nil then s = E.mslot(key) end
		if s then
			local w = mv[i * 2 + (s >= 32 and 1 or 0)]
			if bit.band(w, bit.lshift(1, s % 32)) ~= 0 then return E.MIR[i * 64 + s] end
		end
	end
	local v = E.get(i, key)
	if v == nil then return def or 0 end
	return v
end

function Entity(i)
	i = tonumber(i)
	if not i then return NULL end
	i = floor(i)
	if i < 0 or i >= 8192 then return NULL end
	return wrap(i)
end

function Player(userid)
	userid = tonumber(userid)
	for _, i in ipairs(E.players()) do
		local _, _, uid = E.pinfo(i)
		if uid == userid then return wrap(i) end
	end
	return NULL
end

function EntityMeta:IsValid() return IDX[self] ~= 0 and valid(self) end
function EntityMeta:EntIndex() local i = IDX[self] return (i and i >= 0 and i < 8192) and i or 0 end
function EntityMeta:GetClass() local c = CLASSES[self] or "" if c == "ai_hint" then return "hint" elseif c == "prop_vehicle_jeep_old" then return "prop_vehicle_jeep" end return c end
function EntityMeta:GetTable() return TABLES[self] end
function EntityMeta:SetTable(t) TABLES[self] = t end
function EntityMeta:GetPos()
	local i = IDX[self]
	if not i or i < 0 then return V(0, 0, 0) end
	local hp, pf = E.HOTP, E.POSF
	if hp and pf and i < 8192 then
		local b = i * 32
		if hp[b] ~= 0 and bit.band(hp[b + 31], 3) == 1 then
			local o = i * 3
			return V(pf[o], pf[o + 1], pf[o + 2])
		end
	end
	local x, y, z = E.pos(i)
	return V(x or 0, y or 0, z or 0)
end
function EntityMeta:SetPos(v) local i = IDX[self] if i and i >= 0 then E.setvec(i, "origin", v.x, v.y, v.z) end end
function EntityMeta:GetAngles()
	local i = IDX[self]
	local hp, af = E.HOTP, E.ANGF
	if i and hp and af and i > 0 and i < 8192 then
		local b = i * 32
		if hp[b] ~= 0 and bit.band(hp[b + 31], 7) == 5 then
			local o = i * 3
			return A(af[o], af[o + 1], af[o + 2])
		end
	end
	return ang(self, "angles")
end
function EntityMeta:SetAngles(a) local i = IDX[self] if i and i >= 0 then E.setvec(i, "angles", a.p, a.y, a.r) end end
function EntityMeta:GetLocalPos()
	local i = IDX[self]
	if not i or i < 0 then return V(0, 0, 0) end
	if self:IsPlayer() then return self:GetPos() end
	local x, y, z = E.get(i, "localorigin")
	if x == nil then return self:GetPos() end
	return V(x, y, z)
end
function EntityMeta:SetLocalPos(v) local i = IDX[self] if i and i >= 0 then if self:IsPlayer() then return self:SetPos(v) end E.setvec(i, "localorigin", v.x, v.y, v.z) end end
function EntityMeta:GetLocalAngles()
	local i = IDX[self]
	if not i or i < 0 then return A(0, 0, 0) end
	if self:IsPlayer() then return self:GetAngles() end
	local x, y, z = E.get(i, "localangles")
	if x == nil then return self:GetAngles() end
	return A(x, y, z)
end
function EntityMeta:SetLocalAngles(a) local i = IDX[self] if i and i >= 0 then if self:IsPlayer() then return self:SetAngles(a) end E.setvec(i, "localangles", a.p, a.y, a.r) end end
function EntityMeta:GetNetworkOrigin() return self:GetPos() end
function EntityMeta:GetNetworkAngles() return self:GetAngles() end
function EntityMeta:GetVelocity()
	local i, hp = IDX[self], E.HOTP
	if i and hp and i > 0 and i < 8192 then
		local b = i * 32
		local m = hp[b]
		if m ~= 0 and bit.band(m, 64) ~= 0 and bit.band(hp[b + 30], 7) == 7 then
			local f, o = E.HOTF, i * 8
			return V(f[o], f[o + 1], f[o + 2])
		end
		if m ~= 0 then
			local f = E.c_dynvel
			if f then
				local b = E.cfbuf
				if f(i, b) ~= 0 then return V(b[0], b[1], b[2]) end
			else
				local x, y, z = E.dynvel(i)
				if x then return V(x, y, z) end
			end
		end
	end
	return vec(self, "velocity")
end
function EntityMeta:SetVelocity(v) local i = IDX[self] if i and i >= 0 then if self:IsPlayer() then E.setvec(i, "velimpulse", v.x, v.y, v.z) else E.setvec(i, "velocity", v.x, v.y, v.z) end end end
function EntityMeta:GetAbsVelocity() return self:GetVelocity() end
function EntityMeta:GetForward() return self:GetAngles():Forward() end
function EntityMeta:GetRight() return self:GetAngles():Right() end
function EntityMeta:GetUp() return self:GetAngles():Up() end
function VehicleMeta:GetForward() return -self:GetAngles():Right() end
function VehicleMeta:GetRight() return self:GetAngles():Forward() end
function EntityMeta:EyePos()
	local p = self:GetPos()
	local i = IDX[self]
	local mv = E.MV
	if i and mv and i > 128 and i < 8192 then
		local sl = E.MSLOT["prop:m_vecViewOffset[2]"]
		if sl == nil then sl = E.mslot("prop:m_vecViewOffset[2]") end
		if sl then
			if bit.band(mv[i * 2 + (sl >= 32 and 1 or 0)], bit.lshift(1, sl % 32)) ~= 0 then return V(p.x, p.y, p.z + E.MIR[i * 64 + sl]) end
			return V(p.x, p.y, p.z)
		end
	end
	return p + V(0, 0, num(self, "viewoffset_z", 0))
end
function EntityMeta:EyeAngles() return self:GetAngles() end
function EntityMeta:WorldSpaceCenter() return self:GetPos() end
function EntityMeta:LocalToWorld(v) return LocalToWorld(v, Angle(0, 0, 0), self:GetPos(), self:GetAngles()) end
function EntityMeta:WorldToLocal(v) return WorldToLocal(v, Angle(0, 0, 0), self:GetPos(), self:GetAngles()) end
function EntityMeta:LocalToWorldAngles(a) local _, r = LocalToWorld(V(0, 0, 0), a, self:GetPos(), self:GetAngles()) return r end
function EntityMeta:WorldToLocalAngles(a) local _, r = WorldToLocal(V(0, 0, 0), a, self:GetPos(), self:GetAngles()) return r end
E.MSTR = {}
function EntityMeta:GetModel()
	local i = IDX[self]
	if not i or i < 0 then return nil end
	local hp = E.HOTP
	if hp and i < 8192 then
		local m = hp[i * 32]
		if m ~= 0 and bit.band(m, 128) ~= 0 then
			local mi = hp[i * 32 + 7]
			local c = E.MSTR[mi]
			if c ~= nil then return c end
			c = E.get(i, "model")
			if c == "" then return nil end
			if c ~= nil then c = string.lower(c) E.MSTR[mi] = c end
			return c
		end
	end
	local c = E.get(i, "model")
	if c == "" then return nil end
	return c and string.lower(c)
end
function EntityMeta:SetModel(m) local i = IDX[self] if i and i >= 0 then E.MNGEN = (E.MNGEN or 0) + 1 E.setstr(i, "model", tostring(m)) end end
function EntityMeta:Health()
	local i, hp = IDX[self], E.HOTP
	if hp and i and i >= 0 and i < 8192 then
		local m = hp[i * 32]
		if m ~= 0 then if bit.band(m, 8) ~= 0 then return hp[i * 32 + 3] end return 0 end
	end
	return num(self, "health")
end
function EntityMeta:SetHealth(h)
	local i = IDX[self]
	if not i or i < 0 then return end
	h = floor(tonumber(h) or 0)
	local hp = E.HOTP
	if hp and i < 8192 and h >= -2147483648 and h <= 2147483647 then
		local m = hp[i * 32]
		if m ~= 0 and bit.band(m, 8) ~= 0 and hp[i * 32 + 3] == h then return end
	end
	E.setint(i, "health", h)
end
function EntityMeta:GetMaxHealth() return num(self, "maxhealth", 100) end
function EntityMeta:SetMaxHealth(h) local i = IDX[self] if i and i >= 0 then E.setint(i, "maxhealth", floor(tonumber(h) or 0)) end end
function EntityMeta:GetMoveType()
	local i, hp = IDX[self], E.HOTP
	if hp and i and i >= 0 and i < 8192 then
		local m = hp[i * 32]
		if m ~= 0 then if bit.band(m, 4) ~= 0 then return hp[i * 32 + 2] end return 0 end
	end
	return num(self, "movetype")
end
function EntityMeta:SetMoveType(m) local i = IDX[self] if i and i >= 0 then E.setint(i, "movetype", floor(m)) end end
function EntityMeta:GetCollisionGroup() return num(self, "collisiongroup") end
function EntityMeta:SetCollisionGroup(m) local i = IDX[self] if i and i >= 0 then E.setint(i, "collisiongroup", floor(m)) end end
function EntityMeta:GetFlags() return num(self, "flags") end
function EntityMeta:AddFlags(f) local i = IDX[self] if i and i >= 0 then E.setint(i, "flags", bit.bor(num(self, "flags"), f)) end end
function EntityMeta:RemoveFlags(f) local i = IDX[self] if i and i >= 0 then E.setint(i, "flags", bit.band(num(self, "flags"), bit.bnot(f))) end end
function EntityMeta:IsFlagSet(f) return bit.band(num(self, "flags"), f) ~= 0 end
function EntityMeta:IsOnGround() return bit.band(num(self, "flags"), 1) ~= 0 end
EntityMeta.OnGround = EntityMeta.IsOnGround
function EntityMeta:GetSkin() return num(self, "skin") end
function EntityMeta:SetSkin(s) local i = IDX[self] if i and i >= 0 then E.setint(i, "skin", floor(s)) end end
local COLORSET = setmetatable({}, { __mode = "k" })
do
local function color_of(self)
	local c = num(self, "color", 0xffffffff)
	if c == 0 and not COLORSET[self] then c = 0xffffffff end
	return c
end
function EntityMeta:GetColor()
	local c = color_of(self)
	return Color(c % 256, floor(c / 256) % 256, floor(c / 65536) % 256, floor(c / 16777216) % 256)
end
function EntityMeta:GetColor4Part()
	local c = color_of(self)
	return c % 256, floor(c / 256) % 256, floor(c / 65536) % 256, floor(c / 16777216) % 256
end
end
function EntityMeta:SetColor(c)
	local i = IDX[self]
	if not i or i < 0 or not c then return end
	local v = (c.r or 255) + (c.g or 255) * 256 + (c.b or 255) * 65536 + (c.a or 255) * 16777216
	COLORSET[self] = true
	E.setint(i, "color", floor(v))
end
function EntityMeta:GetRenderMode() return num(self, "rendermode") end
function EntityMeta:SetRenderMode(m) local i = IDX[self] if i and i >= 0 then E.setint(i, "rendermode", floor(m)) end end
function EntityMeta:GetOwner()
	local i = IDX[self]
	if not i or i < 0 then return NULL end
	local hp = E.HOTP
	if hp and i < 8192 and hp[i * 32] ~= 0 then
		local f = hp[i * 32 + 31]
		if bit.band(f, 128) ~= 0 then
			if bit.band(f, 256) == 0 then return NULL end
			return wrap(bit.band(bit.rshift(f, 9), 8191))
		end
	end
	local o = E.get(i, "owner")
	return o and wrap(o) or NULL
end
function EntityMeta:SetOwner(o) local i = IDX[self] if i and i >= 0 then E.setint(i, "owner", (o and IDX[o] and IDX[o] >= 0) and IDX[o] or -1) end end
E.team_cache = setmetatable({}, { __mode = "k" })
function EntityMeta:Team()
	local tc = E.team_cache
	local c = tc[self]
	local t = engine.TickCount()
	if c and c[1] == t then return c[2] end
	local v = num(self, "team")
	if not c then c = {} tc[self] = c end
	c[1], c[2] = t, v
	return v
end
function EntityMeta:IsPlayer() return getmetatable(self) == PlayerMeta or rawequal(debug.getmetatable(self), proxymt.Player) end
function EntityMeta:IsNPC() return rawequal(debug.getmetatable(self), proxymt.NPC) end
function EntityMeta:IsWeapon() return rawequal(debug.getmetatable(self), proxymt.Weapon) end
function EntityMeta:IsVehicle() return rawequal(debug.getmetatable(self), proxymt.Vehicle) end
function __lemni_isveh(e) return rawequal(debug.getmetatable(e), proxymt.Vehicle) end
function EntityMeta:IsNextBot() return rawequal(debug.getmetatable(self), proxymt.NextBot) end
function EntityMeta:IsRagdoll() return CLASSES[self] == "prop_ragdoll" end
function EntityMeta:IsWorld() local i = IDX[self] return i == 0 or (i ~= nil and i >= 8192) end
function EntityMeta:IsDormant() return false end
function EntityMeta:IsSolid() return true end
function EntityMeta:GetCreationID() return (IDX[self] or 0) * 1024 + (SERIAL[self] or 0) end
E.MCID = setmetatable({}, { __mode = "k" })
function EntityMeta:MapCreationID() if CLASSES[self] == "ai_hint" then return -1 end local m = E.MCID[self] if m then return m end local v = num(self, "prop:m_iMapCreatedID", -1) if v == nil or v == 0 then return -1 end return v end
function EntityMeta:CreatedByMap() return self:MapCreationID() >= 0 end
function EntityMeta:GetWorkshopID() return nil end
function EntityMeta:Remove() local i = IDX[self] if i and i > 0 and valid(self) then __lemni_hrun("EntityRemoved", self) E.remove(i) end end
function EntityMeta:GetParent() return NULL end
function EntityMeta:GetChildren() return {} end
function EntityMeta:GetNoDraw() return bit.band(num(self, "effects"), 32) ~= 0 end
function EntityMeta:SetNoDraw(b)
	local i = IDX[self]
	if not i or i < 0 then return end
	local f = num(self, "effects")
	f = b and bit.bor(f, 32) or bit.band(f, bit.bnot(32))
	E.setint(i, "effects", f)
end
function EntityMeta:WaterLevel() return 0 end
function EntityMeta:GetModelScale() return num(self, "modelscale", 1) end
function EntityMeta:SetModelScale(s) local i = IDX[self] if i and i >= 0 then E.setnum(i, "modelscale", s) end end

local function dtkey(kind, i) return "dt:" .. kind .. ":" .. tostring(math.floor(tonumber(i) or 0)) end
function EntityMeta:SetDTBool(i, v) local x = IDX[self] if x and x >= 0 then E.setbool(x, dtkey("bool", i), v and true or false) end end
function EntityMeta:GetDTBool(i) local x = IDX[self] if not x or x < 0 then return false end return E.get(x, dtkey("bool", i)) == true end
function EntityMeta:SetDTInt(i, v) local x = IDX[self] if x and x >= 0 then E.setint(x, dtkey("int", i), math.floor(tonumber(v) or 0)) end end
function EntityMeta:GetDTInt(i) local x = IDX[self] if not x or x < 0 then return 0 end return E.get(x, dtkey("int", i)) or 0 end
function EntityMeta:SetDTFloat(i, v) local x = IDX[self] if x and x >= 0 then E.setnum(x, dtkey("float", i), tonumber(v) or 0) end end
function EntityMeta:GetDTFloat(i) local x = IDX[self] if not x or x < 0 then return 0 end return E.get(x, dtkey("float", i)) or 0 end
function EntityMeta:SetDTVector(i, v) local x = IDX[self] if x and x >= 0 and v then E.setvec(x, dtkey("vector", i), v.x, v.y, v.z) end end
function EntityMeta:GetDTVector(i) local x = IDX[self] if not x or x < 0 then return V(0, 0, 0) end local a, b, c = E.get(x, dtkey("vector", i)) return V(a or 0, b or 0, c or 0) end
function EntityMeta:SetDTAngle(i, v) local x = IDX[self] if x and x >= 0 and v then E.setvec(x, dtkey("angle", i), v.p, v.y, v.r) end end
function EntityMeta:GetDTAngle(i) local x = IDX[self] if not x or x < 0 then return A(0, 0, 0) end local a, b, c = E.get(x, dtkey("angle", i)) return A(a or 0, b or 0, c or 0) end
function EntityMeta:SetDTEntity(i, e) local x = IDX[self] if x and x >= 0 then E.setint(x, dtkey("entity", i), (e and IDX[e] and IDX[e] >= 0 and valid(e)) and IDX[e] or -1) end end
function EntityMeta:GetDTEntity(i) local x = IDX[self] if not x or x < 0 then return NULL end local v = E.get(x, dtkey("entity", i)) if not v or v < 0 then return NULL end return wrap(v) end
function EntityMeta:SetDTString(i, v) local x = IDX[self] if x and x >= 0 then E.setstr(x, dtkey("string", i), tostring(v or "")) end end
function EntityMeta:GetDTString(i) local x = IDX[self] if not x or x < 0 then return "" end return E.get(x, dtkey("string", i)) or "" end

local NWVARS = setmetatable({}, { __mode = "k" })
local GLOBALS = {}
E.nwcopy = function(v)
	if isvector(v) then return Vector(v.x, v.y, v.z) end
	if isangle(v) then return Angle(v.p, v.y, v.r) end
	return v
end
local function nw(self)
	local t = NWVARS[self]
	if not t then t = {} NWVARS[self] = t end
	return t
end
for _, kind in ipairs({ "Angle", "Bool", "Entity", "Float", "Int", "String", "Vector", "Var" }) do
	local defaults = { Angle = Angle(0, 0, 0), Bool = false, Float = 0, Int = 0, String = "", Vector = Vector(0, 0, 0) }
	if kind == "String" or kind == "Int" or kind == "Float" or kind == "Bool" then
		local d0 = defaults[kind]
		EntityMeta["GetNW" .. kind] = function(self, k, def)
			local t = NWVARS[self]
			local v = t and t[k]
			if v == nil then
				if def ~= nil then return def end
				return d0
			end
			return v
		end
	else
		EntityMeta["GetNW" .. kind] = function(self, k, def)
			local t = NWVARS[self]
			local v = t and t[k]
			if v == nil then
				if def ~= nil then return def end
				if kind == "Entity" then return NULL elseif kind == "Angle" then return Angle(0, 0, 0) elseif kind == "Vector" then return Vector(0, 0, 0) end
				return defaults[kind]
			end
			if kind == "Entity" and IsEntity(v) and not IsValid(v) then return def or NULL end
			return E.nwcopy(v)
		end
	end
	EntityMeta["SetNW" .. kind] = function(self, k, v)
		local t = nw(self)
		local old = t[k]
		v = E.nwcopy(v)
		t[k] = v
		if old ~= v and __lemni_send_nwvar and IDX[self] and IDX[self] >= 0 then
			__lemni_send_nwvar(nil, self, v == nil and kind or nil, k, v)
		end
	end
	EntityMeta["GetNW2" .. kind] = EntityMeta["GetNW" .. kind]
	EntityMeta["SetNW2" .. kind] = EntityMeta["SetNW" .. kind]
	EntityMeta["GetNetworked" .. kind] = EntityMeta["GetNW" .. kind]
	EntityMeta["SetNetworked" .. kind] = EntityMeta["SetNW" .. kind]
end
function EntityMeta:GetNWVarTable() return table.Copy(nw(self)) end
function EntityMeta:GetSerialNumber() return SERIAL[self] or 0 end
function __lemni_sync_nwvars(ply)
	local target = ply:EntIndex()
	for e, vars in pairs(NWVARS) do
		if valid(e) then
			for k, v in pairs(vars) do __lemni_send_nwvar(target, e, nil, k, v) end
		end
	end
	for k, v in pairs(GLOBALS) do __lemni_send_nwvar(target, nil, nil, k, v) end
end
function EntityMeta:GetNW2VarTable() local out = {} for k, v in pairs(nw(self)) do out[k] = { type = TypeID(v), value = v } end return out end
function EntityMeta:SetNWVarProxy(k, fn) end
function EntityMeta:SetNW2VarProxy(k, fn) end

for _, kind in ipairs({ "Angle", "Bool", "Entity", "Float", "Int", "String", "Vector", "Var" }) do
	local defaults = { Angle = Angle(0, 0, 0), Bool = false, Float = 0, Int = 0, String = "", Vector = Vector(0, 0, 0) }
	_G["GetGlobal" .. kind] = function(k, def)
		local v = GLOBALS[k]
		if v == nil then if def ~= nil then return def end return E.nwcopy(defaults[kind]) end
		return E.nwcopy(v)
	end
	_G["SetGlobal" .. kind] = function(k, v)
		local old = GLOBALS[k]
		v = E.nwcopy(v)
		GLOBALS[k] = v
		if old ~= v and __lemni_send_nwvar then __lemni_send_nwvar(nil, nil, kind, k, v) end
	end
	_G["GetGlobal2" .. kind] = _G["GetGlobal" .. kind]
	_G["SetGlobal2" .. kind] = _G["SetGlobal" .. kind]
end

E.pinfo_cache = setmetatable({}, { __mode = "k" })
local function pinfo(self)
	local i = IDX[self]
	if not i or i < 1 then return end
	local pc = E.pinfo_cache
	local c = pc[self]
	local t = engine.TickCount()
	if c and c[1] == t and c[2] == i then return c[3], c[4], c[5], c[6], c[7], c[8], c[9], c[10], c[11], c[12] end
	local a1, a2, a3, a4, a5, a6, a7, a8, a9, a10 = E.pinfo(i)
	if a1 == nil then return end
	if not c then c = {} pc[self] = c end
	c[1], c[2], c[3], c[4], c[5], c[6], c[7], c[8], c[9], c[10], c[11], c[12] = t, i, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10
	return a1, a2, a3, a4, a5, a6, a7, a8, a9, a10
end

function PlayerMeta:Nick() local n = pinfo(self) return n or "" end
PlayerMeta.Name = PlayerMeta.Nick
PlayerMeta.GetName = PlayerMeta.Nick
function PlayerMeta:SteamID64() local _, s = pinfo(self) if s == "1" then return "0" end if not s or s == "0" then return nil end return s end
function PlayerMeta:SteamID()
	local _, s, _, _, bot = pinfo(self)
	if bot then return "BOT" end
	if s == "1" then return "STEAM_ID_LAN" end
	if not s or s == "0" then return "STEAM_ID_PENDING" end
	return util.SteamIDFrom64(s)
end
function PlayerMeta:AccountID()
	local _, s, _, _, bot = pinfo(self)
	if s == "1" and not bot then return -1 end
	if bot or not s or s == "0" then return nil end
	local y, z = string.match(util.SteamIDFrom64(s), "^STEAM_%d+:(%d+):(%d+)$")
	if not y then return nil end
	return tonumber(z) * 2 + tonumber(y)
end
function PlayerMeta:OwnerSteamID64()
	local _, s, _, _, bot, _, _, _, _, owner = pinfo(self)
	if bot or s == "1" then return "0" end
	if owner and owner ~= "0" then return owner end
	return s or "0"
end
E.UIDC = setmetatable({}, { __mode = "k" })
function PlayerMeta:UniqueID()
	local sid = self:SteamID()
	if sid == "STEAM_ID_LAN" then sid = "" .. self:IPAddress() end
	local c = E.UIDC[self]
	if c and c[1] == sid then return c[2] end
	local r
	if sid:sub(1, 1) == "" then r = util.CRC("gm_" .. sid:sub(2) .. "_gm") else r = util.CRC("gm_" .. sid .. "_gm") end
	E.UIDC[self] = { sid, r }
	return r
end
function PlayerMeta:UserID() local _, _, u = pinfo(self) return u or -1 end
function PlayerMeta:IPAddress() local _, _, _, ip = pinfo(self) return ip or "" end
E.ISBOT = setmetatable({}, { __mode = "k" })
function PlayerMeta:IsBot()
	local c = E.ISBOT[self]
	if c ~= nil then return c end
	local _, _, _, _, b = pinfo(self)
	if b == nil then return false end
	c = b == true
	E.ISBOT[self] = c
	return c
end
do local busy = false function PlayerMeta:IsListenServerHost() if busy then return false end local c = GetConVar("lemni_superadmin_host") if not (c and c:GetBool()) then return false end busy = true local ok, r = pcall(self.IsSuperAdmin, self) busy = false return ok and r == true end end
function PlayerMeta:Ping() local _, _, _, _, _, p = pinfo(self) return p or 0 end
function PlayerMeta:TimeConnected() local _, _, _, _, _, _, t = pinfo(self) return t and (SysTime() - t) or 0 end
function PlayerMeta:IsConnected() return valid(self) end
function PlayerMeta:IsFullyAuthenticated() local _, _, _, _, bot, _, _, _, authed = pinfo(self) return bot == true or authed == true end
function PlayerMeta:IsTyping() return false end
function PlayerMeta:InVehicle() return false end
function PlayerMeta:GetVehicle() return NULL end
function PlayerMeta:GetActiveWeapon() return NULL end
function PlayerMeta:GetWeapons() return {} end
function PlayerMeta:HasWeapon(c) return false end
function PlayerMeta:GetWeapon(c) return NULL end
function PlayerMeta:Alive() return num(self, "lifestate") == 0 and num(self, "health") > 0 end
E.PSG = 0
E.PSC = setmetatable({}, { __mode = "k" })
function E.pstat(e, key, d)
	local gp = E.GENP
	local c = E.PSC[e]
	local g, eg = E.PSG, gp and gp[0] or -1
	if c and c.g == g and c.eg == eg then
		local v = c[key]
		if v ~= nil then return v end
	else
		c = { g = g, eg = eg }
		E.PSC[e] = c
	end
	local i = IDX[e]
	local v
	if not i or i <= 0 then v = d else v = E.get(i, key) if v == nil then v = d end end
	if gp then c[key] = v end
	return v
end
function PlayerMeta:Armor() return E.pstat(self, "armor", 0) end
function PlayerMeta:SetArmor(a) local i = IDX[self] if i and i >= 0 then E.PSG = E.PSG + 1 E.setint(i, "armor", floor(a)) end end
function PlayerMeta:SetTeam(t) local i = IDX[self] if i and i >= 0 then E.team_cache[self] = nil E.setint(i, "team", floor(t)) end end
function PlayerMeta:Frags() return E.pstat(self, "frags", 0) end
function PlayerMeta:SetFrags(n) local i = IDX[self] if i and i > 0 then E.PSG = E.PSG + 1 E.setint(i, "frags", floor(tonumber(n) or 0)) end end
function PlayerMeta:AddFrags(n) self:SetFrags(self:Frags() + (tonumber(n) or 0)) end
function PlayerMeta:Deaths() return E.pstat(self, "deaths", 0) end
function PlayerMeta:SetDeaths(n) local i = IDX[self] if i and i > 0 then E.PSG = E.PSG + 1 E.setint(i, "deaths", floor(tonumber(n) or 0)) end end
function PlayerMeta:AddDeaths(n) self:SetDeaths(self:Deaths() + (tonumber(n) or 0)) end
E.UIC = setmetatable({}, { __mode = "k" })
E.UIG = setmetatable({}, { __mode = "k" })
function PlayerMeta:GetInfo(k)
	k = string.lower(tostring(k))
	if k == "password" or k == "rcon_password" or k == "sv_password" then return end
	local i = IDX[self]
	if not i or i < 1 then return nil end
	local ug = E.UIGEN
	if ug and i < 256 then
		local g = ug[i]
		local c = E.UIC[self]
		if not c or E.UIG[self] ~= g then c = {} E.UIC[self] = c E.UIG[self] = g end
		local v = c[k]
		if v == nil then v = (E.cvar(i, k) or ""):sub(1, 259) c[k] = v end
		return v
	end
	return (E.cvar(i, k) or ""):sub(1, 259)
end
function PlayerMeta:GetInfoNum(k, def)
	local v = self:GetInfo(k)
	if v == nil then return end
	if self:IsBot() then return 0 end
	if v == "" then return tonumber(def) end
	return E.cvar_float(v)
end
function PlayerMeta:ChatPrint(msg) local i = IDX[self] if i and i > 0 then E.print(i, 3, tostring(msg)) end end
function PlayerMeta:PrintMessage(kind, msg) local i = IDX[self] if i and i > 0 then E.print(i, kind, tostring(msg)) end end
function PlayerMeta:Kick(reason) local i = IDX[self] if i and i > 0 then E.kick(i, reason) end end
function PlayerMeta:Ban(minutes, kick) if kick then self:Kick("Banned") end end
function PlayerMeta:SendLua(code) local i = IDX[self] if i and i > 0 then E.sendlua(i, code) end end
function PlayerMeta:ConCommand(cmd) local i = IDX[self] if i and i > 0 then E.clientcmd(i, cmd) end end
function PlayerMeta:Kill() self:SetHealth(0) __lemni_hrun("PlayerDeath", self, self, self) end
function PlayerMeta:KillSilent() self:SetHealth(0) __lemni_prun("PlayerSilentDeath", self) end
function PlayerMeta:GetShootPos() return self:EyePos() end
function PlayerMeta:EyeAngles()
	local i, hp = IDX[self], E.HOTP
	if i and hp and i >= 0 and i < 8192 then
		local b = i * 32
		if hp[b] ~= 0 then
			local fm, f, o = hp[b + 30], E.HOTF, i * 8
			return A(bit.band(fm, 8) ~= 0 and f[o + 3] or 0, bit.band(fm, 16) ~= 0 and f[o + 4] or 0, 0)
		end
	end
	return ang(self, "eyeangles")
end
function PlayerMeta:EyePos()
	local i, hp, pf = IDX[self], E.HOTP, E.POSF
	if i and hp and pf and i > 0 and i < 8192 then
		local b = i * 32
		local m = hp[b]
		if m ~= 0 and bit.band(m, 2) ~= 0 and bit.band(hp[b + 31], 3) == 1 then
			local o = i * 3
			return V(pf[o], pf[o + 1], pf[o + 2] + (bit.band(hp[b + 1], 2) ~= 0 and 28 or 64))
		end
	end
	return self:GetPos() + V(0, 0, self:Crouching() and 28 or 64)
end
function E.eye_py(self)
	local i, hp = IDX[self], E.HOTP
	if i and hp and i >= 0 and i < 8192 then
		local b = i * 32
		if hp[b] ~= 0 then
			local fm, f, o = hp[b + 30], E.HOTF, i * 8
			return bit.band(fm, 8) ~= 0 and f[o + 3] or 0, bit.band(fm, 16) ~= 0 and f[o + 4] or 0
		end
	end
end
E.fwd_py = __lemni_fwd_py
__lemni_fwd_py = nil
function PlayerMeta:GetAimVector()
	local p, y = E.eye_py(self)
	if p then return E.fwd_py(p, y) end
	return self:EyeAngles():Forward()
end
function PlayerMeta:SetEyeAngles(a) local i = IDX[self] if i and i >= 0 then E.setvec(i, "eyeangles", a.p, a.y, a.r) end end
function PlayerMeta:Crouching() return bit.band(self:GetFlags(), 2) ~= 0 end
function PlayerMeta:KeyDown(k) return bit.band(num(self, "buttons"), k) ~= 0 end
function PlayerMeta:KeyDownLast(k) return false end
function PlayerMeta:KeyPressed(k) return false end
function PlayerMeta:KeyReleased(k) return false end
function PlayerMeta:Freeze(b) if b then self:AddFlags(FL_FROZEN or 64) else self:RemoveFlags(FL_FROZEN or 64) end end
function PlayerMeta:IsFrozen() return self:IsFlagSet(FL_FROZEN or 64) end
function PlayerMeta:Lock() self:AddFlags(bit.bor(FL_FROZEN or 64, FL_GODMODE or 32768)) self:SetMoveType(MOVETYPE_NONE or 0) end
function PlayerMeta:UnLock() self:RemoveFlags(bit.bor(FL_FROZEN or 64, FL_GODMODE or 32768)) self:SetMoveType(MOVETYPE_WALK or 2) end
function PlayerMeta:GodEnable() TABLES[self].__god = true end
function PlayerMeta:GodDisable() TABLES[self].__god = false end
function PlayerMeta:HasGodMode() return TABLES[self].__god == true end
for _, f in ipairs({ "WalkSpeed", "RunSpeed", "CrouchedWalkSpeed", "DuckSpeed", "UnDuckSpeed", "JumpPower", "SlowWalkSpeed", "LadderClimbSpeed", "MaxSpeed", "StepSize" }) do
	local defaults = { WalkSpeed = 200, RunSpeed = 400, CrouchedWalkSpeed = 0.3, DuckSpeed = 0.3, UnDuckSpeed = 0.3, JumpPower = 200, SlowWalkSpeed = 100, LadderClimbSpeed = 200, MaxSpeed = 400, StepSize = 18 }
	PlayerMeta["Get" .. f] = function(self) local t = TABLES[self] local v = t and t["__" .. f] if v == nil then return defaults[f] end return v end
	PlayerMeta["Set" .. f] = function(self, v) local t = TABLES[self] if t then t["__" .. f] = v end end
end
function PlayerMeta:Give(class) return NULL end
function PlayerMeta:StripWeapons() end
function PlayerMeta:StripWeapon(c) end
function PlayerMeta:StripAmmo() end
function PlayerMeta:SelectWeapon(c) end
function PlayerMeta:SetActiveWeapon(w) end
function PlayerMeta:GetViewModel() return NULL end
function PlayerMeta:Spectate(m) end
function PlayerMeta:UnSpectate() end
function PlayerMeta:SpectateEntity(e) end
function PlayerMeta:GetObserverMode() return 0 end
function PlayerMeta:GetObserverTarget() return NULL end
function PlayerMeta:Spawn() __lemni_hrun("PlayerSpawn", self) end
function PlayerMeta:SetPData(k, v) end
function PlayerMeta:GetPData(k, def) return def end
function PlayerMeta:IsSpeaking() return false end
function PlayerMeta:VoiceVolume() return 0 end
function PlayerMeta:IsMuted() return false end
function PlayerMeta:PacketLoss() return 0 end
function PlayerMeta:LastHitGroup() return 0 end
function PlayerMeta:GetHull() return V(-16, -16, 0), V(16, 16, 72) end
function PlayerMeta:GetHullDuck() return V(-16, -16, 0), V(16, 16, 36) end
function PlayerMeta:GetViewOffset() return V(0, 0, 64) end
function PlayerMeta:GetViewOffsetDucked() return V(0, 0, 28) end
function PlayerMeta:GetUserGroup() return self:GetNWString("UserGroup", "user") end

ents = ents or {}
local function allents()
	local gp = E.GENP
	local c = E.ecache
	if gp and c and c.gen == gp[0] then
		local out, n = {}, c.n
		for i = 1, n do out[i] = c[i] end
		return out
	end
	local out = {}
	local lf, bufs = E.c_entlist, E.lbufs
	if lf and bufs then
		local nb = bufs[E.lcur]
		local n = lf(nb, 32768)
		local pb, pn, pfull = E.lprevbuf, E.lprevn or 0, E.lprevfull
		local full = {}
		local i = 0
		for j = 0, n - 1 do
			local ni, ns = nb[j * 2], nb[j * 2 + 1]
			local w
			if pfull and i < pn and pb[i * 2] == ni and pb[i * 2 + 1] == ns then
				w = pfull[i + 1]
				i = i + 1
			elseif pfull and i + 1 < pn and pb[i * 2 + 2] == ni and pb[i * 2 + 3] == ns then
				w = pfull[i + 2]
				i = i + 2
			else
				w = wrap(ni, ns)
			end
			full[j + 1] = w
		end
		E.lprevbuf, E.lprevn, E.lprevfull = nb, n, full
		E.lcur = 3 - E.lcur
		local hid = E.HIDDEN
		if hid and next(hid) ~= nil then
			local m = 0
			for k = 0, n - 1 do
				if hid[nb[k * 2]] ~= nb[k * 2 + 1] then m = m + 1 out[m] = full[k + 1] end
			end
		else
			if gp then
				full.gen, full.n = gp[0], n
				E.ecache = full
				for k = 1, n do out[k] = full[k] end
				return out
			end
			for k = 1, n do out[k] = full[k] end
		end
	else
		local list = E.list()
		for i = 1, #list, 3 do
			out[#out + 1] = wrap(list[i], list[i + 1], list[i + 2])
		end
	end
	if gp then
		c = { gen = gp[0], n = #out }
		for i = 1, #out do c[i] = out[i] end
		E.ecache = c
	end
	return out
end
function ents.GetAll() return allents() end
function ents.GetCount()
	local gp, c = E.GENP, E.ecache
	if gp and c and c.gen == gp[0] then return c.n end
	return #allents()
end
function ents.GetEdictCount() local lf, buf = E.c_entlist, E.entbuf if lf and buf then local m, n, hid = lf(buf, 32768), 0, E.HIDDEN or {} for k = 0, m - 1 do if buf[k * 2] < 8192 and hid[buf[k * 2]] ~= buf[k * 2 + 1] then n = n + 1 end end return n end local l, n = E.list(), 0 for i = 1, #l, 3 do if l[i] < 8192 then n = n + 1 end end return n end
function ents.GetByIndex(i) return Entity(i) end
function ents.FindByClass(pattern)
	local gp = E.GENP
	local fc = E.fbc
	if not (gp and fc and fc.gen == gp[0]) then
		fc = { gen = gp and gp[0] or -1, r = {} }
		E.fbc = fc
	end
	local hit = gp and fc.r[pattern]
	if not hit then
		local wild = string.find(pattern, "*", 1, true)
		local b, all = fc.b, fc.all
		fc.q = (fc.q or 0) + 1
		if not b and not wild and fc.q == 1 then
			all = allents()
			fc.all = all
			hit = {}
			local m = 0
			for k = 1, #all do
				local e = all[k]
				local c = CLASSES[e] or ""
				if c == "ai_hint" then c = "hint" elseif c == "network" then c = "ai_network" end
				if c == pattern then m = m + 1 hit[m] = e end
			end
			if gp then fc.r[pattern] = hit end
			local out = {}
			for k = 1, m do out[k] = hit[k] end
			return out
		end
		if not b then
			b, all = {}, all or allents()
			for k = 1, #all do
				local e = all[k]
				local c = CLASSES[e] or ""
				if c == "ai_hint" then c = "hint" elseif c == "network" then c = "ai_network" end
				local l = b[c]
				if not l then l = {} b[c] = l end
				l[#l + 1] = e
			end
			fc.b, fc.all = b, all
		end
		if wild then
			local pat = "^" .. string.PatternSafe(pattern):gsub("%%%*", ".*") .. "$"
			local ok, any = {}, false
			for c in pairs(b) do if c == pattern or c:match(pat) then ok[c] = true any = true end end
			hit = {}
			if any then
				for k = 1, #all do
					local e = all[k]
					local c = CLASSES[e] or ""
					if c == "ai_hint" then c = "hint" elseif c == "network" then c = "ai_network" end
					if ok[c] then hit[#hit + 1] = e end
				end
			end
		else
			hit = b[pattern] or {}
		end
		if gp then fc.r[pattern] = hit end
	end
	local out = {}
	for k = 1, #hit do out[k] = hit[k] end
	return out
end
function ents.FindByName(name)
	local out = {}
	for _, e in ipairs(allents()) do if e:GetName() == name then out[#out + 1] = e end end
	return out
end
E.MNGEN = 0
E.model_of = function(e)
	local st = E.STATE[e]
	local m = st and st.modelname
	if m ~= nil then return m end
	return e:GetModel() or false
end
function ents.FindByModel(model)
	local out = {}
	local hp = E.HOTP
	local lower = string.lower
	local lmodel = lower(tostring(model))
	local gp, ec = E.GENP, E.ecache
	local list, n
	if gp and ec and ec.gen == gp[0] then list, n = ec, ec.n else list = allents() n = #list end
	local fc = E.FBMC
	if not fc or fc.list ~= list or fc.mng ~= E.MNGEN then
		fc = { list = list, mng = E.MNGEN, ix = {}, mi = {}, raw = {}, lm = {} }
		if list == ec then E.FBMC = fc end
	end
	local ix, mi, raw, lm = fc.ix, fc.mi, fc.raw, fc.lm
	for k = 1, n do
		local i = ix[k]
		if i == nil then i = IDX[list[k]] or -1 ix[k] = i end
		local cur = -1
		if hp and i >= 0 and i < 8192 then
			local f = hp[i * 32]
			if f ~= 0 and bit.band(f, 128) ~= 0 then cur = hp[i * 32 + 7] end
		end
		local m = raw[k]
		if m == nil or mi[k] ~= cur then
			m = E.model_of(list[k])
			raw[k], mi[k], lm[k] = m, cur, m and lower(m) or false
		end
		if m == model or lm[k] == lmodel then out[#out + 1] = list[k] end
	end
	return out
end
function ents.FindInSphere(pos, radius)
	local out = {}
	local r2 = radius * radius
	for _, e in ipairs(allents()) do
		if e:GetPos():DistToSqr(pos) <= r2 then out[#out + 1] = e end
	end
	return out
end
function ents.FindInBox(mins, maxs)
	local out = {}
	for _, e in ipairs(allents()) do
		if e:GetPos():WithinAABox(mins, maxs) then out[#out + 1] = e end
	end
	return out
end
function ents.FindInCone(pos, dir, dist, cos)
	local out = {}
	for _, e in ipairs(allents()) do
		local d = e:GetPos() - pos
		local l = d:Length()
		if l <= dist and (l == 0 or d:GetNormalized():Dot(dir) >= cos) then out[#out + 1] = e end
	end
	return out
end
function ents.FindAlongRay(a, b) return {} end
function ents.FindInPVS(v) return allents() end
local STATE = setmetatable({}, { __mode = "k" })
E.STATE = STATE
local SCRIPTED = {}
local THINK_NEXT = {}
local function think_tick(time)
	return floor(time / engine.TickInterval() + 0.5)
end
local FIRES = {}

local function state(e)
	local s = STATE[e]
	if not s then
		s = { kv = {}, name = "" }
		STATE[e] = s
	end
	return s
end

local function sent_info(class)
	local st = scripted_ents and scripted_ents.Get and scripted_ents.Get(class)
	if st then
		local t = st.Type or "anim"
		local sc = "CSENT_point"
		if t == "anim" then sc = "CSENT_anim"
		elseif t == "ai" then sc = "CSENT_AI"
		elseif t == "nextbot" then sc = "CLuaNextBot" end
		return st, sc, t
	end
	local sw = weapons and weapons.Get and weapons.Get(class)
	if sw then return sw, "CWeaponSWEP", "weapon" end
end

__lemni_sent_info = sent_info

do
	local CHAIN = {
		npc_hunter = { "hunter_flechette" }, npc_vortigaunt = { "vort_charge_token" }, npc_combine_s = { "npc_handgrenade", "item_ammo_ar2_altfire" },
		npc_clawscanner = { "combine_mine" }, npc_alyx = { "env_alyxemp" }, npc_barnacle = { "npc_barnacle_tongue_tip" }, npc_poisonzombie = { "npc_headcrab_poison" },
		npc_strider = { "phys_bone_follower" }, npc_dog = { "phys_bone_follower" }, npc_helicopter = { "phys_bone_follower" }, weapon_bugbait = { "npc_grenade_bugbait" },
		sent_anim = { "sent_anim" }, sent_point = { "sent_point" },
		env_fire = { "env_fire" }, env_smoketrail = { "env_smoketrail" }, npc_bullseye = { "npc_bullseye" }, phys_spring = { "phys_spring" },
		env_sporeexplosion = { "env_sporeexplosion" }, npc_heli_avoidsphere = { "npc_heli_avoidsphere" },
	}
	local done = {}
	function __lemni_precache_chain(class)
		if done[class] then return end
		done[class] = true
		local c = CHAIN[class]
		if c then for _, n in ipairs(c) do E.pool(n) end end
	end
end

local function call_ent(e, name, ...)
	local t = TABLES[e]
	local f = t and rawget(t, name)
	if type(f) == "function" then
		local ok, a, b = pcall(f, e, ...)
		if not ok then ErrorNoHalt(tostring(a) .. "\n") return nil end
		return a, b
	end
end

local CLASS_ALIAS = {
	ai_ally_manager = "ally_manager", ai_battle_line = "battle_line", ai_changehintgroup = "changehintgroup", ai_changetarget = "changetarget",
	ai_citizen_response_system = "citizen_response_system", ai_goal_actbusy = "goal_actbusy", ai_goal_actbusy_queue = "goal_actbusy_queue",
	ai_goal_assault = "goal_assault", ai_goal_follow = "goal_follow", ai_goal_injured_follow = "goal_injured_follow", ai_goal_lead = "goal_lead",
	ai_goal_lead_weapon = "goal_lead_weapon", ai_goal_operator = "goal_operator", ai_goal_police = "goal_police", ai_goal_standoff = "goal_standoff",
	ai_npc_eventresponsesystem = "npc_eventresponsesystem", ai_relationship = "relationship", ai_script_conditions = "script_conditions",
	ai_sound = "sound", ai_speechfilter = "speechfilter",
}
function ents.Create(class)
	class = tostring(class or "")
	if class == "" or class == "player" or class == "worldspawn" then return NULL end
	if class == "instanced_scripted_scene" then return nil end
	local st, sc, kind = sent_info(class)
	if kind == "anim" or kind == "point" then __lemni_precache_chain("sent_" .. kind) end
	local idx, serial = E.create(class, sc, st and class or nil)
	if idx then __lemni_precache_chain(class) end
	if idx then E.BORN[idx] = engine.TickCount() end
	if not idx then return NULL end
	cache[idx] = nil
	E.CSER[idx] = nil
	local e = wrap(idx, serial, (not st and CLASS_ALIAS[class]) or class)
	if st then
		if kind == "weapon" then dsetmt(e, proxymt.Weapon)
		elseif kind == "nextbot" then dsetmt(e, proxymt.NextBot)
		elseif kind == "ai" then dsetmt(e, proxymt.NPC) end
		local t = TABLES[e]
		for k, v in pairs(st) do t[k] = v end
		t.ClassName = class
		t.Entity = e
		t.Weapon = kind == "weapon" and e or nil
		SCRIPTED[idx] = e
		if e.InstallDataTable then pcall(e.InstallDataTable, e) end
		call_ent(e, "SetupDataTables")
	end
	__lemni_hrun("OnEntityCreated", e)
	return e
end

function E.swep_ammo_type(i, slot, info)
	local id = game.GetAmmoID(info.Ammo or "")
	E.setint(i, slot == 1 and "prop:m_iPrimaryAmmoType" or "prop:m_iSecondaryAmmoType", id)
	return id
end

function EntityMeta:Spawn()
	local s = state(self)
	if s.spawned then return end
	s.spawned = true
	s.spawn_tick = engine.TickCount()
	local i = IDX[self]
	if not SCRIPTED[i or -1] then
		local c = CLASSES[self] or ""
		if c == "env_sprite" and (self:GetModel() or "") ~= "" then E.pool("env_sprite") end
		if c:sub(1, 5) == "prop_" or c:sub(1, 5) == "item_" or c:sub(1, 7) == "weapon_" then
			local solid = tonumber(s.kv.solid or "")
			if solid == nil then solid = 6 end
			if self:GetSolid() == 0 then self:SetSolid(solid) end
			if c:sub(1, 12) == "prop_physics" or c:sub(1, 7) == "weapon_" or c:sub(1, 5) == "item_" then self:SetMoveType(MOVETYPE_VPHYSICS or 6) end
		end
	elseif self:IsWeapon() then
		local t = TABLES[self]
		for slot, info in ipairs({ t.Primary or false, t.Secondary or false }) do
			if info then
				E.swep_ammo_type(i, slot, info)
				local size = tonumber(info.ClipSize) or -1
				local clip = size >= 0 and (tonumber(info.DefaultClip) or -1) or -1
				if slot == 1 then self:SetClip1(clip) else self:SetClip2(clip) end
			end
		end
		s.load_default_ammo = { true, true }
		local wm = t.WorldModel
		if wm and wm ~= "" then
			E.setstr(i, "weaponmodels", tostring(t.ViewModel or "") .. "|" .. tostring(wm))
			if (self:GetModel() or "") == "" then self:SetModel(wm) end
		end
	end
	if SCRIPTED[i or -1] and not self:IsWeapon() then
		local t = TABLES[self]
		if t and t.Type == "anim" and (self:GetModel() or "") == "" then self:SetModel("models/error.mdl") end
	end
	call_ent(self, "Initialize")
	if i and SCRIPTED[i] and THINK_NEXT[i] == nil then
		THINK_NEXT[i] = think_tick(CurTime() + 0.1)
	end
end
function EntityMeta:Activate() end
function EntityMeta:GetName() local s = STATE[self] local n = s and s.name if n then return n end if CLASSES[self] == "network" then return "BigNet" end return "" end
function EntityMeta:SetName(n) state(self).name = tostring(n or "") end
function EntityMeta:GetKeyValues()
	local out = {}
	local s = STATE[self]
	if s then for k, v in pairs(s.kv) do out[k] = v end end
	return out
end
function EntityMeta:GetInternalVariable(k)
	k = tostring(k)
	local i = IDX[self]
	if i and i >= 0 then
		local a, b, c = E.get(i, "prop:" .. k)
		if c ~= nil then
			if k:sub(1, 5) == "m_ang" then return A(a, b, c) end
			return V(a, b, c)
		end
		if a ~= nil then
			if type(a) == "number" and (k:match("^m_b%u") or k:match("^m_fIs%u")) then return a ~= 0 end
			return a
		end
	end
	local s = STATE[self]
	return s and s.kv[k]
end
function EntityMeta:SetSaveValue(k, v) state(self).kv[k] = v return true end
function EntityMeta:GetSaveTable()
	local out = {}
	local st = STATE[self]
	if st then for k, v in pairs(st.kv) do out[k] = v end end
	out.m_iName = self:GetName()
	out.classname = self:GetClass()
	return out
end

local function apply_kv(e, k, v)
	local lk = string.lower(k)
	if lk == "skyname" and IDX[e] == 0 then
		__lemni_cv.__Set("sv_skyname", v)
	elseif lk == "limitview" and CLASSES[e] == "prop_vehicle_prisoner_pod" then
		E.pod_view_limit(IDX[e], v)
	elseif lk == "origin" then
		local x, y, z = string.match(v, "^%s*(%S+)%s+(%S+)%s+(%S+)")
		if x then e:SetPos(V(tonumber(x) or 0, tonumber(y) or 0, tonumber(z) or 0)) end
	elseif lk == "angles" then
		local x, y, z = string.match(v, "^%s*(%S+)%s+(%S+)%s+(%S+)")
		if x then e:SetAngles(A(tonumber(x) or 0, tonumber(y) or 0, tonumber(z) or 0)) end
	elseif lk == "targetname" then
		e:SetName(v)
	elseif lk == "model" then
		if v ~= "" then e:SetModel(v) end
	elseif lk == "skin" then
		e:SetSkin(tonumber(v) or 0)
	elseif lk == "rendercolor" then
		local r, g, b = string.match(v, "^%s*(%S+)%s+(%S+)%s+(%S+)")
		if r then local c = e:GetColor() e:SetColor(Color(tonumber(r) or 255, tonumber(g) or 255, tonumber(b) or 255, c.a)) end
	elseif lk == "renderamt" then
		local c = e:GetColor() c.a = tonumber(v) or 255 e:SetColor(c)
	elseif lk == "modelscale" then
		e:SetModelScale(tonumber(v) or 1)
	end
end

function EntityMeta:SetKeyValue(k, v)
	k = tostring(k) v = tostring(v)
	local r = __lemni_prun("EntityKeyValue", self, k, v)
	if r ~= nil then
		if r == true then return end
		v = tostring(r)
	end
	state(self).kv[k] = v
	if call_ent(self, "KeyValue", k, v) == true then return end
	apply_kv(self, k, v)
end

function EntityMeta:Fire(input, param, delay, activator, caller)
	local i = IDX[self]
	if not i or i < 0 then return end
	FIRES[#FIRES + 1] = { i, tostring(input or ""), tostring(param or ""), tonumber(delay) or 0, activator, caller }
end
EntityMeta.Input = function(self, input, activator, caller, param) return __lemni_accept_input(IDX[self] or -1, input, param, activator, caller, true) end

function __lemni_take_fires()
	if #FIRES == 0 then return nil end
	local out = {}
	for i, f in ipairs(FIRES) do out[i] = { f[1], f[2], f[3], f[4] } end
	FIRES = {}
	return out
end

function __lemni_accept_input(idx, input, param, activator, caller, direct)
	local e = wrap(idx)
	if not IsValid(e) and idx ~= 0 then return false end
	activator = activator or NULL
	caller = caller or NULL
	if __lemni_prun("AcceptInput", e, input, activator, caller, param) == true then return true end
	if call_ent(e, "AcceptInput", input, activator, caller, param) == true then return true end
	if string.lower(input) == "kill" or string.lower(input) == "killhierarchy" then
		if SCRIPTED[idx] then e:Remove() return true end
	end
	return false
end

function __lemni_spawn_map_ent(class, kv)
	local e = ents.Create(class)
	if not IsValid(e) then return -1 end
	for _, p in ipairs(kv) do e:SetKeyValue(p[1], p[2]) end
	e:Spawn()
	e:Activate()
	return e:EntIndex()
end

function __lemni_map_ent_created(idx, kv)
	local e = wrap(idx)
	if not IsValid(e) then return end
	local s = state(e)
	for _, p in ipairs(kv) do
		local k, v = p[1], p[2]
		local r = __lemni_prun("EntityKeyValue", e, k, v)
		if r ~= nil and r ~= true then v = tostring(r) end
		s.kv[k] = v
		if string.lower(k) == "targetname" then s.name = v end
	end
	__lemni_hrun("OnEntityCreated", e)
end

function __lemni_ent_removed(idx)
	SCRIPTED[idx] = nil
	THINK_NEXT[idx] = nil
end

function EntityMeta:NextThink(t)
	local i = IDX[self]
	if i then THINK_NEXT[i] = think_tick(t) end
end
E.think_wep = setmetatable({}, { __mode = "k" })
function __lemni_ent_think(now)
	local THINK_WEP = E.think_wep
	local sn = (E.sweep_n or 0) + 1
	if sn >= 66 then
		sn = 0
		local hd = GetConVarNumber("lemni_entity_hibernation") or 0
		if hd > 0 then
			local d = math.max(GetConVarNumber("lemni_entity_hibernation_distance") or 4000, 256)
			E.hib_d2 = d * d
			E.hib_iv = math.max(GetConVarNumber("lemni_entity_hibernation_interval") or 1, 0.1)
		else
			E.hib_d2 = nil
		end
		for e in pairs(TABLES) do if not valid(e) then TABLES[e] = nil end end
		for e in pairs(STATE) do if not valid(e) then STATE[e] = nil end end
		for i, e in pairs(cache) do if not valid(e) then cache[i] = nil E.CSER[i] = nil end end
	end
	E.sweep_n = sn
	local hib_d2, hib_iv, hp = E.hib_d2, E.hib_iv, nil
	local hpol, hcls = E.hib_policy, E.hib_class
	if hpol and next(hpol) == nil then hpol = nil end
	if hcls and next(hcls) == nil then hcls = nil end
	local tick = engine.TickCount()
	if hib_d2 or hpol or hcls then
		hp = {}
		for _, p in ipairs(player.GetHumans()) do hp[#hp + 1] = p:GetPos() end
	end
	for idx, e in pairs(SCRIPTED) do
		local isw = THINK_WEP[e]
		if isw == nil and valid(e) then
			isw = e:IsWeapon() and true or false
			THINK_WEP[e] = isw
		end
		if not valid(e) then
			SCRIPTED[idx] = nil
			THINK_NEXT[idx] = nil
		elseif isw then
		else
			local nt = THINK_NEXT[idx]
			if nt and nt <= tick then
				THINK_NEXT[idx] = nil
				local t = TABLES[e]
				local f = t and rawget(t, "Think")
				if type(f) == "function" then
					local far = false
					local pm = (hpol and hpol[e]) or (hcls and hcls[CLASSES[e] or ""])
					if pm == 2 then
						far = true
					elseif pm ~= 1 and hib_d2 and hp and not IsValid(e:GetParent()) then
						far = true
						local o = e:GetPos()
						for i = 1, #hp do
							if o:DistToSqr(hp[i]) <= hib_d2 then far = false break end
						end
					end
					local ok, r = pcall(f, e)
					if not ok then ErrorNoHalt(tostring(r) .. "\n") end
					if not (ok and r == true) then
						THINK_NEXT[idx] = think_tick(now + 0.2)
					end
					if far and THINK_NEXT[idx] then
						THINK_NEXT[idx] = math.max(THINK_NEXT[idx], think_tick(now + (hib_iv or 1)))
					end
				else
					THINK_NEXT[idx] = think_tick(now + 1)
				end
			end
		end
	end
end

E.RMPEND = {}
function EntityMeta:Remove()
	local i = IDX[self]
	if not i or i <= 0 or not valid(self) then return end
	local s = state(self)
	if s.removing then return end
	s.removing = true
	local p = E.RMPEND
	p[#p + 1] = self
end
function __lemni_remove_now(self)
	local i = IDX[self]
	if not i or i <= 0 or not valid(self) then return end
	local s = state(self)
	if s.removed then return end
	s.removing = true
	s.removed = true
	call_ent(self, "OnRemove")
	__lemni_hrun("EntityRemoved", self, false)
	local dor = s.dor
	if dor then
		s.dor = nil
		for _, e in ipairs(dor) do if IsValid(e) then e:Remove() end end
	end
	SCRIPTED[i] = nil
	THINK_NEXT[i] = nil
	local q = E.RMQ
	q[#q + 1] = i
	q[#q + 1] = SERIAL[self]
	q[#q + 1] = self
	if E.c_physvalid and E.c_physvalid(i) ~= 0 then E.setint(i, "phys_detach", 1) end
	local kids = E.CHILDREN[i]
	if kids then
		E.CHILDREN[i] = nil
		for c in pairs(kids) do
			local ci = IDX[c]
			if ci and ci > 0 and valid(c) and not c:IsPlayer() and E.get(ci, "parent") == i then c:Remove() end
		end
	end
end
E.RMQ = {}
E.CHILDREN = {}
E.BORN = {}
__lemni_born = E.BORN
function __lemni_remove_pending()
	local rounds = 0
	while #E.RMPEND > 0 and rounds < 64 do
		rounds = rounds + 1
		local p = E.RMPEND
		E.RMPEND = {}
		for k = 1, #p do __lemni_remove_now(p[k]) end
	end
end
function __lemni_remove_flush()
	local q = E.RMQ
	if #q == 0 then return end
	E.RMQ = {}
	for k = 1, #q, 3 do
		local i, sr, e = q[k], q[k + 1], q[k + 2]
		if sr == nil or E.serial(i) == sr then E.remove(i) end
		if e then TABLES[e] = nil end
	end
end


player = player or {}
local function allplayers()
	local gp = E.GENP
	local c = E.pcache
	if gp and c and c.gen == gp[0] then
		local out, n = {}, c.n
		for i = 1, n do out[i] = c[i] end
		return out
	end
	local out = {}
	for _, i in ipairs(E.players()) do out[#out + 1] = wrap(i) end
	if gp then
		c = { gen = gp[0], n = #out }
		for i = 1, #out do c[i] = out[i] end
		E.pcache = c
	end
	return out
end
function player.GetAll() return allplayers() end
E.HBC = {}
function E.hbcache(bots)
	local gp = E.GENP
	local g = gp and gp[0]
	local c = E.HBC[bots]
	if not (g and c and c.g == g) then
		c = { g = g, n = 0 }
		for _, p in ipairs(allplayers()) do if p:IsBot() == bots then c.n = c.n + 1 c[c.n] = p end end
		E.HBC[bots] = c
	end
	local out, n = {}, c.n
	for k = 1, n do out[k] = c[k] end
	return out
end
function player.GetHumans() return E.hbcache(false) end
function player.GetBots() return E.hbcache(true) end
function player.GetCount()
	local gp, pc = E.GENP, E.pccount
	if gp and pc and pc[1] == gp[0] then return pc[2] end
	local sp = E.SERP
	local mp = E.maxp
	if not mp then mp = game.MaxPlayers() E.maxp = mp end
	if not sp or not mp then return #E.players() end
	local n = 0
	for i = 1, mp do
		if sp[i] ~= 0 then n = n + 1 end
	end
	if gp then E.pccount = { gp[0], n } end
	return n
end
function player.GetByID(i) local p = Entity(i) if IsValid(p) and p:IsPlayer() then return p end return NULL end
function player.GetBySteamID(s) for _, p in ipairs(allplayers()) do if p:SteamID() == s then return p end end return false end
function player.GetBySteamID64(s) s = tostring(s) for _, p in ipairs(allplayers()) do if p:SteamID64() == s then return p end end return false end
function player.GetByUniqueID(s) for _, p in ipairs(allplayers()) do if tostring(p:UniqueID()) == tostring(s) then return p end end return false end
function player.GetByAccountID(s) for _, p in ipairs(allplayers()) do if p:AccountID() == tonumber(s) then return p end end return false end
function player.CreateNextBot(name) return NULL end

game = game or {}
function game.GetWorld() return Entity(0) end

function PrintMessage(kind, msg) E.print(-1, kind, tostring(msg)) end
function BroadcastLua(code) E.sendlua(-1, code) end

function util.PrecacheModel(m) return E.precache_model(tostring(m)) end
function util.PrecacheSound(s) return E.precache_sound(tostring(s)) end

local AMMO = {}
local AMMO_BY_NAME = {}
do
local STOCK_AMMO = {
	{ name = "AR2", dmgtype = 2, tracer = 4, plydmg = "sk_plr_dmg_ar2", npcdmg = "sk_npc_dmg_ar2", maxcarry = "sk_max_ar2", force = 667.97302246094, flags = 0, minsplash = 4, maxsplash = 8 },
	{ name = "AR2AltFire", dmgtype = 67108864, tracer = 0, plydmg = 0, npcdmg = 0, maxcarry = "sk_max_ar2_altfire", force = 0, flags = 0, minsplash = 4, maxsplash = 8 },
	{ name = "Pistol", dmgtype = 2, tracer = 4, plydmg = "sk_plr_dmg_pistol", npcdmg = "sk_npc_dmg_pistol", maxcarry = "sk_max_pistol", force = 667.97302246094, flags = 0, minsplash = 4, maxsplash = 8 },
	{ name = "SMG1", dmgtype = 2, tracer = 4, plydmg = "sk_plr_dmg_smg1", npcdmg = "sk_npc_dmg_smg1", maxcarry = "sk_max_smg1", force = 667.97302246094, flags = 0, minsplash = 4, maxsplash = 8 },
	{ name = "357", dmgtype = 2, tracer = 4, plydmg = "sk_plr_dmg_357", npcdmg = "sk_npc_dmg_357", maxcarry = "sk_max_357", force = 10905.681640625, flags = 0, minsplash = 4, maxsplash = 8 },
	{ name = "XBowBolt", dmgtype = 2, tracer = 1, plydmg = "sk_plr_dmg_crossbow", npcdmg = "sk_npc_dmg_crossbow", maxcarry = "sk_max_crossbow", force = 17449.08984375, flags = 0, minsplash = 4, maxsplash = 8 },
	{ name = "Buckshot", dmgtype = 536870914, tracer = 1, plydmg = "sk_plr_dmg_buckshot", npcdmg = "sk_npc_dmg_buckshot", maxcarry = "sk_max_buckshot", force = 1308.6817626953, flags = 0, minsplash = 4, maxsplash = 8 },
	{ name = "RPG_Round", dmgtype = 8, tracer = 0, plydmg = "sk_plr_dmg_rpg_round", npcdmg = "sk_npc_dmg_rpg_round", maxcarry = "sk_max_rpg_round", force = 0, flags = 0, minsplash = 4, maxsplash = 8 },
	{ name = "SMG1_Grenade", dmgtype = 8, tracer = 0, plydmg = "sk_plr_dmg_smg1_grenade", npcdmg = "sk_npc_dmg_smg1_grenade", maxcarry = "sk_max_smg1_grenade", force = 0, flags = 0, minsplash = 4, maxsplash = 8 },
	{ name = "Grenade", dmgtype = 8, tracer = 0, plydmg = "sk_plr_dmg_grenade", npcdmg = "sk_npc_dmg_grenade", maxcarry = "sk_max_grenade", force = 0, flags = 0, minsplash = 4, maxsplash = 8 },
	{ name = "slam", dmgtype = 8, tracer = 0, plydmg = 0, npcdmg = 0, maxcarry = 5, force = 0, flags = 0, minsplash = 4, maxsplash = 8 },
	{ name = "AlyxGun", dmgtype = 2, tracer = 1, plydmg = "sk_plr_dmg_alyxgun", npcdmg = "sk_npc_dmg_alyxgun", maxcarry = "sk_max_alyxgun", force = 667.97302246094, flags = 0, minsplash = 4, maxsplash = 8 },
	{ name = "SniperRound", dmgtype = 1073741826, tracer = 0, plydmg = "sk_plr_dmg_sniper_round", npcdmg = "sk_npc_dmg_sniper_round", maxcarry = "sk_max_sniper_round", force = 10633.0390625, flags = 0, minsplash = 4, maxsplash = 8 },
	{ name = "SniperPenetratedRound", dmgtype = 1073741826, tracer = 0, plydmg = "sk_dmg_sniper_penetrate_plr", npcdmg = "sk_dmg_sniper_penetrate_npc", maxcarry = "sk_max_sniper_round", force = 2453.7783203125, flags = 0, minsplash = 4, maxsplash = 8 },
	{ name = "Thumper", dmgtype = 512, tracer = 0, plydmg = 10, npcdmg = 10, maxcarry = 2, force = 0, flags = 0, minsplash = 4, maxsplash = 8 },
	{ name = "Gravity", dmgtype = 128, tracer = 0, plydmg = 0, npcdmg = 0, maxcarry = 8, force = 0, flags = 0, minsplash = 4, maxsplash = 8 },
	{ name = "Battery", dmgtype = 128, tracer = 0, plydmg = 0, npcdmg = 0, maxcarry = 0, force = 0, flags = 0, minsplash = 4, maxsplash = 8 },
	{ name = "GaussEnergy", dmgtype = 256, tracer = 0, plydmg = "sk_jeep_gauss_damage", npcdmg = "sk_jeep_gauss_damage", maxcarry = "sk_max_gauss_round", force = 14177.385742188, flags = 0, minsplash = 4, maxsplash = 8 },
	{ name = "CombineCannon", dmgtype = 2, tracer = 1, plydmg = "sk_npc_dmg_gunship_to_plr", npcdmg = "sk_npc_dmg_gunship", maxcarry = 0, force = 13500, flags = 0, minsplash = 4, maxsplash = 8 },
	{ name = "AirboatGun", dmgtype = 33554432, tracer = 1, plydmg = "sk_plr_dmg_airboat", npcdmg = "sk_npc_dmg_airboat", maxcarry = 0, force = 16.358522415161, flags = 0, minsplash = 4, maxsplash = 8 },
	{ name = "StriderMinigun", dmgtype = 2, tracer = 1, plydmg = 5, npcdmg = 5, maxcarry = 15, force = 9000, flags = 1, minsplash = 4, maxsplash = 8 },
	{ name = "HelicopterGun", dmgtype = 2, tracer = 4, plydmg = "sk_npc_dmg_helicopter_to_plr", npcdmg = "sk_npc_dmg_helicopter", maxcarry = "sk_max_smg1", force = 1335.9460449219, flags = 3, minsplash = 4, maxsplash = 8 },
	{ name = "9mmRound", dmgtype = 4098, tracer = 1, plydmg = "sk_plr_dmg_9mm_bullet", npcdmg = "sk_npc_dmg_9mm_bullet", maxcarry = "sk_max_9mm_bullet", force = 1806.2535400391, flags = 0, minsplash = 4, maxsplash = 8 },
	{ name = "357Round", dmgtype = 4098, tracer = 0, plydmg = "sk_plr_dmg_357_bullet", npcdmg = "sk_plr_dmg_357_bullet", maxcarry = "sk_max_357_bullet", force = 10633.0390625, flags = 0, minsplash = 4, maxsplash = 8 },
	{ name = "BuckshotHL1", dmgtype = 536870914, tracer = 1, plydmg = "sk_plr_dmg_hl1buckshot", npcdmg = "sk_plr_dmg_hl1buckshot", maxcarry = "sk_max_hl1buckshot", force = 654.34088134766, flags = 0, minsplash = 4, maxsplash = 8 },
	{ name = "XBowBoltHL1", dmgtype = 4098, tracer = 1, plydmg = "sk_plr_dmg_xbow_bolt_plr", npcdmg = 0, maxcarry = "sk_max_xbow_bolt", force = 654.34088134766, flags = 0, minsplash = 4, maxsplash = 8 },
	{ name = "MP5_Grenade", dmgtype = 72, tracer = 0, plydmg = "sk_plr_dmg_mp5_grenade", npcdmg = 0, maxcarry = "sk_max_mp5_grenade", force = 0, flags = 0, minsplash = 4, maxsplash = 8 },
	{ name = "RPG_Rocket", dmgtype = 72, tracer = 0, plydmg = "sk_plr_dmg_rpg", npcdmg = 0, maxcarry = "sk_max_rpg_rocket", force = 0, flags = 0, minsplash = 4, maxsplash = 8 },
	{ name = "Uranium", dmgtype = 1024, tracer = 0, plydmg = 0, npcdmg = 0, maxcarry = "sk_max_uranium", force = 0, flags = 0, minsplash = 4, maxsplash = 8 },
	{ name = "GrenadeHL1", dmgtype = 72, tracer = 0, plydmg = "sk_plr_dmg_hl1grenade", npcdmg = 0, maxcarry = "sk_max_hl1grenade", force = 0, flags = 0, minsplash = 4, maxsplash = 8 },
	{ name = "Hornet", dmgtype = 2, tracer = 0, plydmg = "sk_plr_dmg_hornet", npcdmg = "sk_npc_dmg_hornet", maxcarry = "sk_max_hornet", force = 327.17044067383, flags = 0, minsplash = 4, maxsplash = 8 },
	{ name = "Snark", dmgtype = 4, tracer = 0, plydmg = "sk_snark_dmg_bite", npcdmg = 0, maxcarry = "sk_max_snark", force = 0, flags = 0, minsplash = 4, maxsplash = 8 },
	{ name = "TripMine", dmgtype = 72, tracer = 0, plydmg = "sk_plr_dmg_hl1tripmine", npcdmg = 0, maxcarry = "sk_max_hl1tripmine", force = 0, flags = 0, minsplash = 4, maxsplash = 8 },
	{ name = "Satchel", dmgtype = 72, tracer = 0, plydmg = "sk_plr_dmg_hl1satchel", npcdmg = 0, maxcarry = "sk_max_hl1satchel", force = 0, flags = 0, minsplash = 4, maxsplash = 8 },
	{ name = "12mmRound", dmgtype = 4098, tracer = 1, plydmg = 0, npcdmg = "sk_npc_dmg_12mm_bullet", maxcarry = 0, force = 981.51135253906, flags = 0, minsplash = 4, maxsplash = 8 },
	{ name = "StriderMinigunDirect", dmgtype = 2, tracer = 1, plydmg = 2, npcdmg = 2, maxcarry = 15, force = 9000, flags = 1, minsplash = 4, maxsplash = 8 },
	{ name = "CombineHeavyCannon", dmgtype = 2, tracer = 1, plydmg = 40, npcdmg = 40, maxcarry = 0, force = 90000, flags = 1, minsplash = 4, maxsplash = 8 },
}
for i, a in ipairs(STOCK_AMMO) do
	AMMO[i] = a
	AMMO_BY_NAME[string.lower(a.name)] = i
end
local function ammo_num(v)
	if type(v) == "string" then return GetConVarNumber and GetConVarNumber(v) or 0 end
	return tonumber(v) or 0
end

game = game or {}
local function ammo_register(t)
	if not istable(t) or not t.name then return end
	local key = string.lower(t.name)
	if AMMO_BY_NAME[key] then return end
	local id = #AMMO + 1
	if id > 255 then return end
	AMMO[id] = { name = t.name, maxcarry = t.maxcarry or -2, dmgtype = tonumber(t.dmgtype) or 2, tracer = tonumber(t.tracer) or 0, plydmg = t.plydmg or 0, npcdmg = t.npcdmg or 0, force = tonumber(t.force) or 1000, flags = tonumber(t.flags) or 0, minsplash = tonumber(t.minsplash) or 4, maxsplash = tonumber(t.maxsplash) or 8 }
	AMMO_BY_NAME[key] = id
end
game.AddAmmoType = ammo_register
function __lemni_build_ammo()
	local build = game.BuildAmmoTypes
	if type(build) ~= "function" then return end
	local ok, list = pcall(build)
	if not ok or type(list) ~= "table" then return end
	for _, t in ipairs(list) do
		if istable(t) and isstring(t.name) then ammo_register(t) end
	end
end
function game.GetAmmoID(name)
	if type(name) == "number" then return name end
	return AMMO_BY_NAME[string.lower(tostring(name or ""))] or -1
end
function game.GetAmmoName(id) local a = AMMO[tonumber(id) or -1] return a and a.name or nil end
function game.GetAmmoMax(id)
	local a = AMMO[floor(tonumber(id) or -1)]
	if not a then return 0 end
	if a.maxcarry == -2 then return 9999 end
	return ammo_num(a.maxcarry)
end
function game.GetAmmoData(id)
	local a = AMMO[tonumber(id) or -1]
	if not a then return nil end
	return { name = a.name, dmgtype = a.dmgtype, tracer = a.tracer, plydmg = a.plydmg, npcdmg = a.npcdmg, maxcarry = a.maxcarry, force = a.force, flags = a.flags, minsplash = a.minsplash, maxsplash = a.maxsplash }
end
function game.GetAmmoTypes() local out = {} for i, a in ipairs(AMMO) do out[i] = a.name end return out end
function game.BuildAmmoTypes() return game.GetAmmoTypes() end
function game.GetAmmoDamageType(id) local a = AMMO[tonumber(id) or -1] return a and a.dmgtype or 0 end
function game.GetAmmoForce(id) local a = AMMO[tonumber(id) or -1] return a and a.force or 0 end
function game.GetAmmoPlayerDamage(id) local a = AMMO[tonumber(id) or -1] return a and ammo_num(a.plydmg) or 0 end
function game.GetAmmoNPCDamage(id) local a = AMMO[tonumber(id) or -1] return a and ammo_num(a.npcdmg) or 0 end
end

local function eidx(e) local i = e and IDX[e] if i and i >= 0 then return i end end

E.WCACHE = setmetatable({}, { __mode = "k" })
E.wcached = function(ply)
	local i = eidx(ply)
	if not i then return nil end
	local hp = E.HOTP
	local gen = (hp and i <= 255 and hp[i * 32] ~= 0) and hp[i * 32 + 18] or nil
	local c = E.WCACHE[ply]
	local gp = E.GENP
	local eg = gp and gp[0]
	if c and gen and c.gen == gen then
		if eg and c.egen == eg then return c end
		local list = c.list
		local ok = true
		for k = 1, #list do if not IsValid(list[k]) then ok = false break end end
		if ok then c.egen = eg return c end
	end
	local s = E.get(i, "weapons") or ""
	local list, cls = {}, {}
	for w in string.gmatch(s, "%d+") do
		local e = wrap(tonumber(w))
		if IsValid(e) then list[#list + 1] = e cls[#cls + 1] = e:GetClass() end
	end
	c = { gen = gen, egen = eg, list = list, cls = cls }
	if gen then E.WCACHE[ply] = c end
	return c
end
local function weapon_list(ply)
	local c = E.wcached(ply)
	if not c then return {} end
	local out, list = {}, c.list
	for k = 1, #list do out[k] = list[k] end
	return out
end

function PlayerMeta:GetWeapons() return weapon_list(self) end
function PlayerMeta:GetWeapon(class)
	local c = E.wcached(self)
	if c then
		local cls = c.cls
		for k = 1, #cls do if cls[k] == class then return c.list[k] end end
	end
	return NULL
end
function PlayerMeta:HasWeapon(class)
	local c = E.wcached(self)
	if c then
		local cls = c.cls
		for k = 1, #cls do if cls[k] == class then return true end end
	end
	return false
end
function PlayerMeta:GetActiveWeapon()
	local i = eidx(self)
	if not i then return NULL end
	local hp = E.HOTP
	if hp and i <= 255 and hp[i * 32] ~= 0 then
		local a = hp[i * 32 + 17]
		if a == 0 then return NULL end
		return wrap(a - 1)
	end
	local w = E.get(i, "activeweapon")
	if not w or w < 0 then return NULL end
	return wrap(w)
end
function PlayerMeta:GetViewModel(n)
	local i = eidx(self)
	if not i then return NULL end
	local v = E.get(i, "viewmodel:" .. tostring(math.floor(tonumber(n) or 0)))
	if not v or v < 0 then return NULL end
	return wrap(v)
end
function PlayerMeta:GetHands()
	local i = eidx(self)
	if not i then return NULL end
	local v = E.get(i, "hands")
	if not v or v < 0 then return NULL end
	return wrap(v)
end
function PlayerMeta:SetHands(e) local i = eidx(self) if i then E.setint(i, "hands", eidx(e) or -1) end end

function PlayerMeta:GetAmmoCount(t)
	local i = eidx(self)
	local id = type(t) == "number" and math.floor(t) or game.GetAmmoID(t)
	if not i or not AMMO[id] then return 0 end
	local ak = E.AMMOK
	if not ak then ak = {} E.AMMOK = ak end
	local k = ak[id]
	if not k then k = "ammo:" .. id ak[id] = k end
	return E.get(i, k) or 0
end
function PlayerMeta:SetAmmo(n, t)
	local i = eidx(self)
	local id = type(t) == "number" and math.floor(t) or game.GetAmmoID(t)
	if not i or not AMMO[id] then return end
	E.setint(i, "ammo:" .. id, math.floor(tonumber(n) or 0))
end
function PlayerMeta:GiveAmmo(n, t, hidden)
	local id = type(t) == "number" and math.floor(t) or game.GetAmmoID(t)
	n = math.floor(tonumber(n) or 0)
	if n <= 0 then return 0 end
	if id < 1 or id > #AMMO then return 0 end
	local over = GetConVarNumber and GetConVarNumber("gmod_maxammo") or 0
	local max = over > 0 and over or game.GetAmmoMax(id)
	local old = self:GetAmmoCount(id)
	local add = math.min(n, max - old)
	if add < 1 then return 0 end
	if not hidden then self:EmitSound("BaseCombatCharacter.AmmoPickup") end
	self:SetAmmo(old + add, id)
	__lemni_prun("PlayerAmmoChanged", self, id, old, old + add)
	return add
end
function PlayerMeta:RemoveAmmo(n, t) self:SetAmmo(math.max(0, self:GetAmmoCount(t) - (tonumber(n) or 0)), t) end
function PlayerMeta:RemoveAllAmmo() for id = 1, #AMMO do if self:GetAmmoCount(id) > 0 then self:SetAmmo(0, id) end end end
function PlayerMeta:StripAmmo() self:RemoveAllAmmo() end
function PlayerMeta:GetAmmo() local out = {} for id = 1, #AMMO do local c = self:GetAmmoCount(id) if c > 0 then out[id] = c end end return out end

local function wprop(w, k, def) local i = eidx(w) if not i then return def end local v = __lemni_hprop(i, k) if v == nil then return def end return v end
local function wset(w, k, v) local i = eidx(w) if i then E.setint(i, "prop:" .. k, math.floor(tonumber(v) or 0)) end end
function WeaponMeta:Clip1()
	local i, hp = eidx(self), E.HOTP
	if hp and i and i < 8192 then
		local m = hp[i * 32]
		if m ~= 0 then if bit.band(m, 512) ~= 0 then return hp[i * 32 + 9] - 1 end return -1 end
	end
	return wprop(self, "m_iClip1", 0) - 1
end
function WeaponMeta:Clip2()
	local i, hp = eidx(self), E.HOTP
	if hp and i and i < 8192 then
		local m = hp[i * 32]
		if m ~= 0 then if bit.band(m, 1024) ~= 0 then return hp[i * 32 + 10] - 1 end return -1 end
	end
	return wprop(self, "m_iClip2", 0) - 1
end
function WeaponMeta:SetClip1(n)
	local s = STATE[self]
	if s and s.load_default_ammo then s.load_default_ammo[1] = false end
	wset(self, "m_iClip1", math.min(math.max(math.floor(tonumber(n) or 0), -1), 65534) + 1)
end
function WeaponMeta:SetClip2(n)
	local s = STATE[self]
	if s and s.load_default_ammo then s.load_default_ammo[2] = false end
	wset(self, "m_iClip2", math.min(math.max(math.floor(tonumber(n) or 0), -1), 65534) + 1)
end
function WeaponMeta:GetPrimaryAmmoType()
	local t = TABLES[self]
	if t and t.Primary and t.Primary.Ammo then return game.GetAmmoID(t.Primary.Ammo) end
	return wprop(self, "m_iPrimaryAmmoType", -1)
end
function WeaponMeta:GetSecondaryAmmoType()
	local t = TABLES[self]
	if t and t.Secondary and t.Secondary.Ammo then return game.GetAmmoID(t.Secondary.Ammo) end
	return wprop(self, "m_iSecondaryAmmoType", -1)
end
function WeaponMeta:GetMaxClip1() local t = TABLES[self] return t and t.Primary and t.Primary.ClipSize or -1 end
function WeaponMeta:GetMaxClip2() local t = TABLES[self] return t and t.Secondary and t.Secondary.ClipSize or -1 end
function WeaponMeta:IsScripted() return SCRIPTED[eidx(self) or -1] ~= nil end
function WeaponMeta:IsWeapon() return true end
function WeaponMeta:GetSlot() local t = TABLES[self] return t and t.Slot or 0 end
function WeaponMeta:GetSlotPos() local t = TABLES[self] if not t then return 0 end return (tonumber(t.SlotPos) or 1) * 100 end
function WeaponMeta:GetPrintName() local t = TABLES[self] return t and t.PrintName or self:GetClass() end
function WeaponMeta:GetWeaponViewModel() local t = TABLES[self] return t and t.ViewModel or "" end
function WeaponMeta:GetWeaponWorldModel() local t = TABLES[self] return t and t.WorldModel or "" end
function WeaponMeta:HasAmmo()
	local a1, a2 = self:GetPrimaryAmmoType() or -1, self:GetSecondaryAmmoType() or -1
	if a1 < 0 and a2 < 0 then return true end
	local o = self:GetOwner()
	if self:Clip1() > 0 or self:Clip2() > 0 then return true end
	if IsValid(o) and o:IsPlayer() then return o:GetAmmoCount(self:GetPrimaryAmmoType()) > 0 or o:GetAmmoCount(self:GetSecondaryAmmoType()) > 0 end
	return false
end
function WeaponMeta:SetNextPrimaryFire(t) local i = IDX[self] t = tonumber(t) or 0 state(self).npf = t if i then E.setnum(i, "prop:m_flNextPrimaryAttack", t) end end
function WeaponMeta:SetNextSecondaryFire(t) local i = IDX[self] t = tonumber(t) or 0 state(self).nsf = t if i then E.setnum(i, "prop:m_flNextSecondaryAttack", t) end end
function WeaponMeta:GetNextPrimaryFire()
	local i, hp, hd = IDX[self], E.HOTP, E.HOTD
	if hp and hd and i and i > 0 and i < 8192 and hp[i * 32] ~= 0 and bit.band(hp[i * 32 + 19], 1) ~= 0 then return hd[i * 16 + 10] end
	local v = i and E.get(i, "prop:m_flNextPrimaryAttack") if type(v) == "number" then return v end return state(self).npf or 0
end
function WeaponMeta:GetNextSecondaryFire()
	local i, hp, hd = IDX[self], E.HOTP, E.HOTD
	if hp and hd and i and i > 0 and i < 8192 and hp[i * 32] ~= 0 and bit.band(hp[i * 32 + 19], 2) ~= 0 then return hd[i * 16 + 11] end
	local v = i and E.get(i, "prop:m_flNextSecondaryAttack") if type(v) == "number" then return v end return state(self).nsf or 0
end
function WeaponMeta:SetHoldType(h)
	state(self).holdtype = h
	local hi = IDX[self]
	if hi and hi > 0 then E.setstr(hi, "prop:m_strHoldType", tostring(h)) end
	local f = self.SetWeaponHoldType
	if type(f) == "function" then
		local ok, err = pcall(f, self, h)
		if not ok then ErrorNoHalt(tostring(err) .. "\n") end
	end
end
function WeaponMeta:GetHoldType() local t = TABLES[self] return state(self).holdtype or (t and t.HoldType) or "normal" end
function WeaponMeta:SetLastShootTime(t) state(self).lastshoot = t or CurTime() end
function WeaponMeta:LastShootTime() return state(self).lastshoot or 0 end
function WeaponMeta:SetDeploySpeed(s) state(self).deployspeed = s end
function WeaponMeta:GetDeploySpeed() return state(self).deployspeed or math.Clamp(GetConVarNumber and GetConVarNumber("sv_defaultdeployspeed") or 4, 0.1, 10) end
function WeaponMeta:AllowsAutoSwitchFrom() local t = TABLES[self] if t and t.AutoSwitchFrom ~= nil then return t.AutoSwitchFrom end return true end
function WeaponMeta:AllowsAutoSwitchTo() local t = TABLES[self] if t and t.AutoSwitchTo ~= nil then return t.AutoSwitchTo end return true end
function WeaponMeta:IsWeaponVisible() return not self:GetNoDraw() end
function WeaponMeta:SendWeaponAnim(act) state(self).activity = act end
function WeaponMeta:SetActivity(act) state(self).activity = act end
function WeaponMeta:GetActivity() return state(self).activity or 0 end
function WeaponMeta:GetWeight() local t = TABLES[self] return t and t.Weight or 0 end
function WeaponMeta:CallOnClient(name, arg)
	local o = self:GetOwner()
	if IsValid(o) and o:IsPlayer() then o:SendLua("local w = Entity(" .. self:EntIndex() .. ") if IsValid(w) and w[" .. string.format("%q", tostring(name)) .. "] then w[" .. string.format("%q", tostring(name)) .. "](w, " .. string.format("%q", tostring(arg or "")) .. ") end") end
end
function WeaponMeta:DefaultReload(act)
	local o = self:GetOwner()
	if not IsValid(o) or not o:IsPlayer() then return false end
	local max = self:GetMaxClip1()
	local clip = self:Clip1()
	if max <= 0 or clip >= max then return false end
	local id = self:GetPrimaryAmmoType()
	local have = o:GetAmmoCount(id)
	if have <= 0 then return false end
	local take = math.min(max - clip, have)
	self:SetClip1(clip + take)
	o:RemoveAmmo(take, id)
	self:SendWeaponAnim(act)
	return true
end

function PlayerMeta:SelectWeapon(class)
	local w = class
	if type(class) == "string" then w = self:GetWeapon(class) end
	if not IsValid(w) then return end
	local old = self:GetActiveWeapon()
	if old == w then return end
	if __lemni_can_switch and not __lemni_can_switch(self, old, w) then return end
	if __lemni_prun("PlayerSwitchWeapon", self, old, w) == true then return end
	if IsValid(old) then
		if __lemni_holster then
			if __lemni_holster(self, old, w) == false then return end
		else
			local r = call_ent(old, "Holster", w)
			if r == false then return end
		end
	end
	E.setint(IDX[self], "activeweapon", IDX[w])
	if __lemni_pre_deploy then __lemni_pre_deploy(self, w, old) end
	call_ent(w, "Deploy")
end
function PlayerMeta:SetActiveWeapon(w) local i = eidx(self) if i then E.setint(i, "activeweapon", eidx(w) or -1) end end
function PlayerMeta:SwitchToDefaultWeapon()
	local def = self:GetInfo("cl_defaultweapon")
	if def and def ~= "" and self:HasWeapon(def) then self:SelectWeapon(def) end
end

function PlayerMeta:Give(class, noAmmo)
	local i = eidx(self)
	if not i then return NULL end
	class = tostring(class or "")
	if self:HasWeapon(class) then
		return NULL
	end
	local w = ents.Create(class)
	if not IsValid(w) then return NULL end
	local t = TABLES[w]
	if t and (t.ViewModel or t.WorldModel) then
		E.setstr(IDX[w], "weaponmodels", tostring(t.ViewModel or "") .. "|" .. tostring(t.WorldModel or ""))
		if t.WorldModel and t.WorldModel ~= "" then w:SetModel(t.WorldModel) end
	end
	w:SetPos(self:GetPos())
	w:Spawn()
	if not w:IsWeapon() then return w end
	if __lemni_prun("PlayerCanPickupWeapon", self, w) == false then w:Remove() return NULL end
	__lemni_prun("WeaponEquip", w, self)
	if not IsValid(w) then return NULL end
	if not E.setint(i, "give", IDX[w]) then w:Remove() return NULL end
	if t then
		local s = state(w)
		local load_default = s.load_default_ammo
		s.load_default_ammo = nil
		for slot, info in ipairs({ t.Primary or false, t.Secondary or false }) do
			if info then
				local id = E.swep_ammo_type(IDX[w], slot, info)
				if not noAmmo and load_default and load_default[slot] then
					local size = tonumber(info.ClipSize) or -1
					local default = tonumber(info.DefaultClip) or -1
					local reserve = default
					if size >= 0 then
						local clip = math.min(default, size)
						if slot == 1 then w:SetClip1(clip) else w:SetClip2(clip) end
						reserve = default - clip
					end
					if id > 0 and reserve > 0 then self:GiveAmmo(reserve, id, true) end
				end
			end
		end
	end
	if __lemni_engine_equip then __lemni_engine_equip(w, self, noAmmo) end
	call_ent(w, "Equip", self)
	call_ent(w, "OwnerChanged")
	local cur = self:GetActiveWeapon()
	if not IsValid(cur) or (__lemni_should_autoswitch and __lemni_should_autoswitch(cur, w)) then __lemni_select_weapon_raw(self, w) end
	if t and noAmmo then
		if w:Clip1() >= 0 then w:SetClip1(0) end
		if w:Clip2() >= 0 then w:SetClip2(0) end
	end
	return w
end

function PlayerMeta:StripWeapon(class)
	local w = self:GetWeapon(class)
	if IsValid(w) then
		E.setint(IDX[self], "strip", IDX[w])
		w:Remove()
	end
end
function PlayerMeta:StripWeapons()
	for _, w in ipairs(self:GetWeapons()) do
		E.setint(IDX[self], "strip", IDX[w])
		w:Remove()
	end
end
function PlayerMeta:DropWeapon(w, target, vel)
	w = w or self:GetActiveWeapon()
	if not IsValid(w) then return end
	E.setint(IDX[self], "strip", IDX[w])
	call_ent(w, "OnDrop")
	if not IsValid(w) then return end
	w:SetPos(self:GetShootPos() + self:GetAimVector() * 32)
	w:SetCollisionGroup(COLLISION_GROUP_WEAPON or 11)
	w:PhysicsInit(SOLID_VPHYSICS or 6)
	local v
	if vel then
		v = Vector(vel)
		if v:Length() > 400 then v = v:GetNormalized() * 400 end
	elseif target then
		v = (target - w:WorldSpaceCenter()):GetNormalized() * 400
	else
		v = self:GetAimVector() * 400
	end
	local ph = w:GetPhysicsObject()
	if IsValid(ph) then
		ph:Wake()
		ph:AddVelocity(v)
		ph:AddAngleVelocity(Vector(200, 200, 200))
	else
		w:SetVelocity(v)
	end
	if not IsValid(self:GetActiveWeapon()) then self:SwitchToDefaultWeapon() end
end
function PlayerMeta:DropNamedWeapon(class) self:DropWeapon(self:GetWeapon(class)) end
function __lemni_pickup_weapon(ply, w)
	if not IsValid(ply) or not IsValid(w) then return false end
	__lemni_prun("WeaponEquip", w, ply)
	if IsValid(ply) and IsValid(w) and E.setint(IDX[ply], "give", IDX[w]) then
		if __lemni_engine_equip then __lemni_engine_equip(w, ply, false) end
		call_ent(w, "Equip", ply)
		return true
	end
	return false
end
function PlayerMeta:PickupWeapon(w)
	if not IsValid(w) then return false end
	if __lemni_prun("PlayerCanPickupWeapon", self, w) == false then return false end
	return __lemni_pickup_weapon(self, w)
end

function __lemni_select_weapon(pidx, widx)
	local p = wrap(pidx)
	local w = wrap(widx)
	if not IsValid(p) or not IsValid(w) then return end
	if w:GetOwner() ~= p then return end
	__lemni_select_weapon_raw(p, w)
end

function EntityMeta:SetParent(p, att)
	local i = eidx(self)
	if not i then return end
	local ch = E.CHILDREN
	local old = E.get(i, "parent")
	if old and old >= 0 and ch[old] then ch[old][self] = nil end
	local np = eidx(p)
	if np and np >= 0 then
		local t = ch[np]
		if not t then t = setmetatable({}, { __mode = "k" }) ch[np] = t end
		t[self] = true
	end
	E.setint(i, "parent", np or -1)
	if att then E.setint(i, "prop:m_iParentAttachment", math.max(0, math.floor(tonumber(att) or 0))) end
end
function EntityMeta:GetParent()
	local i = eidx(self)
	if not i then return NULL end
	local p = E.get(i, "parent")
	if not p or p < 0 then return NULL end
	return wrap(p)
end
function EntityMeta:GetChildren()
	local out = {}
	local me = eidx(self)
	if not me then return out end
	for _, e in ipairs(ents.GetAll()) do
		if eidx(e) ~= me and E.get(eidx(e), "parent") == me then out[#out + 1] = e end
	end
	return out
end
function EntityMeta:GetEffects()
	local i, hp = IDX[self], E.HOTP
	if hp and i and i >= 0 and i < 8192 then
		local m = hp[i * 32]
		if m ~= 0 then if bit.band(m, 32) ~= 0 then return hp[i * 32 + 5] end return 0 end
	end
	return num(self, "effects")
end
function EntityMeta:AddEffects(f) local i = eidx(self) if i then E.setint(i, "effects", bit.bor(num(self, "effects"), f)) end end
function EntityMeta:RemoveEffects(f) local i = eidx(self) if i then E.setint(i, "effects", bit.band(num(self, "effects"), bit.bnot(f))) end end
function EntityMeta:IsEffectActive(f) return bit.band(num(self, "effects"), f) ~= 0 end
function EntityMeta:SetEffects(f) local i = eidx(self) if i then E.setint(i, "effects", math.floor(f)) end end
function EntityMeta:DrawShadow(b) if b then self:RemoveEffects(16) else self:AddEffects(16) end end
function EntityMeta:SetTransmitWithParent(b) state(self).twp = b end
function EntityMeta:DeleteOnRemove(e)
	local s = state(self)
	s.dor = s.dor or {}
	s.dor[#s.dor + 1] = e
end
function EntityMeta:DontDeleteOnRemove(e)
	local s = STATE[self]
	if not s or not s.dor then return end
	for k, v in ipairs(s.dor) do if v == e then table.remove(s.dor, k) return end end
end

function PlayerMeta:SetClassID(id) local i = eidx(self) if i then E.setint(i, "prop:m_PlayerClass", math.floor(tonumber(id) or 0)) end end
function PlayerMeta:GetClassID()
	local i = eidx(self)
	if not i then return 0 end
	local hp = E.HOTP
	if hp and i < 8192 then
		local m = hp[i * 32]
		if m ~= 0 then if bit.band(m, 64) ~= 0 then return hp[i * 32 + 6] end return 0 end
	end
	return E.get(i, "prop:m_PlayerClass") or 0
end

local MDL_CACHE = {}
local mdlload = __lemni_mdl
do
local SEQIDX = setmetatable({}, { __mode = "k" })
function __lemni_model_info(path)
	if not path or path == "" then return nil end
	local key = string.lower(path)
	local m = MDL_CACHE[key]
	if m == nil then
		m = mdlload(key) or false
		local shared = m and SEQIDX[m.seqnames]
		if shared then
			m.seqbyname, m.seqbyact = shared[1], shared[2]
		elseif m then
			m.seqbyname = {}
			m.seqbyact = {}
			SEQIDX[m.seqnames] = { m.seqbyname, m.seqbyact }
			local names, acts = m.seqnames, m.seqacts
			for i = 1, m.seqcount do
				local idx = i - 1
				local ln = string.lower(names[i])
				if m.seqbyname[ln] == nil then m.seqbyname[ln] = idx end
				if acts[i] ~= "" then
					local la = string.lower(acts[i])
					m.seqbyact[la] = m.seqbyact[la] or {}
					table.insert(m.seqbyact[la], idx)
				end
			end
		end
		if m then
			m.bonebyname = {}
			for i, b in ipairs(m.bones) do m.bonebyname[string.lower(b.name)] = i - 1 end
			m.attbyname = {}
			for i, a in ipairs(m.attachments) do m.attbyname[string.lower(a.name)] = i end
		end
		MDL_CACHE[key] = m
	end
	return m or nil
end
end
local minfo = __lemni_model_info

local ACT_NAMES
local function act_name(act)
	if type(act) == "string" then return string.lower(act) end
	if not ACT_NAMES then
		ACT_NAMES = {}
		for k, v in pairs(_G) do
			if type(k) == "string" and k:sub(1, 4) == "ACT_" and type(v) == "number" and ACT_NAMES[v] == nil then ACT_NAMES[v] = string.lower(k) end
		end
	end
	local n = ACT_NAMES[act]
	if n == nil and type(act) == "number" and act >= 2051 then
		n = util.GetActivityNameByID(act)
		if n then n = string.lower(n) end
	end
	return n
end

local function emdl(e)
	local mdl = e:GetModel()
	local m = minfo(mdl)
	if not m and mdl and string.lower(string.sub(mdl, -4)) == ".mdl" then m = minfo("models/error.mdl") end
	return m
end

function EntityMeta:GetNumBodyGroups() local m = emdl(self) return m and #m.bodyparts or 1 end
function EntityMeta:GetBodygroupCount(g) local m = emdl(self) local bp = m and m.bodyparts[(tonumber(g) or 0) + 1] return bp and bp.num or 0 end
function EntityMeta:GetBodygroupName(g) local m = emdl(self) local bp = m and m.bodyparts[(tonumber(g) or 0) + 1] return bp and bp.name or "" end
function EntityMeta:FindBodygroupByName(name)
	local m = emdl(self)
	if not m then return -1 end
	name = string.lower(tostring(name))
	for i, bp in ipairs(m.bodyparts) do if string.lower(bp.name) == name then return i - 1 end end
	return -1
end
function EntityMeta:GetBodygroup(g)
	local m = emdl(self)
	local bp = m and m.bodyparts[(tonumber(g) or 0) + 1]
	if not bp or bp.num == 0 or bp.base == 0 then return 0 end
	return math.floor(num(self, "prop:m_nBody") / bp.base) % bp.num
end
function EntityMeta:SetBodygroup(g, v)
	local i = IDX[self]
	if not i or i < 0 then return end
	local m = emdl(self)
	local bp = m and m.bodyparts[(tonumber(g) or 0) + 1]
	if not bp or bp.num == 0 or bp.base == 0 then return end
	v = math.Clamp(math.floor(tonumber(v) or 0), 0, bp.num - 1)
	local body = num(self, "prop:m_nBody")
	local cur = math.floor(body / bp.base) % bp.num
	E.setint(i, "prop:m_nBody", body - cur * bp.base + v * bp.base)
end
function EntityMeta:SetBodyGroups(str)
	str = tostring(str or "")
	for k = 1, #str do
		local c = str:sub(k, k)
		local v = tonumber(c, 36)
		if v then self:SetBodygroup(k - 1, v) end
	end
end
function EntityMeta:GetBodyGroups()
	local m = emdl(self)
	local out = {}
	if not m then return out end
	for i, bp in ipairs(m.bodyparts) do
		local sub = {}
		for j, n in ipairs(bp.models) do sub[j - 1] = n end
		out[i] = { id = i - 1, name = bp.name, num = bp.num, submodels = sub }
	end
	return out
end
function EntityMeta:SkinCount() local m = emdl(self) return m and math.max(1, m.skins) or 1 end
function EntityMeta:GetMaterials() local m = emdl(self) return m and table.Copy(m.materials) or {} end
function EntityMeta:GetModelRadius()
	local m = emdl(self)
	if not m then return 0 end
	local r = 0
	for k = 1, 3 do r = math.max(r, math.abs(m.hullmin[k]), math.abs(m.hullmax[k])) end
	return r
end
function EntityMeta:GetModelBounds()
	local m = emdl(self)
	if not m then
		local i = IDX[self]
		if i then
			local x, y, z = E.get(i, "bmodel_mins")
			local a, b, c = E.get(i, "bmodel_maxs")
			if x and a then return Vector(x, y, z), Vector(a, b, c) end
		end
		return Vector(0, 0, 0), Vector(0, 0, 0)
	end
	return Vector(m.hullmin[1], m.hullmin[2], m.hullmin[3]), Vector(m.hullmax[1], m.hullmax[2], m.hullmax[3])
end
EntityMeta.GetModelRenderBounds = EntityMeta.GetModelBounds
function EntityMeta:GetModelKeyValues() local m = emdl(self) return m and m.keyvalues ~= "" and util.KeyValuesToTable(m.keyvalues) or {} end

function EntityMeta:LookupSequence(name)
	local m = emdl(self)
	if not m then return -1, 0 end
	local ln = string.lower(tostring(name))
	local idx = m.seqbyname[ln]
	if idx == nil then
		local list = m.seqbyact[ln]
		idx = list and list[1]
	end
	if idx == nil then return -1, 0 end
	return idx, m.sequences[idx + 1].duration
end
function EntityMeta:GetSequenceCount() local m = emdl(self) return m and m.seqcount or 0 end
function EntityMeta:GetSequenceName(i) local m = emdl(self) local s = m and m.sequences[(tonumber(i) or 0) + 1] if s then return s.name end return m and "Not Found!" or "Unknown" end
function EntityMeta:GetSequenceList()
	local m = emdl(self)
	local out = {}
	if m then for i = 1, m.seqcount do out[i - 1] = m.seqnames[i] end end
	return out
end
function EntityMeta:SequenceDuration(i)
	local m = emdl(self)
	if not m then return 0 end
	if i == nil then i = num(self, "prop:m_nSequence") end
	local s = m.sequences[(tonumber(i) or 0) + 1]
	return s and s.duration or 0.1
end
function EntityMeta:GetSequenceActivityName(i) local m = emdl(self) local s = m and m.sequences[(tonumber(i) or 0) + 1] return s and s.act or "" end
function EntityMeta:GetSequenceActivity(i)
	local n = self:GetSequenceActivityName(i)
	if n == "" then return -1 end
	return _G[string.upper(n)] or util.GetActivityIDByName(n)
end
function EntityMeta:GetSequenceInfo(i)
	local m = emdl(self)
	local s = m and m.sequences[(tonumber(i) or 0) + 1]
	if not s then return nil end
	return { label = s.name, activityname = s.act, activity = self:GetSequenceActivity(i), actweight = s.weight, flags = s.flags, numblends = 1, fadeintime = 0.2, fadeouttime = 0.2 }
end
function EntityMeta:GetSequenceMoveDist() return 0 end
function E.select_weighted_sequence(self, act, seed)
	local m = emdl(self)
	local an = act_name(act)
	if not m or not an then return -1 end
	local list = m.seqbyact[an]
	if not list or #list == 0 then return -1 end
	if m.seqcount == 1 then return list[1] end
	local cur = num(self, "prop:m_nSequence")
	local cs = m.sequences[cur + 1]
	if cs and cs.act == an and (cs.weight or 0) < 0 then return cur end
	local total = 0
	for _, idx in ipairs(list) do total = total + math.abs(m.sequences[idx + 1].weight or 1) end
	local r
	if seed ~= nil then
		r = __lemni_seeded_animation_index(seed, total - 1)
	else
		r = __lemni_shared_random_int("SelectWeightedSequence", 0, total - 1)
	end
	if r == nil then r = math.random(0, math.max(total - 1, 0)) end
	for _, idx in ipairs(list) do
		local w = math.abs(m.sequences[idx + 1].weight or 1)
		if r < w then return idx end
		r = r - w
	end
	return list[#list]
end
function EntityMeta:SelectWeightedSequence(act)
	return E.select_weighted_sequence(self, act)
end
function EntityMeta:SelectWeightedSequenceSeeded(act, seed)
	return E.select_weighted_sequence(self, act, tonumber(seed) or 0)
end
function EntityMeta:GetSequence() return num(self, "prop:m_nSequence") end
function EntityMeta:ResetSequence(seq)
	local i = IDX[self]
	if not i or i < 0 then return end
	if type(seq) == "string" then seq = self:LookupSequence(seq) end
	seq = math.floor(tonumber(seq) or 0)
	if seq < 0 then return end
	E.setint(i, "prop:m_nSequence", seq)
	E.setint(i, "prop:m_nNewSequenceParity", (num(self, "prop:m_nNewSequenceParity") + 1) % 8)
	E.setint(i, "prop:m_nResetEventsParity", (num(self, "prop:m_nResetEventsParity") + 1) % 8)
	E.setnum(i, "prop:m_flCycle", 0)
end
EntityMeta.SetSequence = function(self, seq)
	local i = IDX[self]
	if not i or i < 0 then return end
	if type(seq) == "string" then seq = self:LookupSequence(seq) end
	seq = math.floor(tonumber(seq) or 0)
	if seq >= 0 then E.setint(i, "prop:m_nSequence", seq) end
end
function EntityMeta:ResetSequenceInfo() end
function EntityMeta:GetCycle() return num(self, "prop:m_flCycle") end
function EntityMeta:SetCycle(c) local i = IDX[self] if i and i >= 0 then E.setnum(i, "prop:m_flCycle", math.Clamp(tonumber(c) or 0, 0, 1)) end end
function EntityMeta:GetPlaybackRate() return num(self, "prop:m_flPlaybackRate", 1) end
function EntityMeta:SetPlaybackRate(r) local i = IDX[self] if i and i >= 0 then E.setnum(i, "prop:m_flPlaybackRate", tonumber(r) or 1) end end
function EntityMeta:FrameAdvance() return 0 end

function EntityMeta:LookupBone(name) local m = emdl(self) if not m then return nil end return m.bonebyname[string.lower(tostring(name))] end
function EntityMeta:GetBoneCount() local m = emdl(self) return m and #m.bones or 0 end
function EntityMeta:GetBoneName(i) local m = emdl(self) local b = m and m.bones[(tonumber(i) or 0) + 1] return b and b.name or "__INVALIDBONE__" end
function EntityMeta:GetBoneParent(i) local m = emdl(self) local b = m and m.bones[(tonumber(i) or 0) + 1] return b and b.parent or -1 end
function EntityMeta:GetBonePosition(i)
	local m = emdl(self)
	local b = m and m.bones[(tonumber(i) or 0) + 1]
	if not b then return self:GetPos(), self:GetAngles() end
	return self:LocalToWorld(Vector(b.pos[1], b.pos[2], b.pos[3])), self:GetAngles()
end
function EntityMeta:LookupAttachment(name) local m = emdl(self) if not m then return 0 end return m.attbyname[string.lower(tostring(name))] or 0 end
function EntityMeta:GetAttachments()
	local m = emdl(self)
	local out = {}
	if m then for i, a in ipairs(m.attachments) do out[i] = { id = i, name = a.name } end end
	return out
end
function EntityMeta:GetAttachment(id)
	local m = emdl(self)
	local a = m and m.attachments[tonumber(id) or 0]
	if not a then return nil end
	local aa = a.ang
	return { Pos = self:LocalToWorld(Vector(a.pos[1], a.pos[2], a.pos[3])), Ang = aa and self:LocalToWorldAngles(Angle(aa[1], aa[2], aa[3])) or self:GetAngles(), Bone = a.bone }
end
function EntityMeta:GetNumPoseParameters() local m = emdl(self) return m and #m.pose or 0 end
function EntityMeta:LookupPoseParameter(name)
	local m = emdl(self)
	if not m then return -1 end
	local pi = m.__poseidx
	if not pi then
		pi = {}
		for i, p in ipairs(m.pose) do local k = string.lower(p.name) if pi[k] == nil then pi[k] = i - 1 end end
		m.__poseidx = pi
	end
	if name == nil then return -1 end
	local v = pi[name]
	if v == nil then
		v = pi[string.lower(tostring(name))]
		if v == nil then v = false end
		pi[name] = v
	end
	return v or -1
end
function EntityMeta:GetPoseParameterName(i) local m = emdl(self) local p = m and m.pose[(tonumber(i) or 0) + 1] return p and p.name or "" end
function EntityMeta:GetPoseParameterRange(i) local m = emdl(self) local p = m and m.pose[(tonumber(i) or 0) + 1] if not p then return 0, 1 end return p.start, p["end"] end
function EntityMeta:SetPoseParameter(name, v)
	local idx = type(name) == "number" and name or self:LookupPoseParameter(name)
	if idx < 0 then return end
	state(self).pose = state(self).pose or {}
	state(self).pose[idx] = tonumber(v) or 0
end
function EntityMeta:GetPoseParameter(name)
	local idx = type(name) == "number" and name or self:LookupPoseParameter(name)
	local s = STATE[self]
	return s and s.pose and s.pose[idx] or 0
end
function EntityMeta:ClearPoseParameters() local s = STATE[self] if s then s.pose = nil end end

local function vm_send(vm, seq, rate, w)
	if not IsValid(vm) or seq == nil or seq < 0 then return end
	local i = IDX[vm]
	if not i then return end
	E.setint(i, "prop:m_nSequence", seq)
	E.setint(i, "prop:m_nAnimationParity", (num(vm, "prop:m_nAnimationParity") + 1) % 8)
	E.setnum(i, "anim:restartmain", 0)
	E.setint(i, "prop:m_nNewSequenceParity", (num(vm, "prop:m_nNewSequenceParity") + 1) % 8)
	E.setint(i, "prop:m_nResetEventsParity", (num(vm, "prop:m_nResetEventsParity") + 1) % 8)
	E.setnum(i, "prop:m_flPlaybackRate", rate or 1)
	local wi = IsValid(w) and IDX[w]
	if wi then E.setint(wi, "prop:m_nSequence", seq) end
	state(vm).seqstart = CurTime()
end
function EntityMeta:SendViewModelMatchingSequence(seq) seq = tonumber(seq) if seq then vm_send(self, seq) end end

function WeaponMeta:SendWeaponAnim(act)
	state(self).activity = act
	local o = self:GetOwner()
	if not IsValid(o) or not o:IsPlayer() then return end
	local vm = o:GetViewModel(0)
	if not IsValid(vm) then return end
	local seq = vm:SelectWeightedSequence(act)
	vm_send(vm, seq, 1, self)
	local wi = IDX[self]
	if wi and seq and seq >= 0 then E.setnum(wi, "prop:m_flTimeWeaponIdle", CurTime() + (vm:SequenceDuration(seq) or 0)) end
end

function __lemni_pre_deploy(ply, now, before)
	if not IsValid(now) or now == before then return end
	if __lemni_engine_deploy and __lemni_engine_deploy(ply, now, before) then return end
	local vm = ply:GetViewModel(0)
	if not IsValid(vm) then return end
	local draw = ACT_VM_DRAW or 172
	local seq = vm:SelectWeightedSequence(draw)
	if seq >= 0 then
		local speed = now:GetDeploySpeed()
		local ready = CurTime() + math.max(vm:SequenceDuration(seq), 0) / speed
		state(now).activity = draw
		state(now).vm_idle_at = ready
		vm_send(vm, seq, speed, now)
		E.setnum(IDX[ply], "prop:m_flNextAttack", ready)
		if CLASSES[now] ~= "weapon_physcannon" then
			if now:GetNextPrimaryFire() < ready then now:SetNextPrimaryFire(ready) end
			if now:GetNextSecondaryFire() < ready then now:SetNextSecondaryFire(ready) end
		elseif __lemni_gravgun_deploy then
			__lemni_gravgun_deploy(ply, now)
			state(now).vm_idle_at = ready
		end
	else
		local vi = IDX[vm]
		local speed = now:GetDeploySpeed()
		if vi then
			E.setint(vi, "prop:m_nSequence", 0)
			E.setnum(vi, "prop:m_flPlaybackRate", speed)
		end
		local ready = CurTime()
		E.setnum(IDX[ply], "prop:m_flNextAttack", ready)
		if now:GetNextPrimaryFire() < ready then now:SetNextPrimaryFire(ready) end
		if now:GetNextSecondaryFire() < ready then now:SetNextSecondaryFire(ready) end
	end
	__lemni_prun("OnViewModelChanged", vm, nil, vm:GetModel())
end

local TQ = {}
local function filter_list(filter, out)
	if filter == nil then return out end
	if IDX[filter] then
		local i = IDX[filter]
		if i >= 0 then out[#out + 1] = i end
		return out
	end
	local ft = rawtype(filter)
	if ft == "table" then
		for _, f in pairs(filter) do
			if type(f) == "string" then
				local gp = E.GENP
				local g = gp and gp[0]
				local c = TQ[f]
				if not c or not g or c.gen ~= g then
					c = { gen = g }
					for _, e in ipairs(ents.FindByClass(f)) do local i = IDX[e] if i and i >= 0 then c[#c + 1] = i end end
					TQ[f] = c
				end
				for k = 1, #c do out[#out + 1] = c[k] end
			else
				local i = IDX[f]
				if i and i >= 0 then out[#out + 1] = i end
			end
		end
	elseif ft == "userdata" then
		local i = IDX[filter]
		if i and i >= 0 then out[#out + 1] = i end
	end
	return out
end

E.SLOWT = {}
E.slow_fill = function(...)
	local r = { E.trace_n(...) }
	for k = 1, 17 do E.SLOWT[15 + k] = r[k] end
	E.SLOWTEX = r[12]
	return r[1], r[8]
end
E.slow_tex = function() return E.SLOWTEX end
local function do_trace(t, hull)
	local s = t.start or vector_origin
	local e = t.endpos or s
	local sx, sy, sz, ex, ey, ez = s.x, s.y, s.z, e.x, e.y, e.z
	local ax, ay, az, bx, by, bz = 0, 0, 0, 0, 0, 0
	if hull then
		local mn, mx = t.mins or vector_origin, t.maxs or vector_origin
		ax, ay, az, bx, by, bz = mn.x, mn.y, mn.z, mx.x, mx.y, mx.z
	end
	local mask = t.mask or MASK_SOLID or 33570827 if mask > 2147483647 then mask = mask - 4294967296 end
	local flags = 0
	if t.ignoreworld then flags = flags + 1 end
	local cg = t.collisiongroup
	if type(cg) == "number" and cg > 0 and cg < 256 then flags = flags + math.floor(cg) * 256 end
	local filt = t.filter
	local fn = type(filt) == "function" and filt or nil
	local list
	local fi = filt ~= nil and not fn and IDX[filt]
	local whitelist = t.whitelist and not fn
	local allow
	if whitelist then
		list = {}
		local w = {}
		filter_list(filt, w)
		allow = {}
		for _, x in ipairs(w) do allow[x] = true end
	elseif fi and fi >= 0 then
		list = fi
	else
		list = {}
		if not fn then filter_list(filt, list) end
	end
	local tfill, T, ttex = E.trace_fill, E.TRB, E.trace_tex
	if not tfill or not T then tfill, T, ttex = E.slow_fill, E.SLOWT, E.slow_tex end
	local frac, ent
	local called = false
	for _ = 1, 32 do
		frac, ent = tfill(sx, sy, sz, ex, ey, ez, ax, ay, az, bx, by, bz, mask, list, flags)
		if ent > 0 and (fn or whitelist) then
			local ee = wrap(ent)
			local keep
			if fn then keep = fn(ee) ~= false called = true else keep = allow[ent] == true end
			if keep == false or keep == nil then
				if type(list) == "number" then list = { list } end
				list[#list + 1] = ent
			else
				break
			end
		else
			break
		end
	end
	if called then frac, ent = tfill(sx, sy, sz, ex, ey, ez, ax, ay, az, bx, by, bz, mask, list, flags) end
	local dx, dy, dz = ex - sx, ey - sy, ez - sz
	local len = math.sqrt(dx * dx + dy * dy + dz * dz)
	local bits = T[24]
	local ss = bit.band(bits, 1) ~= 0
	local hit = frac < 1 or ss
	local entv = ent >= 0 and (ent == 0 and game.GetWorld() or wrap(ent)) or NULL
	local out = t.output
	if out == nil then
		out = { Fraction = 0, HitPos = false, HitNormal = false, StartPos = false, Normal = false, Hit = false, StartSolid = false, AllSolid = false, FractionLeftSolid = 0, Contents = 0, Entity = false, HitWorld = false, HitNonWorld = false, HitSky = false, HitNoDraw = false, HitTexture = false, HitGroup = 0, HitBox = 0, PhysicsBone = 0, SurfaceProps = 0, SurfaceFlags = 0, DispFlags = 0, MatType = 0 }
	end
	out.Fraction = frac
	out.HitPos = Vector(T[17], T[18], T[19])
	out.HitNormal = (len == 0 and not ss) and Vector(0, 0, -1) or Vector(T[20], T[21], T[22])
	out.StartPos = Vector(sx, sy, sz)
	out.Normal = len > 0 and Vector(dx / len, dy / len, dz / len) or Vector(0, 0, 0)
	out.Hit = hit
	out.StartSolid = ss
	out.AllSolid = bit.band(bits, 2) ~= 0
	out.FractionLeftSolid = T[32] or 0
	out.Contents = T[25]
	out.Entity = entv
	out.HitWorld = ent == 0
	out.HitNonWorld = ent > 0
	local sflags = T[26]
	out.HitSky = bit.band(sflags, 4) ~= 0
	out.HitNoDraw = bit.band(sflags, 128) ~= 0
	local tex = ttex()
	out.HitTexture = tex ~= "" and tex or "**empty**"
	out.HitGroup = T[28]
	local pbhb = T[31]
	local hb = pbhb % 65536
	out.HitBox = hb
	if bit.band(bits, 4) ~= 0 then __lemni_hbtested[out] = true end
	out.PhysicsBone = (pbhb - hb) / 65536
	out.SurfaceProps = T[29]
	out.SurfaceFlags = sflags
	out.DispFlags = 0
	out.MatType = hit and T[30] or nil
	return out
end

__lemni_hbtested = setmetatable({}, { __mode = "k" })
util = util or {}
function util.TraceLine(t) return do_trace(t or {}, false) end
function util.TraceHull(t) return do_trace(t or {}, true) end
function util.TraceEntity(t, ent)
	t = t or {}
	local mn, mx = Vector(-16, -16, 0), Vector(16, 16, 72)
	if IsValid(ent) then mn, mx = ent:OBBMins(), ent:OBBMaxs() end
	local q = { start = t.start, endpos = t.endpos, mins = mn, maxs = mx, mask = t.mask, filter = t.filter or ent, output = t.output }
	return do_trace(q, true)
end
util.TraceEntityHull = util.TraceEntity
function util.QuickTrace(origin, dir, filter) return util.TraceLine({ start = origin, endpos = origin + dir, filter = filter }) end
function util.IsInWorld(pos)
	local f = E.c_inworld
	if f then
		local v = f(pos.x, pos.y, pos.z)
		if v >= 0 then return v == 1 end
	end
	local r = E.trace({ pos.x, pos.y, pos.z, pos.x, pos.y, pos.z, 0, 0, 0, 0, 0, 0 }, MASK_SOLID_BRUSHONLY or 16395, {}, 2)
	return not r[9]
end
function util.PointContents(pos)
	local f = E.c_pc
	if f then return f(pos.x, pos.y, pos.z) end
	return E.pointcontents(pos.x, pos.y, pos.z)
end

E.mvec = function(i, key)
	local mv = E.MV
	if mv and i and i >= 0 and i < 8192 then
		local s = E.MSLOT[key]
		if s == nil then s = E.mslot(key) end
		if s then
			local w = mv[i * 2 + (s >= 32 and 1 or 0)]
			if bit.band(w, bit.lshift(1, s % 32)) ~= 0 then
				local m, o = E.MIR, i * 64 + s
				return m[o], m[o + 1], m[o + 2]
			end
		end
	end
	return E.get(i or 0, key)
end
function EntityMeta:OBBMins() local a, b, c = E.mvec(IDX[self] or 0, "prop:m_vecMins") return Vector(a or 0, b or 0, c or 0) end
function EntityMeta:OBBMaxs() local a, b, c = E.mvec(IDX[self] or 0, "prop:m_vecMaxs") return Vector(a or 0, b or 0, c or 0) end
function EntityMeta:OBBCenter() return (self:OBBMins() + self:OBBMaxs()) * 0.5 end
function EntityMeta:WorldSpaceCenter() return self:LocalToWorld(self:OBBCenter()) end
function EntityMeta:WorldSpaceAABB()
	local mn, mx = self:OBBMins(), self:OBBMaxs()
	local p = self:GetPos()
	local a = self:GetAngles()
	if self:GetSolid() == 2 or self:IsPlayer() or (a.p == 0 and a.y == 0 and a.r == 0) then return p + mn, p + mx end
	local f, r, u = a:Forward(), a:Right(), a:Up()
	local c = (mn + mx) * 0.5
	local e = (mx - mn) * 0.5
	local w = p + f * c.x - r * c.y + u * c.z
	local ex = math.abs(f.x) * e.x + math.abs(r.x) * e.y + math.abs(u.x) * e.z
	local ey = math.abs(f.y) * e.x + math.abs(r.y) * e.y + math.abs(u.y) * e.z
	local ez = math.abs(f.z) * e.x + math.abs(r.z) * e.y + math.abs(u.z) * e.z
	return Vector(w.x - ex, w.y - ey, w.z - ez), Vector(w.x + ex, w.y + ey, w.z + ez)
end
function EntityMeta:BoundingRadius() return (self:OBBMaxs() - self:OBBMins()):Length() * 0.5 end
function EntityMeta:SetCollisionBounds(mn, mx)
	local i = IDX[self]
	if not i or i < 0 then return end
	local min, max = math.min, math.max
	local ax, ay, az, bx, by, bz = mn.x, mn.y, mn.z, mx.x, mx.y, mx.z
	local lx, ly, lz, hx, hy, hz = min(ax, bx), min(ay, by), min(az, bz), max(ax, bx), max(ay, by), max(az, bz)
	E.setvec(i, "prop:m_vecMins", lx, ly, lz)
	E.setvec(i, "prop:m_vecMaxs", hx, hy, hz)
	E.setvec(i, "prop:m_vecMinsPreScaled", lx, ly, lz)
	E.setvec(i, "prop:m_vecMaxsPreScaled", hx, hy, hz)
end
function EntityMeta:SetCollisionBoundsWS(a, b)
	local p = self:GetPos()
	self:SetCollisionBounds(Vector(math.min(a.x, b.x), math.min(a.y, b.y), math.min(a.z, b.z)) - p, Vector(math.max(a.x, b.x), math.max(a.y, b.y), math.max(a.z, b.z)) - p)
end
function EntityMeta:GetCollisionBounds() return self:OBBMins(), self:OBBMaxs() end
function EntityMeta:SetSolid(s) local i = IDX[self] if i and i >= 0 then E.setint(i, "prop:m_nSolidType", math.floor(tonumber(s) or 0)) end end
function EntityMeta:GetSolid() return num(self, "prop:m_nSolidType") end
function EntityMeta:SetSolidFlags(f) local i = IDX[self] if i and i >= 0 then E.setint(i, "prop:m_usSolidFlags", math.floor(tonumber(f) or 0)) end end
function EntityMeta:GetSolidFlags() return num(self, "prop:m_usSolidFlags") end
function EntityMeta:AddSolidFlags(f) self:SetSolidFlags(bit.bor(self:GetSolidFlags(), f)) end
function EntityMeta:RemoveSolidFlags(f) self:SetSolidFlags(bit.band(self:GetSolidFlags(), bit.bnot(f))) end
function EntityMeta:SetNotSolid(b) if b then self:AddSolidFlags(FSOLID_NOT_SOLID or 4) else self:RemoveSolidFlags(FSOLID_NOT_SOLID or 4) end end
function EntityMeta:SetTrigger(b) if b then self:AddSolidFlags(FSOLID_TRIGGER or 8) else self:RemoveSolidFlags(FSOLID_TRIGGER or 8) end end
function EntityMeta:GetTrigger() return bit.band(self:GetSolidFlags(), FSOLID_TRIGGER or 8) ~= 0 end
function EntityMeta:IsSolid() return self:GetSolid() ~= 0 and bit.band(self:GetSolidFlags(), FSOLID_NOT_SOLID or 4) == 0 end
function EntityMeta:SetCollisionGroup(m) local i = IDX[self] if i and i >= 0 then E.setint(i, "collisiongroup", math.floor(m)) end end

function EntityMeta:PhysicsInitBox(mn, mx)
	self:SetCollisionBounds(mn, mx)
	self:SetSolid(SOLID_BBOX or 2)
	self:SetMoveType(MOVETYPE_VPHYSICS or 6)
	return true
end
function EntityMeta:PhysicsInitSphere()
	self:SetSolid(SOLID_VPHYSICS or 6)
	self:SetMoveType(MOVETYPE_VPHYSICS or 6)
	return true
end
function EntityMeta:PhysicsInit(solid)
	local m = __lemni_model_info(self:GetModel() or "")
	if m then
		self:SetCollisionBounds(Vector(m.hullmin[1], m.hullmin[2], m.hullmin[3]), Vector(m.hullmax[1], m.hullmax[2], m.hullmax[3]))
	end
	solid = tonumber(solid) or 6
	self:SetSolid(solid)
	if solid == (SOLID_VPHYSICS or 6) then self:SetMoveType(MOVETYPE_VPHYSICS or 6) end
	return m ~= nil
end
function EntityMeta:PhysicsInitStatic(solid) local r = self:PhysicsInit(solid) self:SetMoveType(MOVETYPE_NONE or 0) return r end
function EntityMeta:PhysicsInitShadow() return self:PhysicsInit(SOLID_VPHYSICS or 6) end
function EntityMeta:PhysicsInitConvex(points)
	if type(points) ~= "table" or #points == 0 then return false end
	local mn, mx = Vector(math.huge, math.huge, math.huge), Vector(-math.huge, -math.huge, -math.huge)
	for _, p in ipairs(points) do
		mn = Vector(math.min(mn.x, p.x), math.min(mn.y, p.y), math.min(mn.z, p.z))
		mx = Vector(math.max(mx.x, p.x), math.max(mx.y, p.y), math.max(mx.z, p.z))
	end
	self:SetCollisionBounds(mn, mx)
	self:SetSolid(SOLID_VPHYSICS or 6)
	return true
end
function EntityMeta:PhysicsInitMultiConvex(list)
	if type(list) ~= "table" then return false end
	local all = {}
	for _, c in ipairs(list) do for _, p in ipairs(c) do all[#all + 1] = p end end
	return self:PhysicsInitConvex(all)
end
function EntityMeta:PhysicsDestroy() end
function EntityMeta:SetModel(m)
	local i = IDX[self]
	if not i or i < 0 then return end
	m = tostring(m or "")
	E.MNGEN = (E.MNGEN or 0) + 1
	E.setstr(i, "model", m)
	local info = __lemni_model_info(m)
	if not info and string.lower(string.sub(m, -4)) == ".mdl" then info = __lemni_model_info("models/error.mdl") end
	if info and not self:IsPlayer() then
		E.setvec(i, "prop:m_vecMins", info.hullmin[1], info.hullmin[2], info.hullmin[3])
		E.setvec(i, "prop:m_vecMaxs", info.hullmax[1], info.hullmax[2], info.hullmax[3])
		E.setvec(i, "prop:m_vecMinsPreScaled", info.hullmin[1], info.hullmin[2], info.hullmin[3])
		E.setvec(i, "prop:m_vecMaxsPreScaled", info.hullmax[1], info.hullmax[2], info.hullmax[3])
	end
end

local CmdMeta = metas.CUserCmd
local MoveMeta = metas.CMoveData
CmdMeta.MetaName = "CUserCmd"
MoveMeta.MetaName = "CMoveData"
CmdMeta.__index = CmdMeta
MoveMeta.__index = MoveMeta
local CF = setmetatable({}, { __mode = "k" })
local MF = setmetatable({}, { __mode = "k" })
local CMDS, MVS, OLDBTN = {}, {}, {}
OLDBTN.cur = {}

local function newcmd() local p = newproxy(false) dsetmt(p, CmdMeta) CF[p] = {} return p end
local function newmv() local p = newproxy(false) dsetmt(p, MoveMeta) MF[p] = {} return p end

function CmdMeta:CommandNumber() return CF[self].num or 0 end
function CmdMeta:TickCount() return CF[self].tick or 0 end
function CmdMeta:GetButtons() return CF[self].buttons or 0 end
function CmdMeta:SetButtons(b) CF[self].buttons = math.floor(tonumber(b) or 0) end
function CmdMeta:KeyDown(k) return bit.band(CF[self].buttons or 0, k) ~= 0 end
function CmdMeta:AddKey(k) local f = CF[self] f.buttons = bit.bor(f.buttons or 0, k) end
function CmdMeta:RemoveKey(k) local f = CF[self] f.buttons = bit.band(f.buttons or 0, bit.bnot(k)) end
function CmdMeta:ClearButtons() CF[self].buttons = 0 end
function CmdMeta:ClearMovement() local f = CF[self] f.fwd, f.side, f.up = 0, 0, 0 end
function CmdMeta:GetForwardMove() return CF[self].fwd or 0 end
function CmdMeta:GetSideMove() return CF[self].side or 0 end
function CmdMeta:GetUpMove() return CF[self].up or 0 end
function CmdMeta:SetForwardMove(v) CF[self].fwd = tonumber(v) or 0 end
function CmdMeta:SetSideMove(v) CF[self].side = tonumber(v) or 0 end
function CmdMeta:SetUpMove(v) CF[self].up = tonumber(v) or 0 end
function CmdMeta:GetViewAngles() local f = CF[self] return Angle(f.p or 0, f.y or 0, f.r or 0) end
function CmdMeta:SetViewAngles(a) local f = CF[self] f.p, f.y, f.r = a.p, a.y, a.r end
function CmdMeta:GetMouseX() return CF[self].mx or 0 end
function CmdMeta:GetMouseY() return CF[self].my or 0 end
function CmdMeta:SetMouseX(v) CF[self].mx = tonumber(v) or 0 end
function CmdMeta:SetMouseY(v) CF[self].my = tonumber(v) or 0 end
function CmdMeta:GetMouseWheel() return CF[self].wheel or 0 end
function CmdMeta:SetMouseWheel(v) CF[self].wheel = tonumber(v) or 0 end
function CmdMeta:GetImpulse() return CF[self].impulse or 0 end
function CmdMeta:SetImpulse(v) CF[self].impulse = math.floor(tonumber(v) or 0) end
function CmdMeta:IsForced() return false end
function CmdMeta:SelectWeapon(w) CF[self].wsel = IsValid(w) and w:EntIndex() or 0 end
function CmdMeta:GetUpMove() return CF[self].up or 0 end
function CmdMeta:TickCount() return CF[self].tick or 0 end
function CmdMeta:SetUpMove(v) CF[self].up = tonumber(v) or 0 end
function CmdMeta:__tostring() return "CUserCmd" end

local function mvvec(f, k) local v = f[k] return v and Vector(v.x, v.y, v.z) or Vector(0, 0, 0) end
function MoveMeta:GetOrigin() return mvvec(MF[self], "origin") end
function MoveMeta:SetOrigin(v) local f = MF[self] f.origin = Vector(v.x, v.y, v.z) f.dirty = true end
function MoveMeta:GetVelocity() return mvvec(MF[self], "vel") end
function MoveMeta:SetVelocity(v) local f = MF[self] f.vel = Vector(v.x, v.y, v.z) f.dirty = true end
function MoveMeta:GetAngles() local f = MF[self] return Angle(f.p or 0, f.y or 0, f.r or 0) end
function MoveMeta:SetAngles(a) local f = MF[self] f.p, f.y, f.r = a.p, a.y, a.r end
function MoveMeta:GetMoveAngles() local f = MF[self] return Angle(f.mp or f.p or 0, f.my or f.y or 0, f.mr or f.r or 0) end
function MoveMeta:SetMoveAngles(a) local f = MF[self] f.mp, f.my, f.mr = a.p, a.y, a.r end
function MoveMeta:GetAbsMoveAngles() return self:GetMoveAngles() end
function MoveMeta:GetButtons() return MF[self].buttons or 0 end
function MoveMeta:SetButtons(b) MF[self].buttons = math.floor(tonumber(b) or 0) end
function MoveMeta:GetOldButtons() return MF[self].old or 0 end
function MoveMeta:SetOldButtons(b) MF[self].old = math.floor(tonumber(b) or 0) end
function MoveMeta:KeyDown(k) return bit.band(MF[self].buttons or 0, k) ~= 0 end
function MoveMeta:KeyWasDown(k) return bit.band(MF[self].old or 0, k) ~= 0 end
function MoveMeta:KeyPressed(k) local f = MF[self] return bit.band(f.buttons or 0, k) ~= 0 and bit.band(f.old or 0, k) == 0 end
function MoveMeta:KeyReleased(k) local f = MF[self] return bit.band(f.buttons or 0, k) == 0 and bit.band(f.old or 0, k) ~= 0 end
function MoveMeta:AddKey(k) local f = MF[self] f.buttons = bit.bor(f.buttons or 0, k) end
function MoveMeta:GetForwardSpeed() return MF[self].fwd or 0 end
function MoveMeta:GetSideSpeed() return MF[self].side or 0 end
function MoveMeta:GetUpSpeed() return MF[self].up or 0 end
function MoveMeta:SetForwardSpeed(v) MF[self].fwd = tonumber(v) or 0 end
function MoveMeta:SetSideSpeed(v) MF[self].side = tonumber(v) or 0 end
function MoveMeta:SetUpSpeed(v) MF[self].up = tonumber(v) or 0 end
function MoveMeta:GetMaxSpeed() return MF[self].maxspeed or 0 end
function MoveMeta:SetMaxSpeed(v) MF[self].maxspeed = tonumber(v) or 0 MF[self].dirty = true end
function MoveMeta:GetMaxClientSpeed() return MF[self].maxclient or MF[self].maxspeed or 0 end
function MoveMeta:SetMaxClientSpeed(v) MF[self].maxclient = tonumber(v) or 0 MF[self].maxspeed = tonumber(v) or 0 MF[self].dirty = true end
function MoveMeta:GetImpulseCommand() return MF[self].impulse or 0 end
function MoveMeta:SetImpulseCommand(v) MF[self].impulse = v end
function MoveMeta:GetConstraintRadius() return 0 end
function MoveMeta:SetConstraintRadius() end
function MoveMeta:GetConstraintCenter() return Vector(0, 0, 0) end
function MoveMeta:SetConstraintCenter() end
function MoveMeta:GetConstraintSpeedScale() return 0 end
function MoveMeta:SetConstraintSpeedScale() end
function MoveMeta:GetConstraintWidth() return 0 end
function MoveMeta:SetConstraintWidth() end
function MoveMeta:GetFinalIdealVelocity() return self:GetVelocity() end
function MoveMeta:SetFinalIdealVelocity() end
function MoveMeta:GetFinalJumpVelocity() return Vector(0, 0, 0) end
function MoveMeta:SetFinalJumpVelocity() end
function MoveMeta:GetFinalStepHeight() return 0 end
function MoveMeta:SetFinalStepHeight() end
function MoveMeta:__tostring() return "CMoveData" end

__lemni_cmd_io, __lemni_cmd_io_addr = __lemni_f64buf(40)
E.MVGEN = 0
local IO = __lemni_cmd_io
E.CLKW = __lemni_clkw
__lemni_clkw = nil
local IN_ATTACK, IN_ATTACK2, IN_RELOAD = 1, 2048, 8192

local function weapon_frame(ply, idx, buttons, old)
	if __lemni_carrying and __lemni_carrying(ply) then return end
	if ply.InVehicle and ply:InVehicle() and not ply:GetAllowWeaponsInVehicle() then return end
	if __lemni_weapon_cmd then
		local cmd = CMDS[idx]
		if __lemni_weapon_cmd(ply, idx, buttons, old, cmd and CF[cmd].wsel or 0) then return end
	end
	local w = ply:GetActiveWeapon()
	if not IsValid(w) then return end
	local wi = IDX[w]
	if not SCRIPTED[wi] then
		if CLASSES[w] == "weapon_physgun" then
			if __lemni_physgun_frame then __lemni_physgun_frame(ply, w, buttons, old, CMDS[idx]) end
		elseif __lemni_engine_weapon_frame then
			__lemni_engine_weapon_frame(ply, w, buttons, old)
		end
		return
	end
	local t = TABLES[w]
	local now = CurTime()
	local busy = now < (__lemni_hprop(idx, "m_flNextAttack") or 0)
	if not busy then
		call_ent(w, "Think")
		if not IsValid(w) or ply:GetActiveWeapon() ~= w then return end
		if __lemni_check_reload then __lemni_check_reload(w, now) end
		local pressed = bit.band(buttons, bit.bnot(old))
		if bit.band(buttons, IN_ATTACK2) ~= 0 then
			local auto = t.Secondary and t.Secondary.Automatic
			if (auto or bit.band(pressed, IN_ATTACK2) ~= 0) and now >= w:GetNextSecondaryFire() then
				call_ent(w, "SecondaryAttack")
				if not IsValid(w) or ply:GetActiveWeapon() ~= w then return end
			end
		end
		if bit.band(buttons, IN_ATTACK) ~= 0 then
			local auto = t.Primary and t.Primary.Automatic
			if (auto or bit.band(pressed, IN_ATTACK) ~= 0) and now >= w:GetNextPrimaryFire() then
				call_ent(w, "PrimaryAttack")
			end
		end
		if IsValid(w) and bit.band(buttons, IN_RELOAD) ~= 0 and not (w.GetInReload and w:GetInReload()) then call_ent(w, "Reload") end
	end
	if IsValid(w) and rawget(t, "Tick") then call_ent(w, "Tick") end
end

function __lemni_cmd_pre(idx)
	local ply = wrap(idx)
	if not IsValid(ply) then return 0 end
	local cmd = CMDS[idx]
	if not cmd then cmd = newcmd() CMDS[idx] = cmd end
	local cf = CF[cmd]
	cf.buttons, cf.fwd, cf.side, cf.up = IO[1], IO[2], IO[3], IO[4]
	cf.p, cf.y, cf.r = IO[5], IO[6], IO[7]
	cf.impulse, cf.mx, cf.my, cf.wheel, cf.num, cf.tick, cf.wsel = IO[8], IO[9], IO[10], IO[11], IO[12], IO[13], IO[22]
	cf.seed = IO[23] or -1
	__lemni_pred_seed = cf.seed
	local g0 = E.MVGEN
	local clkw = E.CLKW
	local ct = clkw and clkw[0]
	if ct then clkw[0] = IO[35] end
	__lemni_prun("StartCommand", ply, cmd)
	if ct then clkw[0] = ct end
	local op, oy, orr = cf.p, cf.y, cf.r
	local mv = MVS[idx]
	if not mv then mv = newmv() MVS[idx] = mv end
	local mf = MF[mv]
	local old = OLDBTN[idx] or 0
	mf.buttons, mf.old = cf.buttons, old
	OLDBTN.cur[idx] = cf.buttons
	mf.fwd, mf.side, mf.up = cf.fwd, cf.side, cf.up
	mf.p, mf.y, mf.r = op, oy, orr
	mf.mp, mf.my, mf.mr = cf.p, cf.y, cf.r
	mf.impulse = cf.impulse
	local mo, mvv = mf.origin, mf.vel
	if mo then mo.x, mo.y, mo.z = IO[14], IO[15], IO[16] else mf.origin = Vector(IO[14], IO[15], IO[16]) end
	if mvv then mvv.x, mvv.y, mvv.z = IO[17], IO[18], IO[19] else mf.vel = Vector(IO[17], IO[18], IO[19]) end
	local base
	local fast = E.MVGEN == g0 and IO[34] == idx
	if bit.band(cf.buttons, IN_SPEED) ~= 0 and not ply:IsFlagSet(FL_DUCKING) then if fast then base = IO[32] else base = ply:GetRunSpeed() end
	elseif bit.band(cf.buttons, IN_WALK) ~= 0 then if fast then base = IO[33] else base = ply:GetSlowWalkSpeed() end
	elseif fast then base = IO[31]
	else base = ply:GetWalkSpeed() end
	mf.maxspeed = base
	mf.maxclient = base
	IO[20] = base or 0
	mf.dirty = false
	__lemni_prun("SetupMove", ply, mv, cmd)
	if bit.band(cf.buttons, IN_JUMP) ~= 0 and bit.band(old, IN_JUMP) == 0 and (GetConVarNumber("anti_bhop") or 0) > 0 and ply:OnGround() then
		local v = mv:GetVelocity()
		local mx = mv:GetMaxClientSpeed()
		local l = v:Length2D()
		if mx > 0 and l > mx then
			v.x, v.y = v.x * mx / l, v.y * mx / l
			mv:SetVelocity(v)
		end
	end
	local pressed = bit.band(cf.buttons, bit.bnot(old))
	local released = bit.band(old, bit.bnot(cf.buttons))
	if pressed ~= 0 or released ~= 0 then
		local b = 1
		for _ = 0, 25 do
			if bit.band(pressed, b) ~= 0 then __lemni_prun("KeyPress", ply, b) end
			if bit.band(released, b) ~= 0 then __lemni_prun("KeyRelease", ply, b) end
			b = b * 2
		end
	end
	local skip
	if __lemni_vehicle_move and __lemni_vehicle_move(ply, mv) then skip = true else skip = __lemni_prun("Move", ply, mv) == true end
	local aw = ply:GetActiveWeapon()
	local awt = IsValid(aw) and SCRIPTED[IDX[aw]] and TABLES[aw]
	if awt and rawget(awt, "FreezeMovement") and call_ent(aw, "FreezeMovement") == true then
		local ea = ply:EyeAngles()
		mf.mp, mf.my, mf.mr = ea.p, ea.y, ea.r
	end
	local mo2 = mf.origin
	if mo2.x == IO[14] and mo2.y == IO[15] and mo2.z == IO[16] then
		local cx, cy, cz = E.get(idx, "origin")
		if cx and (cx ~= mo2.x or cy ~= mo2.y or cz ~= mo2.z) then
			mo2.x, mo2.y, mo2.z = cx, cy, cz
			mf.dirty = true
		end
	end
	IO[1], IO[2], IO[3], IO[4] = tonumber(mf.buttons) or 0, tonumber(mf.fwd) or 0, tonumber(mf.side) or 0, tonumber(mf.up) or 0
	IO[5], IO[6], IO[7] = tonumber(mf.mp) or 0, tonumber(mf.my) or 0, tonumber(mf.mr) or 0
	IO[24], IO[25], IO[26] = tonumber(mf.p) or 0, tonumber(mf.y) or 0, tonumber(mf.r) or 0
	IO[8], IO[22] = tonumber(cf.impulse) or 0, tonumber(cf.wsel) or 0
	IO[14], IO[15], IO[16] = mf.origin.x, mf.origin.y, mf.origin.z
	IO[17], IO[18], IO[19] = mf.vel.x, mf.vel.y, mf.vel.z
	IO[20] = tonumber(mf.maxspeed) or 0
	local flags = 0
	if skip then flags = flags + 1 end
	if mf.dirty or skip then flags = flags + 2 end
	return flags
end

function __lemni_cmd_post(idx)
	local ply = wrap(idx)
	if not IsValid(ply) then return 0 end
	local mv = MVS[idx]
	if not mv then return 0 end
	local mf = MF[mv]
	local mo, mvv = mf.origin, mf.vel
	if mo then mo.x, mo.y, mo.z = IO[14], IO[15], IO[16] else mf.origin = Vector(IO[14], IO[15], IO[16]) end
	if mvv then mvv.x, mvv.y, mvv.z = IO[17], IO[18], IO[19] else mf.vel = Vector(IO[17], IO[18], IO[19]) end
	mf.fwd, mf.side, mf.up = IO[27], IO[28], IO[29]
	mf.dirty = false
	__lemni_prun("PlayerTick", ply, mv)
	local fin = __lemni_prun("FinishMove", ply, mv)
	local buttons = mf.buttons or 0
	local old = OLDBTN[idx] or 0
	OLDBTN.cur[idx] = buttons
	weapon_frame(ply, idx, buttons, old)
	__lemni_pred_seed = -1
	OLDBTN[idx] = buttons
	OLDBTN.cur[idx] = nil
	IO[14], IO[15], IO[16] = mf.origin.x, mf.origin.y, mf.origin.z
	IO[17], IO[18], IO[19] = mf.vel.x, mf.vel.y, mf.vel.z
	if mf.dirty or fin == true then E.setvec(idx, "velocity", mf.vel.x, mf.vel.y, mf.vel.z) end
	if E.alive_i(idx) then
		__lemni_prun("PlayerPostThink", ply)
	elseif not __lemni_should_deaththink or __lemni_should_deaththink(idx) then
		__lemni_prun("PlayerDeathThink", ply)
	end
	if mf.dirty or fin == true then return 1 end
	return 0
end

function PlayerMeta:KeyDown(k) local i = IDX[self] or -1 return bit.band(OLDBTN.cur[i] or OLDBTN[i] or num(self, "buttons"), k) ~= 0 end
function PlayerMeta:KeyDownLast(k) local m = MVS[IDX[self] or -1] return m ~= nil and bit.band(MF[m].old or 0, k) ~= 0 end
function PlayerMeta:KeyPressed(k) local m = MVS[IDX[self] or -1] return m ~= nil and m:KeyPressed(k) end
function PlayerMeta:KeyReleased(k) local m = MVS[IDX[self] or -1] return m ~= nil and m:KeyReleased(k) end
function PlayerMeta:GetCurrentCommand() return CMDS[IDX[self] or -1] end

local base_spawn = EntityMeta.Spawn
function EntityMeta:Spawn()
	local i = IDX[self]
	local first = not (STATE[self] and STATE[self].spawned)
	base_spawn(self)
	if first and i and SCRIPTED[i] then
		local m = call_ent(self, "UpdateTransmitState")
		if type(m) == "number" then E.setint(i, "transmit", m) end
	end
end
function EntityMeta:SetPreventTransmit(ply, b)
	local s = state(self)
	s.prevent = s.prevent or {}
	s.prevent[ply] = b and true or nil
end
function EntityMeta:AddToMotionController() end
function EntityMeta:RemoveFromMotionController() end

local DmgMeta = metas.CTakeDamageInfo
DmgMeta.MetaName = "CTakeDamageInfo"
DmgMeta.__index = DmgMeta
local DF = setmetatable({}, { __mode = "k" })

function __lemni_newdmg()
	local p = newproxy(false)
	dsetmt(p, DmgMeta)
	DF[p] = { damage = 0, base = false, maxdmg = 0, bonus = 0, dtype = 0, custom = 0, ammo = -1, force = Vector(0, 0, 0), pos = Vector(0, 0, 0), rpos = Vector(0, 0, 0), attacker = NULL, inflictor = NULL, weapon = NULL }
	return p
end
do
	local shared = { force = Vector(0, 0, 0), pos = Vector(0, 0, 0), rpos = Vector(0, 0, 0) }
	local proxy = newproxy(false)
	dsetmt(proxy, DmgMeta)
	DF[proxy] = shared
	function DamageInfo()
		shared.damage, shared.base, shared.maxdmg, shared.bonus, shared.dtype, shared.custom, shared.ammo = 0, false, 0, 0, 0, 0, -1
		local f, ps, r = shared.force, shared.pos, shared.rpos
		f.x, f.y, f.z = 0, 0, 0
		ps.x, ps.y, ps.z = 0, 0, 0
		r.x, r.y, r.z = 0, 0, 0
		shared.attacker, shared.inflictor, shared.weapon = NULL, NULL, NULL
		return proxy
	end
end
local function df(d) return DF[d] or {} end
function DmgMeta:GetDamage() return df(self).damage end
function DmgMeta:SetDamage(v) local f = df(self) f.damage = tonumber(v) or 0 end
function DmgMeta:AddDamage(v) local f = df(self) f.damage = f.damage + (tonumber(v) or 0) end
function DmgMeta:SubtractDamage(v) local f = df(self) f.damage = f.damage - (tonumber(v) or 0) end
function DmgMeta:ScaleDamage(v) local f = df(self) f.damage = f.damage * (tonumber(v) or 1) end
function DmgMeta:GetBaseDamage() local f = df(self) if f.base then return f.base end return f.damage end
function DmgMeta:SetBaseDamage(v) df(self).base = tonumber(v) or 0 end
function DmgMeta:GetMaxDamage() return df(self).maxdmg end
function DmgMeta:SetMaxDamage(v) df(self).maxdmg = tonumber(v) or 0 end
function DmgMeta:GetDamageBonus() return df(self).bonus end
function DmgMeta:SetDamageBonus(v) df(self).bonus = tonumber(v) or 0 end
function DmgMeta:GetDamageType() return df(self).dtype end
function DmgMeta:SetDamageType(v) df(self).dtype = math.floor(tonumber(v) or 0) end
function DmgMeta:AddDamageType(v) local f = df(self) f.dtype = bit.bor(f.dtype, math.floor(tonumber(v) or 0)) end
function DmgMeta:IsDamageType(v) return bit.band(df(self).dtype, v) ~= 0 end
function DmgMeta:IsBulletDamage() return bit.band(df(self).dtype, DMG_BULLET or 2) ~= 0 end
function DmgMeta:IsExplosionDamage() return bit.band(df(self).dtype, DMG_BLAST or 64) ~= 0 end
function DmgMeta:IsFallDamage() return bit.band(df(self).dtype, DMG_FALL or 32) ~= 0 end
function DmgMeta:GetDamageCustom() return df(self).custom end
function DmgMeta:SetDamageCustom(v) df(self).custom = math.floor(tonumber(v) or 0) end
function DmgMeta:GetAmmoType() return df(self).ammo end
function DmgMeta:SetAmmoType(v) df(self).ammo = math.floor(tonumber(v) or -1) end
function DmgMeta:GetDamageForce() local v = df(self).force return Vector(v.x, v.y, v.z) end
function DmgMeta:SetDamageForce(v) df(self).force = Vector(v.x, v.y, v.z) end
function DmgMeta:GetDamagePosition() local v = df(self).pos return Vector(v.x, v.y, v.z) end
function DmgMeta:SetDamagePosition(v) df(self).pos = Vector(v.x, v.y, v.z) end
function DmgMeta:GetReportedPosition() local v = df(self).rpos return Vector(v.x, v.y, v.z) end
function DmgMeta:SetReportedPosition(v) df(self).rpos = Vector(v.x, v.y, v.z) end
function DmgMeta:GetAttacker() return df(self).attacker or NULL end
function DmgMeta:SetAttacker(e) df(self).attacker = e or NULL end
function DmgMeta:GetInflictor() return df(self).inflictor or NULL end
function DmgMeta:SetInflictor(e) df(self).inflictor = e or NULL end
function DmgMeta:GetWeapon() return df(self).weapon or NULL end
function DmgMeta:SetWeapon(e) df(self).weapon = e or NULL end
function DmgMeta:__tostring() return string.format("CTakeDamageInfo [%.1f dmg]", df(self).damage) end

local function copy_dmg(d)
	local n = __lemni_newdmg()
	local a, b = DF[d], DF[n]
	for k, v in pairs(a) do b[k] = v end
	return n
end

local DMG_FALL_, DMG_DROWN_, DMG_POISON_, DMG_RADIATION_ = 32, 16384, 131072, 262144

local function player_die(ply, dmg)
	local i = IDX[ply]
	if not i or not E.alive_i(i) then return end
	local attacker = dmg:GetAttacker()
	local inflictor = dmg:GetInflictor()
	if not IsValid(attacker) and attacker ~= game.GetWorld() then attacker = ply end
	if not IsValid(inflictor) and inflictor ~= game.GetWorld() then inflictor = attacker end
	local active = ply:GetActiveWeapon()
	E.setint(i, "die", 1)
	if __lemni_physgun_drop then __lemni_physgun_drop(ply, false) end
	__lemni_prun("DoPlayerDeath", ply, attacker, dmg)
	local drop = __lemni_prun("ShouldDropWeapon", ply) == true or ply.m_bDropWeapon
	ply:SetMoveType(MOVETYPE_FLYGRAVITY or 5)
	ply:RemoveFlags(FL_ONGROUND or 1)
	if IsValid(active) then
		if drop then
			E.setint(i, "strip", IDX[active])
			active:SetPos(ply:GetPos() + Vector(0, 0, 40))
		else
			timer.Simple(engine.TickInterval() * 2, function()
				if IsValid(active) then
					local oi = IDX[ply]
					if oi and IsValid(ply) then E.setint(oi, "strip", IDX[active]) end
					active:Remove()
				end
			end)
		end
	end
	__lemni_hrun("PlayerDeath", ply, inflictor, attacker)
	if IsValid(active) then __lemni_prun("PlayerSwitchWeapon", ply, active, NULL) end
	__lemni_prun("PostPlayerDeath", ply)
	if ply:Health() < 0 then E.setint(i, "health", 0) end
	ply.m_flDeathTime = CurTime()
end

function EntityMeta:TakeDamageInfo(dmg)
	local i = IDX[self]
	if not i or i < 0 or not valid(self) then return false end
	if self:IsPlayer() then
		if not E.alive_i(i) then return false end
		local attacker = dmg:GetAttacker()
		if __lemni_prun("PlayerShouldTakeDamage", self, attacker) == false then return false end
		if self:HasGodMode() then return false end
		local amount = dmg:GetDamage()
		if amount <= 0 then return false end
		local taken = amount
		local dt = dmg:GetDamageType()
		local armor = self:Armor()
		if armor > 0 and bit.band(dt, DMG_FALL_ + DMG_DROWN_ + DMG_POISON_ + DMG_RADIATION_) == 0 then
			local new = amount * 0.2
			local absorbed = (amount - new) * 1.0
			if absorbed > armor then
				absorbed = armor
				new = amount - absorbed
			end
			self:SetArmor(math.max(0, math.floor(armor - absorbed)))
			amount = new
		end
		local acc = (self.__lemni_dmgacc or 0) + amount
		local whole = math.floor(acc)
		self.__lemni_dmgacc = acc - whole
		if whole <= 0 then return false end
		local hp = self:Health() - whole
		if hp < 1 and self.__lemni_buddha then hp = 1 end
		E.setint(i, "health", hp)
		self:SetVelocity(self:GetVelocity() + dmg:GetDamageForce() / math.max(1, 200 + whole * 4))
		__lemni_hrun("PlayerHurt", self, IsValid(attacker) and attacker or game.GetWorld(), hp, taken)
		if hp <= 0 then player_die(self, dmg) end
		return IsValid(attacker) or attacker == game.GetWorld()
	end
	if SCRIPTED[i] then
		return (tonumber(call_ent(self, "OnTakeDamage", dmg)) or 0) > 0
	end
	local td = num(self, "prop:m_takedamage")
	local hp = self:Health()
	if td == 0 or dmg:GetDamage() < 0 then return false end
	local dt = dmg:GetDamageType()
	if dt ~= 0 and bit.band(dt, 2048) == 0 and not self:IsRagdoll() then
		local ph = self:GetPhysicsObject()
		local f = dmg:GetDamageForce()
		if IsValid(ph) and f:LengthSqr() > 0 then ph:ApplyForceOffset(f, dmg:GetDamagePosition()) end
	end
	if td ~= 2 or hp <= 0 then return true end
	local c = self:GetClass()
	local s = STATE[self]
	if s and s.spawn_tick == engine.TickCount() and (c:sub(1, 12) == "prop_physics" or c:sub(1, 12) == "prop_dynamic") then return true end
	local amount = dmg:GetDamage()
	if __lemni_prop_dmgscale then amount = __lemni_prop_dmgscale(self, dmg, amount) end
	hp = hp - math.floor(amount)
	E.setint(i, "health", hp)
	if hp <= 0 then
		if c:sub(1, 5) == "prop_" or c:sub(1, 11) == "func_breaka" then
			__lemni_hrun("PropBreak", dmg:GetAttacker(), self)
			self:Remove()
		end
	end
	return true
end

function EntityMeta:TakeDamage(amount, attacker, inflictor)
	local d = __lemni_newdmg()
	d:SetDamage(tonumber(amount) or 0)
	local world = game.GetWorld()
	local function ent_or_world(e) if isentity(e) and (IsValid(e) or e == world) then return e end return world end
	d:SetAttacker(ent_or_world(attacker))
	d:SetInflictor(ent_or_world(inflictor))
	d:SetDamageType(DMG_GENERIC or 0)
	d:SetDamagePosition(self:GetPos())
	self:TakeDamageInfo(d)
end
function EntityMeta:TakePhysicsDamage(d)
	if not d or not d.GetDamageForce then return end
	local ph = self:GetPhysicsObject()
	if not IsValid(ph) then return end
	local f = d:GetDamageForce()
	if f.x == 0 and f.y == 0 and f.z == 0 then return end
	ph:ApplyForceOffset(f, d:GetDamagePosition())
end
function EntityMeta:DispatchTraceAttack(d, tr, dir)
	local ent = tr and tr.Entity or self
	if IsValid(ent) then ent:TakeDamageInfo(d) end
end

function PlayerMeta:Alive()
	local i, hp = IDX[self], E.HOTP
	if not i then return false end
	if hp and i >= 0 and i < 8192 then
		local m = hp[i * 32]
		if m ~= 0 then return bit.band(m, 16) == 0 or hp[i * 32 + 4] == 0 end
	end
	return E.get(i, "alive") == true
end
function PlayerMeta:Kill()
	if not self:Alive() then return end
	local d = __lemni_newdmg()
	d:SetDamage(self:Health() + self:Armor() + 1)
	d:SetAttacker(self)
	d:SetInflictor(self)
	d:SetDamageType(DMG_GENERIC or 0)
	E.setint(IDX[self], "health", 0)
	player_die(self, d)
end
function PlayerMeta:KillSilent()
	if not self:Alive() then return end
	local i = IDX[self]
	__lemni_prun("PlayerSilentDeath", self)
	E.setint(i, "health", 0)
	E.setint(i, "die", 1)
	for _, w in ipairs(self:GetWeapons()) do E.setint(i, "strip", IDX[w]) w:Remove() end
	self:SetMoveType(MOVETYPE_NONE or 0)
	self:RemoveFlags(FL_ONGROUND or 1)
	self:SetNoDraw(false)
	__lemni_prun("PostPlayerDeath", self)
	self.m_flDeathTime = CurTime()
end
do
local player_ent_velocity = EntityMeta.GetVelocity
function PlayerMeta:GetVelocity()
	local v = player_ent_velocity(self)
	if self:InVehicle() then
		local p = self:GetVehicle()
		if IsValid(p) then return p:WorldToLocal(p:GetPos() + v) end
	end
	return v
end
function PlayerMeta:GetAbsVelocity() return player_ent_velocity(self) end
end
do
local ent_getmodel = EntityMeta.GetModel
function WeaponMeta:GetModel()
	local o = self:GetOwner()
	if IsValid(o) and o:IsPlayer() then
		return string.lower(self:GetWeaponWorldModel() or "")
	end
	return ent_getmodel(self)
end
end
function PlayerMeta:CreateRagdoll()
	local i = IDX[self]
	if i then E.setvec(i, "ragdoll", 0, 0, 0) end
end
function PlayerMeta:GetRagdollEntity()
	local i = IDX[self]
	if not i then return NULL end
	local r = E.get(i, "ragdoll")
	if not r or r < 0 then return NULL end
	return wrap(r)
end
function PlayerMeta:GodEnable() self:AddFlags(FL_GODMODE or 32768) end
function PlayerMeta:GodDisable() self:RemoveFlags(FL_GODMODE or 32768) end
function PlayerMeta:HasGodMode() return self:IsFlagSet(FL_GODMODE or 32768) end
function PlayerMeta:GetDeathTime() return self.m_flDeathTime or 0 end
function PlayerMeta:SetEyeAngles(a)
	local i = IDX[self]
	if i and i > 0 then E.setvec(i, "fixangle", a.p, a.y, 0) end
end
function PlayerMeta:SnapEyeAngles(a) self:SetEyeAngles(a) end

function PlayerMeta:Spawn()
	local i = IDX[self]
	if not i or i <= 0 then return end
	local r = E.get(i, "ragdoll")
	if r and r >= 0 then local rag = wrap(r) if IsValid(rag) then rag:Remove() end E.setint(i, "clearragdoll", 1) end
	E.setint(i, "respawn", 1)
	local respawn = self.__lemni_spawned
	if respawn then self:AddFlags(FL_AIMTARGET or 131072) end
	self.__lemni_spawned = true
	self.__lemni_dmgacc = 0
	local sp = __lemni_prun("PlayerSelectSpawn", self, false)
	if IsValid(sp) then
		local sp0 = sp:GetPos()
		self:SetPos(Vector(sp0.x, sp0.y, sp0.z + 1))
		local a = sp:GetAngles()
		self:SetAngles(a)
		self:SetEyeAngles(Angle(0, a.y, 0))
	end
	local pos = self:GetPos()
	local tr = util.TraceHull({ start = pos, endpos = pos - Vector(0, 0, 2), mins = Vector(-16, -16, 0), maxs = Vector(16, 16, 72), mask = MASK_PLAYERSOLID or 33636363, filter = self })
	if respawn and tr.Hit and not tr.StartSolid then self:AddFlags(FL_ONGROUND or 1) end
	__lemni_hrun("PlayerSpawn", self, false)
	E.setint(i, "vmrest", 1)
	__lemni_fire_pending_created()
end
function __lemni_fire_pending_created()
	local s = E.get(0, "pendingcreated")
	if not s or s == "" then return end
	for n in string.gmatch(s, "%d+") do
		local e = wrap(tonumber(n))
		if IsValid(e) then __lemni_hrun("OnEntityCreated", e) end
	end
end
function PlayerMeta:Freeze(b)
	if b then self:AddFlags(FL_FROZEN or 64) else self:RemoveFlags(FL_FROZEN or 64) end
end
function PlayerMeta:IsFrozen() return self:IsFlagSet(FL_FROZEN or 64) end

function __lemni_hit_ground(idx, speed)
	local ply = wrap(idx)
	if not IsValid(ply) or not ply:Alive() then return end
	local inwater = ply:WaterLevel() > 0
	if __lemni_prun("OnPlayerHitGround", ply, inwater, false, speed) == true then return end
	if speed <= 526.5 or inwater then return end
	local dmg = __lemni_prun("GetFallDamage", ply, speed)
	if dmg == nil then dmg = (speed - 526.5) * (100 / (922.5 - 526.5)) end
	dmg = tonumber(dmg) or 0
	if dmg <= 0 then return end
	local d = __lemni_newdmg()
	d:SetDamage(dmg)
	d:SetDamageType(DMG_FALL_)
	d:SetAttacker(game.GetWorld())
	d:SetInflictor(game.GetWorld())
	d:SetDamagePosition(ply:GetPos())
	ply:TakeDamageInfo(d)
end

function __lemni_players_think()
	if __lemni_players_think_base then return __lemni_players_think_base() end
end

local function spread_dir(dir, spread, ent, shot)
	if not spread or (spread.x == 0 and spread.y == 0) then return dir end
	if __lemni_shot_spread and ent then
		local d = __lemni_shot_spread(ent, dir, spread, shot)
		if d then d:Normalize() return d end
	end
	local ang = dir:Angle()
	local right, up = ang:Right(), ang:Up()
	local x, y
	repeat
		x = math.Rand(-0.5, 0.5) + math.Rand(-0.5, 0.5)
		y = math.Rand(-0.5, 0.5) + math.Rand(-0.5, 0.5)
	until x * x + y * y <= 1
	local d = dir + right * (x * spread.x) + up * (y * spread.y)
	d:Normalize()
	return d
end

local fire_bullets_body
function EntityMeta:FireBullets(bullet, suppress)
	if type(bullet) ~= "table" then return end
	local i = IDX[self]
	if self:IsPlayer() and i and not E.get(i, "lag:active") and E.get(i, "lag:hascmd") then
		E.setnum(i, "lag:start", 1)
		local ok, err = pcall(fire_bullets_body, self, bullet, suppress)
		E.setnum(i, "lag:finish", 0)
		if not ok then error(err, 0) end
		return
	end
	return fire_bullets_body(self, bullet, suppress)
end
fire_bullets_body = function(self, bullet, suppress)
	if __lemni_prun("EntityFireBullets", self, bullet) == false then return end
	local attacker = bullet.Attacker
	if not IsValid(attacker) then attacker = self end
	local inflictor = bullet.Inflictor
	if not IsValid(inflictor) then inflictor = self:IsPlayer() and self:GetActiveWeapon() or self end
	if not IsValid(inflictor) then inflictor = self end
	local src = bullet.Src or self:GetPos()
	local dir = bullet.Dir or self:GetForward()
	local n = math.max(1, math.floor(tonumber(bullet.Num) or 1))
	local dist = tonumber(bullet.Distance) or 56756
	local damage = tonumber(bullet.Damage) or 1
	local force = (tonumber(bullet.Force) or 1) * GetConVarNumber("phys_pushscale")
	local ign = bullet.IgnoreEntity
	local filter = (IsValid(ign) and ign ~= self) and { self, ign } or self
	local ammoid = bullet.AmmoType and game.GetAmmoID(bullet.AmmoType) or -1
	if damage == 0 and ammoid > 0 then damage = game.GetAmmoPlayerDamage(ammoid) end
	for shot = 1, n do
		local d = spread_dir(dir, bullet.Spread, self, shot)
		local tr = util.TraceLine({ start = src, endpos = src + d * dist, filter = filter, mask = MASK_SHOT or 1174421507 })
		local dmg = __lemni_newdmg()
		dmg:SetDamage(damage)
		dmg:SetAttacker(attacker)
		dmg:SetInflictor(inflictor)
		dmg:SetDamageType(bullet.DamageType or DMG_BULLET or 2)
		dmg:SetDamagePosition(tr.HitPos)
		dmg:SetDamageForce(d * force * 100)
		dmg:SetAmmoType(ammoid)
		local cbres
		if bullet.Callback then
			local ok, r = pcall(bullet.Callback, attacker, tr, dmg)
			if not ok then ErrorNoHalt(tostring(r) .. "\n") else cbres = r end
		end
		local ent = tr.Entity
		if tr.Hit and IsValid(ent) and not (type(cbres) == "table" and cbres.damage == false) then
			if ent:IsPlayer() then

				local hg = tr.HitGroup or 0
				if ent.SetLastHitGroup then ent:SetLastHitGroup(hg) end
				if __lemni_prun("ScalePlayerDamage", ent, hg, dmg) == true then dmg:SetDamage(0) end
			elseif ent:IsNPC() then
				__lemni_prun("ScaleNPCDamage", ent, tr.HitGroup or 0, dmg)
			end
			if dmg:GetDamage() > 0 then ent:TakeDamageInfo(dmg) end
		end
		__lemni_prun("PostEntityFireBullets", self, { Trace = tr, AmmoType = bullet.AmmoType, Tracer = bullet.Tracer, Damage = damage, Force = force, Attacker = attacker, TracerName = bullet.TracerName })
	end
end

util = util or {}
do
	local function blast_distance(pos, center, inflictor, target)
		local tr = util.TraceLine({ start = pos, endpos = center, filter = inflictor, mask = bit.band(MASK_SHOT or 1174421507, bit.bnot(CONTENTS_HITBOX or 1073741824)) })
		if not tr.Hit or tr.Entity == target then return pos:Distance(tr.HitPos), 1 end
		local cover = tr.Entity
		if tr.HitWorld or not IsValid(cover) then return end
		if cover:GetOwner() == target then return pos:Distance(tr.HitPos), 1 end
		local ph = cover:GetPhysicsObject()
		local absorb = IsValid(ph) and ph:GetMass() / 350 or 0.25
		if absorb >= 1 then return end
		tr = util.TraceLine({ start = pos, endpos = center, mask = CONTENTS_SOLID or 1, filter = function(e)
			return e ~= inflictor and e:GetMoveType() ~= (MOVETYPE_VPHYSICS or 6)
		end })
		if not tr.Hit then return pos:Distance(tr.HitPos), 1 - absorb end
	end

	function util.BlastDamageInfo(dmg, pos, radius)
		radius = tonumber(radius) or 0
		local base = dmg:GetDamage()
		if radius < 0 or base <= 0 then return end
		local falloff = radius > 0 and base / radius or 1
		local inflictor = dmg:GetInflictor()
		local force = dmg:GetDamageForce():Length()
		local explicit = force > 0 and dmg:GetDamagePosition():LengthSqr() > 0
		local prevent = bit.band(dmg:GetDamageType(), DMG_PREVENT_PHYSICS_FORCE or 2048) ~= 0
		local pushscale = GetConVarNumber("phys_pushscale")
		pos = pos + Vector(0, 0, 1)
		for _, e in ipairs(ents.FindInSphere(pos, radius)) do
			if IsValid(e) and (e:IsPlayer() or e:IsNPC() or num(e, "prop:m_takedamage") ~= 0 or SCRIPTED[IDX[e]]) then
				local center = e:BodyTarget(pos, false)
				local distance, exposed = blast_distance(pos, center, inflictor, e)
				local damage = distance and (base - distance * falloff) * exposed or 0
				if damage > 0 then
					local d = copy_dmg(dmg)
					d:SetDamage(damage)
					if explicit or not prevent then
						local scale = explicit and force * falloff or math.min(d:GetBaseDamage() * 300, 30000) * math.Rand(0.85, 1.15) * pushscale
						d:SetDamageForce((center - pos):GetNormalized() * scale)
						d:SetDamagePosition(pos)
					end
					e:TakeDamageInfo(d)
				end
			end
		end
	end
end
function util.BlastDamage(inflictor, attacker, pos, radius, damage)
	local d = __lemni_newdmg()
	d:SetDamage(tonumber(damage) or 0)
	d:SetAttacker(attacker or game.GetWorld())
	d:SetInflictor(inflictor or attacker or game.GetWorld())
	d:SetDamageType(DMG_BLAST or 64)
	util.BlastDamageInfo(d, pos, radius)
end
function ents.FindInSphere(pos, radius)
	local out = {}
	local r2 = radius * radius
	for _, e in ipairs(ents.GetAll()) do
		if e:GetPos():DistToSqr(pos) <= r2 then out[#out + 1] = e end
	end
	return out
end

function EntityMeta:IsInWorld() return util.IsInWorld(self:GetPos()) end
function EntityMeta:HasSpawnFlags(f)
	local sf = num(self, "prop:m_spawnflags")
	if sf == 0 then local s = STATE[self] sf = tonumber(s and s.kv.spawnflags or "") or 0 end
	return bit.band(sf, tonumber(f) or 0) ~= 0
end
function EntityMeta:GetSpawnFlags()
	local sf = num(self, "prop:m_spawnflags")
	if sf == 0 then local s = STATE[self] sf = tonumber(s and s.kv.spawnflags or "") or 0 end
	return sf
end
function EntityMeta:AddSpawnFlags(f) local i = IDX[self] if i and i >= 0 then E.setint(i, "prop:m_spawnflags", bit.bor(self:GetSpawnFlags(), f)) end end
function EntityMeta:RemoveSpawnFlags(f) local i = IDX[self] if i and i >= 0 then E.setint(i, "prop:m_spawnflags", bit.band(self:GetSpawnFlags(), bit.bnot(f))) end end
function EntityMeta:IsConstraint() return false end
function PlayerMeta:SetMaxArmor(n) local i = IDX[self] if i and i > 0 then E.setint(i, "prop:m_iMaxArmor", math.floor(tonumber(n) or 0)) end end
function PlayerMeta:GetMaxArmor() return num(self, "prop:m_iMaxArmor", 100) end
function PlayerMeta:SetPlayerColor(v) local i = IDX[self] if i and i > 0 and v then E.setvec(i, "prop:m_PlayerColor", v.x, v.y, v.z) end end
function PlayerMeta:GetPlayerColor() local a, b, c = E.get(IDX[self] or 0, "prop:m_PlayerColor") return Vector(a or 0.24, b or 0.34, c or 0.41) end
function PlayerMeta:SetWeaponColor(v) local i = IDX[self] if i and i > 0 and v then E.setvec(i, "prop:m_WeaponColor", v.x, v.y, v.z) end end
function PlayerMeta:GetWeaponColor() local a, b, c = E.get(IDX[self] or 0, "prop:m_WeaponColor") return Vector(a or 0.3, b or 1.8, c or 2.1) end
function PlayerMeta:IsDrivingEntity() return false end
function PlayerMeta:GetDrivingEntity() return NULL end
function PlayerMeta:SetAvoidPlayers(b) state(self).avoid = b end
function PlayerMeta:GetAvoidPlayers() local s = STATE[self] return s == nil or s.avoid ~= false end
function PlayerMeta:SetNoCollideWithTeammates(b) state(self).nocollideteam = b end
function PlayerMeta:GetNoCollideWithTeammates() local s = STATE[self] return s ~= nil and s.nocollideteam == true end
function PlayerMeta:ShouldDropWeapon(b) self.m_bDropWeapon = b and true or false end
function EntityMeta:WaterLevel() local i = IDX[self] if not i or i < 0 then return 0 end if self:IsPlayer() then local hp = E.HOTP if hp and i < 8192 and hp[i * 32] ~= 0 then return hp[i * 32 + 29] end return E.get(i, "waterlevel") or 0 end local c = util.PointContents(self:GetPos()) return bit.band(c, 48) ~= 0 and 3 or 0 end

local PhysMeta = metas.PhysObj
PhysMeta.MetaName = "PhysObj"
PhysMeta.__index = PhysMeta
local PH = setmetatable({}, { __mode = "k" })
local PHYS_OF = setmetatable({}, { __mode = "k" })
__lemni_physbackend = __lemni_physbackend or nil
local function backend() return __lemni_physbackend end

local function newphys(ent, bone)
	local p = newproxy(false)
	dsetmt(p, PhysMeta)
	local m = __lemni_model_info(ent:GetModel() or "")
	PH[p] = { ent = ent, bone = bone or 0, motion = true, gravity = true, collisions = true, drag = true, mass = (m and m.mass and m.mass > 0) and m.mass or 50, material = m and m.surfaceprop or "default", damping = { 0, 0 }, asleep = false, angvel = Vector(0, 0, 0), inertia = Vector(1, 1, 1) }
	return p
end
local function ph(p) return PH[p] end
local function pent(p) local d = PH[p] return d and d.ent end
PhysMeta.__eq = function(a, b) local x, y = PH[a], PH[b] return x ~= nil and y ~= nil and x.ent == y.ent and x.bone == y.bone end
__lemni_cur_bone = 0
function __lemni_bi(p, e) local d = PH[p] __lemni_cur_bone = d and d.bone or 0 return IDX[e] end

function EntityMeta:GetPhysicsObject()
	local list = PHYS_OF[self]
	if list and list[0] then return list[0] end
	local solid = num(self, "prop:m_nSolidType")
	local mt = self:GetMoveType()
	if solid ~= 6 and mt ~= 6 and not self:IsPlayer() and IDX[self] ~= 0 and not (E.c_physvalid and E.c_physvalid(IDX[self] or -1) ~= 0) then return __lemni_null_phys end
	list = list or {}
	list[0] = newphys(self, 0)
	PHYS_OF[self] = list
	return list[0]
end
function EntityMeta:GetPhysicsObjectNum(n)
	n = tonumber(n) or 0
	if n == 0 then local p = self:GetPhysicsObject() if IsValid(p) then return p end return nil end
	local list = PHYS_OF[self]
	if list and list[n] then return list[n] end
	return nil
end
function EntityMeta:GetPhysicsObjectCount() return IsValid(self:GetPhysicsObject()) and 1 or 0 end
function EntityMeta:PhysWake() local p = self:GetPhysicsObject() if IsValid(p) then p:Wake() end end

__lemni_null_phys = newproxy(false)
dsetmt(__lemni_null_phys, PhysMeta)

function PhysMeta:IsValid() local d = PH[self] return d ~= nil and IsValid(d.ent) end
function PhysMeta:GetEntity() return pent(self) or NULL end
function PhysMeta:__tostring() return self:IsValid() and ("PhysObject [" .. tostring(pent(self)) .. "]") or "[NULL PhysObject]" end
function PhysMeta:GetPos()
	local e = pent(self)
	if not IsValid(e) then return Vector(0, 0, 0) end
	local b = backend()
	return b and b.getpos(__lemni_bi(self, e)) or e:GetPos()
end
function PhysMeta:SetPos(v, teleport) local e = pent(self) if IsValid(e) then e:SetPos(v) local b = backend() if b then b.setpos(__lemni_bi(self, e), v) end end end
function PhysMeta:GetAngles()
	local e = pent(self)
	if not IsValid(e) then return Angle(0, 0, 0) end
	local b = backend()
	return b and b.getang(__lemni_bi(self, e)) or e:GetAngles()
end
function PhysMeta:SetAngles(a) local e = pent(self) if IsValid(e) then e:SetAngles(a) local b = backend() if b then b.setang(__lemni_bi(self, e), a) end end end
function PhysMeta:GetVelocity() local b = backend() local e = pent(self) if b and IsValid(e) then return b.getvel(__lemni_bi(self, e)) end return IsValid(e) and e:GetVelocity() or Vector(0, 0, 0) end
function PhysMeta:SetVelocity(v) local b = backend() local e = pent(self) if b and IsValid(e) then b.setvel(__lemni_bi(self, e), v) elseif IsValid(e) then e:SetVelocity(v) end end
function PhysMeta:SetVelocityInstantaneous(v) self:SetVelocity(v) end
function PhysMeta:AddVelocity(v) self:SetVelocity(self:GetVelocity() + v) end
function PhysMeta:GetAngleVelocity() local b = backend() local e = pent(self) if b and IsValid(e) then return b.getangvel(__lemni_bi(self, e)) end return ph(self) and ph(self).angvel or Vector(0, 0, 0) end
function PhysMeta:AddAngleVelocity(v) local b = backend() local e = pent(self) if b and IsValid(e) then b.setangvel(__lemni_bi(self, e), b.getangvel(__lemni_bi(self, e)) + v) elseif ph(self) then ph(self).angvel = ph(self).angvel + v end end
function __lemni_phys_buoyancy(p, r)
	local b = backend()
	local e = pent(p)
	if not b or not IsValid(e) then return false end
	b.buoyancy(__lemni_bi(p, e), r)
	return true
end
function __lemni_motion_accel(p, lin, ang)
	local b = backend()
	local e = pent(p)
	if not b or not IsValid(e) then return false end
	b.motionaccel(__lemni_bi(p, e), lin, ang)
	return true
end
function PhysMeta:ApplyForceCenter(f) local b = backend() local e = pent(self) if b and IsValid(e) then b.force(__lemni_bi(self, e), f) end end
function PhysMeta:ApplyForceOffset(f, pos) local b = backend() local e = pent(self) if b and IsValid(e) then b.forceoffset(__lemni_bi(self, e), f, pos) end end
function PhysMeta:ApplyTorqueCenter(t) local b = backend() local e = pent(self) if b and IsValid(e) then b.torque(__lemni_bi(self, e), t) end end
function PhysMeta:CalculateForceOffset(f, pos) return f, Vector(0, 0, 0) end
function PhysMeta:CalculateVelocityOffset(f, pos) return f / math.max(self:GetMass(), 0.001), Vector(0, 0, 0) end
function PhysMeta:EnableMotion(b) local d = ph(self) if not d then return end d.motion = b and true or false local be = backend() if be and IsValid(d.ent) then be.motion(__lemni_bi(self, d.ent), d.motion) end end
function PhysMeta:IsMotionEnabled() local d = ph(self) return d ~= nil and d.motion end
function PhysMeta:EnableGravity(b) local d = ph(self) if not d then return end d.gravity = b and true or false local be = backend() if be and IsValid(d.ent) then be.gravity(__lemni_bi(self, d.ent), d.gravity) end end
function PhysMeta:IsGravityEnabled() local d = ph(self) return d ~= nil and d.gravity end
function PhysMeta:EnableCollisions(b) local d = ph(self) if not d then return end d.collisions = b and true or false local be = backend() if be and IsValid(d.ent) then be.collisions(__lemni_bi(self, d.ent), d.collisions) end end
function PhysMeta:IsCollisionEnabled() local d = ph(self) return d ~= nil and d.collisions end
function PhysMeta:EnableDrag(b) local d = ph(self) if d then d.drag = b and true or false end end
function PhysMeta:IsDragEnabled() local d = ph(self) return d ~= nil and d.drag end
function PhysMeta:SetDragCoefficient() end
function PhysMeta:SetAngleDragCoefficient() end
function PhysMeta:GetMass() local d = ph(self) return d and d.mass or 0 end
function PhysMeta:SetMass(m) local d = ph(self) if not d then return end d.mass = math.Clamp(tonumber(m) or 1, 0.001, 50000) local be = backend() if be and IsValid(d.ent) then be.mass(__lemni_bi(self, d.ent), d.mass) end end
function PhysMeta:GetInvMass() local m = self:GetMass() return m > 0 and 1 / m or 0 end
function PhysMeta:GetInertia() local d = ph(self) return d and d.inertia or Vector(1, 1, 1) end
function PhysMeta:SetInertia(v) local d = ph(self) if d then d.inertia = v end end
function PhysMeta:GetInvInertia() local i = self:GetInertia() return Vector(1 / math.max(i.x, 0.001), 1 / math.max(i.y, 0.001), 1 / math.max(i.z, 0.001)) end
function PhysMeta:GetDamping() local d = ph(self) return d and d.damping[1] or 0, d and d.damping[2] or 0 end
function PhysMeta:SetDamping(l, a) local d = ph(self) if not d then return end d.damping = { tonumber(l) or 0, tonumber(a) or 0 } local be = backend() if be and IsValid(d.ent) then be.damping(__lemni_bi(self, d.ent), d.damping[1], d.damping[2]) end end
function PhysMeta:GetMaterial() local d = ph(self) return d and d.material or "default" end
function PhysMeta:SetMaterial(m) local d = ph(self) if d then d.material = tostring(m) end end
function PhysMeta:GetSurfaceArea() return 0 end
function PhysMeta:GetVolume() local e = pent(self) if not IsValid(e) then return 0 end local s = e:OBBMaxs() - e:OBBMins() return s.x * s.y * s.z end
function PhysMeta:Wake()
	local d = ph(self)
	if not d then return end
	d.asleep = false
	local e = d.ent
	local be = backend()
	if be and IsValid(e) then be.wake(__lemni_bi(self, e)) end
end
function PhysMeta:Sleep() local d = ph(self) if not d then return end d.asleep = true local be = backend() if be and IsValid(d.ent) then be.sleep(__lemni_bi(self, d.ent)) end end
function PhysMeta:IsAsleep()
	local d = ph(self)
	if not d then return false end
	local e = d.ent
	local cs = E.c_physstate
	if cs and (d.bone or 0) == 0 then
		local i = IDX[e]
		if i and i >= 0 then
			local st = cs(i)
			if st > 0 and IsValid(e) then return st % 8 >= 4 end
		end
	end
	local be = backend()
	if be and IsValid(e) then return be.asleep(__lemni_bi(self, e)) end
	return d.asleep
end
function PhysMeta:IsMoveable() return self:IsMotionEnabled() end
function PhysMeta:IsPenetrating()
	local d = ph(self)
	local i = d and IDX[d.ent]
	if not i then return false end
	local b = d.bone or 0
	return E.get(i, b > 0 and ("physb" .. b .. "_penetrating") or "phys_penetrating") == true
end
function PhysMeta:GetAABB() local e = pent(self) if not IsValid(e) then return Vector(0, 0, 0), Vector(0, 0, 0) end return e:OBBMins(), e:OBBMaxs() end
function PhysMeta:LocalToWorld(v) local e = pent(self) if not IsValid(e) then return v end local p = LocalToWorld(v, Angle(0, 0, 0), self:GetPos(), self:GetAngles()) return p end
function PhysMeta:WorldToLocal(v) local e = pent(self) if not IsValid(e) then return v end local p = WorldToLocal(v, Angle(0, 0, 0), self:GetPos(), self:GetAngles()) return p end
function PhysMeta:LocalToWorldVector(v) local e = pent(self) if not IsValid(e) then return v end local r = Vector(v.x, v.y, v.z) r:Rotate(self:GetAngles()) return r end
function PhysMeta:WorldToLocalVector(v) local e = pent(self) if not IsValid(e) then return v end local p = WorldToLocal(Vector(v.x, v.y, v.z), Angle(0, 0, 0), Vector(0, 0, 0), self:GetAngles()) return p end
function PhysMeta:GetMassCenter() return Vector(0, 0, 0) end
function PhysMeta:GetEnergy() local v = self:GetVelocity() return 0.5 * self:GetMass() * v:LengthSqr() end
function PhysMeta:GetSpeedDamping() return 0 end
function PhysMeta:GetRotDamping() return 0 end
function PhysMeta:GetStress()
	local d = ph(self)
	if not d or not IsValid(d.ent) then return 0, 0 end
	local i = IDX[d.ent]
	if not i then return 0, 0 end
	local b = d.bone or 0
	return tonumber(E.get(i, b > 0 and ("physb" .. b .. "_stress") or "phys_stress")) or 0, 0
end
function PhysMeta:GetContents() return CONTENTS_SOLID or 1 end
function PhysMeta:SetContents() end
function PhysMeta:AddGameFlag(f) local d = ph(self) if d then d.gflags = bit.bor(d.gflags or 0, f) end end
function PhysMeta:ClearGameFlag(f) local d = ph(self) if d then d.gflags = bit.band(d.gflags or 0, bit.bnot(f)) end end
function PhysMeta:HasGameFlag(f) local d = ph(self) return d ~= nil and bit.band(d.gflags or 0, f) ~= 0 end
function PhysMeta:GetFrictionSnapshot() return {} end
function PhysMeta:OutputDebugInfo() end
function PhysMeta:RecheckCollisionFilter() end
function PhysMeta:SetBuoyancyRatio() end
local function shadow_to(self, pos, ang, params)
	local e = pent(self)
	if not IsValid(e) then return end
	local i = IDX[e]
	if i and E.get(i, "phys_valid") == true then
		pos = pos or e:GetPos()
		ang = ang or e:GetAngles()
		params = params or {}
		local ms = tonumber(params.maxspeed) or 400
		local ma = tonumber(params.maxangular) or 400
		E.setvec(i, "phys_shadow_p1", tonumber(params.secondstoarrive) or 0.1, ms, ma)
		E.setvec(i, "phys_shadow_p2", tonumber(params.maxspeeddamp) or ms * 2, tonumber(params.maxangulardamp) or ma * 2, tonumber(params.dampfactor) or 0.8)
		E.setvec(i, "phys_shadow_pos", pos.x, pos.y, pos.z)
		E.setvec(i, "phys_shadow_ang", ang.p, ang.y, ang.r)
	else
		if pos then e:SetPos(pos) end
		if ang then e:SetAngles(ang) end
	end
end
function PhysMeta:UpdateShadow(pos, ang, dt) shadow_to(self, pos, ang, { secondstoarrive = dt or 0.1, maxspeed = 100000, maxangular = 100000, dampfactor = 1 }) end
function PhysMeta:ComputeShadowControl(params) if params then shadow_to(self, params.pos, params.angle, params) end end
function PhysMeta:GetMesh() return nil end
function PhysMeta:GetMeshConvexes() return {} end
function PhysMeta:GetShadowAngles() return self:GetAngles() end
function PhysMeta:GetShadowPos() return self:GetPos() end
function PhysMeta:SetMaterial(m) local d = ph(self) if d then d.material = tostring(m) end end
function PhysMeta:EnableDrag(b) local d = ph(self) if d then d.drag = b end end

function __lemni_phys_reset(ent) PHYS_OF[ent] = nil end

local CLEANUP_KEEP = { worldspawn = true, player = true, predicted_viewmodel = true, gmod_hands = true, player_manager = true, gmod_gamerules = true, hl2mp_ragdoll = true, physgun_beam = true }
function __lemni_cleanup_map(dontSend, filters)
	local keep = {}
	if type(filters) == "table" then for _, c in ipairs(filters) do keep[c] = true end end
	for _, e in ipairs(ents.GetAll()) do
		local i = IDX[e]
		if i and i > 0 and not e:IsPlayer() then
			local c = e:GetClass()
			local owner = e.GetOwner and e:GetOwner()
			local held = IsValid(owner) and owner:IsPlayer() and (e:IsWeapon() or c == "gmod_hands")
			if not CLEANUP_KEEP[c] and not keep[c] and not held and num(e, "prop:m_iMapCreatedID", -1) == -1 and E.get(i, "mapent") ~= true then
				e:Remove()
			end
		end
	end
end

local function v3(v) if not v then return nil end return { v.x or v[1] or 0, v.y or v[2] or 0, v.z or v[3] or 0 } end
local function a3(a) if not a then return nil end return { a.p or a[1] or 0, a.y or a[2] or 0, a.r or a[3] or 0 } end
local function targets_of(filter)
	if filter == nil then return nil end
	local ox = E.OFX
	if ox and ox[filter] then return filter end
	local list
	if __lemni_filter_players and __lemni_filter_players(filter) then list = __lemni_filter_players(filter)
	elseif IDX[filter] then list = { filter }
	elseif rawtype(filter) == "table" then list = filter end
	if not list then return nil end
	local out = {}
	for _, p in ipairs(list) do local i = IDX[p] if i and i > 0 then out[#out + 1] = i end end
	return out
end

function E.emit_hooked(name, ent, eobj, pos, level, pitch, volume, channel, flags, dsp, targets)
	local w, ch, vol, pit, lvl = E.soundres(name, level, pitch, volume, channel)
	if not w then return end
	local t = { Ambient = false, Channel = ch, DSP = dsp, Entity = eobj, Flags = flags, OriginalSoundName = name, Pitch = pit, SoundLevel = lvl, SoundName = w, SoundTime = 0, Volume = vol }
	if pos then t.Pos = Vector(pos[1], pos[2], pos[3]) end
	local r = __lemni_prun("EntityEmitSound", t)
	if r == false then return end
	if r == true then
		w = tostring(t.SoundName or w)
		ch, vol, pit, lvl = tonumber(t.Channel) or ch, tonumber(t.Volume) or vol, tonumber(t.Pitch) or pit, tonumber(t.SoundLevel) or lvl
		flags, dsp = tonumber(t.Flags) or flags, tonumber(t.DSP) or dsp
		if t.Pos then pos = { t.Pos.x, t.Pos.y, t.Pos.z } end
		local ni = t.Entity and IDX[t.Entity]
		if ni and ni >= 0 then ent = ni end
	end
	E.sound({ name = w, entity = ent, origin = pos, level = lvl, pitch = pit, volume = vol, channel = ch, flags = flags, dsp = dsp, targets = targets })
end
function EntityMeta:EmitSound(name, level, pitch, volume, channel, flags, dsp, filter)
	local i = IDX[self]
	if not i or i < 0 then return end
	local c = self:GetClass()
	E.SNDPRED = self:IsWeapon() or c == "predicted_viewmodel" or c == "viewmodel"
	E.emit_hooked(tostring(name or ""), i, self, nil, tonumber(level) or 75, tonumber(pitch) or 100, tonumber(volume) or 1, tonumber(channel) or -1, tonumber(flags) or 0, tonumber(dsp) or 0, targets_of(filter))
	E.SNDPRED = nil
end
function EntityMeta:StopSound(name)
	local i = IDX[self]
	if not i or i < 0 then return end
	E.sound({ name = tostring(name or ""), entity = i, flags = 4, volume = 0, level = 0, channel = -1 })
end
function EmitSound(name, pos, ent, channel, volume, level, flags, pitch, dsp, filter)
	local ei = tonumber(ent) or 0
	E.emit_hooked(tostring(name or ""), ei, ei == 0 and game.GetWorld() or Entity(ei), v3(pos), tonumber(level) or 75, tonumber(pitch) or 100, tonumber(volume) or 1, tonumber(channel) or 0, tonumber(flags) or 0, tonumber(dsp) or 0, targets_of(filter))
end
function EmitSentence() end
sound = sound or {}
function sound.Play(name, pos, level, pitch, volume, dsp)
	E.emit_hooked(tostring(name or ""), 0, game.GetWorld(), v3(pos), tonumber(level) or 75, tonumber(pitch) or 100, tonumber(volume) or 1, 6, 0, tonumber(dsp) or 0, nil)
end
function sound.Add(t)
	if type(t) ~= "table" or not t.name then return end
	E.soundadd(t)
end
function sound.GetProperties(name) return E.soundprops(tostring(name or "")) end
function sound.GetTable() return E.soundlist() end
function sound.EmitHint() end
function sound.GetLoudestSoundHint() return nil end
function util.PrecacheSound(name) end

local SPMeta = metas.CSoundPatch
SPMeta.MetaName = "CSoundPatch"
SPMeta.__index = SPMeta
local SP = setmetatable({}, { __mode = "k" })
function CreateSound(ent, name, filter)
	local p = newproxy(false)
	dsetmt(p, SPMeta)
	SP[p] = { ent = ent, name = tostring(name or ""), filter = filter, playing = false, volume = 1, pitch = 100, level = 75, dsp = 0 }
	return p
end
local function sp_emit(d, flags)
	local e = d.ent
	local i = IDX[e] or 0
	E.sound({ name = d.name, entity = i, level = d.level, pitch = d.pitch, volume = d.volume, channel = 0, flags = flags or 0, dsp = d.dsp, targets = targets_of(d.filter), patch = true })
end
do
local SP_RAMP = {}
local function sp_clear(d) d.vr, d.pr, d.shut = nil, nil, nil end
function SPMeta:Play() local d = SP[self] if not d then return end sp_clear(d) d.playing = true d.sv, d.sp = d.volume, math.floor(d.pitch + 0.5) sp_emit(d, 0) end
function SPMeta:PlayEx(vol, pitch) local d = SP[self] if not d then return end d.volume = math.Clamp(tonumber(vol) or d.volume, 0, 1) d.pitch = math.Clamp(tonumber(pitch) or d.pitch, 0, 255) self:Play() end
function SPMeta:Stop() local d = SP[self] if not d then return end sp_clear(d) SP_RAMP[self] = nil if not d.playing then return end d.playing = false sp_emit(d, 4) end
local function sp_ramp(self, d, key, target, dt)
	dt = tonumber(dt) or 0
	if dt <= 0 or not d.playing then
		d[key] = target
		if key == "volume" then d.vt, d.vr = nil, nil else d.pt, d.pr = nil, nil end
		return true
	end
	local rate = math.abs(target - d[key]) / dt
	if key == "volume" then d.vt, d.vr = target, rate else d.pt, d.pr = target, rate end
	SP_RAMP[self] = true
	return false
end
local function sp_flush(d)
	if not d.playing then return end
	local f = 0
	local pi = math.floor(d.pitch + 0.5)
	if math.abs(d.volume - (d.sv or -1)) >= 0.004 or (d.volume == 0 and d.sv ~= 0) then f = f + 1 d.sv = d.volume end
	if pi ~= d.sp then f = f + 2 d.sp = pi end
	if f ~= 0 then sp_emit(d, f) end
end
function SPMeta:FadeOut(t)
	local d = SP[self]
	if not d or not d.playing then return end
	t = tonumber(t) or 0
	if t <= 0 then return self:Stop() end
	sp_ramp(self, d, "volume", 0, t)
	d.shut = CurTime() + t
	SP_RAMP[self] = true
end
function SPMeta:ChangeVolume(v, dt) local d = SP[self] if not d then return end if sp_ramp(self, d, "volume", math.Clamp(tonumber(v) or 1, 0, 1), dt) then sp_flush(d) end end
function SPMeta:ChangePitch(p, dt) local d = SP[self] if not d then return end if sp_ramp(self, d, "pitch", math.Clamp(tonumber(p) or 100, 0, 255), dt) then sp_flush(d) end end
local sp_last
local function sp_think(now)
	local dt = sp_last and (now - sp_last) or 0
	sp_last = now
	if next(SP_RAMP) == nil then return end
	if dt < 0 then dt = 0 end
	for p in pairs(SP_RAMP) do
		local d = SP[p]
		if not d or not d.playing then
			SP_RAMP[p] = nil
		else
			if d.vr then
				d.volume = math.Approach(d.volume, d.vt, d.vr * dt)
				if d.volume == d.vt then d.vt, d.vr = nil, nil end
			end
			if d.pr then
				d.pitch = math.Approach(d.pitch, d.pt, d.pr * dt)
				if d.pitch == d.pt then d.pt, d.pr = nil, nil end
			end
			if d.shut and now >= d.shut then
				SP_RAMP[p] = nil
				d.shut, d.vr, d.pr = nil, nil, nil
				d.playing = false
				sp_emit(d, 4)
			else
				sp_flush(d)
				if not d.vr and not d.pr and not d.shut then SP_RAMP[p] = nil end
			end
		end
	end
end
local sp_base_think = __lemni_ent_think
function __lemni_ent_think(now, ...)
	sp_think(now)
	return sp_base_think(now, ...)
end
end
function SPMeta:IsPlaying() local d = SP[self] return d ~= nil and d.playing end
function SPMeta:GetVolume() local d = SP[self] return d and d.volume or 0 end
function SPMeta:GetPitch() local d = SP[self] return d and d.pitch or 0 end
function SPMeta:SetSoundLevel(l) local d = SP[self] if d then d.level = tonumber(l) or 75 end end
function SPMeta:GetSoundLevel() local d = SP[self] return d and d.level or 0 end
function SPMeta:SetDSP(x) local d = SP[self] if d then d.dsp = tonumber(x) or 0 end end
function SPMeta:GetDSP() local d = SP[self] return d and d.dsp or 0 end
function SPMeta:__tostring() return "CSoundPatch" end

local EDMeta = metas.CEffectData
EDMeta.MetaName = "CEffectData"
EDMeta.__index = EDMeta
local ED = setmetatable({}, { __mode = "k" })
do
local ED_SHARED = { origin = Vector(0, 0, 0), start = Vector(0, 0, 0), normal = Vector(0, 0, 0), angles = Angle(0, 0, 0), flags = 0, magnitude = 0, scale = 1, radius = 0, attachment = 0, entindex = 0, surfaceprop = 0, material = 0, damagetype = 0, hitbox = 0, color = 0 }
function EffectData()
	local p = newproxy(false)
	dsetmt(p, EDMeta)
	ED[p] = ED_SHARED
	return p
end
end
local function edget(k) return function(self) local d = ED[self] return d and d[k] end end
local function edset(k, conv) return function(self, v) local d = ED[self] if d then d[k] = conv and conv(v) or v end end end
local function vcopy(v) return Vector(v.x, v.y, v.z) end
local function acopy(a) return Angle(a.p, a.y, a.r) end
do
	local function edsetv(k) return function(self, v) local d = ED[self] if d then local o = d[k] if o then o.x, o.y, o.z = v.x, v.y, v.z else d[k] = vcopy(v) end end end end
	local function edgetv(k) return function(self) local d = ED[self] local o = d and d[k] if o then return Vector(o.x, o.y, o.z) end end end
	EDMeta.GetOrigin, EDMeta.SetOrigin = edgetv("origin"), edsetv("origin")
	EDMeta.GetStart, EDMeta.SetStart = edgetv("start"), edsetv("start")
	EDMeta.GetNormal, EDMeta.SetNormal = edgetv("normal"), edsetv("normal")
end
EDMeta.GetAngles, EDMeta.SetAngles = edget("angles"), edset("angles", acopy)
EDMeta.GetFlags, EDMeta.SetFlags = edget("flags"), edset("flags", math.floor)
EDMeta.GetMagnitude, EDMeta.SetMagnitude = edget("magnitude"), edset("magnitude", tonumber)
EDMeta.GetScale, EDMeta.SetScale = edget("scale"), edset("scale", tonumber)
EDMeta.GetRadius, EDMeta.SetRadius = edget("radius"), edset("radius", tonumber)
EDMeta.GetAttachment, EDMeta.SetAttachment = edget("attachment"), edset("attachment", math.floor)
EDMeta.GetSurfaceProp, EDMeta.SetSurfaceProp = edget("surfaceprop"), edset("surfaceprop", math.floor)
EDMeta.GetMaterialIndex, EDMeta.SetMaterialIndex = edget("material"), edset("material", math.floor)
EDMeta.GetDamageType, EDMeta.SetDamageType = edget("damagetype"), edset("damagetype", math.floor)
EDMeta.GetHitBox, EDMeta.SetHitBox = edget("hitbox"), edset("hitbox", math.floor)
EDMeta.GetColor, EDMeta.SetColor = edget("color"), edset("color", math.floor)
EDMeta.GetEntIndex, EDMeta.SetEntIndex = edget("entindex"), edset("entindex", math.floor)
function EDMeta:SetEntity(e) local d = ED[self] if d then d.entindex = (IsValid(e) and e:EntIndex()) or 0 end end
function EDMeta:GetEntity() local d = ED[self] if not d or d.entindex == 0 then return NULL end return Entity(d.entindex) end
function EDMeta:__tostring() return "CEffectData" end

function util.Effect(name, data, allowOverride, filter)
	local d = ED[data]
	if not d then return end
	local ignorepred = filter == true
	if rawtype(filter) == "boolean" then filter = nil end
	local ce, b, tb = E.c_effect, E.EFB, E.EFT
	if ce and b and tb then
		local tg = targets_of(filter)
		if not ignorepred and E.supp_targets then tg = E.supp_targets(tg) end
		local o, st, nm, an = d.origin, d.start, d.normal, d.angles
		b[0], b[1], b[2], b[3], b[4], b[5] = o.x, o.y, o.z, st.x, st.y, st.z
		b[6], b[7], b[8], b[9], b[10], b[11] = nm.x, nm.y, nm.z, an.p, an.y, an.r
		b[12], b[13], b[14], b[15], b[16], b[17] = tonumber(d.flags) or 0, tonumber(d.magnitude) or 0, tonumber(d.scale) or 0, tonumber(d.radius) or 0, tonumber(d.attachment) or 0, tonumber(d.entindex) or 0
		b[18], b[19], b[20], b[21], b[22], b[23] = tonumber(d.surfaceprop) or 0, tonumber(d.material) or 0, tonumber(d.damagetype) or 0, tonumber(d.hitbox) or 0, tonumber(d.color) or 0, allowOverride ~= false and 1 or 0
		local nt = -1
		if rawtype(tg) == "table" then
			nt = 0
			for k = 1, #tg do
				local x = tonumber(tg[k])
				if x and nt < 65536 then tb[nt] = x nt = nt + 1 end
			end
		end
		local nms = tostring(name or "")
		ce(nms, #nms, b, tb, nt)
		return
	end
	local en = E.effect_n
	if en then
		local tg = targets_of(filter)
		if not ignorepred and E.supp_targets then tg = E.supp_targets(tg) end
		local o, st, nm, an = d.origin, d.start, d.normal, d.angles
		en(tostring(name or ""), o.x, o.y, o.z, st.x, st.y, st.z, nm.x, nm.y, nm.z, an.p, an.y, an.r, d.flags, d.magnitude, d.scale, d.radius, d.attachment, d.entindex, d.surfaceprop, d.material, d.damagetype, d.hitbox, d.color, allowOverride ~= false, tg)
		return
	end
	E.effect({ ignorepred = ignorepred, name = tostring(name or ""), origin = v3(d.origin), start = v3(d.start), normal = v3(d.normal), angles = a3(d.angles), flags = d.flags, magnitude = d.magnitude, scale = d.scale, radius = d.radius, attachment = d.attachment, entindex = d.entindex, surfaceprop = d.surfaceprop, material = d.material, damagetype = d.damagetype, hitbox = d.hitbox, color = d.color, allowoverride = allowOverride ~= false, targets = targets_of(filter) })
end

function util.Decal(name, start, finish, filter)
	if type(filter) ~= "function" and start and finish then
		local list
		local fi = filter ~= nil and IDX[filter]
		if fi and fi >= 0 then list = fi else list = filter_list(filter, {}) end
		local sx, sy, sz = start.x, start.y, start.z
		local frac, px, py, pz, _, _, _, ent, bits, _, sflags = E.trace_n(sx, sy, sz, finish.x, finish.y, finish.z, 0, 0, 0, 0, 0, 0, MASK_SOLID_BRUSHONLY or 16395, list, 0)
		if not (frac < 1 or bit.band(bits, 1) ~= 0) or bit.band(sflags, 4) ~= 0 then return end
		local nm = type(name) == "string" and name or tostring(name or "")
		local cd = E.c_decal
		if cd then cd(nm, #nm, px, py, pz, sx, sy, sz, ent > 0 and ent or 0) else E.decal({ name = nm, origin = { px, py, pz }, start = { sx, sy, sz }, entity = ent > 0 and ent or 0 }) end
		return
	end
	local tr = util.TraceLine({ start = start, endpos = finish, filter = filter, mask = MASK_SOLID_BRUSHONLY or 16395 })
	if not tr.Hit or tr.HitSky then return end
	local ent = 0
	if IsValid(tr.Entity) and not tr.HitWorld then ent = tr.Entity:EntIndex() end
	E.decal({ name = tostring(name or ""), origin = v3(tr.HitPos), start = v3(start), entity = ent })
end
function util.ParticleTracer(name, start, finish, attach) end
function util.ParticleTracerEx() end
function ParticleEffect() end
function ParticleEffectAttach() end
function util.ScreenShake(pos, amp, freq, dur, radius) end

local HELD = setmetatable({}, { __mode = "k" })
local FROZEN_BY = setmetatable({}, { __mode = "k" })
local IN_USE_, IN_ATTACK_, IN_ATTACK2_, IN_RELOAD_ = 32, 1, 2048, 8192

local function beam_for(ply, w)
	local s = state(w)
	if IsValid(s.beam) then return s.beam end
	local b = ents.Create("physgun_beam")
	if not IsValid(b) then return NULL end
	b:SetOwner(ply)
	b:SetPos(ply:GetPos())
	b:SetParent(ply)
	b:Spawn()
	s.beam = b
	local bi, wi = IDX[b], IDX[w]
	if bi then
		E.setvec(bi, "prop:m_vecMins", -64, -64, -64)
		E.setvec(bi, "prop:m_vecMaxs", 64, 64, 64)
		E.setvec(bi, "prop:m_vecMinsPreScaled", -64, -64, -64)
		E.setvec(bi, "prop:m_vecMaxsPreScaled", 64, 64, 64)
		E.setint(bi, "effects", 16)
		E.setint(bi, "prop:m_usSolidFlags", 4)
	end
	if bi and wi then E.setint(wi, "handle:m_hPhysBeam", bi) end
	return b
end

local function set_beam(ply, w, on, target, holdpos)
	local b = beam_for(ply, w)
	if not IsValid(b) then return end
	local bi = IDX[b]
	E.setint(bi, "prop:m_bIsOn", on and 1 or 0)
	E.setint(bi, "handle:m_hTargetEnt", IsValid(target) and IDX[target] or -1)
	if holdpos then E.setvec(bi, "prop:m_HoldPos", holdpos.x, holdpos.y, holdpos.z) end
	local wi = IDX[w]
	if wi then E.setint(wi, "handle:m_hGrabbedEntity", IsValid(target) and IDX[target] or -1) end
end

local function physgun_drop(ply, throw)
	local h = HELD[ply]
	if not h then return end
	HELD[ply] = nil
	local ent = h.ent
	if h.shadow then E.setint(h.shadow, (h.pk or "phys_") .. "shadow_off", 1) end
	if IsValid(ent) and IDX[ent] and not ent:IsPlayer() then E.setint(IDX[ent], "phys_held", 0) end
	if IsValid(h.weapon) then set_beam(ply, h.weapon, false, nil) end
	if IsValid(ent) then
		local phys = (h.bone or 0) > 0 and ent:GetPhysicsObjectNum(h.bone) or ent:GetPhysicsObject()
		if IsValid(phys) then phys:EnableGravity(true) if h.drag ~= nil then phys:EnableDrag(h.drag) end phys:Wake() end
		if IsValid(phys) and h.vel and throw ~= false then phys:SetVelocity(h.vel) phys:Wake() end
		if ent:IsPlayer() then ent:SetMoveType(MOVETYPE_WALK or 2) end
		__lemni_hrun("PhysgunDrop", ply, ent)
	end
end
__lemni_physgun_drop = physgun_drop

local function eye_trace(ply, range)
	local eye = ply:EyePos()
	return util.TraceLine({ start = eye, endpos = eye + ply:GetAimVector() * range, filter = ply, mask = MASK_SHOT or 1174421507 })
end

function PlayerMeta:PhysgunUnfreeze()
	local n = 0
	local list = FROZEN_BY[self]
	if not list then return 0 end
	for ent in pairs(list) do
		if IsValid(ent) then
			for b = 0, math.max(ent:GetPhysicsObjectCount(), 1) - 1 do
				local phys = ent:GetPhysicsObjectNum(b)
				if IsValid(phys) and not phys:IsMotionEnabled() then
					phys:EnableMotion(true)
					phys:Wake()
					n = n + 1
				end
			end
		end
	end
	FROZEN_BY[self] = nil
	return n
end
function PlayerMeta:UnfreezePhysicsObjects() return self:PhysgunUnfreeze() end

E.raw_enable_motion = PhysMeta.EnableMotion
function __lemni_physgun_frame(ply, w, buttons, old, cmd)
	beam_for(ply, w)
	local pressed = bit.band(buttons, bit.bnot(old))
	local h = HELD[ply]
	local range = GetConVarNumber and GetConVarNumber("physgun_maxrange") or 4096
	if range <= 0 then range = 4096 end
	if h and (not IsValid(h.ent) or h.weapon ~= w) then physgun_drop(ply) h = nil end
	if state(w).regrab_lock and CurTime() >= state(w).regrab_lock then state(w).regrab_lock = nil end
	if bit.band(buttons, IN_ATTACK_) ~= 0 then
		if bit.band(pressed, IN_ATTACK_) ~= 0 then w:SendWeaponAnim(ACT_VM_PRIMARYATTACK or 181) end
		if not h and state(w).regrab_lock then
			local s = STATE[w]
			if s and IsValid(s.beam) and num(s.beam, "prop:m_bIsOn") ~= 0 then set_beam(ply, w, false, nil) end
		elseif not h then
			do
				local tr = eye_trace(ply, range)
				local ent = tr.Entity
				if IsValid(ent) and not tr.HitWorld and __lemni_prun("PhysgunPickup", ply, ent) ~= false then
					local eye = ply:EyePos()
					local ea = ply:EyeAngles()
					local bone = (IDX[ent] and E.get(IDX[ent], "physrag_is") == true) and (tr.PhysicsBone or 0) or 0
					local bphys = bone > 0 and ent:GetPhysicsObjectNum(bone) or nil
					local bpos, bang = ent:GetPos(), ent:GetAngles()
					if IDX[ent] and E.get(IDX[ent], "physrag_is") == true then local bp = ent:GetPhysicsObjectNum(bone) if IsValid(bp) then bpos, bang = bp:GetPos(), bp:GetAngles() end end
					local loff = WorldToLocal(tr.HitPos, Angle(0, 0, 0), bpos, bang)
					h = { ent = ent, weapon = w, bone = bone, pk = bone > 0 and ("physb" .. bone .. "_") or "phys_", dist = tr.HitPos:Distance(eye), offset = loff, angoff = bang - Angle(0, ea.y, 0), lastpos = bpos }
					HELD[ply] = h
					__lemni_hrun("OnPhysgunPickup", ply, ent)
					local phys = bphys or ent:GetPhysicsObject()
					if IsValid(phys) then h.drag = phys:IsDragEnabled() phys:EnableDrag(false) E.raw_enable_motion(phys, true) phys:EnableGravity(false) phys:Wake() end
					if ent:IsPlayer() then ent:SetMoveType(MOVETYPE_NONE or 0) end
					local list = FROZEN_BY[ply]
					if list then list[ent] = nil end
					if IDX[ent] and not ent:IsPlayer() then E.setint(IDX[ent], "phys_held", 1) end
					set_beam(ply, w, true, ent, h.offset)
				else
					set_beam(ply, w, true, nil)
				end
			end
		end
		if h then
			local mx, my, wheel = 0, 0, 0
			if cmd then mx, my, wheel = cmd:GetMouseX(), cmd:GetMouseY(), cmd:GetMouseWheel() end
			if wheel ~= 0 then h.dist = math.Clamp(h.dist + wheel * 20, 16, range) end
			if bit.band(buttons, IN_USE_) ~= 0 and (mx ~= 0 or my ~= 0) then
				h.angoff = Angle(h.angoff.p + my * 0.15, h.angoff.y + mx * 0.15, h.angoff.r)
			end
			local eye = ply:EyePos()
			local ea = ply:EyeAngles()
			local target = eye + ply:GetAimVector() * h.dist
			local ang = Angle(h.angoff.p, h.angoff.y + ea.y, h.angoff.r)
			local ent = h.ent
			local off = Vector(h.offset.x, h.offset.y, h.offset.z)
			off:Rotate(ang)
			local newpos = target - off
			local hp = (h.bone or 0) > 0 and ent:GetPhysicsObjectNum(h.bone) or ent:GetPhysicsObject()
			local ei = IDX[ent]
			local pk = h.pk or "phys_"
			if IsValid(hp) and ei and E.get(ei, "phys_valid") == true and not ent:IsPlayer() then
				local gc = GetConVarNumber or function() return nil end
				local rag = ent:GetClass() == "prop_ragdoll"
				local tta = (rag and gc("physgun_timeToArriveRagdoll") or gc("physgun_timeToArrive")) or (rag and 0.1 or 0.05)
				local ms = gc("physgun_maxSpeed") or 5000
				local ma = gc("physgun_maxAngular") or 5000
				E.setvec(ei, pk .. "shadow_p1", tta, ms, ma)
				E.setvec(ei, pk .. "shadow_p2", ms * 2, gc("physgun_maxAngularDamping") or 10000, gc("physgun_DampingFactor") or 0.8)
				E.setvec(ei, pk .. "shadow_pos", newpos.x, newpos.y, newpos.z)
				E.setvec(ei, pk .. "shadow_ang", ang.p, ang.y, ang.r)
				h.vel = nil
				h.shadow = ei
			else
				ent:SetAngles(ang)
				ent:SetPos(newpos)
				local dt = engine.TickInterval and engine.TickInterval() or 0.015
				h.vel = (newpos - h.lastpos) / dt
				h.lastpos = newpos
			end
			if bit.band(pressed, IN_ATTACK2_) ~= 0 then
				local phys = (h.bone or 0) > 0 and ent:GetPhysicsObjectNum(h.bone) or ent:GetPhysicsObject()
				if IsValid(phys) then
					local fr = __lemni_prun("OnPhysgunFreeze", w, phys, ent, ply)
					if fr ~= false and phys:IsMotionEnabled() then phys:EnableMotion(false) end
					FROZEN_BY[ply] = FROZEN_BY[ply] or setmetatable({}, { __mode = "k" })
					FROZEN_BY[ply][ent] = true
				end
				physgun_drop(ply, false)
				state(w).regrab_lock = CurTime() + 0.5
				if w.SetNextPrimaryFire then w:SetNextPrimaryFire(CurTime() + 0.5) end
			end
		end
	else
		if h then physgun_drop(ply) end
		local s = STATE[w]
		if s and IsValid(s.beam) and num(s.beam, "prop:m_bIsOn") ~= 0 then set_beam(ply, w, false, nil) end
		if bit.band(pressed, IN_RELOAD_) ~= 0 then
			__lemni_prun("OnPhysgunReload", w, ply)
		end
	end
end


local base_select2 = PlayerMeta.SelectWeapon
function PlayerMeta:SelectWeapon(c)
	if HELD[self] then physgun_drop(self, false) end
	return base_select2(self, c)
end
__lemni_select_weapon_raw = PlayerMeta.SelectWeapon

function EntityMeta:NearestPoint(pos)
	local mn, mx = self:OBBMins(), self:OBBMaxs()
	local l = self:WorldToLocal(pos)
	l = Vector(math.Clamp(l.x, mn.x, mx.x), math.Clamp(l.y, mn.y, mx.y), math.Clamp(l.z, mn.z, mx.z))
	return self:LocalToWorld(l)
end
function EntityMeta:IsMarkedForDeletion() local s = STATE[self] return s ~= nil and s.removing == true end
function EntityMeta:SetSpawnEffect(b) state(self).spawneffect = b end
function EntityMeta:GetSpawnEffect() local s = STATE[self] return s ~= nil and s.spawneffect == true end

local function vt(v) return v.x, v.y, v.z end
E.KC = {}
local function K(op)
	local b = __lemni_cur_bone
	if not b or b <= 0 then b = 0 end
	local t = E.KC[b]
	if not t then t = {} E.KC[b] = t end
	local k = t[op]
	if not k then
		if b > 0 then k = "physb" .. b .. "_" .. op else k = "phys_" .. op end
		t[op] = k
	end
	return k
end
__lemni_physbackend = {
	setpos = function(i, v) end,
	setang = function(i, a) end,
	getpos = function(i)
		local x, y, z = E.get(i, K("pos"))
		if x ~= nil then return Vector(x, y, z) end
	end,
	getang = function(i)
		local x, y, z = E.get(i, K("ang"))
		if x ~= nil then return Angle(x, y, z) end
	end,
	getvel = function(i)
		local f = E.c_physvel
		if f then local b = E.cfbuf f(i, __lemni_cur_bone or 0, b) return Vector(b[0], b[1], b[2]) end
		local x, y, z = E.physvel(i, __lemni_cur_bone or 0)
		return Vector(x, y, z)
	end,
	setvel = function(i, v) E.setvec(i, K("vel"), vt(v)) end,
	getangvel = function(i) local x, y, z = E.get(i, K("angvel")) return Vector(x or 0, y or 0, z or 0) end,
	setangvel = function(i, v) E.setvec(i, K("angvel"), vt(v)) end,
	force = function(i, f) E.setvec(i, K("impulse"), vt(f)) end,
	forceoffset = function(i, f, pos) E.setvec(i, K("offset"), vt(pos)) E.setvec(i, K("impulse_offset"), vt(f)) end,
	torque = function(i, t) E.setvec(i, K("torque"), vt(t)) end,
	motionaccel = function(i, lin, ang) if lin then E.setvec(i, K("motion_lin"), vt(lin)) end if ang then E.setvec(i, K("motion_ang"), vt(ang)) end end,
	buoyancy = function(i, r) E.setnum(i, K("buoyancy"), r) end,
	motion = function(i, b) E.setbool(i, K("motion"), b) end,
	gravity = function(i, b) E.setbool(i, K("gravity"), b) end,
	collisions = function(i, b) E.setbool(i, K("collide"), b) end,
	mass = function(i, m) E.setnum(i, K("mass"), m) end,
	damping = function(i, l, a) E.setvec(i, K("damping"), l, a, 0) end,
	wake = function(i) E.setint(i, K("wake"), 1) end,
	sleep = function(i) E.setint(i, K("sleep"), 1) end,
	asleep = function(i) return E.get(i, K("asleep")) == true end,
}

local base_getphys = EntityMeta.GetPhysicsObject
function EntityMeta:GetPhysicsObject()
	local i = IDX[self]
	if not i or i < 0 then return __lemni_null_phys end
	local cpv = E.c_physvalid
	local pv
	if cpv then pv = cpv(i) ~= 0 else pv = E.physvalid(i) end
	if not pv and cpv and E.physvalid and (num(self, "prop:m_nSolidType") == 6 or self:GetMoveType() == 6) then pv = E.physvalid(i) end
	if not pv and not self:IsPlayer() then return __lemni_null_phys end
	local p = base_getphys(self)
	if p == __lemni_null_phys and pv then
		__lemni_phys_reset(self)
		p = base_getphys(self)
	end
	return p
end

local function physinit(self, key, arg)
	local i = IDX[self]
	if not i or i <= 0 then return false end
	__lemni_phys_reset(self)
	if key == "physinit_sphere" then return E.setnum(i, key, arg) == true end
	return E.setint(i, key, 1) == true
end

local base_init = EntityMeta.PhysicsInit
function EntityMeta:PhysicsInit(solid)
	local os, om, omn, omx = self:GetSolid(), self:GetMoveType(), self:OBBMins(), self:OBBMaxs()
	base_init(self, solid)
	solid = tonumber(solid) or 6
	if solid == (SOLID_VPHYSICS or 6) then
		if physinit(self, "physinit_model") then return true end
		self:SetSolid(os)
		self:SetMoveType(om)
		self:SetCollisionBounds(omn, omx)
		return false
	end
	if solid == 0 then E.setint(IDX[self] or 0, "physdestroy", 1) end
	return true
end
local function pendmat(self, mat) local i = IDX[self] if i and i > 0 and mat ~= nil then E.setstr(i, "physmat_pending", tostring(mat)) end end
local base_box = EntityMeta.PhysicsInitBox
function EntityMeta:PhysicsInitBox(mn, mx, mat) base_box(self, mn, mx) pendmat(self, mat) return physinit(self, "physinit_box") end
local base_sphere = EntityMeta.PhysicsInitSphere
function EntityMeta:PhysicsInitSphere(r, mat) base_sphere(self, r) pendmat(self, mat) return physinit(self, "physinit_sphere", tonumber(r) or 1) end
local base_convex = EntityMeta.PhysicsInitConvex
function EntityMeta:PhysicsInitConvex(pts) base_convex(self, pts) return physinit(self, "physinit_box") end
local base_mconvex = EntityMeta.PhysicsInitMultiConvex
function EntityMeta:PhysicsInitMultiConvex(l) base_mconvex(self, l) return physinit(self, "physinit_box") end
function EntityMeta:PhysicsInitShadow()
	base_init(self, SOLID_VPHYSICS or 6)
	return physinit(self, "physinit_mshadow")
end
function EntityMeta:PhysicsInitStatic(solid)
	local ok = self:PhysicsInit(solid)
	local p = self:GetPhysicsObject()
	if IsValid(p) then p:EnableMotion(false) end
	return ok
end
function EntityMeta:PhysicsDestroy() local i = IDX[self] if i and i > 0 then E.setint(i, "physdestroy", 1) __lemni_phys_reset(self) end end

local base_spawn3 = EntityMeta.Spawn
function EntityMeta:Spawn()
	local i = IDX[self]
	local first = not (STATE[self] and STATE[self].spawned)
	base_spawn3(self)
	if first and i and not SCRIPTED[i] then
		local c = CLASSES[self] or ""
		if (c:sub(1, 12) == "prop_physics" or c == "prop_ragdoll" or c:sub(1, 7) == "weapon_" or c:sub(1, 5) == "item_") and E.get(i, "phys_valid") ~= true then
			if not (self:IsWeapon() and IsValid(self:GetOwner())) then physinit(self, "physinit_model") end
		end
	end
end

local PMeta = metas.PhysObj
local base_surf = PMeta.GetMaterial
function PMeta:GetMaterial()
	local e = self:GetEntity()
	if IsValid(e) then local s = E.get(IDX[e], "phys_surfaceprop") if s then return s end end
	return base_surf(self)
end
local base_getmass = PMeta.GetMass
function PMeta:GetMass()
	local e = self:GetEntity()
	if IsValid(e) then local m = E.get(IDX[e], "phys_mass") if m and m > 0 then return m end end
	return base_getmass(self)
end
local base_motion = PMeta.IsMotionEnabled
function PMeta:IsMotionEnabled()
	local d = PH[self]
	local e = d and d.ent
	local i = e and IDX[e]
	local cs = E.c_physstate
	if cs and i and i >= 0 and (d.bone or 0) == 0 and IsValid(e) then
		local st = cs(i)
		if st >= 0 then
			if st ~= 0 then return st >= 2 and st % 4 >= 2 end
			return base_motion(self)
		end
	end
	if IsValid(e) and E.get(IDX[e], "phys_valid") == true then return E.get(IDX[e], "phys_motion") == true end
	return base_motion(self)
end
function PMeta:IsMoveable()
	local d = PH[self]
	local e = d and d.ent
	local i = e and IDX[e]
	local cs = E.c_physstate
	if cs and i and i >= 0 and (d.bone or 0) == 0 and IsValid(e) then
		local st = cs(i)
		if st >= 8 then return false end
	end
	return self:IsMotionEnabled()
end

local RAD = math.pi / 180
local function pi_(self) local e = self:GetEntity() if IsValid(e) and IDX[e] then return __lemni_bi(self, e) end end
do
local function phys_convexes(self)
	local i = pi_(self)
	if not i then return nil end
	local str = E.get(i, K("convexes"))
	if type(str) ~= "string" or str == "" then return nil end
	local out = {}
	for chunk in string.gmatch(str, "([^;]+);") do
		local verts = {}
		local n = {}
		for num in string.gmatch(chunk, "%S+") do
			n[#n + 1] = tonumber(num) or 0
			if #n == 3 then
				verts[#verts + 1] = { pos = Vector(n[1], n[2], n[3]) }
				n = {}
			end
		end
		if #verts > 0 then out[#out + 1] = verts end
	end
	return out
end
function PMeta:GetMeshConvexes() return phys_convexes(self) or {} end
local AABB_CACHE = {}
local base_aabb = PMeta.GetAABB
function PMeta:GetAABB()
	local e = self:GetEntity()
	if IsValid(e) and E.get(IDX[e], "phys_sphere") == true then return end
	local m = IsValid(e) and e:GetModel()
	if not m or e:IsRagdoll() then return base_aabb(self) end
	local c = AABB_CACHE[m]
	if c == nil then
		local cv = phys_convexes(self)
		if cv and #cv > 0 then
			local lo = Vector(math.huge, math.huge, math.huge)
			local hi = Vector(-math.huge, -math.huge, -math.huge)
			for _, verts in ipairs(cv) do
				for _, v in ipairs(verts) do
					local p = v.pos
					lo.x, lo.y, lo.z = math.min(lo.x, p.x), math.min(lo.y, p.y), math.min(lo.z, p.z)
					hi.x, hi.y, hi.z = math.max(hi.x, p.x), math.max(hi.y, p.y), math.max(hi.z, p.z)
				end
			end
			c = { lo, hi }
		else
			c = false
		end
		AABB_CACHE[m] = c
	end
	if not c then return base_aabb(self) end
	return Vector(c[1].x, c[1].y, c[1].z), Vector(c[2].x, c[2].y, c[2].z)
end
function PMeta:GetMesh()
	local c = phys_convexes(self)
	if not c then return nil end
	local all = {}
	for _, verts in ipairs(c) do
		for _, v in ipairs(verts) do all[#all + 1] = v end
	end
	return all
end
end
local function pvec(self, op, dx, dy, dz) local i = pi_(self) if not i then return Vector(dx or 0, dy or 0, dz or 0) end local x, y, z = E.get(i, K(op)) return Vector(x or dx or 0, y or dy or 0, z or dz or 0) end
function PMeta:SetAngleVelocity(v) local i = pi_(self) if i and v then E.setvec(i, K("angvel"), v.x, v.y, v.z) end end
PMeta.SetAngleVelocityInstantaneous = PMeta.SetAngleVelocity
function PMeta:GetInertia() return pvec(self, "inertia", 1, 1, 1) end
function PMeta:SetInertia(v) local i = pi_(self) if i and v then E.setvec(i, K("inertia"), v.x, v.y, v.z) end end
function PMeta:GetMassCenter() return pvec(self, "masscenter") end
function PMeta:GetDamping() local v = pvec(self, "damping") return v.x, v.y end
function PMeta:GetSpeedDamping() return pvec(self, "damping").x end
function PMeta:GetRotDamping() return pvec(self, "damping").y end
function PMeta:SetMaterial(m) m = tostring(m) local si = E.get(0, "phys_sp_idx:" .. m) if not si or si <= 0 then return end local d = PH[self] if d then d.material = m end local i = pi_(self) if i then E.setstr(i, K("material"), m) end end
function PMeta:GetMaterial() local i = pi_(self) if i then local s = E.get(i, K("surfaceprop")) if s then return s end end local d = PH[self] return d and d.material or "default" end
function PMeta:EnableDrag(b) local d = PH[self] if d then d.drag = b and true or false end local i = pi_(self) if i then E.setbool(i, K("drag"), b and true or false) end end
function PMeta:IsDragEnabled() local i = pi_(self) if i then return E.get(i, K("drag")) == true end return false end
function PMeta:SetDragCoefficient(c) local i = pi_(self) if i then E.setnum(i, K("dragcoef"), tonumber(c) or 0) end end
function PMeta:SetAngleDragCoefficient(c) local i = pi_(self) if i then E.setnum(i, K("angdragcoef"), tonumber(c) or 0) end end
function PMeta:GetEnergy() local i = pi_(self) if i then return E.get(i, K("energy")) or 0 end return 0 end
local base_volume = PMeta.GetVolume
function PMeta:GetVolume() local i = pi_(self) if i then local v = E.get(i, K("volume")) if v and v > 0 then return v end end return base_volume(self) end
function __lemni_phys_area(o) local i = pi_(o) if i then local v = E.get(i, K("area")) if v and v > 0 then return v end end end
function PMeta:IsGravityEnabled() local i = pi_(self) if i then return E.get(i, K("gravity")) == true end return false end
function PMeta:IsCollisionEnabled() local i = pi_(self) if i then return E.get(i, K("collide")) == true end return false end
function PMeta:CalculateForceOffset(force, pos)
	local mc = self:LocalToWorld(self:GetMassCenter())
	local t = ((pos - mc) * 0.0254):Cross(force * 0.0254)
	return Vector(force.x, force.y, force.z), self:WorldToLocalVector(t) * (1 / RAD)
end
function PMeta:CalculateVelocityOffset(force, pos)
	if not self:IsMotionEnabled() then return Vector(0, 0, 0), Vector(0, 0, 0) end
	local f, t = self:CalculateForceOffset(force, pos)
	local ii = self:GetInvInertia()
	return f * self:GetInvMass(), Vector(t.x * ii.x, t.y * ii.y, t.z * ii.z)
end
function PMeta:GetVelocityAtPoint(pos)
	local w = pvec(self, "worldangvel") * RAD
	local r = pos - self:LocalToWorld(self:GetMassCenter())
	return self:GetVelocity() + w:Cross(r)
end

local CALLBACKS = setmetatable({}, { __mode = "k" })
function EntityMeta:AddCallback(name, fn)
	if type(fn) ~= "function" then return end
	local t = CALLBACKS[self] or {}
	CALLBACKS[self] = t
	local l = t[name] or { n = 0 }
	t[name] = l
	l.n = l.n + 1
	l[l.n] = fn
	return l.n
end
function EntityMeta:RemoveCallback(name, id)
	local t = CALLBACKS[self]
	local l = t and t[name]
	local n = tonumber(id)
	if l and n then l[n] = nil end
end
function EntityMeta:GetCallbacks(name)
	local out = {}
	local t = CALLBACKS[self]
	local l = t and t[name]
	if l then for i = 1, l.n do out[i] = l[i] end end
	return out
end
function CALLBACKS.run(e, name, ...)
	local t = CALLBACKS[e]
	local list = t and t[name]
	if not list then return end
	for i = 1, list.n do
		local f = list[i]
		if f then
			local ok, err = pcall(f, e, ...)
			if not ok then ErrorNoHalt(tostring(err) .. "\n") end
		end
	end
end

local function collide_side(self, other, idx, sign, speed, dt, sa, sb, pos, n, ov, tv, oav, tav, onv, tnv, hs)
	if idx <= 0 or not IsValid(self) then return false end
	local t = TABLES[self]
	local has = SCRIPTED[idx] and t ~= nil and type(rawget(t, "PhysicsCollide")) == "function"
	local cbt = CALLBACKS[self]
	local cbs = cbt and cbt.PhysicsCollide
	if not has and not cbs then return false end
	local po = self:GetPhysicsObject()
	local data = {
		HitPos = pos, HitEntity = other, HitObject = IsValid(other) and other:GetPhysicsObject() or __lemni_null_phys, PhysObject = po,
		OurOldVelocity = ov, TheirOldVelocity = tv, OurOldAngularVelocity = oav, TheirOldAngularVelocity = tav,
		OurNewVelocity = onv, TheirNewVelocity = tnv, Speed = speed, DeltaTime = dt, HitNormal = n * sign, HitSpeed = hs * sign,
		OurSurfaceProps = sa, TheirSurfaceProps = sb,
	}
	if cbs then CALLBACKS.run(self, "PhysicsCollide", data) end
	if has and IsValid(self) then call_ent(self, "PhysicsCollide", data, po) end
	return has
end

function __lemni_phys_collide(a, b, speed, dt, sa, sb, px, py, pz, nx, ny, nz, avx, avy, avz, bvx, bvy, bvz, aax, aay, aaz, bax, bay, baz, apx, apy, apz, bpx, bpy, bpz, cx, cy, cz)
	if (a <= 0 or not SCRIPTED[a] and not CALLBACKS[wrap(a)]) and (b <= 0 or not SCRIPTED[b] and not CALLBACKS[wrap(b)]) then return 0 end
	local ea, eb = a == 0 and game.GetWorld() or wrap(a), b == 0 and game.GetWorld() or wrap(b)
	local pos, n, hs = Vector(px, py, pz), Vector(nx, ny, nz), Vector(cx, cy, cz)
	local va, vb, wa, wb, pa, pb = Vector(avx, avy, avz), Vector(bvx, bvy, bvz), Vector(aax, aay, aaz), Vector(bax, bay, baz), Vector(apx, apy, apz), Vector(bpx, bpy, bpz)
	local mask = 0
	if collide_side(ea, eb, a, 1, speed, dt, sa, sb, pos, n, va, vb, wa, wb, pa, pb, hs) then mask = mask + 1 end
	if a ~= b and collide_side(eb, ea, b, -1, speed, dt, sb, sa, pos, n, vb, va, wb, wa, pb, pa, hs) then mask = mask + 2 end
	return mask
end

function __lemni_constraint_broken(idx)
	local c = wrap(idx)
	if IsValid(c) then
		call_ent(c, "OnBroken")
		__lemni_fire_output(c, "OnBreak", c)
		__lemni_remove_now(c)
	end
end

function EntityMeta:SetPhysConstraintObjects(p1, p2) local s = state(self) s.cobj1, s.cobj2 = p1, p2 end
local CKIND = { phys_constraint = "weld", phys_ballsocket = "ballsocket", phys_lengthconstraint = "rope", phys_spring = "spring", phys_hinge = "hinge", phys_slideconstraint = "slider", phys_ragdollconstraint = "ragdoll" }
local function pent_of(p) if p == nil then return nil end local e = p.GetEntity and p:GetEntity() if e == game.GetWorld() then return 0 end if IsValid(e) then return IDX[e] end return nil end
local function vecarg(s) local x, y, z = tostring(s or ""):match("(%S+)%s+(%S+)%s+(%S+)") return Vector(tonumber(x) or 0, tonumber(y) or 0, tonumber(z) or 0) end
local function make_constraint(self)
	local s = STATE[self]
	if not s or s.cdone then return end
	local cls = CLASSES[self] or ""
	local kv = s.kv
	local ia, ib = pent_of(s.cobj1), pent_of(s.cobj2)
	if ia == nil or ib == nil then return end
	local ea = ia == 0 and game.GetWorld() or wrap(ia)
	local eb = ib == 0 and game.GetWorld() or wrap(ib)
	local flags = tonumber(kv.spawnflags or "0") or 0
	local force, torque = tonumber(kv.forcelimit or "0") or 0, tonumber(kv.torquelimit or "0") or 0
	local nocollide = bit.band(flags, 1) ~= 0 and 1 or 0
	local pos = self:GetPos()
	local ba, bb = (PH[s.cobj1] and PH[s.cobj1].bone) or 0, (PH[s.cobj2] and PH[s.cobj2].bone) or 0
	local ra, rb = ia > 0 and E.get(ia, "physrag_is") == true, ib > 0 and E.get(ib, "physrag_is") == true
	local function tolocal(i, e, r, p, v) if i == 0 then return v end if r then return p:WorldToLocal(v) end return e:WorldToLocal(v) end
	local la, lb = tolocal(ia, ea, ra, s.cobj1, pos), tolocal(ib, eb, rb, s.cobj2, pos)
	local wa, wb, axis, length, rigid = pos, pos, Vector(0, 0, 1), 0, 0
	local lim, onlyrot, ang, constant, damping, relative_damping = { 0, 0, 0, 0, 0, 0 }, 0, self:GetAngles(), 0, 0, 0
	local kind
	if cls == "logic_collision_pair" then
		if tonumber(kv.startdisabled or "0") == 1 then return end
		kind = "nocollide"
	else
		kind = CKIND[cls]
	end
	if not kind then return end
	if kind == "rope" then
		local ap = vecarg(kv.attachpoint or kv.springaxis)
		lb = tolocal(ib, eb, rb, s.cobj2, ap)
		length = tonumber(kv.length or "") or pos:Distance(ap)
		rigid = bit.band(flags, 2) ~= 0 and 1 or 0
	elseif kind == "hinge" then
		local p2 = vecarg(kv.hingeaxis)
		axis = (p2 - pos):GetNormalized()
	elseif kind == "slider" then
		wb = vecarg(kv.slideaxis)
	elseif kind == "ragdoll" then
		local function k(n) return tonumber(kv[n] or "0") or 0 end
		lim = { k("xmin"), k("xmax"), k("ymin"), k("ymax"), k("zmin"), k("zmax") }
		onlyrot = bit.band(flags, 2) ~= 0 and 1 or 0
	elseif kind == "spring" then
		local ap = vecarg(kv.springaxis)
		lb = tolocal(ib, eb, rb, s.cobj2, ap)
		length = tonumber(kv.length or "") or 0
		if length <= 0 then length = pos:Distance(ap) end
		nocollide = 0
		rigid = bit.band(flags, 1) ~= 0 and 1 or 0
		constant = tonumber(kv.constant or "150") or 150
		damping = tonumber(kv.damping or "2") or 2
		relative_damping = tonumber(kv.relativedamping or "0.01") or 0.01
	end
	s.cdone = true
	E.constraint(IDX[self], kind, ia, ib, { force, torque, nocollide, la.x, la.y, la.z, lb.x, lb.y, lb.z, wa.x, wa.y, wa.z, wb.x, wb.y, wb.z, axis.x, axis.y, axis.z, length, rigid, ba, bb, lim[1], lim[2], lim[3], lim[4], lim[5], lim[6], onlyrot, ang.p, ang.y, ang.r, constant, damping, relative_damping })
end
local base_activate = EntityMeta.Activate
function EntityMeta:Activate()
	if base_activate then base_activate(self) end
	local c = CLASSES[self] or ""
	if CKIND[c] or c == "logic_collision_pair" then make_constraint(self) end
end
function __lemni_cspring(e, input, param)
	local s = STATE[e]
	if not s or not s.cdone or CLASSES[e] ~= "phys_spring" then return false end
	local i = IDX[e]
	local x = tonumber(param)
	if not i or not x then return false end
	if input == "setspringlength" then E.setnum(i, "cspring_length", x) return true end
	if input == "setspringconstant" then E.setnum(i, "cspring_constant", x) return true end
	if input == "setspringdamping" then E.setnum(i, "cspring_damping", x) return true end
	return false
end
local base_accept = __lemni_accept_input
function __lemni_accept_input(idx, input, param, activator, caller, direct)
	local e = wrap(idx)
	if IsValid(e) and CLASSES[e] == "phys_spring" and __lemni_cspring(e, string.lower(tostring(input)), param) then return true end
	if IsValid(e) and CLASSES[e] == "logic_collision_pair" then
		local l = string.lower(tostring(input))
		local s = state(e)
		if l == "disablecollisions" then s.kv.startdisabled = "0" s.cdone = nil make_constraint(e) return true end
		if l == "enablecollisions" then E.setint(idx, "physdestroy", 1) return true end
	end
	return base_accept(idx, input, param, activator, caller, direct)
end
local base_getphys2 = EntityMeta.GetPhysicsObject
function EntityMeta:GetPhysicsObject()
	if IDX[self] == 0 then
		local s = state(self)
		if not s.worldphys then s.worldphys = base_getphys(self) end
		return s.worldphys
	end
	return base_getphys2(self)
end

function SetPhysConstraintSystem(e) end
function EntityMeta:SetEntity(name, ent)
	local i = IDX[self]
	if not i or i < 0 then return end
	local s = state(self)
	s.ents = s.ents or {}
	s.ents[name] = ent
	if CLASSES[self] == "keyframe_rope" or CLASSES[self] == "move_rope" then
		local key = (name == "StartEntity") and "handle:m_hStartPoint" or ((name == "EndEntity") and "handle:m_hEndPoint" or nil)
		if key then E.setint(i, key, (IsValid(ent) or ent == game.GetWorld()) and IDX[ent] or -1) end
	end
end
local base_spawn4 = EntityMeta.Spawn
function EntityMeta:Spawn()
	local i = IDX[self]
	local c = CLASSES[self]
	local first = not (STATE[self] and STATE[self].spawned)
	base_spawn4(self)
	if first and i and (c == "keyframe_rope" or c == "move_rope") then
		local kv = state(self).kv
		local function n(k, d) return tonumber(kv[k] or "") or d end
		E.setnum(i, "prop:m_Width", n("Width", 2))
		E.setnum(i, "prop:m_TextureScale", n("TextureScale", 1))
		E.setint(i, "prop:m_RopeLength", math.floor(n("Length", 0)))
		E.setint(i, "prop:m_Slack", math.floor(n("Slack", 0)))
		E.setint(i, "prop:m_Subdiv", math.floor(n("Subdiv", 2)))
		E.setint(i, "prop:m_nSegments", math.floor(math.Clamp(n("NumSegments", 10), 2, 10)))
		E.setint(i, "prop:m_iStartBone", math.floor(n("StartBone", 0)))
		E.setint(i, "prop:m_iEndBone", math.floor(n("EndBone", 0)))
		E.setint(i, "prop:m_fLockedPoints", 3)
		local flags = 8
		if n("Collide", 0) ~= 0 then flags = bit.bor(flags, 4) end
		if n("Barbed", 0) ~= 0 then flags = bit.bor(flags, 2) end
		E.setint(i, "prop:m_RopeFlags", flags)
		local function off(k) local x, y, z = tostring(kv[k] or ""):match("(%S+)%s+(%S+)%s+(%S+)") return tonumber(x) or 0, tonumber(y) or 0, tonumber(z) or 0 end
		E.setvec(i, "prop:m_vecStartOffset", off("StartOffset"))
		E.setvec(i, "prop:m_vecEndOffset", off("EndOffset"))
		local mat = tostring(kv.RopeMaterial or "cable/cable")
		if not mat:find("%.vmt$") then mat = mat .. ".vmt" end
		E.setint(i, "prop:m_iRopeMaterialModelIndex", E.precache_model(mat) or 0)
		local col = kv.rendercolor
		if col then local r, g, b = tostring(col):match("(%S+)%s+(%S+)%s+(%S+)") if r then self:SetColor(Color(tonumber(r) or 255, tonumber(g) or 255, tonumber(b) or 255, 255)) end end
	end
end

local function mvset(key) return function(self, v) local i = IDX[self] if i and i > 0 then E.MVGEN = E.MVGEN + 1 E.PSG = E.PSG + 1 E.setnum(i, key, tonumber(v) or 0) end end end
local function mvget(key, d) return function(self) local i = IDX[self] if not i or i <= 0 then return d end return E.pstat(self, key, d) end end
PlayerMeta.SetWalkSpeed, PlayerMeta.GetWalkSpeed = mvset("speed_walk"), mvget("speed_walk", 200)
PlayerMeta.SetRunSpeed, PlayerMeta.GetRunSpeed = mvset("speed_run"), mvget("speed_run", 400)
PlayerMeta.SetSlowWalkSpeed, PlayerMeta.GetSlowWalkSpeed = mvset("speed_slowwalk"), mvget("speed_slowwalk", 100)
PlayerMeta.SetCrouchedWalkSpeed, PlayerMeta.GetCrouchedWalkSpeed = mvset("speed_crouch"), mvget("speed_crouch", 0.3)
PlayerMeta.SetJumpPower, PlayerMeta.GetJumpPower = mvset("jumppower"), mvget("jumppower", 200)
PlayerMeta.SetLaggedMovementValue, PlayerMeta.GetLaggedMovementValue = mvset("laggedmove"), mvget("laggedmove", 1)
function PlayerMeta:SetMaxSpeed(v) self:SetRunSpeed(v) end
function PlayerMeta:GetMaxSpeed() local i = IDX[self] local v = i and E.get(i, "prop:m_flMaxspeed") return tonumber(v) or self:GetWalkSpeed() end
function PlayerMeta:SetLadderClimbSpeed(v) local i = IDX[self] if i then E.setnum(i, "prop:m_fLadderSpeed", tonumber(v) or 200) end end
function PlayerMeta:GetLadderClimbSpeed() return num(self, "prop:m_fLadderSpeed", 200) end
function PlayerMeta:SetDuckSpeed(v) local i = IDX[self] if i then E.setnum(i, "prop:m_fDuckSpeed", tonumber(v) or 0.1) end end
function PlayerMeta:GetDuckSpeed() return num(self, "prop:m_fDuckSpeed", 0.1) end
function PlayerMeta:SetUnDuckSpeed(v) local i = IDX[self] if i then E.setnum(i, "prop:m_fUnDuckSpeed", tonumber(v) or 0.1) end end
function PlayerMeta:GetUnDuckSpeed() return num(self, "prop:m_fUnDuckSpeed", 0.1) end
function PlayerMeta:SetStepSize(v) local i = IDX[self] if i then E.setnum(i, "prop:m_StepSize", tonumber(v) or 18) E.setnum(i, "prop:m_flStepSize", tonumber(v) or 18) end end
function PlayerMeta:GetStepSize() return num(self, "prop:m_StepSize", 18) end
function EntityMeta:SetGravity(v) local i = IDX[self] if not i or i < 0 then return end if self:IsPlayer() then E.setnum(i, "gravityscale", tonumber(v) or 1) else state(self).gravity = tonumber(v) or 1 end end
function EntityMeta:GetGravity() local i = IDX[self] if not i or i < 0 then return 1 end if self:IsPlayer() then return E.get(i, "gravityscale") or 1 end local s = STATE[self] return s and s.gravity or 1 end

function EntityMeta:SetUseType(t) state(self).usetype = tonumber(t) or 0 end
function EntityMeta:GetUseType() local s = STATE[self] return s and s.usetype or 0 end
local USE_HELD = setmetatable({}, { __mode = "k" })
local find_use
do
local USE_TANGENTS = { 0, 1, 0.57735026919, 0.3639702342, 0.267949192431, 0.1763269807, -0.1763269807, -0.267949192431 }
local USE_RADIUS = 80
local USE_MASK = bit.bor(MASK_SOLID or 33570827, 0x4000000, 0x10000)
local function use_caps(e)
	if not IsValid(e) or e:IsWorld() then return 0 end
	local caps = e.ObjectCaps and e:ObjectCaps() or 0
	if e:IsVehicle() or e:IsNPC() then caps = bit.bor(caps, 0x10) end
	local c = CLASSES[e] or ""
	if c:sub(1, 12) == "prop_physics" then caps = bit.bor(caps, 0x10) end
	if c:sub(1, 5) == "item_" then caps = bit.bor(caps, 0x10, 0x200) end
	local i = IDX[e]
	if i and SCRIPTED[i] then local t = TABLES[e] if t and t.Use then caps = bit.bor(caps, 0x10) end end
	local st = STATE[e]
	if st and st.def and st.def.use then caps = bit.bor(caps, 0x10) end if c == "func_button" and bit.band(e:GetSpawnFlags(), 16384) ~= 0 then caps = bit.bor(caps, 0x10, 0x200) end
	return caps
end
local function usable(e, required)
	local caps = use_caps(e)
	if bit.band(caps, 0x10 + 0x20 + 0x40 + 0x80) == 0 then return false end
	if required ~= 0 and bit.band(caps, required) == 0 then return false end
	return true
end
local function interval_dist(x, x0, x1)
	if x0 > x1 then x0, x1 = x1, x0 end
	if x < x0 then return x0 - x elseif x > x1 then return x - x1 end
	return 0
end
local function nearest_point(e, p)
	local mn, mx = e:WorldSpaceAABB()
	return Vector(math.Clamp(p.x, mn.x, mx.x), math.Clamp(p.y, mn.y, mx.y), math.Clamp(p.z, mn.z, mx.z))
end
local function dist_to_line(pt, s, dir)
	local v = pt - s
	local t = v:Dot(dir)
	if t < 0 then return v:Length() end
	return (v - dir * t):Length()
end
find_use = function(ply)
	local center = ply:EyePos()
	local ea = ply:EyeAngles()
	local fwd, up = ea:Forward(), ea:Up()
	local nearest, nearest_dist = nil, math.huge
	local pz = ply:WorldSpaceCenter().z
	local pmn, pmx = ply:OBBMins(), ply:OBBMaxs()
	for k, tg in ipairs(USE_TANGENTS) do
		local tr
		if k == 1 then
			tr = util.TraceLine({ start = center, endpos = center + fwd * 1024, filter = ply, mask = USE_MASK })
		else
			local down = (fwd - up * tg):GetNormalized()
			tr = util.TraceHull({ start = center, endpos = center + down * 72, mins = Vector(-16, -16, -16), maxs = Vector(16, 16, 16), filter = ply, mask = USE_MASK })
		end
		local obj = tr.Entity
		local ok = usable(obj, 0)
		while IsValid(obj) and not ok and IsValid(obj:GetParent()) do
			obj = obj:GetParent()
			ok = usable(obj, 0)
		end
		if ok then
			local d = tr.HitPos - tr.StartPos
			d.z = interval_dist(tr.HitPos.z, pz + pmn.z, pz + pmx.z)
			if d:Length() < USE_RADIUS then
				nearest = obj
				if k == 1 then
					local r = __lemni_prun("FindUseEntity", ply, obj)
					if r ~= nil then return IsValid(r) and r or nil end
					return obj
				end
			end
		end
	end
	local ground = ply:GetGroundEntity()
	if IsValid(ground) and usable(ground, 0x100) then nearest = ground end
	if nearest then nearest_dist = dist_to_line(nearest_point(nearest, center), center, fwd) end
	for _, obj in ipairs(ents.FindInSphere(center, USE_RADIUS)) do
		if obj ~= ply and usable(obj, 0x200) then
			local pt = nearest_point(obj, center)
			local dir = (pt - center):GetNormalized()
			if dir:Dot(fwd) >= 0.8 then
				local d = dist_to_line(pt, center, fwd)
				if d < nearest_dist then
					local tr = util.TraceLine({ start = center, endpos = pt, filter = ply, mask = USE_MASK })
					if tr.Fraction == 1 or tr.Entity == obj then nearest, nearest_dist = obj, d end
				end
			end
		end
	end
	if not nearest then
		local tr = util.TraceLine({ start = center, endpos = center + fwd * USE_RADIUS, filter = ply, mask = MASK_OPAQUE_AND_NPCS or 33579137 })
		if IsValid(tr.Entity) and tr.Entity:IsNPC() and usable(tr.Entity, 0) then nearest = tr.Entity end
	end
	local r = __lemni_prun("FindUseEntity", ply, nearest)
	if r ~= nil then nearest = r end
	if IsValid(nearest) then return nearest end
end
end
__lemni_pickup_use = { prop_physics = 512, prop_physics_multiplayer = 512, prop_physics_override = 512, prop_physics_respawnable = 512, func_physbox = 0, func_physbox_multiplayer = 0 }
local function do_use(ply, ent, first)
	if __lemni_prun("PlayerUse", ply, ent) == false then return end
	if __lemni_isveh(ent) then if first and __lemni_vehicle_use then __lemni_vehicle_use(ply, ent) end return end
	local i = IDX[ent]
	local pu = __lemni_pickup_use[CLASSES[ent] or ""]
	if pu and not SCRIPTED[i] then
		if first then
			if ent:HasSpawnFlags(256) then ent:Fire("FireUser1", "", 0, ply, ply) end
			if pu == 0 or not ent:HasSpawnFlags(pu) then ply:PickupObject(ent) end
			ent:Fire("Use", "", 0, ply, ply)
		end
		return
	end
	if SCRIPTED[i] then
		local ut = __lemni_ehidden.GetUseType(ent)
		if ut == 3 and not first then return end
		if __lemni_accept_input(i, "Use", "", ply, ply) == true or not IsValid(ent) then return end
		call_ent(ent, "Use", ply, ply, ut == 3 and 3 or 1, 1)
		return
	end
	if first then ent:Fire("Use", "", 0, ply, ply) end
end
function __lemni_player_use(idx, buttons, old)
	local ply = wrap(idx)
	if not IsValid(ply) or not ply:Alive() then return end
	local pressed = bit.band(buttons, 32) ~= 0 and bit.band(old, 32) == 0
	local held = bit.band(buttons, 32) ~= 0
	if pressed then
		if __lemni_carry_use and __lemni_carry_use(ply) then USE_HELD[ply] = nil return end
		local ent = find_use(ply)
		USE_HELD[ply] = ent
		if ent then do_use(ply, ent, true) end
	elseif held then
		local ent = USE_HELD[ply]
		if IsValid(ent) and SCRIPTED[IDX[ent]] and __lemni_ehidden.GetUseType(ent) ~= 3 then do_use(ply, ent, false) end
	else
		USE_HELD[ply] = nil
	end
end
local base_post = __lemni_cmd_post
function __lemni_cmd_post(idx)
	local r = base_post(idx)
	local mv = MVS[idx]
	if mv then local f = MF[mv] __lemni_player_use(idx, f.buttons or 0, f.old or 0) end
	return r
end

local base_accept2 = __lemni_accept_input
function __lemni_accept_input(idx, input, param, activator, caller, direct)
	local e = wrap(idx)
	if IsValid(e) and CLASSES[e] == "lua_run" then
		local l = string.lower(tostring(input))
		local s = state(e)
		local code
		if l == "runcode" then code = s.kv.Code or s.kv.code
		elseif l == "runpassedcode" then code = param end
		if code and code ~= "" then
			ACTIVATOR, CALLER = activator or NULL, caller or NULL
			TRIGGER_PLAYER = (IsValid(activator) and activator:IsPlayer()) and activator or NULL
			local f = CompileString(code, "lua_run#" .. idx, false)
			if type(f) == "function" then local ok, err = pcall(f) if not ok then ErrorNoHalt(tostring(err) .. "\n") end else ErrorNoHalt(tostring(f) .. "\n") end
			ACTIVATOR, CALLER, TRIGGER_PLAYER = nil, nil, nil
		end
		return true
	end
	return base_accept2(idx, input, param, activator, caller, direct)
end
function __lemni_run_map_luarun()
	for _, e in ipairs(ents.FindByClass("lua_run")) do
		local s = STATE[e]
		if s and bit.band(tonumber(s.kv.spawnflags or "0") or 0, 1) ~= 0 then __lemni_accept_input(IDX[e], "RunCode", "", NULL, NULL) end
	end
end

local IN_VEH = setmetatable({}, { __mode = "k" })
local SAVED_WEP = setmetatable({}, { __mode = "k" })

function PlayerMeta:InVehicle() return IsValid(IN_VEH[self]) end
function PlayerMeta:GetVehicle() local v = IN_VEH[self] if IsValid(v) then return v end return NULL end
function PlayerMeta:SetAllowWeaponsInVehicle(b) state(self).vehweapons = b and true or false end
function PlayerMeta:GetAllowWeaponsInVehicle() local s = STATE[self] return s ~= nil and s.vehweapons == true end

function VehicleMeta:GetDriver() local s = STATE[self] local d = s and s.driver if IsValid(d) then return d end return NULL end
function VehicleMeta:GetPassenger(n) if (tonumber(n) or 0) == 0 then return self:GetDriver() end return NULL end
function VehicleMeta:IsVehicle() return true end
function VehicleMeta:IsValidVehicle() return IsValid(self) end
function VehicleMeta:SetVehicleClass(c) state(self).vclass = tostring(c) end
function VehicleMeta:GetVehicleClass() local s = STATE[self] return s and s.vclass or "" end
function VehicleMeta:SetThirdPersonMode(b) state(self).third = b and true or false end
function VehicleMeta:GetThirdPersonMode() local s = STATE[self] return s ~= nil and s.third == true end
function VehicleMeta:SetCameraDistance(d) state(self).camdist = tonumber(d) or 0 end
function VehicleMeta:GetCameraDistance() local s = STATE[self] return s and s.camdist or 0 end
function VehicleMeta:SetVehicleEntryAnim(b) state(self).entryanim = b end
function VehicleMeta:GetVehicleViewPosition(role) local a = self:GetAttachment(self:LookupAttachment("vehicle_driver_eyes")) if a then return a.Pos, a.Ang, 75 end return self:GetPos() + Vector(0, 0, 32), self:GetAngles(), 75 end
function VehicleMeta:GetPassengerSeatPoint(role) local a = self:GetAttachment(self:LookupAttachment("vehicle_feet_passenger0")) if a then return a.Pos, a.Ang end return self:GetPos(), self:GetAngles() end
function VehicleMeta:EnableEngine(b) state(self).engine = b end
function VehicleMeta:IsEngineEnabled() local s = STATE[self] return s == nil or s.engine ~= false end
function VehicleMeta:StartEngine(b) state(self).started = b end
function VehicleMeta:IsEngineStarted() local s = STATE[self] return s ~= nil and s.started == true end
function VehicleMeta:GetSpeed() return self:GetVelocity():Length() * 0.0568 end
function VehicleMeta:GetHLSpeed() return self:GetVelocity():Length() end
function VehicleMeta:GetThrottle() return 0 end
function VehicleMeta:SetThrottle() end
function VehicleMeta:GetSteering() return 0 end
function VehicleMeta:SetSteering() end
function VehicleMeta:SetHandbrake() end
function VehicleMeta:IsBoosting() return false end
function VehicleMeta:HasBoost() return false end
function VehicleMeta:GetRPM() return 0 end
function VehicleMeta:GetMaxSpeed() return 0 end
function VehicleMeta:GetSpeed() return 0 end
function VehicleMeta:GetWheelCount() return 0 end
function VehicleMeta:GetOperatingParams() return { RPM = 0, gear = 0, isTorqueBoosting = false, speed = 0, steeringAngle = 0, wheelsInContact = 0 } end
function VehicleMeta:GetVehicleParams() return {} end
function VehicleMeta:SetVehicleParams() end
function VehicleMeta:CheckExitPoint(yaw, dist) return self:GetPos() end
function VehicleMeta:ReleaseHandbrake() end
function VehicleMeta:SetBoost() end
function VehicleMeta:SetHasBrakePedal() end
function VehicleMeta:SetMaxReverseThrottle() end
function VehicleMeta:SetMaxThrottle() end
function VehicleMeta:SetSpringLength() end
function VehicleMeta:SetWheelFriction() end
function VehicleMeta:IsVehicleBodyInWater() return false end

local function seat_pos(veh)
	local a = veh:GetAttachment(veh:LookupAttachment("vehicle_feet_passenger0"))
	if a then return a.Pos, a.Ang end
	return veh:GetPos(), veh:GetAngles()
end

function PlayerMeta:EnterVehicle(veh)
	if not IsValid(veh) or not veh:IsVehicle() or self:InVehicle() or not self:Alive() then return end
	if IsValid(veh:GetDriver()) then return end
	if __lemni_prun("CanPlayerEnterVehicle", self, veh, 0) == false then return end
	local pi, vi = IDX[self], IDX[veh]
	IN_VEH[self] = veh
	state(veh).driver = self
	E.setint(vi, "handle:m_hPlayer", pi)
	E.setint(pi, "handle:m_hVehicle", vi)
	E.setint(pi, "movetype", 0)
	E.setvec(pi, "velocity", 0, 0, 0)
	if not self:GetAllowWeaponsInVehicle() then
		SAVED_WEP[self] = self:GetActiveWeapon()
		E.setint(pi, "activeweapon", -1)
	end
	local pos = seat_pos(veh)
	self:SetPos(pos)
	__lemni_prun("PlayerEnteredVehicle", self, veh, 0)
end

local function exit_spot(ply, veh)
	local base = veh:GetPos()
	local va = veh:GetAngles()
	local right, fwd, up = va:Right(), va:Forward(), va:Up()
	for _, off in ipairs({ -right * 48, right * 48, -fwd * 64, fwd * 64, up * 72 }) do
		local p = base + off + Vector(0, 0, 4)
		local tr = util.TraceHull({ start = p, endpos = p, mins = Vector(-16, -16, 0), maxs = Vector(16, 16, 72), filter = { ply, veh } })
		if not tr.StartSolid and not tr.Hit then return p end
	end
	return base + Vector(0, 0, 72)
end

function PlayerMeta:ExitVehicle()
	local veh = IN_VEH[self]
	if not veh then return end
	local pi = IDX[self]
	IN_VEH[self] = nil
	if IsValid(veh) then
		state(veh).driver = nil
		E.setint(IDX[veh], "handle:m_hPlayer", -1)
	end
	E.setint(pi, "handle:m_hVehicle", -1)
	E.setint(pi, "movetype", 2)
	if IsValid(veh) then
		local p = exit_spot(self, veh)
		local hp = __lemni_prun("PlayerLeaveVehicle", self, veh)
		self:SetPos(p)
		self:SetEyeAngles(Angle(0, veh:GetAngles().y + 90, 0))
	end
	local w = SAVED_WEP[self]
	SAVED_WEP[self] = nil
	if IsValid(w) and w:GetOwner() == self then E.setint(pi, "activeweapon", IDX[w]) end
end

function __lemni_vehicle_use(ply, ent)
	if ply:InVehicle() then
		local veh = ply:GetVehicle()
		if __lemni_prun("CanExitVehicle", veh, ply) == false then return true end
		ply:ExitVehicle()
		return true
	end
	if IsValid(ent) and ent:IsVehicle() then
		ply:EnterVehicle(ent)
		return true
	end
	return false
end

function __lemni_vehicles_think()
	for ply, veh in pairs(IN_VEH) do
		if not IsValid(ply) then
		elseif not IsValid(veh) or not ply:Alive() then
			ply:ExitVehicle()
		else
			local pos = seat_pos(veh)
			ply:SetPos(pos)
		end
	end
end

local base_use = __lemni_player_use
function __lemni_player_use(idx, buttons, old)
	local ply = wrap(idx)
	if IsValid(ply) and bit.band(buttons, 32) ~= 0 and bit.band(old, 32) == 0 then
		if ply:InVehicle() then __lemni_vehicle_use(ply, nil) return end
	end
	return base_use(idx, buttons, old)
end
local base_fire = EntityMeta.Fire
function EntityMeta:Fire(input, param, delay, activator, caller)
	if __lemni_isveh(self) and string.lower(tostring(input)) == "use" and IsValid(activator) and activator:IsPlayer() and (tonumber(delay) or 0) == 0 then
		__lemni_vehicle_use(activator, self)
		return
	end
	return base_fire(self, input, param, delay, activator, caller)
end
local base_pthink = __lemni_players_think
function __lemni_players_think()
	base_pthink()
	__lemni_vehicles_think()
end
local base_spawn5 = EntityMeta.Spawn
function EntityMeta:Spawn()
	local i = IDX[self]
	local first = not (STATE[self] and STATE[self].spawned)
	base_spawn5(self)
	if first and i and (CLASSES[self] or ""):sub(1, 13) == "prop_vehicle_" and E.get(i, "phys_valid") ~= true then
		self:SetSolid(6)
		self:SetMoveType(6)
		E.setint(i, "physinit_model", 1)
		__lemni_phys_reset(self)
	end
end
local base_remove2 = EntityMeta.Remove
function EntityMeta:Remove()
	if self:IsVehicle() then local d = self:GetDriver() if IsValid(d) then d:ExitVehicle() end end
	if self:IsPlayer() and self:InVehicle() then self:ExitVehicle() end
	return base_remove2(self)
end

do
local function muzzle_bump(e)
	local i = IDX[e]
	if not i or i < 0 then return end
	E.setint(i, "prop:m_nMuzzleFlashParity", (num(e, "prop:m_nMuzzleFlashParity") + 1) % 4)
end
function EntityMeta:MuzzleFlash()
	local i = IDX[self]
	if not i or i < 0 then return end
	if self:IsPlayer() then
		for k = 0, 2 do
			local vm = self:GetViewModel(k)
			if IsValid(vm) then muzzle_bump(vm) end
		end
	end
	if self:IsPlayer() or self:IsNPC() then
		local w = self:GetActiveWeapon()
		if IsValid(w) then muzzle_bump(w) return end
	end
	muzzle_bump(self)
end
end
local ANIM_TO_EVENT = { [5] = 0, [7] = 3, [2] = 6, [4] = 8 }
function PlayerMeta:SetAnimation(anim)
	local i = IDX[self]
	if not i or i <= 0 then return end
	local ev = ANIM_TO_EVENT[tonumber(anim) or -1]
	if ev == nil then return end
	self:DoAnimationEvent(ev, 0)
end
function PlayerMeta:DoAnimationEvent(ev, data)
	local i = IDX[self]
	if not i or i <= 0 then return end
	local r = __lemni_prun("DoAnimationEvent", self, ev, data or 0)
	E.animevent(i, math.floor(tonumber(ev) or 0), math.floor(tonumber(data) or 0))
end
function PlayerMeta:AnimRestartGesture(slot, act, autokill) end
function PlayerMeta:AnimRestartMainSequence() end
function PlayerMeta:AnimResetGestureSlot(slot) end
function PlayerMeta:AnimSetGestureSequence(slot, seq) end
function PlayerMeta:AnimSetGestureWeight(slot, w) end
function EntityMeta:AddVCDSequenceToGestureSlot() end
function EntityMeta:AddGesture(act) return 0 end
function EntityMeta:AddGestureSequence(seq) return 0 end
function EntityMeta:AddLayeredSequence(seq) return 0 end
function EntityMeta:RestartGesture(act) end
function EntityMeta:RemoveGesture(act) end
function EntityMeta:RemoveAllGestures() end

local HL2W = {
	weapon_pistol = { rate = 0.1, damage = 5, spread = 0.01, auto = false, sound = "Weapon_Pistol.Single", reload = 1.4, dmgtype = 2, tracer = "Tracer" },
	weapon_357 = { rate = 0.75, damage = 40, spread = 0.0, auto = false, sound = "Weapon_357.Single", reload = 3.0, dmgtype = 2, tracer = "Tracer" },
	weapon_smg1 = { rate = 0.075, damage = 4, spread = 0.045, auto = true, sound = "Weapon_SMG1.Single", reload = 1.5, dmgtype = 2, tracer = "Tracer" },
	weapon_ar2 = { rate = 0.1, damage = 8, spread = 0.02, auto = true, sound = "Weapon_AR2.Single", reload = 1.7, dmgtype = 2, tracer = "AR2Tracer" },
	weapon_shotgun = { rate = 0.7, damage = 8, pellets = 7, spread = 0.087, auto = false, sound = "Weapon_Shotgun.Single", reload = 2.2, dmgtype = 2 + 536870912, tracer = "Tracer" },
	weapon_alyxgun = { rate = 0.1, damage = 5, spread = 0.02, auto = true, sound = "Weapon_Alyx_Gun.Single", reload = 1.5, dmgtype = 2, tracer = "Tracer" },
}
local MELEE = {
	weapon_crowbar = { rate = 0.4, damage = 25, range = 75, sound = "Weapon_Crowbar.Single", hitsound = "Weapon_Crowbar.Melee_Hit", dmgtype = 128 },
	weapon_stunstick = { rate = 0.8, damage = 40, range = 75, sound = "Weapon_StunStick.Swing", hitsound = "Weapon_StunStick.Melee_Hit", dmgtype = 128 + 256 },
}
local WSTATE = setmetatable({}, { __mode = "k" })
local function ws(w) local s = WSTATE[w] if not s then s = { next1 = 0, next2 = 0 } WSTATE[w] = s end return s end

local others_filter
do
local OTHERS = setmetatable({}, { __mode = "k" })
function others_filter(ply)
	local f = OTHERS[ply]
	if f then return f end
	local i = IDX[ply]
	if not i or i <= 0 then return {} end
	f = { 2147483648 + i }
	OTHERS[ply] = f
	E.OFX = E.OFX or setmetatable({}, { __mode = "k" })
	E.OFX[f] = true
	return f
end
end

local function shoot(ply, w, def)
	local clip = w:Clip1()
	if clip <= 0 then
		ply:EmitSound("Weapon_Pistol.Empty", 75, 100, 1, CHAN_WEAPON or 1, 0, 0, others_filter(ply))
		ws(w).next1 = CurTime() + 0.3
		return
	end
	w:SetClip1(clip - 1)
	ply:FireBullets({ Attacker = ply, Inflictor = w, Num = def.pellets or 1, Src = ply:GetShootPos(), Dir = ply:GetAimVector(), Spread = Vector(def.spread, def.spread, 0), Damage = def.damage, Force = def.damage, DamageType = def.dmgtype, AmmoType = game.GetAmmoName(w:GetPrimaryAmmoType()) or "Pistol", TracerName = def.tracer })
	ply:EmitSound(def.sound, 140, 100, 1, CHAN_WEAPON or 1, 0, 0, others_filter(ply))
	w:MuzzleFlash()
	ply:SetAnimation(PLAYER_ATTACK1 or 5)
	ws(w).next1 = CurTime() + def.rate
end

local function melee(ply, w, def)
	local eye = ply:GetShootPos()
	local tr = util.TraceLine({ start = eye, endpos = eye + ply:GetAimVector() * def.range, filter = ply, mask = MASK_SHOT_HULL or 100679691 })
	if not tr.Hit then
		tr = util.TraceHull({ start = eye, endpos = eye + ply:GetAimVector() * def.range, mins = Vector(-16, -16, -18), maxs = Vector(16, 16, 18), filter = ply, mask = MASK_SHOT_HULL or 100679691 })
	end
	ply:SetAnimation(PLAYER_ATTACK1 or 5)
	if tr.Hit then
		ply:EmitSound(def.hitsound, 75, 100, 1, CHAN_WEAPON or 1, 0, 0, others_filter(ply))
		local ent = tr.Entity
		if IsValid(ent) then
			local d = __lemni_newdmg()
			d:SetDamage(def.damage)
			d:SetAttacker(ply)
			d:SetInflictor(w)
			d:SetDamageType(def.dmgtype)
			d:SetDamagePosition(tr.HitPos)
			d:SetDamageForce(ply:GetAimVector() * def.damage * 300)
			ent:TakeDamageInfo(d)
			local ph = ent:GetPhysicsObject()
			if IsValid(ph) then ph:ApplyForceOffset(ply:GetAimVector() * def.damage * 100, tr.HitPos) end
		end
	else
		ply:EmitSound(def.sound, 75, 100, 1, CHAN_WEAPON or 1, 0, 0, others_filter(ply))
	end
	ws(w).next1 = CurTime() + def.rate
end

local function reload(ply, w, def)
	local s = ws(w)
	if s.reloading then return end
	local max = ({ weapon_pistol = 18, weapon_357 = 6, weapon_smg1 = 45, weapon_ar2 = 30, weapon_shotgun = 6, weapon_alyxgun = 30 })[w:GetClass()] or 0
	local clip = w:Clip1()
	local id = w:GetPrimaryAmmoType()
	if clip >= max or ply:GetAmmoCount(id) <= 0 then return end
	s.reloading = CurTime() + def.reload
	ply:SetAnimation(PLAYER_RELOAD or 7)
	timer.Simple(def.reload, function()
		if not IsValid(w) or not IsValid(ply) then return end
		s.reloading = nil
		if ply:GetActiveWeapon() ~= w then return end
		local take = math.min(max - w:Clip1(), ply:GetAmmoCount(id))
		if take > 0 then w:SetClip1(w:Clip1() + take) ply:RemoveAmmo(take, id) end
	end)
end

local function explode(pos, attacker, inflictor, damage, radius)
	local ed = EffectData()
	ed:SetOrigin(pos)
	ed:SetMagnitude(1)
	ed:SetScale(1)
	util.Effect("Explosion", ed, true, true)
	sound.Play("BaseExplosionEffect.Sound", pos, 140, 100, 1)
	util.BlastDamage(IsValid(inflictor) and inflictor or game.GetWorld(), IsValid(attacker) and attacker or game.GetWorld(), pos, radius, damage)
	util.Decal("Scorch", pos + Vector(0, 0, 8), pos - Vector(0, 0, 32))
end

local function throw_grenade(ply, w)
	local id = w:GetPrimaryAmmoType()
	if ply:GetAmmoCount(id) <= 0 then return end
	ply:RemoveAmmo(1, id)
	local g = ents.Create("npc_grenade_frag")
	if not IsValid(g) then return end
	g:SetModel("models/Items/grenadeAmmo.mdl")
	g:SetPos(ply:GetShootPos() + ply:GetAimVector() * 18)
	g:SetAngles(ply:EyeAngles())
	g:SetOwner(ply)
	g:Spawn()
	g:PhysicsInit(SOLID_VPHYSICS or 6)
	local ph = g:GetPhysicsObject()
	if IsValid(ph) then ph:SetVelocity(ply:GetAimVector() * 1200 + ply:GetVelocity()) ph:AddAngleVelocity(Vector(600, math.random(-1200, 1200), 0)) end
	ply:SetAnimation(PLAYER_ATTACK1 or 5)
	timer.Simple(3, function()
		if not IsValid(g) then return end
		local pos = g:GetPos()
		g:Remove()
		explode(pos, ply, w, 150, 250)
	end)
	ws(w).next1 = CurTime() + 1.2
end

local ROCKETS = {}
local function fire_rocket(ply, w)
	local id = w:GetPrimaryAmmoType()
	if ply:GetAmmoCount(id) <= 0 then return end
	ply:RemoveAmmo(1, id)
	local r = ents.Create("rpg_missile")
	if not IsValid(r) then return end
	r:SetModel("models/weapons/w_missile_launch.mdl")
	local dir = ply:GetAimVector()
	r:SetPos(ply:GetShootPos() + dir * 32)
	r:SetAngles(dir:Angle())
	r:SetOwner(ply)
	r:Spawn()
	ROCKETS[r] = { ply = ply, w = w, dir = dir, speed = 1500, die = CurTime() + 10 }
	ply:EmitSound("Weapon_RPG.Single", 140, 100, 1, CHAN_WEAPON or 1, 0, 0, others_filter(ply))
	ply:SetAnimation(PLAYER_ATTACK1 or 5)
	ws(w).next1 = CurTime() + 2
end
local BOLTS = {}
local function fire_bolt(ply, w)
	local clip = w:Clip1()
	if clip <= 0 then return end
	w:SetClip1(clip - 1)
	local b = ents.Create("crossbow_bolt")
	if not IsValid(b) then return end
	b:SetModel("models/crossbow_bolt.mdl")
	local dir = ply:GetAimVector()
	b:SetPos(ply:GetShootPos() + dir * 16)
	b:SetAngles(dir:Angle())
	b:SetOwner(ply)
	b:Spawn()
	BOLTS[b] = { ply = ply, w = w, dir = dir, speed = 3500, die = CurTime() + 10 }
	ply:EmitSound("Weapon_Crossbow.Single", 140, 100, 1, CHAN_WEAPON or 1, 0, 0, others_filter(ply))
	ply:SetAnimation(PLAYER_ATTACK1 or 5)
	ws(w).next1 = CurTime() + 1.5
end

local function step_projectiles(list, ondone)
	local dt = engine.TickInterval and engine.TickInterval() or 0.015
	for e, d in pairs(list) do
		if not IsValid(e) or CurTime() > d.die then
			if IsValid(e) then e:Remove() end
			list[e] = nil
		else
			local from = e:GetPos()
			local to = from + d.dir * d.speed * dt
			local tr = util.TraceLine({ start = from, endpos = to, filter = { e, d.ply }, mask = MASK_SHOT or 1174421507 })
			if tr.Hit then
				list[e] = nil
				ondone(e, d, tr)
			else
				e:SetPos(to)
			end
		end
	end
end

E.rocket_done = function(e, d, tr)
	local pos = tr.HitPos
	e:Remove()
	explode(pos, d.ply, d.w, 150, 200)
end
E.bolt_done = function(e, d, tr)
	local ent = tr.Entity
	if IsValid(ent) and not tr.HitWorld then
		local dmg = __lemni_newdmg()
		dmg:SetDamage(100)
		dmg:SetAttacker(IsValid(d.ply) and d.ply or game.GetWorld())
		dmg:SetInflictor(e)
		dmg:SetDamageType(4096 + 2)
		dmg:SetDamagePosition(tr.HitPos)
		dmg:SetDamageForce(d.dir * 10000)
		ent:TakeDamageInfo(dmg)
		e:Remove()
	else
		e:SetPos(tr.HitPos - d.dir * 4)
		timer.Simple(10, function() if IsValid(e) then e:Remove() end end)
	end
end
function __lemni_hl2_projectiles()
	if next(ROCKETS) ~= nil then step_projectiles(ROCKETS, E.rocket_done) end
	if next(BOLTS) ~= nil then step_projectiles(BOLTS, E.bolt_done) end
end

local GRAV = setmetatable({}, { __mode = "k" })
local function gg_state(ply, w)
	local i = IDX[w]
	if not i then return end
	local held = GRAV[ply]
	local st, open = 1, 0
	if IsValid(held) then
		st, open = 3, 1
	else
		local tr = util.TraceLine({ start = ply:GetShootPos(), endpos = ply:GetShootPos() + ply:GetAimVector() * 250, filter = ply })
		local ent = tr.Entity
		if IsValid(ent) and IsValid(ent:GetPhysicsObject()) and ent:GetPhysicsObject():IsMotionEnabled() and not ent:IsPlayer() then st, open = 2, 1 end
	end
	local s = ws(w)
	if s.launch and CurTime() < s.launch then st = 4 end
	if s.ggst ~= st then
		s.ggst = st
		E.setint(i, "prop:m_EffectState", st)
		E.setint(i, "prop:m_bOpen", open)
		E.setint(i, "prop:m_bActive", st == 3 and 1 or 0)
		E.setint(i, "handle:m_hAttachedObject", IsValid(held) and IDX[held] or -1)
	end
end
local gravgun
do
local function gg_idle(ply, w)
	local st = state(w)
	local now = CurTime()
	if st.vm_idle_at and now < st.vm_idle_at then return end
	local want = IsValid(GRAV[ply]) and (ACT_VM_RELOAD or 183) or (ACT_VM_IDLE or 174)
	if st.activity ~= want then w:SendWeaponAnim(want) end
	st.vm_idle_at = nil
end
local function gg_anim(w, act)
	w:SendWeaponAnim(act)
	local o = w:GetOwner()
	local vm = IsValid(o) and o:IsPlayer() and o:GetViewModel(0)
	state(w).vm_idle_at = CurTime() + (IsValid(vm) and vm:SequenceDuration(vm:GetSequence()) or 0.5)
end
function gravgun(ply, w, buttons, pressed)
	local pi = IDX[ply]
	if __lemni_gravgun_preframe then __lemni_gravgun_preframe(ply, w) end
	if pi and CurTime() < (__lemni_hprop(pi, "m_flNextAttack") or 0) then return end
	if __lemni_gravgun_frame then return __lemni_gravgun_frame(ply, w, buttons, pressed) end
	gg_idle(ply, w)
end
end

function __lemni_engine_weapon_frame(ply, w, buttons, old)
	local cls = w:GetClass()
	local pressed = bit.band(buttons, bit.bnot(old))
	local s = ws(w)
	local now = CurTime()
	if cls == "weapon_physcannon" then gravgun(ply, w, buttons, pressed) return end
	if s.reloading and now < s.reloading then return end
	if bit.band(pressed, 8192) ~= 0 then
		local def = HL2W[cls]
		if def then reload(ply, w, def) end
		return
	end
	if bit.band(buttons, 1) == 0 or now < s.next1 then return end
	local def = HL2W[cls]
	if def then
		if def.auto or bit.band(pressed, 1) ~= 0 then shoot(ply, w, def) end
		return
	end
	local m = MELEE[cls]
	if m then melee(ply, w, m) return end
	if bit.band(pressed, 1) == 0 then return end
	if cls == "weapon_frag" then throw_grenade(ply, w)
	elseif cls == "weapon_rpg" then fire_rocket(ply, w)
	elseif cls == "weapon_crossbow" then fire_bolt(ply, w) end
end

local base_pthink2 = __lemni_players_think
function __lemni_players_think()
	base_pthink2()
	__lemni_hl2_projectiles()
end

local BONEPHYS = setmetatable({}, { __mode = "k" })
local PMeta2 = metas.PhysObj
local function boneof(p) local e = p.GetEntity and p:GetEntity() return BONEPHYS[p] end
local function bkey(p, op)
	local b = BONEPHYS[p]
	if b and b > 0 then return "physb" .. b .. "_" .. op end
	return "phys_" .. op
end
local function vt2(v) return v.x, v.y, v.z end
local base_eget = __lemni_physbackend
function EntityMeta:GetPhysicsObjectCount()
	local i = IDX[self]
	if not i or i < 0 then return 0 end
	local n = E.get(i, "phys_count") or 0
	local valid = IsValid(self:GetPhysicsObject())
	if n >= 1 and not valid then return 0 end
	if n == 0 and valid then return 1 end
	return n
end
local base_num = EntityMeta.GetPhysicsObjectNum
local function bone_phys(self, n)
	local s = state(self)
	s.bonephys = s.bonephys or {}
	if not s.bonephys[n] then
		local p = newproxy(false)
		debug.setmetatable(p, PMeta2)
		s.bonephys[n] = p
		BONEPHYS[p] = n
		PH[p] = { ent = self, bone = n, motion = true, gravity = true, collisions = true, drag = true, mass = 5, material = "flesh", damping = { 0, 0 }, asleep = false, angvel = Vector(0, 0, 0), inertia = Vector(1, 1, 1) }
	end
	return s.bonephys[n]
end
__lemni_bonephys = bone_phys
function EntityMeta:GetPhysicsObjectNum(n)
	n = math.floor(tonumber(n) or 0)
	if n == 0 then local p = self:GetPhysicsObject() if IsValid(p) then return p end return nil end
	local i = IDX[self]
	if not i or n < 0 or n >= self:GetPhysicsObjectCount() then return nil end
	local s = state(self)
	s.bonephys = s.bonephys or {}
	if not s.bonephys[n] then
		local root = self:GetPhysicsObject()
		local p = newproxy(false)
		debug.setmetatable(p, PMeta2)
		s.bonephys[n] = p
		BONEPHYS[p] = n
		local m = __lemni_model_info(self:GetModel() or "")
		PH[p] = { ent = self, bone = n, motion = true, gravity = true, collisions = true, drag = true, mass = 5, material = "flesh", damping = { 0, 0 }, asleep = false, angvel = Vector(0, 0, 0), inertia = Vector(1, 1, 1) }
	end
	return s.bonephys[n]
end
for _, op in ipairs({ "vel", "angvel", "impulse", "torque", "motion", "gravity", "collide", "mass", "damping", "wake", "sleep", "asleep", "valid" }) do end
local base_spawn6 = EntityMeta.Spawn
function EntityMeta:Spawn()
	local i = IDX[self]
	local first = not (STATE[self] and STATE[self].spawned)
	base_spawn6(self)
	if first and i and CLASSES[self] == "prop_ragdoll" then
		E.setint(i, "physdestroy", 1)
		local owner = state(self).ragowner
		E.setint(i, "physinit_ragdoll", IDX[owner] or 0)
		__lemni_phys_reset(self)
	end
end
local CLIPMAX = { weapon_pistol = 18, weapon_357 = 6, weapon_smg1 = 45, weapon_ar2 = 30, weapon_shotgun = 6, weapon_alyxgun = 30, weapon_crossbow = 1 }
local function set_times(w, nextp, nexts)
	local i = IDX[w]
	if not i then return end
	local s = ws(w)
	if nextp then s.next1 = nextp E.setnum(i, "prop:m_flNextPrimaryAttack", nextp) end
	if nexts then s.next2 = nexts E.setnum(i, "prop:m_flNextSecondaryAttack", nexts) end
end
local function vm_act(ply, act)
	local vm = ply:GetViewModel(0)
	if not IsValid(vm) then return 0 end
	local seq = vm:SelectWeightedSequence(act)
	if seq < 0 then return 0 end
	return vm:SequenceDuration(seq)
end
local function start_reload(ply, w)
	local s = ws(w)
	if s.reloading then return false end
	local max = CLIPMAX[w:GetClass()] or 0
	local clip = w:Clip1()
	local id = w:GetPrimaryAmmoType()
	if max <= 0 or clip >= max or ply:GetAmmoCount(id) <= 0 then return false end
	local dur = vm_act(ply, ACT_VM_RELOAD or 183)
	if dur <= 0 then dur = (HL2W[w:GetClass()] or {}).reload or 1.5 end
	s.reloading = CurTime() + dur
	set_times(w, CurTime() + dur, CurTime() + dur)
	ply:SetAnimation(PLAYER_RELOAD or 7)
	return true
end
local function finish_reload(ply, w)
	local s = ws(w)
	s.reloading = nil
	local max = CLIPMAX[w:GetClass()] or 0
	local id = w:GetPrimaryAmmoType()
	local take = math.min(max - w:Clip1(), ply:GetAmmoCount(id))
	if take > 0 then w:SetClip1(w:Clip1() + take) ply:RemoveAmmo(take, id) end
end

shoot = function(ply, w, def)
	local clip = w:Clip1()
	if clip <= 0 then
		if not start_reload(ply, w) then
			ply:EmitSound("Weapon_Pistol.Empty", 75, 100, 1, CHAN_WEAPON or 1, 0, 0, others_filter(ply))
			set_times(w, CurTime() + 0.5)
		end
		return
	end
	w:SetClip1(clip - 1)
	ply:FireBullets({ Attacker = ply, Inflictor = w, Num = def.pellets or 1, Src = ply:GetShootPos(), Dir = ply:GetAimVector(), Spread = Vector(def.spread, def.spread, 0), Damage = def.damage, Force = def.damage, DamageType = def.dmgtype, AmmoType = game.GetAmmoName(w:GetPrimaryAmmoType()) or "Pistol", TracerName = def.tracer })
	ply:EmitSound(def.sound, 140, 100, 1, CHAN_WEAPON or 1, 0, 0, others_filter(ply))
	w:MuzzleFlash()
	ply:SetAnimation(PLAYER_ATTACK1 or 5)
	local rate = def.rate
	if w:GetClass() == "weapon_shotgun" then local d = vm_act(ply, ACT_VM_PRIMARYATTACK or 180) if d > 0 then rate = d end end
	set_times(w, CurTime() + rate, CurTime() + rate)
end

function __lemni_engine_weapon_frame(ply, w, buttons, old)
	local cls = w:GetClass()
	local pressed = bit.band(buttons, bit.bnot(old))
	local s = ws(w)
	local now = CurTime()
	if cls == "weapon_physcannon" then gravgun(ply, w, buttons, pressed) return end
	if s.reloading then
		if now >= s.reloading then finish_reload(ply, w) else return end
	end
	local def = HL2W[cls]
	if bit.band(pressed, 8192) ~= 0 and def then start_reload(ply, w) return end
	if bit.band(buttons, 1) == 0 then
		if def and w:Clip1() == 0 and now >= s.next1 then start_reload(ply, w) end
		return
	end
	if now < s.next1 then return end
	if def then
		if def.auto or bit.band(pressed, 1) ~= 0 then shoot(ply, w, def) end
		return
	end
	local m = MELEE[cls]
	if m then melee(ply, w, m) set_times(w, CurTime() + m.rate) return end
	if bit.band(pressed, 1) == 0 then return end
	if cls == "weapon_frag" then throw_grenade(ply, w) set_times(w, CurTime() + 1.2)
	elseif cls == "weapon_rpg" then fire_rocket(ply, w) set_times(w, CurTime() + 2)
	elseif cls == "weapon_crossbow" then fire_bolt(ply, w) set_times(w, CurTime() + 1.5) end
end

function __lemni_impulse(idx, imp)
	local ply = wrap(idx)
	if not IsValid(ply) then return end
	if imp == 100 then
		local on = not ply:FlashlightIsOn()
		if __lemni_prun("PlayerSwitchFlashlight", ply, on) == false then return end
		ply:Flashlight(on)
	end
end
function PlayerMeta:FlashlightIsOn() return bit.band(num(self, "effects"), 4) ~= 0 end
function PlayerMeta:Flashlight(on) if on then self:AddEffects(4) else self:RemoveEffects(4) end end
function PlayerMeta:AllowFlashlight(b) self.m_bFlashlight = b end
function PlayerMeta:CanUseFlashlight() return self.m_bFlashlight ~= false end

if util then
	function util.GetSurfaceIndex(name) return E.get(0, "phys_sp_idx:" .. tostring(name or "")) or -1 end
	function util.GetSurfacePropName(id) return E.get(0, "phys_sp_name:" .. tostring(math.floor(tonumber(id) or -1))) or "" end
	local SURF_FIELDS = { "friction", "elasticity", "density", "thickness", "dampening", "reflectivity", "hardnessFactor", "roughnessFactor", "roughThreshold", "hardThreshold", "hardVelocityThreshold", "jumpFactor", "maxSpeedFactor", "climbable", "material", "stepLeftSound", "stepRightSound", "impactSoftSound", "impactHardSound", "scrapeSmoothSound", "scrapeRoughSound", "bulletImpactSound", "rollingSound", "breakSound", "strainSound" }
	function util.GetSurfaceData(id)
		id = math.floor(tonumber(id) or -1)
		if E.get(0, "phys_sp_data:" .. id .. ":friction") == nil then return nil end
		local t = {}
		for _, f in ipairs(SURF_FIELDS) do t[f] = E.get(0, "phys_sp_data:" .. id .. ":" .. f) end
		return t
	end
end


function EntityMeta:GetPersistent() local s = STATE[self] return s ~= nil and s.persistent == true end
function EntityMeta:SetPersistent(b) state(self).persistent = b and true or nil end
__lemni_int = { IDX = IDX, E = E, state = state, wrap = wrap, num = num, call_ent = call_ent, SCRIPTED = SCRIPTED, CLASSES = CLASSES, TABLES = TABLES, STATE = STATE, eidx = eidx, emdl = emdl, vm_send = vm_send, ws = ws, HL2W = HL2W, others_filter = others_filter, HELD = HELD, explode = explode, engine_frame = __lemni_engine_weapon_frame, PlayerMeta = PlayerMeta, WeaponMeta = WeaponMeta, PH = PH, BONEPHYS = BONEPHYS, FROZEN_BY = FROZEN_BY, physgun_drop = physgun_drop, set_beam = set_beam, eye_trace = eye_trace }
__lemni_int.COLORSET = COLORSET __lemni_int.valid = valid __lemni_int.SERIAL = SERIAL __lemni_int.proxymt = proxymt __lemni_int.NWVARS = NWVARS __lemni_int.GLOBALS = GLOBALS __lemni_int.cache = cache __lemni_int.THINK_NEXT = THINK_NEXT __lemni_int.FIRES = FIRES __lemni_int.minfo = minfo __lemni_int.act_name = act_name __lemni_int.filter_list = filter_list __lemni_int.targets_of = targets_of __lemni_int.CF = CF __lemni_int.MF = MF __lemni_int.CMDS = CMDS __lemni_int.MVS = MVS __lemni_int.OLDBTN = OLDBTN __lemni_int.DF = DF __lemni_int.ED = ED __lemni_int.SP = SP __lemni_int.allents = allents __lemni_int.vec = vec __lemni_int.ang = ang __lemni_int.kind_for = kind_for __lemni_int.PH = PH __lemni_int.PHYS_OF = PHYS_OF
__lemni_int.run_callbacks = CALLBACKS.run
__lemni_int.entity_callbacks = CALLBACKS
