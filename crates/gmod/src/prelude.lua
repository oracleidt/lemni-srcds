local ffi, clockaddr, rotaddr, angvaddr = ...
if clockaddr and clockaddr ~= 0 then
	local clk = ffi.cast("const double*", clockaddr)
	__lemni_clkw = ffi.cast("double*", clockaddr)
	CurTime = function() return clk[0] end
	UnPredictedCurTime = CurTime
	FrameTime = function() return clk[1] end
	RealTime = function() return clk[3] end
	if engine then
		engine.TickCount = function() return clk[2] end
		engine.AbsoluteFrameTime = FrameTime
	end
end
__lemni_explode_c = rawget(string, "lemniexplode")
string.lemniexplode = nil
local rawtype = type
__lemni_rawtype = type
local f32buf = ffi.new("float[1]")
function __lemni_u32ptr(addr) if not addr or addr == 0 then return nil end return ffi.cast("uint32_t*", addr) end
function __lemni_f64ptr(addr) if not addr or addr == 0 then return nil end return ffi.cast("double*", addr) end
function __lemni_f32ptr(addr) if not addr or addr == 0 then return nil end return ffi.cast("float*", addr) end
function __lemni_i32ptr(addr) if not addr or addr == 0 then return nil end return ffi.cast("int32_t*", addr) end
function __lemni_f64buf(n) local b = ffi.new("double[?]", n) return b, tonumber(ffi.cast("uintptr_t", b)) end
function __lemni_cfunc(addr, ct) if not addr or addr == 0 then return nil end return ffi.cast(ct, addr) end
__lemni_cfbuf = ffi.new("float[8]")
__lemni_ffinew = ffi.new
__lemni_egetbuf = ffi.new("double[4]")
__lemni_u8buf = ffi.new("uint8_t[65536]")
__lemni_sendbuf = ffi.new("uint32_t[32768]")
__lemni_egetsp = ffi.new("const uint8_t*[1]")
__lemni_ffistring = ffi.string
__lemni_entbuf = ffi.new("uint32_t[32768]")
__lemni_entbufs = { ffi.new("uint32_t[32768]"), ffi.new("uint32_t[32768]") }
local function f32(x)
	if x == 0 then return x end
	if x < 1e38 and x > -1e38 and (x > 1.2e-38 or x < -1.2e-38) then
		local t = x * 536870913
		return t - (t - x)
	end
	f32buf[0] = x
	return f32buf[0]
end
__lemni_f32 = f32
local rawgetmetatable = getmetatable
__lemni_rawgetmt = rawgetmetatable
local dbg_getmetatable = debug.getmetatable
local sqrt, abs, floor, atan2, asin, cos, sin, rad, deg, format = math.sqrt, math.abs, math.floor, math.atan2, math.asin, math.cos, math.sin, math.rad, math.deg, string.format

ffi.cdef [[
typedef struct { float x, y, z; } gm_vector;
typedef struct { float p, y, r; } gm_angle;
typedef struct { float v[17]; } gm_matrix;
]]

local metas = __lemni_metas

local VectorMeta = metas.Vector
local AngleMeta = metas.Angle
VectorMeta.MetaName = "Vector"
AngleMeta.MetaName = "Angle"

local vct, act
local function isvec(v) return rawtype(v) == "cdata" and ffi.istype(vct, v) end
local function isang(v) return rawtype(v) == "cdata" and ffi.istype(act, v) end


local sbyte = string.byte
local VK = { [120] = 1, [88] = 1, [114] = 1, [121] = 2, [89] = 2, [103] = 2, [122] = 3, [90] = 3, [98] = 3 }
local AK = { [112] = 1, [80] = 1, [120] = 1, [88] = 1, [121] = 2, [89] = 2, [114] = 3, [82] = 3, [122] = 3, [90] = 3 }
local function keyslot(map, k, mm)
	local t = rawtype(k)
	if t == "string" then return map[sbyte(k)] end
	if t == "number" then
		local i = k >= 0 and floor(k) or -floor(-k)
		if i >= 1 and i <= 3 then return i end
		return nil
	end
	__lemni_argerr(2, "string", k, true, 3, mm)
end

local vmt = {
	__index = function(v, k)
		local m = VectorMeta[k]
		if m ~= nil then return m end
		local i = keyslot(VK, k, "__index")
		if i == 1 then return v.x elseif i == 2 then return v.y elseif i == 3 then return v.z end
	end,
	__newindex = function(v, k, val)
		local i = keyslot(VK, k, "__newindex")
		if i == 1 then v.x = val elseif i == 2 then v.y = val elseif i == 3 then v.z = val end
	end,
}
local amt = {
	__index = function(a, k)
		local m = AngleMeta[k]
		if m ~= nil then return m end
		local i = keyslot(AK, k, "__index")
		if i == 1 then return a.p elseif i == 2 then return a.y elseif i == 3 then return a.r end
	end,
	__newindex = function(a, k, val)
		local i = keyslot(AK, k, "__newindex")
		if i == 1 then a.p = val elseif i == 2 then a.y = val elseif i == 3 then a.r = val end
	end,
}

