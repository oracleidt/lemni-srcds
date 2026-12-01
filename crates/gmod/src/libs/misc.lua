local sqrt, abs, floor, atan2, cos, sin, rad, deg, max, min = math.sqrt, math.abs, math.floor, math.atan2, math.cos, math.sin, math.rad, math.deg, math.max, math.min
local rawtype, setmetatable, newproxy, dsetmt, select, tostring, tonumber, format = type, setmetatable, newproxy, debug.setmetatable, select, tostring, tonumber, string.format
local metas = __lemni_metas

local AngleMeta = metas.Angle
if AngleMeta and not rawget(AngleMeta, "Random") then
	function AngleMeta:Random(lo, hi)
		lo, hi = lo or -360, hi or 360
		self.p, self.y, self.r = math.Rand(lo, hi), math.Rand(lo, hi), math.Rand(lo, hi)
		return self
	end
end

do
	local I = __lemni_int
	local E = I and I.E
	local VM = metas.Vector
	if E and E.ffifn and E.ffifn.vecrotate and __lemni_cfunc and __lemni_ffinew and VM then
		local vr = __lemni_cfunc(E.ffifn.vecrotate, "void(*)(float*)")
		local RB = __lemni_ffinew("float[6]")
		function VM:Rotate(ang)
			RB[0], RB[1], RB[2], RB[3], RB[4], RB[5] = self.x, self.y, self.z, ang.p, ang.y, ang.r
			vr(RB)
			self.x, self.y, self.z = RB[0], RB[1], RB[2]
		end
	end
end
local deferred = {}
local defer_mark
do
	local I = __lemni_int
	local E = I and I.E
	if E and E.ffifn and E.ffifn.defermark and __lemni_cfunc then defer_mark = __lemni_cfunc(E.ffifn.defermark, "void(*)(void)") end
