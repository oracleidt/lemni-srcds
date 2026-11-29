local FileMeta = FindMetaTable("File")
FileMeta.__index = FileMeta
local writeRaw = file.__WriteRaw
file.__WriteRaw = nil
local spack = string.char
local floor = math.floor

local function u(s, i, n)
	local v = 0
	for k = n, 1, -1 do v = v * 256 + s:byte(i + k - 1) end
	return v
end

function __lemni_file_object(content, mode, writePath, base)
	local f = setmetatable({}, FileMeta)
	rawset(f, "_base", base or 0)
	rawset(f, "_d", content)
	rawset(f, "_p", 0)
	rawset(f, "_m", mode)
	rawset(f, "_w", writePath)
	rawset(f, "_out", {})
	return f
end

function FileMeta:Size() return (self._base or 0) + #self._d + #table.concat(self._out) end
function FileMeta:Tell() return self._p end
function FileMeta:Seek(p) self._p = math.max(0, math.min(p, #self._d)) end
function FileMeta:Skip(n) self:Seek(self._p + n) return self._p end
function FileMeta:EndOfFile() return self._p >= #self._d end
function FileMeta:Read(n)
	n = n or (#self._d - self._p)
	if self._p >= #self._d then return nil end
	local s = self._d:sub(self._p + 1, self._p + n)
	self._p = self._p + #s
	return s
end
function FileMeta:ReadLine()
	if self._p >= #self._d then return nil end
	local e = self._d:find("\n", self._p + 1, true) or #self._d
	local s = self._d:sub(self._p + 1, e)
	self._p = e
	return s
end
function FileMeta:ReadByte() local s = self:Read(1) return s and s:byte() end
function FileMeta:ReadBool() local b = self:ReadByte() return b ~= nil and b ~= 0 end
function FileMeta:ReadUShort() local s = self:Read(2) return s and #s == 2 and u(s, 1, 2) or nil end
function FileMeta:ReadShort() local v = self:ReadUShort() if v and v >= 32768 then v = v - 65536 end return v end
function FileMeta:ReadULong() local s = self:Read(4) return s and #s == 4 and u(s, 1, 4) or nil end
function FileMeta:ReadLong() local v = self:ReadULong() if v and v >= 2147483648 then v = v - 4294967296 end return v end
function FileMeta:ReadUInt64() local s = self:Read(8) return s and #s == 8 and tostring(u(s, 1, 8)) or nil end
function FileMeta:ReadUInt64() local s = self:Read(8) return s and #s == 8 and tostring(u(s, 1, 8)) or nil end
function FileMeta:ReadFloat()
	local s = self:Read(4)
	if not s or #s < 4 then return nil end
	local b = u(s, 1, 4)
	local sign = b >= 2147483648 and -1 or 1
	local exp = floor(b / 8388608) % 256
	local mant = b % 8388608
	if exp == 0 then return sign * mant * 2 ^ -149 end
	if exp == 255 then return mant == 0 and sign * math.huge or 0 / 0 end
	return sign * (1 + mant / 8388608) * 2 ^ (exp - 127)
end
function FileMeta:ReadDouble()
	local s = self:Read(8)
	if not s or #s < 8 then return nil end
	local lo, hi = u(s, 1, 4), u(s, 5, 4)
	local sign = hi >= 2147483648 and -1 or 1
	local exp = floor(hi / 1048576) % 2048
	local mant = (hi % 1048576) * 4294967296 + lo
	if exp == 0 then return sign * mant * 2 ^ -1074 end
	if exp == 2047 then return mant == 0 and sign * math.huge or 0 / 0 end
	return sign * (1 + mant / 4503599627370496) * 2 ^ (exp - 1023)
end

local function put(f, s) local o = f._out o[#o + 1] = s end
local function le(v, n) local t = {} for i = 1, n do t[i] = spack(v % 256) v = floor(v / 256) end return table.concat(t) end
function FileMeta:Write(s) put(self, tostring(s)) end
function FileMeta:WriteByte(v) put(self, spack(floor(v) % 256)) end
function FileMeta:WriteBool(v) put(self, spack(v and 1 or 0)) end
function FileMeta:WriteShort(v) v = floor(v) if v < 0 then v = v + 65536 end put(self, le(v, 2)) end
function FileMeta:WriteUShort(v) put(self, le(floor(v) % 65536, 2)) end
function FileMeta:WriteLong(v) v = floor(v) if v < 0 then v = v + 4294967296 end put(self, le(v, 4)) end
function FileMeta:WriteULong(v) put(self, le(floor(v) % 4294967296, 4)) end
function FileMeta:WriteFloat(v)
	local b
	if v == 0 then b = (1 / v < 0) and 2147483648 or 0
	elseif v ~= v then b = 2143289344
	else
		local sign = v < 0 and 2147483648 or 0
		v = math.abs(v)
		local m, e = math.frexp(v)
		e = e + 126
		if e <= 0 then m = v / 2 ^ -149 e = 0 else m = (m * 2 - 1) * 8388608 end
		if e >= 255 then e = 255 m = 0 end
		b = sign + e * 8388608 + floor(m + 0.5)
	end
	put(self, le(b, 4))
end
function FileMeta:WriteDouble(v)
	local sign = v < 0 and 2147483648 or 0
	v = math.abs(v)
	local hi, lo
	if v == 0 then hi, lo = sign, 0
	else
		local m, e = math.frexp(v)
		e = e + 1022
		m = (m * 2 - 1) * 4503599627370496
		hi = sign + e * 1048576 + floor(m / 4294967296)
		lo = m % 4294967296
	end
	put(self, le(lo, 4) .. le(hi, 4))
end
function FileMeta:Flush()
	if self._w and #self._out > 0 then
		writeRaw(self._w, table.concat(self._out), self._m:find("a", 1, true) ~= nil or self._flushed == true)
		self._out = {}
		self._flushed = true
	end
end
function FileMeta:Close() self:Flush() end
FileMeta.__tostring = function(s) return "File [" .. tostring(s._w or "read") .. "]" end