local function utname(v)
	local t = rawtype(v)
	if t == "cdata" then return "userdata" end
	return t
end
VectorMeta.__index, VectorMeta.__newindex = vmt.__index, vmt.__newindex
AngleMeta.__index, AngleMeta.__newindex = amt.__index, amt.__newindex
vmt.__eq = function(a, b) if isvec(a) and isvec(b) then local f = VectorMeta.__eq if f then return f(a, b) end end return false end
amt.__eq = function(a, b) if isang(a) and isang(b) then local f = AngleMeta.__eq if f then return f(a, b) end end return false end
for _, name in ipairs({ "__add", "__sub", "__mul", "__div", "__unm", "__tostring" }) do
	vmt[name] = function(a, b) local f = VectorMeta[name] if f then return f(a, b) end error("attempt to perform arithmetic on a userdata value", 2) end
	amt[name] = function(a, b) local f = AngleMeta[name] if f then return f(a, b) end error("attempt to perform arithmetic on a userdata value", 2) end
end
for _, mt in ipairs({ vmt, amt }) do
	local function cmp(a, b)
		local t1, t2 = utname(a), utname(b)
		if t1 == t2 then error("attempt to compare two " .. t1 .. " values", 2) end
		error("attempt to compare " .. t1 .. " with " .. t2, 2)
	end
	mt.__lt, mt.__le = cmp, cmp
	mt.__concat = function() error("attempt to concatenate a userdata value", 2) end
	mt.__len = function() error("attempt to get length of a userdata value", 2) end
	mt.__call = function() error("attempt to call a userdata value", 2) end
	mt.__mod = function() error("attempt to perform arithmetic on a userdata value", 2) end
	mt.__pow = function() error("attempt to perform arithmetic on a userdata value", 2) end
end

vct = ffi.metatype("gm_vector", vmt)
act = ffi.metatype("gm_angle", amt)
local MatrixMeta = metas.VMatrix
local mct
local function ismat(v) return rawtype(v) == "cdata" and ffi.istype(mct, v) end
do
	local mmt = {
		__index = function(m, k) return MatrixMeta[k] end,
		__newindex = function() error("attempt to index a VMatrix value", 2) end,
		__eq = function(a, b) if ismat(a) and ismat(b) then local f = MatrixMeta.__eq if f then return f(a, b) end end return false end,
	}
	for _, name in ipairs({ "__add", "__sub", "__mul", "__div", "__unm", "__tostring" }) do
		mmt[name] = function(a, b) local f = MatrixMeta[name] if f then return f(a, b) end error("attempt to perform arithmetic on a userdata value", 2) end
	end
	local function cmp(a, b)
		local t1, t2 = utname(a), utname(b)
		if t1 == t2 then error("attempt to compare two " .. t1 .. " values", 2) end
		error("attempt to compare " .. t1 .. " with " .. t2, 2)
	end
	mmt.__lt, mmt.__le = cmp, cmp
	mmt.__concat = function() error("attempt to concatenate a userdata value", 2) end
	mmt.__len = function() error("attempt to get length of a userdata value", 2) end
	mmt.__call = function() error("attempt to call a userdata value", 2) end
	mmt.__mod = function() error("attempt to perform arithmetic on a userdata value", 2) end
	mmt.__pow = function() error("attempt to perform arithmetic on a userdata value", 2) end
	mct = ffi.metatype("gm_matrix", mmt)
