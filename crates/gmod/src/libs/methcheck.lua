local metas = __lemni_metas
local argerr = __lemni_argerr
local select, tonumber, rawtype = select, tonumber, __lemni_rawtype
local dgetmt = debug.getmetatable
local isV, isA, isM = isvector, isangle, __lemni_ismatrix
local DMG, EFD = metas.CTakeDamageInfo, metas.CEffectData
local function isD(v) return dgetmt(v) == DMG end
local function isE(v) return dgetmt(v) == EFD end
local isEnt = IsEntity
local function num(v)
	local t = rawtype(v)
	if t == "number" then return v end
	if t == "string" then return tonumber(v) end
end
local Vector, Angle = Vector, Angle


do local f = metas.Vector.Add if f then metas.Vector.Add = function(...)
	local a1, a2 = ...
	if not isV(a1) then argerr(1, "Vector", a1, select("#", ...) >= 1, 2) end
	if not isV(a2) then argerr(2, "Vector", a2, select("#", ...) >= 2, 2) end
	f(...)
end end end

do local f = metas.Vector.Angle if f then metas.Vector.Angle = function(...)
	local a1 = ...
	if not isV(a1) then argerr(1, "Vector", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end

do local f = metas.Vector.AngleEx if f then metas.Vector.AngleEx = function(...)
	local a1, a2 = ...
	if not isV(a1) then argerr(1, "Vector", a1, select("#", ...) >= 1, 2) end
	if not isV(a2) then argerr(2, "Vector", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end

do local f = metas.Vector.Cross if f then metas.Vector.Cross = function(...)
	local a1, a2 = ...
	if not isV(a1) then argerr(1, "Vector", a1, select("#", ...) >= 1, 2) end
	if not isV(a2) then argerr(2, "Vector", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end

do local f = metas.Vector.DistToSqr if f then metas.Vector.DistToSqr = function(...)
	local a1, a2 = ...
	if not isV(a1) then argerr(1, "Vector", a1, select("#", ...) >= 1, 2) end
	if not isV(a2) then argerr(2, "Vector", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end

do local f = metas.Vector.Distance if f then metas.Vector.Distance = function(...)
	local a1, a2 = ...
	if not isV(a1) then argerr(1, "Vector", a1, select("#", ...) >= 1, 2) end
	if not isV(a2) then argerr(2, "Vector", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end

do local f = metas.Vector.Distance2D if f then metas.Vector.Distance2D = function(...)
	local a1, a2 = ...
	if not isV(a1) then argerr(1, "Vector", a1, select("#", ...) >= 1, 2) end
	if not isV(a2) then argerr(2, "Vector", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end

do local f = metas.Vector.Distance2DSqr if f then metas.Vector.Distance2DSqr = function(...)
	local a1, a2 = ...
	if not isV(a1) then argerr(1, "Vector", a1, select("#", ...) >= 1, 2) end
	if not isV(a2) then argerr(2, "Vector", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end

do local f = metas.Vector.Div if f then metas.Vector.Div = function(...)
	local a1, a2 = ...
	if not isV(a1) then argerr(1, "Vector", a1, select("#", ...) >= 1, 2) end
	if not isV(a2) then local n = num(a2) if not n then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n end
	f(a1, a2, select(3, ...))
end end end

do local f = metas.Vector.Dot if f then metas.Vector.Dot = function(...)
	local a1, a2 = ...
	if not isV(a1) then argerr(1, "Vector", a1, select("#", ...) >= 1, 2) end
	if not isV(a2) then argerr(2, "Vector", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end

do local f = metas.Vector.DotProduct if f then metas.Vector.DotProduct = function(...)
	local a1, a2 = ...
	if not isV(a1) then argerr(1, "Vector", a1, select("#", ...) >= 1, 2) end
	if not isV(a2) then argerr(2, "Vector", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end

do local f = metas.Vector.GetNegated if f then metas.Vector.GetNegated = function(...)
	local a1 = ...
	if not isV(a1) then argerr(1, "Vector", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end

do local f = metas.Vector.GetNormal if f then metas.Vector.GetNormal = function(...)
	local a1 = ...
	if not isV(a1) then argerr(1, "Vector", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end

do local f = metas.Vector.GetNormalized if f then metas.Vector.GetNormalized = function(...)
	local a1 = ...
	if not isV(a1) then argerr(1, "Vector", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end

do local f = metas.Vector.IsEqualTol if f then metas.Vector.IsEqualTol = function(...)
	local a1, a2, a3 = ...
	if not isV(a1) then argerr(1, "Vector", a1, select("#", ...) >= 1, 2) end
	if not isV(a2) then argerr(2, "Vector", a2, select("#", ...) >= 2, 2) end
	local n3 = num(a3) if not n3 then argerr(3, "number", a3, select("#", ...) >= 3, 2) end a3 = n3
	return f(a1, a2, a3, select(4, ...))
end end end

do local f = metas.Vector.IsZero if f then metas.Vector.IsZero = function(...)
	local a1 = ...
	if not isV(a1) then argerr(1, "Vector", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end

do local f = metas.Vector.Length if f then metas.Vector.Length = function(...)
	local a1 = ...
	if not isV(a1) then argerr(1, "Vector", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end

do local f = metas.Vector.Length2D if f then metas.Vector.Length2D = function(...)
	local a1 = ...
	if not isV(a1) then argerr(1, "Vector", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end

do local f = metas.Vector.Length2DSqr if f then metas.Vector.Length2DSqr = function(...)
	local a1 = ...
	if not isV(a1) then argerr(1, "Vector", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end

do local f = metas.Vector.LengthSqr if f then metas.Vector.LengthSqr = function(...)
	local a1 = ...
	if not isV(a1) then argerr(1, "Vector", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end

do local f = metas.Vector.Mul if f then metas.Vector.Mul = function(...)
	local a1, a2 = ...
	if not isV(a1) then argerr(1, "Vector", a1, select("#", ...) >= 1, 2) end
	if not isV(a2) then local n = num(a2) if not n then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n end
	f(a1, a2, select(3, ...))
end end end

do local f = metas.Vector.Negate if f then metas.Vector.Negate = function(...)
	local a1 = ...
	if not isV(a1) then argerr(1, "Vector", a1, select("#", ...) >= 1, 2) end
	f(...)
end end end

do local f = metas.Vector.Normalize if f then metas.Vector.Normalize = function(...)
	local a1 = ...
	if not isV(a1) then argerr(1, "Vector", a1, select("#", ...) >= 1, 2) end
	f(...)
end end end

do local f = metas.Vector.Random if f then metas.Vector.Random = function(...)
	local a1 = ...
	if not isV(a1) then argerr(1, "Vector", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end

do local f = metas.Vector.Rotate if f then metas.Vector.Rotate = function(...)
	local a1, a2 = ...
	if not isV(a1) then argerr(1, "Vector", a1, select("#", ...) >= 1, 2) end
	if not isA(a2) then argerr(2, "Angle", a2, select("#", ...) >= 2, 2) end
	f(...)
end end end

do local f = metas.Vector.Set if f then metas.Vector.Set = function(...)
	local a1, a2 = ...
	if not isV(a1) then argerr(1, "Vector", a1, select("#", ...) >= 1, 2) end
	if not isV(a2) then argerr(2, "Vector", a2, select("#", ...) >= 2, 2) end
	f(...)
end end end

do local f = metas.Vector.SetUnpacked if f then metas.Vector.SetUnpacked = function(...)
	local a1, a2, a3, a4 = ...
	if not isV(a1) then argerr(1, "Vector", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	local n3 = num(a3) if not n3 then argerr(3, "number", a3, select("#", ...) >= 3, 2) end a3 = n3
	local n4 = num(a4) if not n4 then argerr(4, "number", a4, select("#", ...) >= 4, 2) end a4 = n4
	f(a1, a2, a3, a4, select(5, ...))
end end end

do local f = metas.Vector.Sub if f then metas.Vector.Sub = function(...)
	local a1, a2 = ...
	if not isV(a1) then argerr(1, "Vector", a1, select("#", ...) >= 1, 2) end
	if not isV(a2) then argerr(2, "Vector", a2, select("#", ...) >= 2, 2) end
	f(...)
end end end

do local f = metas.Vector.ToTable if f then metas.Vector.ToTable = function(...)
	local a1 = ...
	if not isV(a1) then argerr(1, "Vector", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end

do local f = metas.Vector.Unpack if f then metas.Vector.Unpack = function(...)
	local a1 = ...
	if not isV(a1) then argerr(1, "Vector", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end

do local f = metas.Vector.WithinAABox if f then metas.Vector.WithinAABox = function(...)
	local a1, a2, a3 = ...
	if not isV(a1) then argerr(1, "Vector", a1, select("#", ...) >= 1, 2) end
	if not isV(a2) then argerr(2, "Vector", a2, select("#", ...) >= 2, 2) end
	if not isV(a3) then argerr(3, "Vector", a3, select("#", ...) >= 3, 2) end
	return f(...)
end end end

do local f = metas.Vector.Zero if f then metas.Vector.Zero = function(...)
	local a1 = ...
	if not isV(a1) then argerr(1, "Vector", a1, select("#", ...) >= 1, 2) end
	f(...)
end end end

do local f = metas.Vector.__add if f then metas.Vector.__add = function(...)
	local a1, a2 = ...
	if not isV(a1) then argerr(1, "Vector", a1, select("#", ...) >= 1, 2, "__add") end
	if not isV(a2) then argerr(2, "Vector", a2, select("#", ...) >= 2, 2, "__add") end
	return f(...)
end end end

do local f = metas.Vector.__eq if f then metas.Vector.__eq = function(...)
	local a1, a2 = ...
	if not isV(a1) then argerr(1, "Vector", a1, select("#", ...) >= 1, 2, "__eq") end
	if not isV(a2) then argerr(2, "Vector", a2, select("#", ...) >= 2, 2, "__eq") end
	return f(...)
end end end

do local f = metas.Vector.__sub if f then metas.Vector.__sub = function(...)
	local a1, a2 = ...
	if not isV(a1) then argerr(1, "Vector", a1, select("#", ...) >= 1, 2, "__sub") end
	if not isV(a2) then argerr(2, "Vector", a2, select("#", ...) >= 2, 2, "__sub") end
	return f(...)
end end end

do local f = metas.Vector.__tostring if f then metas.Vector.__tostring = function(...)
	local a1 = ...
	if not isV(a1) then argerr(1, "Vector", a1, select("#", ...) >= 1, 2, "__tostring") end
	return f(...)
end end end

do local f = metas.Vector.__unm if f then metas.Vector.__unm = function(...)
	local a1 = ...
	if not isV(a1) then argerr(1, "Vector", a1, select("#", ...) >= 1, 2, "__unm") end
	return f(...)
end end end

do local f = metas.Angle.Add if f then metas.Angle.Add = function(...)
	local a1, a2 = ...
	if not isA(a1) then argerr(1, "Angle", a1, select("#", ...) >= 1, 2) end
	if not isA(a2) then argerr(2, "Angle", a2, select("#", ...) >= 2, 2) end
	f(...)
end end end

do local f = metas.Angle.Div if f then metas.Angle.Div = function(...)
	local a1, a2 = ...
	if not isA(a1) then argerr(1, "Angle", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	f(a1, a2, select(3, ...))
end end end

do local f = metas.Angle.Forward if f then metas.Angle.Forward = function(...)
	local a1 = ...
	if not isA(a1) then argerr(1, "Angle", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end

do local f = metas.Angle.IsEqualTol if f then metas.Angle.IsEqualTol = function(...)
	local a1, a2, a3 = ...
	if not isA(a1) then argerr(1, "Angle", a1, select("#", ...) >= 1, 2) end
	if not isA(a2) then argerr(2, "Angle", a2, select("#", ...) >= 2, 2) end
	local n3 = num(a3) if not n3 then argerr(3, "number", a3, select("#", ...) >= 3, 2) end a3 = n3
	return f(a1, a2, a3, select(4, ...))
end end end

do local f = metas.Angle.IsZero if f then metas.Angle.IsZero = function(...)
	local a1 = ...
	if not isA(a1) then argerr(1, "Angle", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end

do local f = metas.Angle.Mul if f then metas.Angle.Mul = function(...)
	local a1, a2 = ...
	if not isA(a1) then argerr(1, "Angle", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	f(a1, a2, select(3, ...))
end end end

do local f = metas.Angle.Normalize if f then metas.Angle.Normalize = function(...)
	local a1 = ...
	if not isA(a1) then argerr(1, "Angle", a1, select("#", ...) >= 1, 2) end
	f(...)
end end end

do local f = metas.Angle.Random if f then metas.Angle.Random = function(...)
	local a1 = ...
	if not isA(a1) then argerr(1, "Angle", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end

do local f = metas.Angle.Right if f then metas.Angle.Right = function(...)
	local a1 = ...
	if not isA(a1) then argerr(1, "Angle", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end

do local f = metas.Angle.RotateAroundAxis if f then metas.Angle.RotateAroundAxis = function(...)
	local a1, a2, a3 = ...
	if not isA(a1) then argerr(1, "Angle", a1, select("#", ...) >= 1, 2) end
	if not isV(a2) then argerr(2, "Vector", a2, select("#", ...) >= 2, 2) end
	local n3 = num(a3) if not n3 then argerr(3, "number", a3, select("#", ...) >= 3, 2) end a3 = n3
	f(a1, a2, a3, select(4, ...))
end end end

do local f = metas.Angle.Set if f then metas.Angle.Set = function(...)
	local a1, a2 = ...
	if not isA(a1) then argerr(1, "Angle", a1, select("#", ...) >= 1, 2) end
	if not isA(a2) then argerr(2, "Angle", a2, select("#", ...) >= 2, 2) end
	f(...)
end end end

do local f = metas.Angle.SetUnpacked if f then metas.Angle.SetUnpacked = function(...)
	local a1, a2, a3, a4 = ...
	if not isA(a1) then argerr(1, "Angle", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	local n3 = num(a3) if not n3 then argerr(3, "number", a3, select("#", ...) >= 3, 2) end a3 = n3
	local n4 = num(a4) if not n4 then argerr(4, "number", a4, select("#", ...) >= 4, 2) end a4 = n4
	f(a1, a2, a3, a4, select(5, ...))
end end end

do local f = metas.Angle.Sub if f then metas.Angle.Sub = function(...)
	local a1, a2 = ...
	if not isA(a1) then argerr(1, "Angle", a1, select("#", ...) >= 1, 2) end
	if not isA(a2) then argerr(2, "Angle", a2, select("#", ...) >= 2, 2) end
	f(...)
end end end

do local f = metas.Angle.ToTable if f then metas.Angle.ToTable = function(...)
	local a1 = ...
	if not isA(a1) then argerr(1, "Angle", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end

do local f = metas.Angle.Unpack if f then metas.Angle.Unpack = function(...)
	local a1 = ...
	if not isA(a1) then argerr(1, "Angle", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end

do local f = metas.Angle.Up if f then metas.Angle.Up = function(...)
	local a1 = ...
	if not isA(a1) then argerr(1, "Angle", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end

do local f = metas.Angle.Zero if f then metas.Angle.Zero = function(...)
	local a1 = ...
	if not isA(a1) then argerr(1, "Angle", a1, select("#", ...) >= 1, 2) end
	f(...)
end end end

do local f = metas.Angle.__add if f then metas.Angle.__add = function(...)
	local a1, a2 = ...
	if not isA(a1) then argerr(1, "Angle", a1, select("#", ...) >= 1, 2, "__add") end
	if not isA(a2) then argerr(2, "Angle", a2, select("#", ...) >= 2, 2, "__add") end
	return f(...)
end end end

do local f = metas.Angle.__eq if f then metas.Angle.__eq = function(...)
	local a1, a2 = ...
	if not isA(a1) then argerr(1, "Angle", a1, select("#", ...) >= 1, 2, "__eq") end
	if not isA(a2) then argerr(2, "Angle", a2, select("#", ...) >= 2, 2, "__eq") end
	return f(...)
end end end

do local f = metas.Angle.__sub if f then metas.Angle.__sub = function(...)
	local a1, a2 = ...
	if not isA(a1) then argerr(1, "Angle", a1, select("#", ...) >= 1, 2, "__sub") end
	if not isA(a2) then argerr(2, "Angle", a2, select("#", ...) >= 2, 2, "__sub") end
	return f(...)
end end end

do local f = metas.Angle.__tostring if f then metas.Angle.__tostring = function(...)
	local a1 = ...
	if not isA(a1) then argerr(1, "Angle", a1, select("#", ...) >= 1, 2, "__tostring") end
	return f(...)
end end end

do local f = metas.Angle.__unm if f then metas.Angle.__unm = function(...)
	local a1 = ...
	if not isA(a1) then argerr(1, "Angle", a1, select("#", ...) >= 1, 2, "__unm") end
	return f(...)
end end end

do local f = metas.VMatrix.Add if f then metas.VMatrix.Add = function(...)
	local a1, a2 = ...
	if not isM(a1) then argerr(1, "VMatrix", a1, select("#", ...) >= 1, 2) end
	if not isM(a2) then argerr(2, "VMatrix", a2, select("#", ...) >= 2, 2) end
	f(...)
end end end

do local f = metas.VMatrix.GetAngles if f then metas.VMatrix.GetAngles = function(...)
	local a1 = ...
	if not isM(a1) then argerr(1, "VMatrix", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end

do local f = metas.VMatrix.GetField if f then metas.VMatrix.GetField = function(...)
	local a1, a2, a3 = ...
	if not isM(a1) then argerr(1, "VMatrix", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	local n3 = num(a3) if not n3 then argerr(3, "number", a3, select("#", ...) >= 3, 2) end a3 = n3
	return f(a1, a2, a3, select(4, ...))
end end end

do local f = metas.VMatrix.GetForward if f then metas.VMatrix.GetForward = function(...)
	local a1 = ...
	if not isM(a1) then argerr(1, "VMatrix", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end

do local f = metas.VMatrix.GetInverse if f then metas.VMatrix.GetInverse = function(...)
	local a1 = ...
	if not isM(a1) then argerr(1, "VMatrix", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end

do local f = metas.VMatrix.GetInverseTR if f then metas.VMatrix.GetInverseTR = function(...)
	local a1 = ...
	if not isM(a1) then argerr(1, "VMatrix", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end

do local f = metas.VMatrix.GetRight if f then metas.VMatrix.GetRight = function(...)
	local a1 = ...
	if not isM(a1) then argerr(1, "VMatrix", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end

do local f = metas.VMatrix.GetScale if f then metas.VMatrix.GetScale = function(...)
	local a1 = ...
	if not isM(a1) then argerr(1, "VMatrix", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end

do local f = metas.VMatrix.GetTranslation if f then metas.VMatrix.GetTranslation = function(...)
	local a1 = ...
	if not isM(a1) then argerr(1, "VMatrix", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end

do local f = metas.VMatrix.GetTransposed if f then metas.VMatrix.GetTransposed = function(...)
	local a1 = ...
	if not isM(a1) then argerr(1, "VMatrix", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end

do local f = metas.VMatrix.GetUp if f then metas.VMatrix.GetUp = function(...)
	local a1 = ...
	if not isM(a1) then argerr(1, "VMatrix", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end

do local f = metas.VMatrix.Identity if f then metas.VMatrix.Identity = function(...)
	local a1 = ...
	if not isM(a1) then argerr(1, "VMatrix", a1, select("#", ...) >= 1, 2) end
	f(...)
end end end

do local f = metas.VMatrix.Invert if f then metas.VMatrix.Invert = function(...)
	local a1 = ...
	if not isM(a1) then argerr(1, "VMatrix", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end

do local f = metas.VMatrix.InvertTR if f then metas.VMatrix.InvertTR = function(...)
	local a1 = ...
	if not isM(a1) then argerr(1, "VMatrix", a1, select("#", ...) >= 1, 2) end
	f(...)
end end end

do local f = metas.VMatrix.InvertTR2 if f then metas.VMatrix.InvertTR2 = function(...)
	local a1 = ...
	if not isM(a1) then argerr(1, "VMatrix", a1, select("#", ...) >= 1, 2) end
	f(...)
end end end

do local f = metas.VMatrix.IsIdentity if f then metas.VMatrix.IsIdentity = function(...)
	local a1 = ...
	if not isM(a1) then argerr(1, "VMatrix", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end

do local f = metas.VMatrix.IsRotationMatrix if f then metas.VMatrix.IsRotationMatrix = function(...)
	local a1 = ...
	if not isM(a1) then argerr(1, "VMatrix", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end

do local f = metas.VMatrix.IsZero if f then metas.VMatrix.IsZero = function(...)
	local a1 = ...
	if not isM(a1) then argerr(1, "VMatrix", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end

do local f = metas.VMatrix.Mul if f then metas.VMatrix.Mul = function(...)
	local a1, a2 = ...
	if not isM(a1) then argerr(1, "VMatrix", a1, select("#", ...) >= 1, 2) end
	if not isM(a2) then argerr(2, "VMatrix", a2, select("#", ...) >= 2, 2) end
	f(...)
end end end

do local f = metas.VMatrix.Rotate if f then metas.VMatrix.Rotate = function(...)
	local a1, a2 = ...
	if not isM(a1) then argerr(1, "VMatrix", a1, select("#", ...) >= 1, 2) end
	if not isA(a2) then argerr(2, "Angle", a2, select("#", ...) >= 2, 2) end
	f(...)
end end end

do local f = metas.VMatrix.Scale if f then metas.VMatrix.Scale = function(...)
	local a1, a2 = ...
	if not isM(a1) then argerr(1, "VMatrix", a1, select("#", ...) >= 1, 2) end
	if not isV(a2) then argerr(2, "Vector", a2, select("#", ...) >= 2, 2) end
	f(...)
end end end

do local f = metas.VMatrix.ScaleTranslation if f then metas.VMatrix.ScaleTranslation = function(...)
	local a1, a2 = ...
	if not isM(a1) then argerr(1, "VMatrix", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	f(a1, a2, select(3, ...))
end end end

do local f = metas.VMatrix.Set if f then metas.VMatrix.Set = function(...)
	local a1, a2 = ...
	if not isM(a1) then argerr(1, "VMatrix", a1, select("#", ...) >= 1, 2) end
	if not isM(a2) then argerr(2, "VMatrix", a2, select("#", ...) >= 2, 2) end
	f(...)
end end end

do local f = metas.VMatrix.SetAngles if f then metas.VMatrix.SetAngles = function(...)
	local a1, a2 = ...
	if not isM(a1) then argerr(1, "VMatrix", a1, select("#", ...) >= 1, 2) end
	if not isA(a2) then argerr(2, "Angle", a2, select("#", ...) >= 2, 2) end
	f(...)
end end end

do local f = metas.VMatrix.SetField if f then metas.VMatrix.SetField = function(...)
	local a1, a2, a3, a4 = ...
	if not isM(a1) then argerr(1, "VMatrix", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	local n3 = num(a3) if not n3 then argerr(3, "number", a3, select("#", ...) >= 3, 2) end a3 = n3
	local n4 = num(a4) if not n4 then argerr(4, "number", a4, select("#", ...) >= 4, 2) end a4 = n4
	f(a1, a2, a3, a4, select(5, ...))
end end end

do local f = metas.VMatrix.SetForward if f then metas.VMatrix.SetForward = function(...)
	local a1, a2 = ...
	if not isM(a1) then argerr(1, "VMatrix", a1, select("#", ...) >= 1, 2) end
	if not isV(a2) then argerr(2, "Vector", a2, select("#", ...) >= 2, 2) end
	f(...)
end end end

do local f = metas.VMatrix.SetRight if f then metas.VMatrix.SetRight = function(...)
	local a1, a2 = ...
	if not isM(a1) then argerr(1, "VMatrix", a1, select("#", ...) >= 1, 2) end
	if not isV(a2) then argerr(2, "Vector", a2, select("#", ...) >= 2, 2) end
	f(...)
end end end

do local f = metas.VMatrix.SetScale if f then metas.VMatrix.SetScale = function(...)
	local a1, a2 = ...
	if not isM(a1) then argerr(1, "VMatrix", a1, select("#", ...) >= 1, 2) end
	if not isV(a2) then argerr(2, "Vector", a2, select("#", ...) >= 2, 2) end
	f(...)
end end end

do local f = metas.VMatrix.SetTranslation if f then metas.VMatrix.SetTranslation = function(...)
	local a1, a2 = ...
	if not isM(a1) then argerr(1, "VMatrix", a1, select("#", ...) >= 1, 2) end
	if not isV(a2) then argerr(2, "Vector", a2, select("#", ...) >= 2, 2) end
	f(...)
end end end

do local f = metas.VMatrix.SetUnpacked if f then metas.VMatrix.SetUnpacked = function(...)
	local a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17 = ...
	if not isM(a1) then argerr(1, "VMatrix", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	local n3 = num(a3) if not n3 then argerr(3, "number", a3, select("#", ...) >= 3, 2) end a3 = n3
	local n4 = num(a4) if not n4 then argerr(4, "number", a4, select("#", ...) >= 4, 2) end a4 = n4
	local n5 = num(a5) if not n5 then argerr(5, "number", a5, select("#", ...) >= 5, 2) end a5 = n5
	local n6 = num(a6) if not n6 then argerr(6, "number", a6, select("#", ...) >= 6, 2) end a6 = n6
	local n7 = num(a7) if not n7 then argerr(7, "number", a7, select("#", ...) >= 7, 2) end a7 = n7
	local n8 = num(a8) if not n8 then argerr(8, "number", a8, select("#", ...) >= 8, 2) end a8 = n8
	local n9 = num(a9) if not n9 then argerr(9, "number", a9, select("#", ...) >= 9, 2) end a9 = n9
	local n10 = num(a10) if not n10 then argerr(10, "number", a10, select("#", ...) >= 10, 2) end a10 = n10
	local n11 = num(a11) if not n11 then argerr(11, "number", a11, select("#", ...) >= 11, 2) end a11 = n11
	local n12 = num(a12) if not n12 then argerr(12, "number", a12, select("#", ...) >= 12, 2) end a12 = n12
	local n13 = num(a13) if not n13 then argerr(13, "number", a13, select("#", ...) >= 13, 2) end a13 = n13
	local n14 = num(a14) if not n14 then argerr(14, "number", a14, select("#", ...) >= 14, 2) end a14 = n14
	local n15 = num(a15) if not n15 then argerr(15, "number", a15, select("#", ...) >= 15, 2) end a15 = n15
	local n16 = num(a16) if not n16 then argerr(16, "number", a16, select("#", ...) >= 16, 2) end a16 = n16
	local n17 = num(a17) if not n17 then argerr(17, "number", a17, select("#", ...) >= 17, 2) end a17 = n17
	return f(a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, select(18, ...))
end end end

do local f = metas.VMatrix.SetUp if f then metas.VMatrix.SetUp = function(...)
	local a1, a2 = ...
	if not isM(a1) then argerr(1, "VMatrix", a1, select("#", ...) >= 1, 2) end
	if not isV(a2) then argerr(2, "Vector", a2, select("#", ...) >= 2, 2) end
	f(...)
end end end

do local f = metas.VMatrix.Sub if f then metas.VMatrix.Sub = function(...)
	local a1, a2 = ...
	if not isM(a1) then argerr(1, "VMatrix", a1, select("#", ...) >= 1, 2) end
	if not isM(a2) then argerr(2, "VMatrix", a2, select("#", ...) >= 2, 2) end
	f(...)
end end end

do local f = metas.VMatrix.ToTable if f then metas.VMatrix.ToTable = function(...)
	local a1 = ...
	if not isM(a1) then argerr(1, "VMatrix", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end

do local f = metas.VMatrix.Translate if f then metas.VMatrix.Translate = function(...)
	local a1, a2 = ...
	if not isM(a1) then argerr(1, "VMatrix", a1, select("#", ...) >= 1, 2) end
	if not isV(a2) then argerr(2, "Vector", a2, select("#", ...) >= 2, 2) end
	f(...)
end end end

do local f = metas.VMatrix.Unpack if f then metas.VMatrix.Unpack = function(...)
	local a1 = ...
	if not isM(a1) then argerr(1, "VMatrix", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end

do local f = metas.VMatrix.Zero if f then metas.VMatrix.Zero = function(...)
	local a1 = ...
	if not isM(a1) then argerr(1, "VMatrix", a1, select("#", ...) >= 1, 2) end
	f(...)
end end end

do local f = metas.VMatrix.__add if f then metas.VMatrix.__add = function(...)
	local a1, a2 = ...
	if not isM(a1) then argerr(1, "VMatrix", a1, select("#", ...) >= 1, 2, "__add") end
	if not isM(a2) then argerr(2, "VMatrix", a2, select("#", ...) >= 2, 2, "__add") end
	return f(...)
end end end

do local f = metas.VMatrix.__eq if f then metas.VMatrix.__eq = function(...)
	local a1, a2 = ...
	if not isM(a1) then argerr(1, "VMatrix", a1, select("#", ...) >= 1, 2, "__eq") end
	if not isM(a2) then argerr(2, "VMatrix", a2, select("#", ...) >= 2, 2, "__eq") end
	return f(...)
end end end

do local f = metas.VMatrix.__sub if f then metas.VMatrix.__sub = function(...)
	local a1, a2 = ...
	if not isM(a1) then argerr(1, "VMatrix", a1, select("#", ...) >= 1, 2, "__sub") end
	if not isM(a2) then argerr(2, "VMatrix", a2, select("#", ...) >= 2, 2, "__sub") end
	return f(...)
end end end

do local f = metas.VMatrix.__tostring if f then metas.VMatrix.__tostring = function(...)
	local a1 = ...
	if not isM(a1) then argerr(1, "VMatrix", a1, select("#", ...) >= 1, 2, "__tostring") end
	return f(...)
end end end

do local f = metas.VMatrix.__unm if f then metas.VMatrix.__unm = function(...)
	local a1 = ...
	if not isM(a1) then argerr(1, "VMatrix", a1, select("#", ...) >= 1, 2, "__unm") end
	return f(...)
end end end

do local f = metas.CTakeDamageInfo.AddDamage if f then metas.CTakeDamageInfo.AddDamage = function(...)
	local a1, a2 = ...
	if not isD(a1) then argerr(1, "CTakeDamageInfo", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	f(a1, a2, select(3, ...))
end end end

do local f = metas.CTakeDamageInfo.GetAmmoType if f then metas.CTakeDamageInfo.GetAmmoType = function(...)
	local a1 = ...
	if not isD(a1) then argerr(1, "CTakeDamageInfo", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end

do local f = metas.CTakeDamageInfo.GetAttacker if f then metas.CTakeDamageInfo.GetAttacker = function(...)
	local a1 = ...
	if not isD(a1) then argerr(1, "CTakeDamageInfo", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end

do local f = metas.CTakeDamageInfo.GetBaseDamage if f then metas.CTakeDamageInfo.GetBaseDamage = function(...)
	local a1 = ...
	if not isD(a1) then argerr(1, "CTakeDamageInfo", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end

do local f = metas.CTakeDamageInfo.GetDamage if f then metas.CTakeDamageInfo.GetDamage = function(...)
	local a1 = ...
	if not isD(a1) then argerr(1, "CTakeDamageInfo", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end

do local f = metas.CTakeDamageInfo.GetDamageBonus if f then metas.CTakeDamageInfo.GetDamageBonus = function(...)
	local a1 = ...
	if not isD(a1) then argerr(1, "CTakeDamageInfo", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end

do local f = metas.CTakeDamageInfo.GetDamageCustom if f then metas.CTakeDamageInfo.GetDamageCustom = function(...)
	local a1 = ...
	if not isD(a1) then argerr(1, "CTakeDamageInfo", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end

do local f = metas.CTakeDamageInfo.GetDamageForce if f then metas.CTakeDamageInfo.GetDamageForce = function(...)
	local a1 = ...
	if not isD(a1) then argerr(1, "CTakeDamageInfo", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end

do local f = metas.CTakeDamageInfo.GetDamagePosition if f then metas.CTakeDamageInfo.GetDamagePosition = function(...)
	local a1 = ...
	if not isD(a1) then argerr(1, "CTakeDamageInfo", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end

do local f = metas.CTakeDamageInfo.GetDamageType if f then metas.CTakeDamageInfo.GetDamageType = function(...)
	local a1 = ...
	if not isD(a1) then argerr(1, "CTakeDamageInfo", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end

do local f = metas.CTakeDamageInfo.GetInflictor if f then metas.CTakeDamageInfo.GetInflictor = function(...)
	local a1 = ...
	if not isD(a1) then argerr(1, "CTakeDamageInfo", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end

do local f = metas.CTakeDamageInfo.GetMaxDamage if f then metas.CTakeDamageInfo.GetMaxDamage = function(...)
	local a1 = ...
	if not isD(a1) then argerr(1, "CTakeDamageInfo", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end

do local f = metas.CTakeDamageInfo.GetReportedPosition if f then metas.CTakeDamageInfo.GetReportedPosition = function(...)
	local a1 = ...
	if not isD(a1) then argerr(1, "CTakeDamageInfo", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end

do local f = metas.CTakeDamageInfo.GetWeapon if f then metas.CTakeDamageInfo.GetWeapon = function(...)
	local a1 = ...
	if not isD(a1) then argerr(1, "CTakeDamageInfo", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end

do local f = metas.CTakeDamageInfo.IsBulletDamage if f then metas.CTakeDamageInfo.IsBulletDamage = function(...)
	local a1 = ...
	if not isD(a1) then argerr(1, "CTakeDamageInfo", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end

do local f = metas.CTakeDamageInfo.IsDamageType if f then metas.CTakeDamageInfo.IsDamageType = function(...)
	local a1, a2 = ...
	if not isD(a1) then argerr(1, "CTakeDamageInfo", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end

do local f = metas.CTakeDamageInfo.IsExplosionDamage if f then metas.CTakeDamageInfo.IsExplosionDamage = function(...)
	local a1 = ...
	if not isD(a1) then argerr(1, "CTakeDamageInfo", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end

do local f = metas.CTakeDamageInfo.IsFallDamage if f then metas.CTakeDamageInfo.IsFallDamage = function(...)
	local a1 = ...
	if not isD(a1) then argerr(1, "CTakeDamageInfo", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end

do local f = metas.CTakeDamageInfo.IsValid if f then metas.CTakeDamageInfo.IsValid = function(...)
	local a1 = ...
	if not isD(a1) then argerr(1, "CTakeDamageInfo", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end

do local f = metas.CTakeDamageInfo.ScaleDamage if f then metas.CTakeDamageInfo.ScaleDamage = function(...)
	local a1, a2 = ...
	if not isD(a1) then argerr(1, "CTakeDamageInfo", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	f(a1, a2, select(3, ...))
end end end

do local f = metas.CTakeDamageInfo.SetAmmoType if f then metas.CTakeDamageInfo.SetAmmoType = function(...)
	local a1, a2 = ...
	if not isD(a1) then argerr(1, "CTakeDamageInfo", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	f(a1, a2, select(3, ...))
end end end

do local f = metas.CTakeDamageInfo.SetAttacker if f then metas.CTakeDamageInfo.SetAttacker = function(...)
	local a1, a2 = ...
	if not isD(a1) then argerr(1, "CTakeDamageInfo", a1, select("#", ...) >= 1, 2) end
	if not isEnt(a2) then argerr(2, "Entity", a2, select("#", ...) >= 2, 2) end
	f(...)
end end end

do local f = metas.CTakeDamageInfo.SetBaseDamage if f then metas.CTakeDamageInfo.SetBaseDamage = function(...)
	local a1, a2 = ...
	if not isD(a1) then argerr(1, "CTakeDamageInfo", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	f(a1, a2, select(3, ...))
end end end

do local f = metas.CTakeDamageInfo.SetDamage if f then metas.CTakeDamageInfo.SetDamage = function(...)
	local a1, a2 = ...
	if not isD(a1) then argerr(1, "CTakeDamageInfo", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	f(a1, a2, select(3, ...))
end end end

do local f = metas.CTakeDamageInfo.SetDamageBonus if f then metas.CTakeDamageInfo.SetDamageBonus = function(...)
	local a1, a2 = ...
	if not isD(a1) then argerr(1, "CTakeDamageInfo", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	f(a1, a2, select(3, ...))
end end end

do local f = metas.CTakeDamageInfo.SetDamageCustom if f then metas.CTakeDamageInfo.SetDamageCustom = function(...)
	local a1, a2 = ...
	if not isD(a1) then argerr(1, "CTakeDamageInfo", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	f(a1, a2, select(3, ...))
end end end

do local f = metas.CTakeDamageInfo.SetDamageForce if f then metas.CTakeDamageInfo.SetDamageForce = function(...)
	local a1, a2 = ...
	if not isD(a1) then argerr(1, "CTakeDamageInfo", a1, select("#", ...) >= 1, 2) end
	if not isV(a2) then argerr(2, "Vector", a2, select("#", ...) >= 2, 2) end
	f(...)
end end end

do local f = metas.CTakeDamageInfo.SetDamagePosition if f then metas.CTakeDamageInfo.SetDamagePosition = function(...)
	local a1, a2 = ...
	if not isD(a1) then argerr(1, "CTakeDamageInfo", a1, select("#", ...) >= 1, 2) end
	if not isV(a2) then argerr(2, "Vector", a2, select("#", ...) >= 2, 2) end
	f(...)
end end end

do local f = metas.CTakeDamageInfo.SetDamageType if f then metas.CTakeDamageInfo.SetDamageType = function(...)
	local a1, a2 = ...
	if not isD(a1) then argerr(1, "CTakeDamageInfo", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	f(a1, a2, select(3, ...))
end end end

do local f = metas.CTakeDamageInfo.SetInflictor if f then metas.CTakeDamageInfo.SetInflictor = function(...)
	local a1, a2 = ...
	if not isD(a1) then argerr(1, "CTakeDamageInfo", a1, select("#", ...) >= 1, 2) end
	if not isEnt(a2) then argerr(2, "Entity", a2, select("#", ...) >= 2, 2) end
	f(...)
end end end

do local f = metas.CTakeDamageInfo.SetMaxDamage if f then metas.CTakeDamageInfo.SetMaxDamage = function(...)
	local a1, a2 = ...
	if not isD(a1) then argerr(1, "CTakeDamageInfo", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	f(a1, a2, select(3, ...))
end end end

do local f = metas.CTakeDamageInfo.SetReportedPosition if f then metas.CTakeDamageInfo.SetReportedPosition = function(...)
	local a1, a2 = ...
	if not isD(a1) then argerr(1, "CTakeDamageInfo", a1, select("#", ...) >= 1, 2) end
	if not isV(a2) then argerr(2, "Vector", a2, select("#", ...) >= 2, 2) end
	f(...)
end end end

do local f = metas.CTakeDamageInfo.SetWeapon if f then metas.CTakeDamageInfo.SetWeapon = function(...)
	local a1, a2 = ...
	if not isD(a1) then argerr(1, "CTakeDamageInfo", a1, select("#", ...) >= 1, 2) end
	if not isEnt(a2) then argerr(2, "Entity", a2, select("#", ...) >= 2, 2) end
	f(...)
end end end

do local f = metas.CTakeDamageInfo.SubtractDamage if f then metas.CTakeDamageInfo.SubtractDamage = function(...)
	local a1, a2 = ...
	if not isD(a1) then argerr(1, "CTakeDamageInfo", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	f(a1, a2, select(3, ...))
end end end

do local f = metas.CTakeDamageInfo.__tostring if f then metas.CTakeDamageInfo.__tostring = function(...)
	local a1 = ...
	if not isD(a1) then argerr(1, "CTakeDamageInfo", a1, select("#", ...) >= 1, 2, "__tostring") end
	return f(...)
end end end

do local f = metas.CEffectData.GetAngles if f then metas.CEffectData.GetAngles = function(...)
	local a1 = ...
	if not isE(a1) then argerr(1, "CEffectData", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end

do local f = metas.CEffectData.GetAttachment if f then metas.CEffectData.GetAttachment = function(...)
	local a1 = ...
	if not isE(a1) then argerr(1, "CEffectData", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end

do local f = metas.CEffectData.GetColor if f then metas.CEffectData.GetColor = function(...)
	local a1 = ...
	if not isE(a1) then argerr(1, "CEffectData", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end

do local f = metas.CEffectData.GetDamageType if f then metas.CEffectData.GetDamageType = function(...)
	local a1 = ...
	if not isE(a1) then argerr(1, "CEffectData", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end

do local f = metas.CEffectData.GetEntIndex if f then metas.CEffectData.GetEntIndex = function(...)
	local a1 = ...
	if not isE(a1) then argerr(1, "CEffectData", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end

do local f = metas.CEffectData.GetEntity if f then metas.CEffectData.GetEntity = function(...)
	local a1 = ...
	if not isE(a1) then argerr(1, "CEffectData", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end

do local f = metas.CEffectData.GetFlags if f then metas.CEffectData.GetFlags = function(...)
	local a1 = ...
	if not isE(a1) then argerr(1, "CEffectData", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end

do local f = metas.CEffectData.GetHitBox if f then metas.CEffectData.GetHitBox = function(...)
	local a1 = ...
	if not isE(a1) then argerr(1, "CEffectData", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end

do local f = metas.CEffectData.GetMagnitude if f then metas.CEffectData.GetMagnitude = function(...)
	local a1 = ...
	if not isE(a1) then argerr(1, "CEffectData", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end

do local f = metas.CEffectData.GetMaterialIndex if f then metas.CEffectData.GetMaterialIndex = function(...)
	local a1 = ...
	if not isE(a1) then argerr(1, "CEffectData", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end

do local f = metas.CEffectData.GetNormal if f then metas.CEffectData.GetNormal = function(...)
	local a1 = ...
	if not isE(a1) then argerr(1, "CEffectData", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end

do local f = metas.CEffectData.GetOrigin if f then metas.CEffectData.GetOrigin = function(...)
	local a1 = ...
	if not isE(a1) then argerr(1, "CEffectData", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end

do local f = metas.CEffectData.GetRadius if f then metas.CEffectData.GetRadius = function(...)
	local a1 = ...
	if not isE(a1) then argerr(1, "CEffectData", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end

do local f = metas.CEffectData.GetScale if f then metas.CEffectData.GetScale = function(...)
	local a1 = ...
	if not isE(a1) then argerr(1, "CEffectData", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end

do local f = metas.CEffectData.GetStart if f then metas.CEffectData.GetStart = function(...)
	local a1 = ...
	if not isE(a1) then argerr(1, "CEffectData", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end

do local f = metas.CEffectData.GetSurfaceProp if f then metas.CEffectData.GetSurfaceProp = function(...)
	local a1 = ...
	if not isE(a1) then argerr(1, "CEffectData", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end

do local f = metas.CEffectData.IsValid if f then metas.CEffectData.IsValid = function(...)
	local a1 = ...
	if not isE(a1) then argerr(1, "CEffectData", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end

do local f = metas.CEffectData.SetAngles if f then metas.CEffectData.SetAngles = function(...)
	local a1, a2 = ...
	if not isE(a1) then argerr(1, "CEffectData", a1, select("#", ...) >= 1, 2) end
	if not isA(a2) then argerr(2, "Angle", a2, select("#", ...) >= 2, 2) end
	f(...)
end end end

do local f = metas.CEffectData.SetAttachment if f then metas.CEffectData.SetAttachment = function(...)
	local a1, a2 = ...
	if not isE(a1) then argerr(1, "CEffectData", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	f(a1, a2, select(3, ...))
end end end

do local f = metas.CEffectData.SetColor if f then metas.CEffectData.SetColor = function(...)
	local a1, a2 = ...
	if not isE(a1) then argerr(1, "CEffectData", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	f(a1, a2, select(3, ...))
end end end

do local f = metas.CEffectData.SetDamageType if f then metas.CEffectData.SetDamageType = function(...)
	local a1, a2 = ...
	if not isE(a1) then argerr(1, "CEffectData", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	f(a1, a2, select(3, ...))
end end end

do local f = metas.CEffectData.SetEntIndex if f then metas.CEffectData.SetEntIndex = function(...)
	local a1, a2 = ...
	if not isE(a1) then argerr(1, "CEffectData", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	f(a1, a2, select(3, ...))
end end end

do local f = metas.CEffectData.SetEntity if f then metas.CEffectData.SetEntity = function(...)
	local a1 = ...
	if not isE(a1) then argerr(1, "CEffectData", a1, select("#", ...) >= 1, 2) end
	f(...)
end end end

do local f = metas.CEffectData.SetFlags if f then metas.CEffectData.SetFlags = function(...)
	local a1, a2 = ...
	if not isE(a1) then argerr(1, "CEffectData", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	f(a1, a2, select(3, ...))
end end end

do local f = metas.CEffectData.SetHitBox if f then metas.CEffectData.SetHitBox = function(...)
	local a1, a2 = ...
	if not isE(a1) then argerr(1, "CEffectData", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	f(a1, a2, select(3, ...))
end end end

do local f = metas.CEffectData.SetMagnitude if f then metas.CEffectData.SetMagnitude = function(...)
	local a1, a2 = ...
	if not isE(a1) then argerr(1, "CEffectData", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	f(a1, a2, select(3, ...))
end end end

do local f = metas.CEffectData.SetMaterialIndex if f then metas.CEffectData.SetMaterialIndex = function(...)
	local a1, a2 = ...
	if not isE(a1) then argerr(1, "CEffectData", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	f(a1, a2, select(3, ...))
end end end

do local f = metas.CEffectData.SetNormal if f then metas.CEffectData.SetNormal = function(...)
	local a1, a2 = ...
	if not isE(a1) then argerr(1, "CEffectData", a1, select("#", ...) >= 1, 2) end
	if not isV(a2) then argerr(2, "Vector", a2, select("#", ...) >= 2, 2) end
	f(...)
end end end

do local f = metas.CEffectData.SetOrigin if f then metas.CEffectData.SetOrigin = function(...)
	local a1, a2 = ...
	if not isE(a1) then argerr(1, "CEffectData", a1, select("#", ...) >= 1, 2) end
	if not isV(a2) then argerr(2, "Vector", a2, select("#", ...) >= 2, 2) end
	f(...)
end end end

do local f = metas.CEffectData.SetRadius if f then metas.CEffectData.SetRadius = function(...)
	local a1, a2 = ...
	if not isE(a1) then argerr(1, "CEffectData", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	f(a1, a2, select(3, ...))
end end end

do local f = metas.CEffectData.SetScale if f then metas.CEffectData.SetScale = function(...)
	local a1, a2 = ...
	if not isE(a1) then argerr(1, "CEffectData", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	f(a1, a2, select(3, ...))
end end end

do local f = metas.CEffectData.SetStart if f then metas.CEffectData.SetStart = function(...)
	local a1, a2 = ...
	if not isE(a1) then argerr(1, "CEffectData", a1, select("#", ...) >= 1, 2) end
	if not isV(a2) then argerr(2, "Vector", a2, select("#", ...) >= 2, 2) end
	f(...)
end end end

do local f = metas.CEffectData.SetSurfaceProp if f then metas.CEffectData.SetSurfaceProp = function(...)
	local a1, a2 = ...
	if not isE(a1) then argerr(1, "CEffectData", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	f(a1, a2, select(3, ...))
end end end

do local f = metas.CEffectData.__tostring if f then metas.CEffectData.__tostring = function(...)
	local a1 = ...
	if not isE(a1) then argerr(1, "CEffectData", a1, select("#", ...) >= 1, 2, "__tostring") end
	return f(...)
end end end

do local f = metas.Vector.__mul if f then metas.Vector.__mul = function(...)
	local a, b = ...
	if isV(a) then
		if isV(b) then return f(a, b) end
		local n = num(b) if not n then argerr(2, "number", b, select("#", ...) >= 2, 2, "__mul") end
		return f(a, n)
	end
	if rawtype(a) == "number" then
		if not isV(b) then argerr(2, "Vector", b, select("#", ...) >= 2, 2, "__mul") end
		return f(b, a)
	end
	argerr(1, "Vector", a, select("#", ...) >= 1, 2, "__mul")
end end end
do local f = metas.Vector.__div if f then metas.Vector.__div = function(...)
	local a, b = ...
	if isV(a) then
		if isV(b) then return f(a, b) end
		local n = num(b) if not n then argerr(2, "number", b, select("#", ...) >= 2, 2, "__div") end
		return f(a, n)
	end
	if rawtype(a) == "number" then
		if not isV(b) then argerr(2, "Vector", b, select("#", ...) >= 2, 2, "__div") end
		return f(b, a)
	end
	argerr(1, "Vector", a, select("#", ...) >= 1, 2, "__div")
end end end
do local f = metas.Angle.__mul if f then metas.Angle.__mul = function(...)
	local a, b = ...
	if isA(a) then
		local n = num(b) if not n then argerr(2, "number", b, select("#", ...) >= 2, 2, "__mul") end
		return f(a, n)
	end
	if rawtype(a) == "number" then
		if not isA(b) then argerr(2, "Angle", b, select("#", ...) >= 2, 2, "__mul") end
		return f(b, a)
	end
	argerr(1, "Angle", a, select("#", ...) >= 1, 2, "__mul")
end end end
do local f = metas.Angle.__div if f then metas.Angle.__div = function(...)
	local a, b = ...
	if isA(a) then
		local n = num(b) if not n then argerr(2, "number", b, select("#", ...) >= 2, 2, "__div") end
		return f(a, n)
	end
	if rawtype(a) == "number" then
		if not isA(b) then argerr(2, "Angle", b, select("#", ...) >= 2, 2, "__div") end
		return f(b, a)
	end
	argerr(1, "Angle", a, select("#", ...) >= 1, 2, "__div")
end end end
do local f = metas.VMatrix.__mul if f then metas.VMatrix.__mul = function(...)
	local a, b = ...
	if not isM(a) then argerr(1, "VMatrix", a, select("#", ...) >= 1, 2, "__mul") end
	if not isV(b) and not isM(b) then argerr(2, "Vector or Matrix", b, select("#", ...) >= 2, 2, "__mul") end
	return f(a, b)
end end end
metas.VMatrix.Copy = nil
metas.CTakeDamageInfo.AddDamageType = nil
metas.Vector.__concat = nil
metas.Angle.__concat = nil