end
function __lemni_defer(fn, ...)
	deferred[#deferred + 1] = { fn, select("#", ...), ... }
	if defer_mark then defer_mark() end
end
function __lemni_run_deferred()
	if #deferred == 0 then return end
	local list = deferred
	deferred = {}
	for i = 1, #list do
		local e = list[i]
		local ok, err = pcall(e[1], unpack(e, 3, 2 + e[2]))
		if not ok then __lemni_report(err) end
	end
end

local jutil = package.loaded["jit.util"]
if not jutil and package.preload and package.preload["jit.util"] then
	local ok, m = pcall(package.preload["jit.util"], "jit.util")
	if ok then jutil = m end
end
if jutil then package.loaded["jit.util"] = jutil end
if package.preload then for k in pairs(package.preload) do package.preload[k] = nil end end
if jit then
	jit.util = jit.util or jutil
	jit.version = "LuaJIT 2.1.0-beta3"
	jit.version_num = 20100
end

io = nil
package.loaded.io = nil
dofile = nil
loadfile = nil
__lemni_loadstring = loadstring
load = nil
loadstring = nil
package.loadlib = nil
package.searchpath = nil
if os then
	os.execute, os.exit, os.getenv, os.remove, os.rename, os.tmpname, os.setlocale = nil, nil, nil, nil, nil, nil, nil
	local raw_date = os.date
	local valid = "aAbBcdHIjmMpSUwWxXyYzZ%"
	os.date = function(fmt, t)
		if fmt ~= nil then
			if rawtype(fmt) == "number" then fmt = tostring(fmt) end
			if rawtype(fmt) ~= "string" then __lemni_argerr(1, "string", fmt, true, 2) end
			if t ~= nil and not tonumber(t) then __lemni_argerr(2, "number", t, true, 2) end
			local s = fmt:sub(1, 1) == "!" and fmt:sub(2) or fmt
			if s:sub(1, 2) ~= "*t" then
				local i = 1
				while true do
					local p = s:find("%", i, true)
					if not p then break end
					local c = s:sub(p + 1, p + 1)
					if c == "#" then c = s:sub(p + 2, p + 2) p = p + 1 end
					if c == "" or not valid:find(c, 1, true) then
						error(format("bad argument #1 to 'date' (invalid conversion specifier '%%%s')", c), 2)
					end
					i = p + 2
				end
			end
		end
		if t ~= nil then
			t = tonumber(t)
			if not t then error("bad argument #2 to 'date' (number expected)", 2) end
			if t < 0 then t = 0 elseif t > 32535215999 then t = 32535215999 end
		end
		return raw_date(fmt, t)
	end
end

string.gfind = string.gfind or string.gmatch
math.mod = math.mod or math.fmod
math.Max = math.Max or math.max
math.Min = math.Min or math.min
if Format == nil then Format = string.format end

function ColorToHSV(c)
	local r, g, b = (c.r or 0) / 255, (c.g or 0) / 255, (c.b or 0) / 255
	local mx, mn = max(r, g, b), min(r, g, b)
	local d = mx - mn
	local h = 0
	if d ~= 0 then
		if mx == r then h = (g - b) / d
		elseif mx == g then h = 2 + (b - r) / d
		else h = 4 + (r - g) / d end
		h = h * 60
		if h < 0 then h = h + 360 end
	end
	local s = mx == 0 and 0 or d / mx
	return h, s, mx
end

function ColorToHSL(c)
	local r, g, b = (c.r or 0) / 255, (c.g or 0) / 255, (c.b or 0) / 255
	local mx, mn = max(r, g, b), min(r, g, b)
	local d = mx - mn
	local l = (mx + mn) / 2
	local h, s = 0, 0
	if d ~= 0 then
		s = l > 0.5 and d / (2 - mx - mn) or d / (mx + mn)
		if mx == r then h = (g - b) / d + (g < b and 6 or 0)
		elseif mx == g then h = (b - r) / d + 2
		else h = (r - g) / d + 4 end
		h = h * 60
	end
	return h, s, l
end

local VM = metas.VMatrix
VM.__index = VM
local mct, ismat = __lemni_mct, __lemni_ismatrix
local function newm(t)
	local m = mct()
	local v = m.v
	for k = 1, 16 do v[k] = t[k] end
	return m
end
local function ident() return { 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1 } end
local function data(m)
	if not ismat(m) then error("bad argument (VMatrix expected, got " .. type(m) .. ")", 3) end
	return m.v
end
local function unpack16(d) return d[1], d[2], d[3], d[4], d[5], d[6], d[7], d[8], d[9], d[10], d[11], d[12], d[13], d[14], d[15], d[16] end

local function mul(a, b)
	local r = {}
	for i = 0, 3 do
		local a1, a2, a3, a4 = a[i * 4 + 1], a[i * 4 + 2], a[i * 4 + 3], a[i * 4 + 4]
		for j = 1, 4 do
			r[i * 4 + j] = a1 * b[j] + a2 * b[4 + j] + a3 * b[8 + j] + a4 * b[12 + j]
		end
	end
	return r
end

local function anglemat(p, y, r)
	local sp, cp = sin(rad(p)), cos(rad(p))
	local sy, cy = sin(rad(y)), cos(rad(y))
	local sr, cr = sin(rad(r)), cos(rad(r))
	return cp * cy, sp * sr * cy - cr * sy, sp * cr * cy + sr * sy,
		cp * sy, sp * sr * sy + cr * cy, sp * cr * sy - sr * cy,
		-sp, sr * cp, cr * cp
end

local function matangles(m)
	local fx, fy, fz = m[1], m[5], m[9]
	local lx, ly, lz = m[2], m[6], m[10]
	local uz = m[11]
	local xy = sqrt(fx * fx + fy * fy)
	if xy > 0.001 then
		return deg(atan2(-fz, xy)), deg(atan2(fy, fx)), deg(atan2(lz, uz))
	end
	return deg(atan2(-fz, xy)), deg(atan2(-lx, ly)), 0
end

local function invert(m)
	local a = {}
	for i = 1, 16 do a[i] = m[i] end
	local inv = ident()
	for c = 0, 3 do
		local piv, best = c, abs(a[c * 4 + c + 1])
		for r = c + 1, 3 do
			local v = abs(a[r * 4 + c + 1])
			if v > best then piv, best = r, v end
		end
		if best < 1e-12 then return nil end
		if piv ~= c then
			for k = 1, 4 do
				a[c * 4 + k], a[piv * 4 + k] = a[piv * 4 + k], a[c * 4 + k]
				inv[c * 4 + k], inv[piv * 4 + k] = inv[piv * 4 + k], inv[c * 4 + k]
			end
		end
		local d = a[c * 4 + c + 1]
		for k = 1, 4 do
			a[c * 4 + k] = a[c * 4 + k] / d
			inv[c * 4 + k] = inv[c * 4 + k] / d
		end
		for r = 0, 3 do
			if r ~= c then
				local f = a[r * 4 + c + 1]
				if f ~= 0 then
					for k = 1, 4 do
						a[r * 4 + k] = a[r * 4 + k] - f * a[c * 4 + k]
						inv[r * 4 + k] = inv[r * 4 + k] - f * inv[c * 4 + k]
					end
				end
			end
		end
	end
	return inv
end

local function invertTR(m)
	local r = {
		m[1], m[5], m[9], 0,
		m[2], m[6], m[10], 0,
		m[3], m[7], m[11], 0,
		0, 0, 0, 1,
	}
	local tx, ty, tz = m[4], m[8], m[12]
	r[4] = -(r[1] * tx + r[2] * ty + r[3] * tz)
	r[8] = -(r[5] * tx + r[6] * ty + r[7] * tz)
	r[12] = -(r[9] * tx + r[10] * ty + r[11] * tz)
	return r
end

function Matrix(t)
	local m = mct()
	local d = m.v
	if rawtype(t) == "table" then
		d[1], d[6], d[11], d[16] = 1, 1, 1, 1
		for r = 1, 4 do
			local row = t[r]
			if rawtype(row) == "table" then
				for c = 1, 4 do
					local v = tonumber(row[c])
					if v then d[(r - 1) * 4 + c] = v end
				end
			end
		end
	elseif ismat(t) then
		local s = t.v
		for i = 1, 16 do d[i] = s[i] end
	else
		d[1], d[6], d[11], d[16] = 1, 1, 1, 1
	end
	return m
end

function VM:GetField(r, c) return data(self)[(floor(r) - 1) * 4 + floor(c)] end
function VM:SetField(r, c, v) data(self)[(floor(r) - 1) * 4 + floor(c)] = tonumber(v) or 0 end
function VM:Identity() local d = data(self) local i = ident() for k = 1, 16 do d[k] = i[k] end end
function VM:Zero() local d = data(self) for k = 1, 16 do d[k] = 0 end end
function VM:IsIdentity()
	local d, i = data(self), ident()
	for k = 1, 16 do if d[k] ~= i[k] then return false end end
	return true
end
function VM:IsZero()
	local d = data(self)
	for k = 1, 16 do if d[k] ~= 0 then return false end end
	return true
end
function VM:GetTranslation() local d = data(self) return Vector(d[4], d[8], d[12]) end
function VM:SetTranslation(v) local d = data(self) d[4], d[8], d[12] = v.x, v.y, v.z end
function VM:GetForward() local d = data(self) return Vector(d[1], d[5], d[9]) end
function VM:GetRight() local d = data(self) return Vector(-d[2], -d[6], -d[10]) end
function VM:GetUp() local d = data(self) return Vector(d[3], d[7], d[11]) end
function VM:SetForward(v) local d = data(self) d[1], d[5], d[9] = v.x, v.y, v.z end
function VM:SetRight(v) local d = data(self) d[2], d[6], d[10] = -v.x, -v.y, -v.z end
function VM:SetUp(v) local d = data(self) d[3], d[7], d[11] = v.x, v.y, v.z end
function VM:GetAngles() return Angle(matangles(data(self))) end
function VM:SetAngles(a)
	local d = data(self)
	d[1], d[2], d[3], d[5], d[6], d[7], d[9], d[10], d[11] = anglemat(a.p, a.y, a.r)
end
local function rotmat(a)
	local m = ident()
	m[1], m[2], m[3], m[5], m[6], m[7], m[9], m[10], m[11] = anglemat(a.p, a.y, a.r)
	return m
end
local function setd(d, r) for k = 1, 16 do d[k] = r[k] end end
function VM:Rotate(a) local d = data(self) setd(d, mul(d, rotmat(a))) end
function VM:Translate(v)
	local d = data(self)
	local t = ident()
	t[4], t[8], t[12] = v.x, v.y, v.z
	setd(d, mul(d, t))
end
function VM:Scale(v)
	local d = data(self)
	local s = ident()
	s[1], s[6], s[11] = v.x, v.y, v.z
	setd(d, mul(d, s))
end
function VM:ScaleTranslation(n) local d = data(self) d[4], d[8], d[12] = d[4] * n, d[8] * n, d[12] * n end
function VM:GetScale()
	local d = data(self)
	return Vector(sqrt(d[1] * d[1] + d[5] * d[5] + d[9] * d[9]), sqrt(d[2] * d[2] + d[6] * d[6] + d[10] * d[10]), sqrt(d[3] * d[3] + d[7] * d[7] + d[11] * d[11]))
end
function VM:SetScale(v)
	local d = data(self)
	local sc = { v.x, v.y, v.z }
	for c = 1, 3 do
		local l = sqrt(d[c] * d[c] + d[4 + c] * d[4 + c] + d[8 + c] * d[8 + c])
		local f = l > 0 and sc[c] / l or 0
		if l == 0 then d[c], d[4 + c], d[8 + c] = 0, 0, 0 d[(c - 1) * 4 + c] = sc[c]
		else d[c], d[4 + c], d[8 + c] = d[c] * f, d[4 + c] * f, d[8 + c] * f end
	end
end
function VM:Invert()
	local d = data(self)
	local r = invert(d)
	if not r then return false end
	setd(d, r)
	return true
end
function VM:GetInverse()
	local r = invert(data(self))
	if not r then return nil end
	return newm(r)
end
function VM:InvertTR() local d = data(self) setd(d, invertTR(d)) end
VM.InvertTR2 = VM.InvertTR
function VM:GetInverseTR() return newm(invertTR(data(self))) end
function VM:IsRotationMatrix()
	local d = data(self)
	local function col(c) return d[c], d[4 + c], d[8 + c] end
	local ax, ay, az = col(1)
	local bx, by, bz = col(2)
	local cx, cy, cz = col(3)
	local eps = 1e-3
	if abs(ax * ax + ay * ay + az * az - 1) > eps or abs(bx * bx + by * by + bz * bz - 1) > eps or abs(cx * cx + cy * cy + cz * cz - 1) > eps then return false end
	if abs(ax * bx + ay * by + az * bz) > eps or abs(ax * cx + ay * cy + az * cz) > eps or abs(bx * cx + by * cy + bz * cz) > eps then return false end
	return true
end
function VM:GetTransposed()
	local d = data(self)
	local r = {}
	for i = 0, 3 do for j = 0, 3 do r[j * 4 + i + 1] = d[i * 4 + j + 1] end end
	return newm(r)
end
function VM:Mul(o) local d = data(self) setd(d, mul(d, data(o))) end
function VM:Add(o) local d, e = data(self), data(o) for k = 1, 16 do d[k] = d[k] + e[k] end end
function VM:Sub(o) local d, e = data(self), data(o) for k = 1, 16 do d[k] = d[k] - e[k] end end
function VM:Set(o) setd(data(self), data(o)) end
function VM:SetUnpacked(...)
	local d = data(self)
	for k = 1, 16 do d[k] = tonumber((select(k, ...))) or 0 end
end
function VM:Unpack() return unpack16(data(self)) end
function VM:ToTable()
	local d = data(self)
	return { { d[1], d[2], d[3], d[4] }, { d[5], d[6], d[7], d[8] }, { d[9], d[10], d[11], d[12] }, { d[13], d[14], d[15], d[16] } }
end
function VM:Copy() local s = data(self) local m = mct() local d = m.v for k = 1, 16 do d[k] = s[k] end return m end
VM.__mul = function(a, b)
	local d = data(a)
	if ismat(b) then return newm(mul(d, b.v)) end
	if isvector(b) then
		local x, y, z = b.x, b.y, b.z
		return Vector(d[1] * x + d[2] * y + d[3] * z + d[4], d[5] * x + d[6] * y + d[7] * z + d[8], d[9] * x + d[10] * y + d[11] * z + d[12])
	end
	error("VMatrix * " .. type(b) .. " is not supported", 2)
end
VM.__add = function(a, b) local d, e, r = data(a), data(b), {} for k = 1, 16 do r[k] = d[k] + e[k] end return newm(r) end
VM.__sub = function(a, b) local d, e, r = data(a), data(b), {} for k = 1, 16 do r[k] = d[k] - e[k] end return newm(r) end
VM.__eq = function(a, b)
	if not ismat(a) or not ismat(b) then return false end
	local d, e = a.v, b.v
	for k = 1, 16 do if d[k] ~= e[k] then return false end end
	return true
end
VM.__tostring = function(m)
	local d = data(m)
	local rows = {}
	for r = 0, 3 do rows[#rows + 1] = format("[%f,\t%f,\t%f,\t%f]", d[r * 4 + 1], d[r * 4 + 2], d[r * 4 + 3], d[r * 4 + 4]) end
	return table.concat(rows, "\n")
end

local function nrm(a)
	a = a % 360
	if a > 180 then a = a - 360 end
	return a
end

do
	local I = __lemni_int
	local IDX, E = I and I.IDX, I and I.E
	local EM = metas.Entity
	local f32 = __lemni_f32
	local band = bit.band
	local MV = __lemni_vec
	local ROT = setmetatable({}, { __mode = "k" })
	local function xform(e)
		local px, py, pz, ap, ay, ar
		local i = IDX[e]
		local hp, pf, af = E.HOTP, E.POSF, E.ANGF
		if i and hp and pf and af and i > 0 and i < 8192 and hp[i * 32] ~= 0 and band(hp[i * 32 + 31], 7) == 5 then
			local o = i * 3
			px, py, pz, ap, ay, ar = pf[o], pf[o + 1], pf[o + 2], af[o], af[o + 1], af[o + 2]
		else
			local p, a = e:GetPos(), e:GetAngles()
			px, py, pz, ap, ay, ar = p.x, p.y, p.z, a.p, a.y, a.r
		end
		local c = ROT[e]
		if not c then c = {} ROT[e] = c end
		if c[10] ~= ap or c[11] ~= ay or c[12] ~= ar then
			c[1], c[2], c[3], c[4], c[5], c[6], c[7], c[8], c[9] = anglemat(ap, ay, ar)
			c[10], c[11], c[12] = ap, ay, ar
		end
		return px, py, pz, c
	end
	local function center(e)
		local i = IDX[e] or 0
		local mv = E.MV
		if mv and i >= 0 and i < 8192 then
			local s1, s2 = E.MSLOT["prop:m_vecMins"], E.MSLOT["prop:m_vecMaxs"]
			if s1 == nil then s1 = E.mslot("prop:m_vecMins") end
			if s2 == nil then s2 = E.mslot("prop:m_vecMaxs") end
			if s1 and s2 then
				local w1, w2 = mv[i * 2 + (s1 >= 32 and 1 or 0)], mv[i * 2 + (s2 >= 32 and 1 or 0)]
				if band(w1, bit.lshift(1, s1 % 32)) ~= 0 and band(w2, bit.lshift(1, s2 % 32)) ~= 0 then
					local m, a, b = E.MIR, i * 64 + s1, i * 64 + s2
					return f32(m[a] + m[b]) * 0.5, f32(m[a + 1] + m[b + 1]) * 0.5, f32(m[a + 2] + m[b + 2]) * 0.5
				end
			end
		end
		local a, b = e:OBBMins(), e:OBBMaxs()
		return f32(a.x + b.x) * 0.5, f32(a.y + b.y) * 0.5, f32(a.z + b.z) * 0.5
	end
	if EM and IDX and E and f32 then
		function EM:LocalToWorld(v)
			local px, py, pz, c = xform(self)
			local x, y, z = v.x, v.y, v.z
			return MV(px + c[1] * x + c[2] * y + c[3] * z, py + c[4] * x + c[5] * y + c[6] * z, pz + c[7] * x + c[8] * y + c[9] * z)
		end
		function EM:WorldToLocal(v)
			local px, py, pz, c = xform(self)
			local x, y, z = v.x - px, v.y - py, v.z - pz
			return MV(c[1] * x + c[4] * y + c[7] * z, c[2] * x + c[5] * y + c[8] * z, c[3] * x + c[6] * y + c[9] * z)
		end
		local function bound(e, key)
			local i = IDX[e] or 0
			local mv = E.MV
			if mv and i >= 0 and i < 8192 then
				local s = E.MSLOT[key]
				if s == nil then s = E.mslot(key) end
				if s and band(mv[i * 2 + (s >= 32 and 1 or 0)], bit.lshift(1, s % 32)) ~= 0 then
					local m, o = E.MIR, i * 64 + s
					return MV(m[o], m[o + 1], m[o + 2])
				end
			end
			local a, b, c = E.get(i, key)
			return MV(a or 0, b or 0, c or 0)
		end
		function EM:OBBMins() return bound(self, "prop:m_vecMins") end
		function EM:OBBMaxs() return bound(self, "prop:m_vecMaxs") end
		local mvec, sqrtf = E.mvec, math.sqrt
		local WMASK = bit.bor(CONTENTS_WATER or 32, CONTENTS_SLIME or 16)
		E.waterlevel = function(e, i)
			local px, py, pz, c = xform(e)
			local ax, ay, az = mvec(i, "prop:m_vecMins")
			local bx, by, bz = mvec(i, "prop:m_vecMaxs")
			ax, ay, az, bx, by, bz = ax or 0, ay or 0, az or 0, bx or 0, by or 0, bz or 0
			local lx, ly, lz = f32(f32(ax + bx) * 0.5), f32(f32(ay + by) * 0.5), f32(f32(az + bz) * 0.5)
			local cx = f32(px + c[1] * lx + c[2] * ly + c[3] * lz)
			local cy = f32(py + c[4] * lx + c[5] * ly + c[6] * lz)
			local cz = f32(pz + c[7] * lx + c[8] * ly + c[9] * lz)
			local pc = E.c_pc or E.pointcontents
			if band(pc(cx, cy, f32(pz + az + 1)), WMASK) == 0 then return 0 end
			if band(pc(cx, cy, cz), WMASK) == 0 then return 1 end
			if band(pc(cx, cy, f32(pz + bz - 1)), WMASK) == 0 then return 2 end
			return 3
		end
		function EM:BoundingRadius()
			local i = IDX[self] or 0
			local ax, ay, az = mvec(i, "prop:m_vecMins")
			local bx, by, bz = mvec(i, "prop:m_vecMaxs")
			local dx, dy, dz = f32((bx or 0) - (ax or 0)), f32((by or 0) - (ay or 0)), f32((bz or 0) - (az or 0))
			return f32(f32(sqrtf(f32(f32(f32(dx * dx) + f32(dy * dy)) + f32(dz * dz)))) * 0.5)
		end
		function EM:OBBCenter()
			local x, y, z = center(self)
			return MV(x, y, z)
		end
		function EM:WorldSpaceCenter()
			local x, y, z = center(self)
			local px, py, pz, c = xform(self)
			return MV(px + c[1] * x + c[2] * y + c[3] * z, py + c[4] * x + c[5] * y + c[6] * z, pz + c[7] * x + c[8] * y + c[9] * z)
		end
		E.wscn = function(e)
			local x, y, z = center(e)
			if x == 0 and y == 0 and z == 0 then local p = e:GetPos() return p.x, p.y, p.z end
			local px, py, pz, c = xform(e)
			return f32(px + c[1] * x + c[2] * y + c[3] * z), f32(py + c[4] * x + c[5] * y + c[6] * z), f32(pz + c[7] * x + c[8] * y + c[9] * z)
		end
	end
end

local function angles9(c11, c21, c31, c12, c22, c32, c33)
	local xy = sqrt(c11 * c11 + c21 * c21)
	if xy > 0.001 then
		return deg(atan2(-c31, xy)), deg(atan2(c21, c11)), deg(atan2(c32, c33))
	end
	return deg(atan2(-c31, xy)), deg(atan2(-c12, c22)), 0
end

function LocalToWorld(lpos, lang, opos, oang)
	local op, oy, orr, lp_, ly, lr = 0, 0, 0, 0, 0, 0
	if oang then op, oy, orr = oang.p, oang.y, oang.r end
	if lang then lp_, ly, lr = lang.p, lang.y, lang.r end
	local o1, o2, o3, o4, o5, o6, o7, o8, o9 = anglemat(op, oy, orr)
	local l1, l2, l3, l4, l5, l6, l7, l8, l9 = anglemat(lp_, ly, lr)
	local x, y, z = lpos.x, lpos.y, lpos.z
	local wp = Vector(opos.x + o1 * x + o2 * y + o3 * z, opos.y + o4 * x + o5 * y + o6 * z, opos.z + o7 * x + o8 * y + o9 * z)
	local p, yw, r = angles9(o1 * l1 + o2 * l4 + o3 * l7, o4 * l1 + o5 * l4 + o6 * l7, o7 * l1 + o8 * l4 + o9 * l7, o1 * l2 + o2 * l5 + o3 * l8, o4 * l2 + o5 * l5 + o6 * l8, o7 * l2 + o8 * l5 + o9 * l8, o7 * l3 + o8 * l6 + o9 * l9)
	return wp, Angle(p, yw, r)
end

function WorldToLocal(pos, ang, npos, nang)
	local np, ny, nr, wp_, wy, wr = 0, 0, 0, 0, 0, 0
	if nang then np, ny, nr = nang.p, nang.y, nang.r end
	if ang then wp_, wy, wr = ang.p, ang.y, ang.r end
	local n1, n2, n3, n4, n5, n6, n7, n8, n9 = anglemat(np, ny, nr)
	local w1, w2, w3, w4, w5, w6, w7, w8, w9 = anglemat(wp_, wy, wr)
	local x, y, z = pos.x - npos.x, pos.y - npos.y, pos.z - npos.z
	local lp = Vector(n1 * x + n4 * y + n7 * z, n2 * x + n5 * y + n8 * z, n3 * x + n6 * y + n9 * z)
	local p, yw, r = angles9(n1 * w1 + n4 * w4 + n7 * w7, n2 * w1 + n5 * w4 + n8 * w7, n3 * w1 + n6 * w4 + n9 * w7, n1 * w2 + n4 * w5 + n7 * w8, n2 * w2 + n5 * w5 + n8 * w8, n3 * w2 + n6 * w5 + n9 * w8, n3 * w3 + n6 * w6 + n9 * w9)
	return lp, Angle(p, yw, r)
end

if net then
	local nstarted, nreading = __lemni_net_started, __lemni_net_reading
	function net.WriteMatrix(...)
		if not nstarted() then return end
		local m = ...
		if not ismat(m) then __lemni_argerr(1, "VMatrix", m, select("#", ...) > 0, 2) end
		local d = m.v
		for k = 1, 16 do net.WriteFloat(d[k]) end
	end
	function net.ReadMatrix()
		if not nreading() then return end
		local d = {}
		for k = 1, 16 do d[k] = net.ReadFloat() or 0 end
		return newm(d)
	end
end

local RF = metas.CRecipientFilter
RF.__index = RF
local rfstore = setmetatable({}, { __mode = "k" })
local function rfd(f)
	local d = rfstore[f]
	if not d then error("bad argument (CRecipientFilter expected, got " .. type(f) .. ")", 3) end
	return d
end
local function rf_add(d, p)
	if not IsValid(p) or not p:IsPlayer() then return end
	if d.set[p] then return end
	d.set[p] = true
	d.list[#d.list + 1] = p
end
local function rf_rebuild(d, keep)
	local nl, ns = {}, {}
	for _, p in ipairs(d.list) do
		if keep(p) then nl[#nl + 1] = p ns[p] = true end
	end
	d.list, d.set = nl, ns
end
local function each_player(fn) if player and player.GetAll then for _, p in ipairs(player.GetAll()) do fn(p) end end end
local function plist(x)
	if rfstore[x] then return rfstore[x].list end
	if rawtype(x) == "table" then return x end
	return { x }
end

function RecipientFilter(unreliable)
	local u = newproxy(false)
	dsetmt(u, RF)
	rfstore[u] = { list = {}, set = {}, unreliable = unreliable and true or false }
	return u
end
function __lemni_filter_players(f)
	local d = rfstore[f]
	if not d then return nil end
	local out = {}
	for _, p in ipairs(d.list) do if IsValid(p) then out[#out + 1] = p end end
	return out
end
function RF:AddAllPlayers() local d = rfd(self) each_player(function(p) rf_add(d, p) end) end
function RF:AddPlayer(p) rf_add(rfd(self), p) end
function RF:AddPlayers(x) local d = rfd(self) for _, p in ipairs(plist(x)) do rf_add(d, p) end end
function RF:AddPAS(pos) self:AddAllPlayers() end
function RF:AddPVS(pos) self:AddAllPlayers() end
function RF:AddRecipientsByTeam(t) local d = rfd(self) each_player(function(p) if p:Team() == t then rf_add(d, p) end end) end
function RF:RemoveAllPlayers() local d = rfd(self) d.list, d.set = {}, {} end
function RF:RemovePlayer(p) local d = rfd(self) if d.set[p] then rf_rebuild(d, function(x) return x ~= p end) end end
function RF:RemovePlayers(x)
	local d = rfd(self)
	local rm = {}
	for _, p in ipairs(plist(x)) do rm[p] = true end
	rf_rebuild(d, function(p) return not rm[p] end)
end
function RF:RemovePAS(pos) end
function RF:RemovePVS(pos) end
function RF:RemoveRecipientsByTeam(t) rf_rebuild(rfd(self), function(p) return not (IsValid(p) and p:Team() == t) end) end
function RF:RemoveRecipientsNotOnTeam(t) rf_rebuild(rfd(self), function(p) return IsValid(p) and p:Team() == t end) end
function RF:RemoveMismatchedPlayers(other)
	local keep = {}
	for _, p in ipairs(plist(other)) do keep[p] = true end
	rf_rebuild(rfd(self), function(p) return keep[p] end)
end
function RF:GetCount()
	local n = 0
	for _, p in ipairs(rfd(self).list) do if IsValid(p) then n = n + 1 end end
	return n
end
function RF:GetPlayers() return __lemni_filter_players(self) end
RF.__tostring = function(f) return "CRecipientFilter [" .. RF.GetCount(f) .. " players]" end

local function none() end

debugoverlay = debugoverlay or {}
for _, n in ipairs({ "Axis", "Box", "BoxAngles", "Cross", "EntityTextAtPosition", "Grid", "Line", "ScreenText", "Sphere", "SweptBox", "Text", "Triangle" }) do
	debugoverlay[n] = none
end

local FileMeta = metas.File
if FileMeta then
	local u64 = __lemni_u64
	function FileMeta:ReadUInt64()
		local s = self:Read(8)
		if not s or #s ~= 8 then return nil end
		return u64.u64str(s)
	end
	function FileMeta:WriteUInt64(v) self:Write(u64.u64bytes(v)) end
end
__lemni_u64 = nil

if file then
	function file.AsyncRead(name, path, cb, sync)
		local data = file.Read(name, path)
		local status = data and FSASYNC_OK or FSASYNC_ERR_FILEOPEN
		status = status or (data and 0 or -1)
		if cb then
			if sync then cb(name, path, status, data or "")
			else __lemni_defer(cb, name, path, status, data or "") end
		end
		return FSASYNC_OK or 0
	end
end

util = util or {}

function util.AimVector(ang, fov, x, y, sw, sh)
	local f, r, u = ang:Forward(), ang:Right(), ang:Up()
	local half = sw / 2
	local d = half / math.tan(rad(fov) / 2)
	local dx = x - half
	local dy = sh / 2 - y
	local v = f * d + r * dx + u * dy
	v:Normalize()
	return v
end

function util.DistanceToLine(s, e, p)
	local dir = e - s
	local len = dir:Length()
	if len == 0 then return p:Distance(s), Vector(s), 0 end
	dir:Div(len)
	local along = (p - s):Dot(dir)
	local t = math.Clamp and math.Clamp(along, 0, len) or max(0, min(len, along))
	local nearest = s + dir * t
	return p:Distance(nearest), nearest, along
end

function util.IntersectRayWithPlane(origin, dir, ppos, pnormal)
	local denom = dir:Dot(pnormal)
	if denom == 0 then return nil end
	local t = (ppos - origin):Dot(pnormal) / denom
	if t < 0 then return nil end
	return origin + dir * t
end

function util.IntersectRayWithSphere(origin, delta, center, radius)
	local m = origin - center
	local a = delta:Dot(delta)
	if a == 0 then return nil end
	local b = 2 * m:Dot(delta)
	local c = m:Dot(m) - radius * radius
	local disc = b * b - 4 * a * c
	if disc < 0 then return nil end
	local sq = sqrt(disc)
	local t1, t2 = (-b - sq) / (2 * a), (-b + sq) / (2 * a)
	if t2 < 0 or t1 > 1 then return nil end
	return max(t1, 0), min(t2, 1)
end

function util.IntersectRayWithTriangle(origin, dir, p1, p2, p3)
	local e1, e2 = p2 - p1, p3 - p1
	local h = dir:Cross(e2)
	local a = e1:Dot(h)
	if abs(a) < 1e-7 then return nil end
	local f = 1 / a
	local s = origin - p1
	local u = f * s:Dot(h)
	if u < 0 or u > 1 then return nil end
	local q = s:Cross(e1)
	local v = f * dir:Dot(q)
	if v < 0 or u + v > 1 then return nil end
	local t = f * e2:Dot(q)
	if t < 0 or t > 1 then return nil end
	return origin + dir * t
end

function util.IntersectRayWithOBB(origin, delta, boxOrigin, boxAngles, mins, maxs)
	local lo = WorldToLocal(origin, Angle(), boxOrigin, boxAngles)
	local f, r, u = boxAngles:Forward(), boxAngles:Right(), boxAngles:Up()
	local ld = Vector(delta:Dot(f), -delta:Dot(r), delta:Dot(u))
	local tmin, tmax = 0, 1
	local hitAxis, hitSign = 0, 0
	local o = { lo.x, lo.y, lo.z }
	local d = { ld.x, ld.y, ld.z }
	local mn = { mins.x, mins.y, mins.z }
	local mx = { maxs.x, maxs.y, maxs.z }
	for i = 1, 3 do
		if abs(d[i]) < 1e-9 then
			if o[i] < mn[i] or o[i] > mx[i] then return nil end
		else
			local t1, t2 = (mn[i] - o[i]) / d[i], (mx[i] - o[i]) / d[i]
			local sign = -1
			if t1 > t2 then t1, t2 = t2, t1 sign = 1 end
			if t1 > tmin then tmin, hitAxis, hitSign = t1, i, sign end
			if t2 < tmax then tmax = t2 end
			if tmin > tmax then return nil end
		end
	end
	local hit = origin + delta * tmin
	local ln = Vector(0, 0, 0)
	if hitAxis > 0 then ln[hitAxis] = hitSign end
	local normal = f * ln.x - r * ln.y + u * ln.z
	return hit, normal, tmin
end

function util.IsBoxIntersectingBox(min1, max1, min2, max2)
	return not (min1.x > max2.x or max1.x < min2.x or min1.y > max2.y or max1.y < min2.y or min1.z > max2.z or max1.z < min2.z)
end

function util.IsBoxIntersectingSphere(mins, maxs, center, radius)
	local d = 0
	for _, k in ipairs({ "x", "y", "z" }) do
		local c = center[k]
		if c < mins[k] then d = d + (c - mins[k]) ^ 2
		elseif c > maxs[k] then d = d + (c - maxs[k]) ^ 2 end
	end
	return d <= radius * radius
end

function util.IsSphereIntersectingSphere(c1, r1, c2, r2)
	local r = r1 + r2
	return c1:DistToSqr(c2) <= r * r
end

function util.IsPointInCone(point, origin, axis, cosHalf, length)
	local d = point - origin
	local dist = d:Length()
	if dist > length then return false end
	if dist == 0 then return true end
	return d:Dot(axis) / dist >= cosHalf
end

function util.IsSphereIntersectingCone(center, radius, origin, axis, sinHalf, cosHalf)
	local d = center - origin
	local proj = d:Dot(axis)
	local distSqr = d:Dot(d)
	if distSqr <= radius * radius then return true end
	local perp = sqrt(max(0, distSqr - proj * proj))
	local val = proj * sinHalf - perp * cosHalf
	if val > radius then return false end
	return proj * cosHalf + perp * sinHalf >= -radius
end

function util.IsRayIntersectingRay(s1, e1, s2, e2)
	local d1, d2 = e1 - s1, e2 - s2
	local r = s1 - s2
	local a, e = d1:Dot(d1), d2:Dot(d2)
	local f = d2:Dot(r)
	local c = d1:Dot(r)
	local b = d1:Dot(d2)
	local denom = a * e - b * b
	if abs(denom) < 1e-9 then return false end
	local t1 = (b * f - c * e) / denom
	local t2 = (a * f - b * c) / denom
	return t1 >= 0 and t2 >= 0, t1, t2
end

function util.IsOBBIntersectingOBB(p1, a1, mn1, mx1, p2, a2, mn2, mx2, tol)
	tol = tol or 0
	local function axes(a) return { a:Forward(), -a:Right(), a:Up() } end
	local A, B = axes(a1), axes(a2)
	local c1 = p1 + A[1] * ((mn1.x + mx1.x) / 2) + A[2] * ((mn1.y + mx1.y) / 2) + A[3] * ((mn1.z + mx1.z) / 2)
	local c2 = p2 + B[1] * ((mn2.x + mx2.x) / 2) + B[2] * ((mn2.y + mx2.y) / 2) + B[3] * ((mn2.z + mx2.z) / 2)
	local e1 = { (mx1.x - mn1.x) / 2, (mx1.y - mn1.y) / 2, (mx1.z - mn1.z) / 2 }
	local e2 = { (mx2.x - mn2.x) / 2, (mx2.y - mn2.y) / 2, (mx2.z - mn2.z) / 2 }
	local t = c2 - c1
	local test = { A[1], A[2], A[3], B[1], B[2], B[3] }
	for i = 1, 3 do for j = 1, 3 do
		local c = A[i]:Cross(B[j])
		if c:LengthSqr() > 1e-9 then test[#test + 1] = c:GetNormalized() end
	end end
	for _, L in ipairs(test) do
		local r1 = e1[1] * abs(A[1]:Dot(L)) + e1[2] * abs(A[2]:Dot(L)) + e1[3] * abs(A[3]:Dot(L))
		local r2 = e2[1] * abs(B[1]:Dot(L)) + e2[2] * abs(B[2]:Dot(L)) + e2[3] * abs(B[3]:Dot(L))
		if abs(t:Dot(L)) > r1 + r2 + tol then return false end
	end
	return true
end

do
	local I = __lemni_int
	local E = I and I.E
	local cf = __lemni_cfunc
	if E and cf and E.ffifn and E.ffifn.systime then
		local st = cf(E.ffifn.systime, "double(*)(void)")
		SysTime = function() return st() end
		VGUIFrameTime = function() return st() end
	end
	if E and cf and E.ffifn and E.ffifn.gsubplain and __lemni_u8buf and __lemni_ffistring and __lemni_f64buf then
		local cg = cf(E.ffifn.gsubplain, "int(*)(const char*, size_t, const char*, size_t, const char*, size_t, uint8_t*, int, int32_t*)")
		local gbuf, gfs = __lemni_u8buf, __lemni_ffistring
		local chold, caddr = __lemni_f64buf(1)
		local cnt = cf(caddr, "int32_t*")
		local raw_gsub, sfind, rt = string.gsub, string.find, type
		local MAGIC = "[%^%$%(%)%%%.%[%]%*%+%-%?]"
		local PPAT, PREP, NPAT, NREP = {}, {}, 0, 0
		string.gsub = function(s, pat, repl, n)
			if n == nil and rt(s) == "string" and rt(pat) == "string" and rt(repl) == "string" and pat ~= "" then
				local ok = PPAT[pat]
				if ok == nil then
					ok = not sfind(pat, MAGIC) and not sfind(pat, "\0", 1, true)
					if NPAT >= 4096 then PPAT, NPAT = {}, 0 end
					PPAT[pat] = ok
					NPAT = NPAT + 1
				end
				local rok = PREP[repl]
				if rok == nil then
					rok = not sfind(repl, "%", 1, true)
					if NREP >= 4096 then PREP, NREP = {}, 0 end
					PREP[repl] = rok
					NREP = NREP + 1
				end
				if ok and rok and chold then
					local len = cg(s, #s, pat, #pat, repl, #repl, gbuf, 65536, cnt)
					if len >= 0 then return gfs(gbuf, len), cnt[0] end
				end
			end
			return raw_gsub(s, pat, repl, n)
		end
	end
	if E and cf and E.ffifn and E.ffifn.crc and util then
		local ccrc = cf(E.ffifn.crc, "double(*)(const char*, size_t)")
		local cb64 = cf(E.ffifn.b64, "int(*)(const char*, size_t, uint8_t*, int, int)")
		local buf, fstr = __lemni_u8buf, __lemni_ffistring
		local raw_crc, raw_b64 = util.CRC, util.Base64Encode
		local tostr = tostring
		util.CRC = function(s, ...)
			if type(s) == "string" then return tostr(ccrc(s, #s)) end
			return raw_crc(s, ...)
		end
		util.Base64Encode = function(s, inline, ...)
			if type(s) == "string" and buf and fstr and (inline == nil or type(inline) == "boolean") then
				local n = cb64(s, #s, buf, 65536, inline and 1 or 0)
				if n >= 0 then return fstr(buf, n) end
			end
			return raw_b64(s, inline, ...)
		end
	end
	local function const(t, k)
		local raw = t and t[k]
		if type(raw) ~= "function" then return end
		local v, have = nil, false
		t[k] = function()
			if have then return v end
			local r = raw()
			if E and E.READY then v, have = r, true end
			return r
		end
	end
	const(game, "GetMap")
	const(game, "MaxPlayers")
	const(game, "SinglePlayer")
	const(engine, "TickInterval")
end