end
__lemni_mct = mct
function __lemni_hc3(n, g, a, b) hook.Call(n, g, a, b) end
do
	local raw_sort = table.sort
	local floor_, rerror, rawequal_ = math.floor, error, rawequal
	local function auxsort(t, l, u, lt, d)
		while l < u do
			local al, au = t[l], t[u]
			if lt(au, al) then t[l], t[u] = au, al end
			if u - l == 1 then break end
			local i = floor_((l + u) / 2)
			local ai, al2 = t[i], t[l]
			if lt(ai, al2) then
				t[i], t[l] = al2, ai
			else
				local au2 = t[u]
				if lt(au2, ai) then t[i], t[u] = au2, ai end
			end
			if u - l == 2 then break end
			local P = t[i]
			t[i] = t[u - 1]
			t[u - 1] = P
			i = l
			local j = u - 1
			while true do
				i = i + 1
				local x = t[i]
				while lt(x, P) do
					if i >= u then rerror("invalid order function for sorting", d + 2) end
					i = i + 1
					x = t[i]
				end
				j = j - 1
				local y = t[j]
				while lt(P, y) do
					if j <= l then rerror("invalid order function for sorting", d + 2) end
					j = j - 1
					y = t[j]
				end
				if j < i then break end
				t[i] = y
				t[j] = x
			end
			local x, y = t[u - 1], t[i]
			t[u - 1] = y
			t[i] = x
			if i - l < u - i then
				j = l
				i = i - 1
				l = i + 2
			else
				j = i + 1
				i = u
				u = j - 2
			end
			auxsort(t, j, i, lt, d + 1)
		end
	end
	local function auxsort_lt(t, l, u, d)
		while l < u do
			local al, au = t[l], t[u]
			if au < al then t[l], t[u] = au, al end
			if u - l == 1 then break end
			local i = floor_((l + u) / 2)
			local ai, al2 = t[i], t[l]
			if ai < al2 then
				t[i], t[l] = al2, ai
			else
				local au2 = t[u]
				if au2 < ai then t[i], t[u] = au2, ai end
			end
			if u - l == 2 then break end
			local P = t[i]
			t[i] = t[u - 1]
			t[u - 1] = P
			i = l
			local j = u - 1
			while true do
				i = i + 1
				local x = t[i]
				while x < P do
					if i >= u then rerror("invalid order function for sorting", d + 2) end
					i = i + 1
					x = t[i]
				end
				j = j - 1
				local y = t[j]
				while P < y do
					if j <= l then rerror("invalid order function for sorting", d + 2) end
					j = j - 1
					y = t[j]
				end
				if j < i then break end
				t[i] = y
				t[j] = x
			end
			local x, y = t[u - 1], t[i]
			t[u - 1] = y
			t[i] = x
			if i - l < u - i then
				j = l
				i = i - 1
				l = i + 2
			else
				j = i + 1
				i = u
				u = j - 2
			end
			auxsort_lt(t, j, i, d + 1)
		end
	end
	table.sort = function(t, comp)
		if rawtype(t) ~= "table" or rawgetmetatable(t) ~= nil then return raw_sort(t, comp) end
		local n = #t
		if comp == nil then
			if n < 2 then return raw_sort(t, comp) end
			local k1 = rawtype(t[1])
			if k1 ~= "number" and k1 ~= "string" then return raw_sort(t, comp) end
			for k = 2, n do if rawtype(t[k]) ~= k1 then return raw_sort(t, comp) end end
			auxsort_lt(t, 1, n, 1)
			return
		end
		if rawtype(comp) ~= "function" then return raw_sort(t, comp) end
		auxsort(t, 1, n, comp, 1)
	end
end
do
	local pl = package and package.preload and package.preload["table.new"]
	if pl then
		local had = rawget(table, "new")
		local ok, r = pcall(pl)
		local tn = rawget(table, "new")
		if had == nil then rawset(table, "new", nil) end
		if package.loaded then package.loaded["table.new"] = nil end
		if rawtype(tn) == "function" then __lemni_tnew = tn elseif ok and rawtype(r) == "function" then __lemni_tnew = r end
	end
	for _, nm in ipairs({ "lnkeys", "lhasval" }) do
		local ld = package and package.preload and package.preload["table." .. nm]
		if ld then
			local had = rawget(table, nm)
			pcall(ld)
			local fn = rawget(table, nm)
			if had == nil then rawset(table, nm, nil) end
			if package.loaded then package.loaded["table." .. nm] = nil end
			package.preload["table." .. nm] = nil
			if rawtype(fn) == "function" then _G["__lemni_t" .. nm] = fn end
		end
	end
end
__lemni_ismatrix = ismat

local function V(x, y, z) return vct(x or 0, y or 0, z or 0) end
local function A(p, y, r) return act(p or 0, y or 0, r or 0) end

function Vector(x, y, z)
	if rawtype(x) == "cdata" and isvec(x) then return vct(x.x, x.y, x.z) end
	if rawtype(x) == "string" then
		local a, b, c = x:match("^%s*(%S+)%s+(%S+)%s+(%S+)")
		return vct(tonumber(a) or 0, tonumber(b) or 0, tonumber(c) or 0)
	end
	return vct(tonumber(x) or 0, tonumber(y) or 0, tonumber(z) or 0)
end

function Angle(p, y, r)
	if rawtype(p) == "cdata" and isang(p) then return act(p.p, p.y, p.r) end
	if rawtype(p) == "string" then
		local a, b, c = p:match("^%s*(%S+)%s+(%S+)%s+(%S+)")
		return act(tonumber(a) or 0, tonumber(b) or 0, tonumber(c) or 0)
	end
	return act(tonumber(p) or 0, tonumber(y) or 0, tonumber(r) or 0)
end

VectorMeta.__add = function(a, b) return vct(a.x + b.x, a.y + b.y, a.z + b.z) end
VectorMeta.__sub = function(a, b) return vct(a.x - b.x, a.y - b.y, a.z - b.z) end
local EPS10 = f32(1e-10)
local PI = math.pi
local function lsq3(x, y, z) return f32(f32(f32(x * x) + f32(y * y)) + f32(z * z)) end
local function lsq2(x, y) return f32(f32(x * x) + f32(y * y)) end
local function rcp(s) return f32(1 / f32(s)) end
VectorMeta.__mul = function(a, b)
	if rawtype(a) == "number" then a = f32(a) return vct(b.x * a, b.y * a, b.z * a) end
	if rawtype(b) == "number" then b = f32(b) return vct(a.x * b, a.y * b, a.z * b) end
	return vct(a.x * b.x, a.y * b.y, a.z * b.z)
end
VectorMeta.__div = function(a, b)
	if rawtype(b) == "number" then local r = rcp(b) return vct(a.x * r, a.y * r, a.z * r) end
	return vct(a.x / b.x, a.y / b.y, a.z / b.z)
end
VectorMeta.__unm = function(a) return vct(-a.x, -a.y, -a.z) end
VectorMeta.__eq = function(a, b) return isvec(a) and isvec(b) and a.x == b.x and a.y == b.y and a.z == b.z end
VectorMeta.__tostring = function(a) return format("%f %f %f", a.x, a.y, a.z) end

function VectorMeta:Length() return f32(sqrt(lsq3(self.x, self.y, self.z))) end
function VectorMeta:LengthSqr() return lsq3(self.x, self.y, self.z) end
function VectorMeta:Length2D() return f32(sqrt(lsq2(self.x, self.y))) end
function VectorMeta:Length2DSqr() return lsq2(self.x, self.y) end
function VectorMeta:Distance(o) return f32(sqrt(lsq3(f32(self.x - o.x), f32(self.y - o.y), f32(self.z - o.z)))) end
function VectorMeta:DistToSqr(o) return lsq3(f32(self.x - o.x), f32(self.y - o.y), f32(self.z - o.z)) end
function VectorMeta:Distance2D(o) return f32(sqrt(lsq2(f32(self.x - o.x), f32(self.y - o.y)))) end
function VectorMeta:Distance2DSqr(o) return lsq2(f32(self.x - o.x), f32(self.y - o.y)) end
function VectorMeta:Dot(o) return f32(f32(f32(self.x * o.x) + f32(self.y * o.y)) + f32(self.z * o.z)) end
VectorMeta.DotProduct = VectorMeta.Dot
function VectorMeta:Cross(o) return vct(f32(self.y * o.z) - f32(self.z * o.y), f32(self.z * o.x) - f32(self.x * o.z), f32(self.x * o.y) - f32(self.y * o.x)) end
function VectorMeta:Add(o) self.x, self.y, self.z = self.x + o.x, self.y + o.y, self.z + o.z return self end
function VectorMeta:Sub(o) self.x, self.y, self.z = self.x - o.x, self.y - o.y, self.z - o.z return self end
function VectorMeta:Mul(s)
	if rawtype(s) == "number" then s = f32(s) self.x, self.y, self.z = self.x * s, self.y * s, self.z * s
	else self.x, self.y, self.z = self.x * s.x, self.y * s.y, self.z * s.z end
	return self
end
function VectorMeta:Div(s)
	if rawtype(s) == "number" then local r = f32(1 / s) self.x, self.y, self.z = self.x * r, self.y * r, self.z * r
	else self.x, self.y, self.z = self.x / s.x, self.y / s.y, self.z / s.z end
	return self
end
function VectorMeta:Negate() self.x, self.y, self.z = -self.x, -self.y, -self.z return self end
function VectorMeta:GetNegated() return vct(-self.x, -self.y, -self.z) end
function VectorMeta:Normalize()
	local x, y, z = self.x, self.y, self.z
	local r = rcp(f32(sqrt(lsq3(x, y, z))) + EPS10)
	self.x, self.y, self.z = x * r, y * r, z * r
	return self
end
function VectorMeta:GetNormalized()
	local x, y, z = self.x, self.y, self.z
	local r = rcp(f32(sqrt(lsq3(x, y, z))) + EPS10)
	return vct(x * r, y * r, z * r)
end
VectorMeta.GetNormal = VectorMeta.GetNormalized
function VectorMeta:IsZero() return self.x == 0 and self.y == 0 and self.z == 0 end
function VectorMeta:Zero() self.x, self.y, self.z = 0, 0, 0 end
function VectorMeta:Set(o) self.x, self.y, self.z = o.x, o.y, o.z return self end
function VectorMeta:SetUnpacked(x, y, z) self.x, self.y, self.z = x, y, z end
function VectorMeta:Unpack() return self.x, self.y, self.z end
function VectorMeta:ToTable() return { self.x, self.y, self.z } end
function VectorMeta:IsEqualTol(o, tol) return abs(self.x - o.x) <= tol and abs(self.y - o.y) <= tol and abs(self.z - o.z) <= tol end
function VectorMeta:WithinAABox(mins, maxs)
	return self.x >= math.min(mins.x, maxs.x) and self.x <= math.max(mins.x, maxs.x)
		and self.y >= math.min(mins.y, maxs.y) and self.y <= math.max(mins.y, maxs.y)
		and self.z >= math.min(mins.z, maxs.z) and self.z <= math.max(mins.z, maxs.z)
end
function VectorMeta:Angle()
	local x, y, z = self.x, self.y, self.z
	local pitch, yaw
	if y == 0 and x == 0 then
		yaw = 0
		pitch = z > 0 and 270 or 90
	else
		yaw = f32(atan2(y, x) * 180 / PI)
		if yaw < 0 then yaw = yaw + 360 end
		local tmp = f32(sqrt(lsq2(x, y)))
		pitch = f32(atan2(-z, tmp) * 180 / PI)
		if pitch < 0 then pitch = pitch + 360 end
	end
	return act(pitch, yaw, 0)
end
function VectorMeta:AngleEx(up)
	local fwd = self:GetNormalized()
	local left = up:Cross(fwd):GetNormalized()
	local upn = fwd:Cross(left)
	local xyDist = f32(sqrt(lsq2(fwd.x, fwd.y)))
	local p, y, r
	if xyDist > 0.001 then
		y = deg(atan2(fwd.y, fwd.x))
		p = deg(atan2(-fwd.z, xyDist))
		r = deg(atan2(left.z, upn.z))
	else
		y = deg(atan2(-left.x, left.y))
		p = deg(atan2(-fwd.z, xyDist))
		r = 0
	end
	return act(p, y, r)
end
function VectorMeta:Rotate(ang)
	local f, r, u = ang:Forward(), ang:Right(), ang:Up()
	local x, y, z = self.x, self.y, self.z
	self.x = f32(f32(x * f.x) - f32(y * r.x)) + f32(z * u.x)
	self.y = f32(f32(x * f.y) - f32(y * r.y)) + f32(z * u.y)
	self.z = f32(f32(x * f.z) - f32(y * r.z)) + f32(z * u.z)
end
function VectorMeta:ToColor() return Color(self.x * 255, self.y * 255, self.z * 255) end
function VectorMeta:Random(lo, hi)
	lo, hi = lo or -1, hi or 1
	self.x, self.y, self.z = math.Rand(lo, hi), math.Rand(lo, hi), math.Rand(lo, hi)
end

AngleMeta.__add = function(a, b) return act(a.p + b.p, a.y + b.y, a.r + b.r) end
AngleMeta.__sub = function(a, b) return act(a.p - b.p, a.y - b.y, a.r - b.r) end
AngleMeta.__mul = function(a, b)
	if rawtype(a) == "number" then a = f32(a) return act(b.p * a, b.y * a, b.r * a) end
	b = f32(b)
	return act(a.p * b, a.y * b, a.r * b)
end
AngleMeta.__div = function(a, b) local r = rcp(b) return act(a.p * r, a.y * r, a.r * r) end
AngleMeta.__unm = function(a) return act(-a.p, -a.y, -a.r) end
AngleMeta.__eq = function(a, b) return isang(a) and isang(b) and a.p == b.p and a.y == b.y and a.r == b.r end
AngleMeta.__tostring = function(a) return format("%.3f %.3f %.3f", a.p, a.y, a.r) end

do
local D2R, HPI, IPI = 0.01745329238474369, 1.5707963705062866, 0.31830987334251404
local P1, P2, P3, P4 = 3.140625, 0.00096750259399414062, 1.5099067240953445e-07, 5.1266881365141792e-12
local K4, K3, K2, K1 = 2.6057805371237919e-06, -0.00019809602235909551, 0.0083330627530813217, -0.16666659712791443
local function ssin(x)
	if x == 0 then return x end
	local neg = x < 0
	local ax = neg and -x or x
	if ax > 10000 or ax ~= ax then return f32(sin(x)) end
	local q = f32(ax * IPI)
	local n = floor(q + 0.5)
	if n - q == 0.5 and n % 2 == 1 then n = n - 1 end
	local r = f32(ax - f32(n * P1))
	r = f32(r - f32(n * P2))
	r = f32(r - f32(n * P3))
	r = f32(r - f32(n * P4))
	local r2 = f32(r * r)
	if n % 2 == 1 then r = -r end
	local k = f32(f32(K4 * r2) + K3)
	k = f32(f32(k * r2) + K2)
	k = f32(f32(k * r2) + K1)
	local v = f32(r + f32(f32(r2 * k) * r))
	if neg then return -v end
	return v
end
local function sc1(x)
	local ax = x < 0 and -x or x
	if ax < 0.0001220703125 then return x, f32(1 - f32(f32(ax * ax) * 0.5)) end
	return ssin(x), ssin(f32(ax + HPI))
end
local AV = ffi.new("float[9]")
local avf = angvaddr and angvaddr ~= 0 and ffi.cast("void(*)(float, float, float, float*)", angvaddr)
local function pyv(p, y)
	p, y = f32(p * D2R), f32(y * D2R)
	return ssin(p), ssin(f32(p + HPI)), ssin(y), ssin(f32(y + HPI))
end
if avf then
	function AngleMeta:Forward()
		avf(self.p, self.y, 0, AV)
		return vct(AV[0], AV[1], AV[2])
	end
	function __lemni_fwd_py(p, y)
		avf(p, y, 0, AV)
		return vct(AV[0], AV[1], AV[2])
	end
	function AngleMeta:Right()
		avf(self.p, self.y, self.r, AV)
		return vct(AV[3], AV[4], AV[5])
	end
	function AngleMeta:Up()
		avf(self.p, self.y, self.r, AV)
		return vct(AV[6], AV[7], AV[8])
	end
else
function AngleMeta:Forward()
	local sp, cp, sy, cy = pyv(self.p, self.y)
	return vct(f32(cp * cy), f32(cp * sy), -sp)
end
function __lemni_fwd_py(p, y)
	local sp, cp, sy, cy = pyv(p, y)
	return vct(f32(cp * cy), f32(cp * sy), -sp)
end
function AngleMeta:Right()
	local sp, cp, sy, cy = pyv(self.p, self.y)
	local sr, cr = sc1(f32(self.r * D2R))
	local t = f32(sr * sp)
	return vct(f32(f32(cr * sy) - f32(t * cy)), f32(-f32(cr * cy) - f32(t * sy)), -f32(sr * cp))
end
function AngleMeta:Up()
	local sp, cp, sy, cy = pyv(self.p, self.y)
	local sr, cr = sc1(f32(self.r * D2R))
	local t = f32(cr * sp)
	return vct(f32(f32(t * cy) + f32(sr * sy)), f32(f32(t * sy) - f32(sr * cy)), f32(cr * cp))
end
end
__lemni_svsin = ssin
__lemni_sc1 = sc1
__lemni_d2r = D2R
end
local function normang(a) a = a % 360 if a > 180 then a = a - 360 end return a end
function AngleMeta:Normalize() self.p, self.y, self.r = normang(self.p), normang(self.y), normang(self.r) return self end
function AngleMeta:IsZero() return self.p == 0 and self.y == 0 and self.r == 0 end
function AngleMeta:Zero() self.p, self.y, self.r = 0, 0, 0 end
function AngleMeta:Set(o) self.p, self.y, self.r = o.p, o.y, o.r return self end
function AngleMeta:SetUnpacked(p, y, r) self.p, self.y, self.r = p, y, r end
function AngleMeta:Unpack() return self.p, self.y, self.r end
function AngleMeta:ToTable() return { self.p, self.y, self.r } end
function AngleMeta:Add(o) self.p, self.y, self.r = self.p + o.p, self.y + o.y, self.r + o.r return self end
function AngleMeta:Sub(o) self.p, self.y, self.r = self.p - o.p, self.y - o.y, self.r - o.r return self end
function AngleMeta:Mul(s) s = f32(s) self.p, self.y, self.r = self.p * s, self.y * s, self.r * s return self end
function AngleMeta:Div(s) local r = rcp(s) self.p, self.y, self.r = self.p * r, self.y * r, self.r * r return self end
function AngleMeta:IsEqualTol(o, tol) return abs(self.p - o.p) <= tol and abs(self.y - o.y) <= tol and abs(self.r - o.r) <= tol end
function AngleMeta:SnapTo(component, degrees)
	if degrees == 0 then ErrorNoHalt("The snap degrees must be non-zero.\n") return self end
	if not self[component] then ErrorNoHalt("You must choose a valid component of Angle( p || pitch, y || yaw, r || roll ) to snap such as Angle( 80, 40, 30 ):SnapTo( \"p\", 90 ):SnapTo( \"y\", 45 ):SnapTo( \"r\", 40 ) and yes, you can keep adding snaps.\n") return self end
	self[component] = math.Round(self[component] / degrees) * degrees
	self[component] = math.NormalizeAngle(self[component])
	return self
end
local rotfn = rotaddr and rotaddr ~= 0 and ffi.cast("void(*)(float*)", rotaddr) or nil
local rotbuf = ffi.new("float[7]")
function AngleMeta:RotateAroundAxis(axis, degrees)
	local b = rotbuf
	b[0], b[1], b[2], b[3], b[4], b[5], b[6] = self.p, self.y, self.r, axis.x, axis.y, axis.z, degrees
	rotfn(b)
	self.p, self.y, self.r = b[0], b[1], b[2]
	return self
end

local TYPES = {
	["nil"] = TYPE_NIL or 0, boolean = 1, lightuserdata = 2, number = 3, string = 4, table = 5, ["function"] = 6, userdata = 7, thread = 8,
}

function type(v)
	local t = rawtype(v)
	if t == "cdata" then
		if isvec(v) then return "Vector" end
		if isang(v) then return "Angle" end
		if ismat(v) then return "VMatrix" end
		return "cdata"
	end
	return t
end

function getmetatable(...)
	local v = ...
	if select("#", ...) == 0 then
		local info = debug.getinfo(1, "n")
		error("bad argument #1 to '" .. (info and info.name or "?") .. "' (table expected, got no value)", 2)
	end
	if rawtype(v) == "cdata" then
		if isvec(v) then return VectorMeta end
		if isang(v) then return AngleMeta end
		if ismat(v) then return MatrixMeta end
	end
	return rawgetmetatable(v)
end

local raw_debug_getmetatable = debug.getmetatable
debug.getmetatable = function(...)
	local v = ...
	if select("#", ...) == 0 then
		local info = debug.getinfo(1, "n")
		error("bad argument #1 to '" .. (info and info.name or "?") .. "' (value expected)", 2)
	end
	if rawtype(v) == "cdata" then
		if isvec(v) then return VectorMeta end
		if isang(v) then return AngleMeta end
		if ismat(v) then return MatrixMeta end
	end
	return raw_debug_getmetatable(v)
end

function TypeID(v)
	local t = rawtype(v)
	if t == "cdata" then
		if isvec(v) then return 10 end
		if isang(v) then return 11 end
		if ismat(v) then return 29 end
		return -1
	end
	if t == "userdata" then
		local mt = raw_debug_getmetatable(v)
		if mt and rawtype(mt) == "table" and rawget(mt, "MetaID") then return rawget(mt, "MetaID") end
		return 7
	end
	return TYPES[t] or -1
end

function isvector(v) return isvec(v) end
function isangle(v) return isang(v) end

function LerpVector(f, a, b)
	f = f32(f)
	return vct(a.x + f32(f32(b.x - a.x) * f), a.y + f32(f32(b.y - a.y) * f), a.z + f32(f32(b.z - a.z) * f))
end
local function angquat(a)
	local sc, d2r = __lemni_sc1, __lemni_d2r
	local sy, cy = sc(f32(f32(a.y * d2r) * 0.5))
	local sp, cp = sc(f32(f32(a.p * d2r) * 0.5))
	local sr, cr = sc(f32(f32(a.r * d2r) * 0.5))
	local srcp, crsp = f32(sr * cp), f32(cr * sp)
	local crcp, srsp = f32(cr * cp), f32(sr * sp)
	return f32(f32(srcp * cy) - f32(crsp * sy)), f32(f32(crsp * cy) + f32(srcp * sy)), f32(f32(crcp * sy) - f32(srsp * cy)), f32(f32(crcp * cy) + f32(srsp * sy))
end
local R2D = f32(180 / math.pi)
function LerpAngle(f, a, b)
	f = f32(f)
	local px, py, pz, pw = angquat(a)
	local qx, qy, qz, qw = angquat(b)
	local d0, d1, d2, d3 = f32(px - qx), f32(py - qy), f32(pz - qz), f32(pw - qw)
	local s0, s1, s2, s3 = f32(px + qx), f32(py + qy), f32(pz + qz), f32(pw + qw)
	local da = f32(f32(f32(f32(d0 * d0) + f32(d1 * d1)) + f32(d2 * d2)) + f32(d3 * d3))
	local sa = f32(f32(f32(f32(s0 * s0) + f32(s1 * s1)) + f32(s2 * s2)) + f32(s3 * s3))
	if da > sa then qx, qy, qz, qw = -qx, -qy, -qz, -qw end
	local sp = f32(1 - f)
	local x = f32(f32(sp * px) + f32(f * qx))
	local y = f32(f32(sp * py) + f32(f * qy))
	local z = f32(f32(sp * pz) + f32(f * qz))
	local w = f32(f32(sp * pw) + f32(f * qw))
	local rad = f32(f32(f32(f32(x * x) + f32(y * y)) + f32(z * z)) + f32(w * w))
	if rad ~= 0 then
		local ir = f32(1 / f32(sqrt(rad)))
		x, y, z, w = f32(x * ir), f32(y * ir), f32(z * ir), f32(w * ir)
	end
	local f0 = f32(1 - 2 * y * y - 2 * z * z)
	local f1 = f32(2 * x * y + 2 * w * z)
	local f2 = f32(2 * x * z - 2 * w * y)
	local l0 = f32(f32(f32(2 * x) * y) - f32(f32(2 * w) * z))
	local l1 = f32(f32(1 - f32(f32(2 * x) * x)) - f32(f32(2 * z) * z))
	local l2 = f32(f32(f32(2 * y) * z) + f32(f32(2 * w) * x))
	local u2 = f32(f32(1 - f32(f32(2 * x) * x)) - f32(f32(2 * y) * y))
	local xy = f32(sqrt(f32(f32(f0 * f0) + f32(f1 * f1))))
	if xy > 0.001 then
		return act(f32(f32(atan2(-f2, xy)) * R2D), f32(f32(atan2(f1, f0)) * R2D), f32(f32(atan2(l2, u2)) * R2D))
	end
	return act(f32(f32(atan2(-f2, xy)) * R2D), f32(f32(atan2(-l0, l1)) * R2D), 0)
end
function OrderVectors(a, b)
	if a.x > b.x then a.x, b.x = b.x, a.x end
	if a.y > b.y then a.y, b.y = b.y, a.y end
	if a.z > b.z then a.z, b.z = b.z, a.z end
end

__lemni_isvec = isvec
__lemni_isang = isang
__lemni_vec = V
__lemni_ang = A

function isstring(v) return rawtype(v) == "string" end
function isnumber(v) return rawtype(v) == "number" end
function istable(v) return rawtype(v) == "table" end
function isfunction(v) return rawtype(v) == "function" end
function isbool(v) return rawtype(v) == "boolean" end
function ispanel(v) return false end
function ismatrix(v) return ismat(v) end
local fast_getmetatable = rawgetmetatable
function IsEntity(v)
	if rawtype(v) ~= "userdata" then return false end
	local fm = fast_getmetatable(v)
	if rawtype(fm) == "table" and rawget(fm, "MetaID") == 9 then return true end
	local mt = raw_debug_getmetatable(v)
	return mt ~= nil and rawtype(mt) == "table" and rawget(mt, "MetaID") == 9
end
isentity = IsEntity

local raw_tinsert = table.insert
local rawset, select, error = rawset, select, error
table.insert = function(...)
	local t, a, b = ...
	local n = select("#", ...)
	if rawtype(t) ~= "table" then
		local info = debug.getinfo(1, "n")
		local nm = info and info.name or "?"
		error("bad argument #1 to '" .. nm .. "' (table expected, got " .. (n == 0 and "no value" or type(t)) .. ")", 2)
	end
	if n == 2 then
		local pos = #t + 1
		rawset(t, pos, a)
		return pos
	elseif n == 3 then
		raw_tinsert(t, a, b)
		return a
	end
	error("wrong number of arguments to 'insert'", 2)
end

do
	local IH = {}
	local function run(ev, ...)
		local l = IH[ev]
		if not l then return end
		for i = 1, #l do
			local ok, err = pcall(l[i], ...)
			if not ok and ErrorNoHalt then ErrorNoHalt(tostring(err) .. "\n") end
		end
	end
	function __lemni_ihook_add(ev, fn)
		local l = IH[ev]
		if not l then l = {} IH[ev] = l end
		l[#l + 1] = fn
	end
	__lemni_ihook_run = run
	function __lemni_prun(ev, ...)
		local ok, a, b, c, d, e, f = xpcall(hook.Call, __lemni_errhandler, ev, gmod and gmod.GetGamemode and gmod.GetGamemode() or GAMEMODE, ...)
		if ok then return a, b, c, d, e, f end
	end
	function __lemni_hrun(ev, ...)
		run(ev, ...)
		local ok, a, b, c, d, e, f = xpcall(hook.Call, __lemni_errhandler, ev, gmod and gmod.GetGamemode and gmod.GetGamemode() or GAMEMODE, ...)
		if ok then return a, b, c, d, e, f end
	end
end
do
	local tremove = table.remove
	function table.remove(t, pos)
		if pos == nil and rawtype(t) == "table" then
			local len = #t
			if len ~= 0 then
				local old = t[len]
				t[len] = nil
				return old
			end
			return
		end
		return tremove(t, pos)
	end
end
