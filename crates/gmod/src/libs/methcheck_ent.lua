local metas = __lemni_metas
local argerr = __lemni_argerr
local select, tonumber, rawtype = select, tonumber, __lemni_rawtype
local dgetmt = debug.getmetatable
local isV, isA, isM = isvector, isangle, __lemni_ismatrix
local DMG, PHYS = metas.CTakeDamageInfo, metas.PhysObj
local function isD(v) return dgetmt(v) == DMG end
local function isPhys(v) return dgetmt(v) == PHYS end
local fgetmt = __lemni_rawgetmt
local function isEnt(v)
	if rawtype(v) ~= "userdata" then return false end
	local mt = fgetmt(v)
	if rawtype(mt) == "table" and rawget(mt, "MetaID") == 9 then return true end
	mt = dgetmt(v)
	return mt ~= nil and rawget(mt, "MetaID") == 9
end
local function isTab(v) return rawtype(v) == "table" end
local function isFn(v) return rawtype(v) == "function" end
local function num(v)
	local t = rawtype(v)
	if t == "number" then return v end
	if t == "string" then return tonumber(v) end
end
local function str(v)
	local t = rawtype(v)
	return t == "string" or t == "number"
end

do local t = metas.Entity local f = t and rawget(t, "Activate") if f then t.Activate = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "AddCallback") if f then t.AddCallback = function(...)
	local a1, a2, a3 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	if not isFn(a3) then argerr(3, "function", a3, select("#", ...) >= 3, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "AddEFlags") if f then t.AddEFlags = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "AddEffects") if f then t.AddEffects = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "AddFlags") if f then t.AddFlags = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "AddGesture") if f then t.AddGesture = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "AddGestureSequence") if f then t.AddGestureSequence = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "AddLayeredSequence") if f then t.AddLayeredSequence = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "AddSolidFlags") if f then t.AddSolidFlags = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "AddToMotionController") if f then t.AddToMotionController = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not isPhys(a2) then argerr(2, "PhysObj", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "AlignAngles") if f then t.AlignAngles = function(...)
	local a1, a2, a3 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not isA(a2) then argerr(2, "Angle", a2, select("#", ...) >= 2, 2) end
	if not isA(a3) then argerr(3, "Angle", a3, select("#", ...) >= 3, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "Alive") if f then t.Alive = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "Blocked") if f then t.Blocked = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not isEnt(a2) then argerr(2, "Entity", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "BodyTarget") if f then t.BodyTarget = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not isV(a2) then argerr(2, "Vector", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "BoneHasFlag") if f then t.BoneHasFlag = function(...)
	local a1, a2, a3 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	local n3 = num(a3) if not n3 then argerr(3, "number", a3, select("#", ...) >= 3, 2) end a3 = n3
	return f(a1, a2, a3, select(4, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "BoneLength") if f then t.BoneLength = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "BoundingRadius") if f then t.BoundingRadius = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "ClearAllOutputs") if f then t.ClearAllOutputs = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "ClearPoseParameters") if f then t.ClearPoseParameters = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "CollisionRulesChanged") if f then t.CollisionRulesChanged = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "CopyBoneMatrix") if f then t.CopyBoneMatrix = function(...)
	local a1, a2, a3 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	if not isM(a3) then argerr(3, "VMatrix", a3, select("#", ...) >= 3, 2) end
	return f(a1, a2, a3, select(4, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "CreateBoneFollowers") if f then t.CreateBoneFollowers = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "CreatedByMap") if f then t.CreatedByMap = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "DeleteOnRemove") if f then t.DeleteOnRemove = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not isEnt(a2) then argerr(2, "Entity", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "DestroyBoneFollowers") if f then t.DestroyBoneFollowers = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "DispatchTraceAttack") if f then t.DispatchTraceAttack = function(...)
	local a1, a2, a3 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not isD(a2) then argerr(2, "CTakeDamageInfo", a2, select("#", ...) >= 2, 2) end
	if not isTab(a3) then argerr(3, "table", a3, select("#", ...) >= 3, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "Dissolve") if f then t.Dissolve = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "DontDeleteOnRemove") if f then t.DontDeleteOnRemove = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not isEnt(a2) then argerr(2, "Entity", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "DrawShadow") if f then t.DrawShadow = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "DropToFloor") if f then t.DropToFloor = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "EmitSound") if f then t.EmitSound = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "EmitStepSound") if f then t.EmitStepSound = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "EnableConstraints") if f then t.EnableConstraints = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "EnableCustomCollisions") if f then t.EnableCustomCollisions = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "EntIndex") if f then t.EntIndex = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "Extinguish") if f then t.Extinguish = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "EyeAngles") if f then t.EyeAngles = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "EyePos") if f then t.EyePos = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "FindBodygroupByName") if f then t.FindBodygroupByName = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "FindGestureLayer") if f then t.FindGestureLayer = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "FindGestureSequenceLayer") if f then t.FindGestureSequenceLayer = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "FindTransitionSequence") if f then t.FindTransitionSequence = function(...)
	local a1, a2, a3 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n3 = num(a3) if not n3 then argerr(3, "number", a3, select("#", ...) >= 3, 2) end a3 = n3
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, a3, select(4, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "Fire") if f then t.Fire = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "FireBullets") if f then t.FireBullets = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not isTab(a2) then argerr(2, "table", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "FrameAdvance") if f then t.FrameAdvance = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetAbsVelocity") if f then t.GetAbsVelocity = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetAngles") if f then t.GetAngles = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetAnimCount") if f then t.GetAnimCount = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetAnimInfo") if f then t.GetAnimInfo = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "GetAnimTimeInterval") if f then t.GetAnimTimeInterval = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetAttachment") if f then t.GetAttachment = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "GetAttachments") if f then t.GetAttachments = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetBaseVelocity") if f then t.GetBaseVelocity = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetBloodColor") if f then t.GetBloodColor = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetBodyGroups") if f then t.GetBodyGroups = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetBodygroup") if f then t.GetBodygroup = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "GetBodygroupCount") if f then t.GetBodygroupCount = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "GetBodygroupName") if f then t.GetBodygroupName = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "GetBoneContents") if f then t.GetBoneContents = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "GetBoneController") if f then t.GetBoneController = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "GetBoneCount") if f then t.GetBoneCount = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetBoneFollowers") if f then t.GetBoneFollowers = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetBoneMatrix") if f then t.GetBoneMatrix = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "GetBoneName") if f then t.GetBoneName = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "GetBoneParent") if f then t.GetBoneParent = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "GetBonePosition") if f then t.GetBonePosition = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "GetBoneSurfaceProp") if f then t.GetBoneSurfaceProp = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "GetBrushPlane") if f then t.GetBrushPlane = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "GetBrushPlaneCount") if f then t.GetBrushPlaneCount = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetBrushSurfaces") if f then t.GetBrushSurfaces = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetCallbacks") if f then t.GetCallbacks = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetChildren") if f then t.GetChildren = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetClass") if f then t.GetClass = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetCollisionBounds") if f then t.GetCollisionBounds = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetCollisionGroup") if f then t.GetCollisionGroup = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetColor4Part") if f then t.GetColor4Part = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetConstrainedEntities") if f then t.GetConstrainedEntities = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetConstrainedPhysObjects") if f then t.GetConstrainedPhysObjects = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetCreationID") if f then t.GetCreationID = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetCreationTime") if f then t.GetCreationTime = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetCustomCollisionCheck") if f then t.GetCustomCollisionCheck = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetCycle") if f then t.GetCycle = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetDTAngle") if f then t.GetDTAngle = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "GetDTBool") if f then t.GetDTBool = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "GetDTEntity") if f then t.GetDTEntity = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "GetDTFloat") if f then t.GetDTFloat = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "GetDTInt") if f then t.GetDTInt = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "GetDTString") if f then t.GetDTString = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "GetDTVector") if f then t.GetDTVector = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "GetEFlags") if f then t.GetEFlags = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetEffects") if f then t.GetEffects = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetElasticity") if f then t.GetElasticity = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetFlags") if f then t.GetFlags = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetFlexBounds") if f then t.GetFlexBounds = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "GetFlexIDByName") if f then t.GetFlexIDByName = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetFlexName") if f then t.GetFlexName = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "GetFlexNum") if f then t.GetFlexNum = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetFlexScale") if f then t.GetFlexScale = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetFlexType") if f then t.GetFlexType = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "GetFlexWeight") if f then t.GetFlexWeight = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "GetForward") if f then t.GetForward = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetFriction") if f then t.GetFriction = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetGravity") if f then t.GetGravity = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetGroundEntity") if f then t.GetGroundEntity = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetGroundSpeedVelocity") if f then t.GetGroundSpeedVelocity = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetHitBoxBone") if f then t.GetHitBoxBone = function(...)
	local a1, a2, a3 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	local n3 = num(a3) if not n3 then argerr(3, "number", a3, select("#", ...) >= 3, 2) end a3 = n3
	return f(a1, a2, a3, select(4, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "GetHitBoxBounds") if f then t.GetHitBoxBounds = function(...)
	local a1, a2, a3 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	local n3 = num(a3) if not n3 then argerr(3, "number", a3, select("#", ...) >= 3, 2) end a3 = n3
	return f(a1, a2, a3, select(4, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "GetHitBoxCount") if f then t.GetHitBoxCount = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "GetHitBoxGroupCount") if f then t.GetHitBoxGroupCount = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetHitBoxHitGroup") if f then t.GetHitBoxHitGroup = function(...)
	local a1, a2, a3 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	local n3 = num(a3) if not n3 then argerr(3, "number", a3, select("#", ...) >= 3, 2) end a3 = n3
	return f(a1, a2, a3, select(4, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "GetHitboxBone") if f then t.GetHitboxBone = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "GetHitboxSet") if f then t.GetHitboxSet = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetHitboxSetCount") if f then t.GetHitboxSetCount = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetInternalVariable") if f then t.GetInternalVariable = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetKeyValues") if f then t.GetKeyValues = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetLayerCycle") if f then t.GetLayerCycle = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetLayerDuration") if f then t.GetLayerDuration = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetLayerPlaybackRate") if f then t.GetLayerPlaybackRate = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetLayerSequence") if f then t.GetLayerSequence = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetLayerWeight") if f then t.GetLayerWeight = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetLightingOriginEntity") if f then t.GetLightingOriginEntity = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetLocalAngles") if f then t.GetLocalAngles = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetLocalAngularVelocity") if f then t.GetLocalAngularVelocity = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetLocalPos") if f then t.GetLocalPos = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetManipulateBoneAngles") if f then t.GetManipulateBoneAngles = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetManipulateBoneJiggle") if f then t.GetManipulateBoneJiggle = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetManipulateBonePosition") if f then t.GetManipulateBonePosition = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetManipulateBoneScale") if f then t.GetManipulateBoneScale = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetMaterial") if f then t.GetMaterial = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetMaterialType") if f then t.GetMaterialType = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetMaterials") if f then t.GetMaterials = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetMaxHealth") if f then t.GetMaxHealth = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetModel") if f then t.GetModel = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetModelBounds") if f then t.GetModelBounds = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetModelContents") if f then t.GetModelContents = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetModelRadius") if f then t.GetModelRadius = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetModelRenderBounds") if f then t.GetModelRenderBounds = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetModelScale") if f then t.GetModelScale = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetMomentaryRotButtonPos") if f then t.GetMomentaryRotButtonPos = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetMoveCollide") if f then t.GetMoveCollide = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetMoveParent") if f then t.GetMoveParent = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetMoveType") if f then t.GetMoveType = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetNW2Angle") if f then t.GetNW2Angle = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetNW2Bool") if f then t.GetNW2Bool = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetNW2Entity") if f then t.GetNW2Entity = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetNW2Float") if f then t.GetNW2Float = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetNW2Int") if f then t.GetNW2Int = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetNW2String") if f then t.GetNW2String = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetNW2Var") if f then t.GetNW2Var = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetNW2VarTable") if f then t.GetNW2VarTable = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetNW2Vector") if f then t.GetNW2Vector = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetNWAngle") if f then t.GetNWAngle = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetNWBool") if f then t.GetNWBool = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetNWEntity") if f then t.GetNWEntity = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetNWFloat") if f then t.GetNWFloat = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetNWInt") if f then t.GetNWInt = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetNWString") if f then t.GetNWString = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetNWVarTable") if f then t.GetNWVarTable = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetNWVector") if f then t.GetNWVector = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetName") if f then t.GetName = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetNetworkAngles") if f then t.GetNetworkAngles = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetNetworkOrigin") if f then t.GetNetworkOrigin = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetNetworked2Angle") if f then t.GetNetworked2Angle = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetNetworked2Bool") if f then t.GetNetworked2Bool = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetNetworked2Entity") if f then t.GetNetworked2Entity = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetNetworked2Float") if f then t.GetNetworked2Float = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetNetworked2Int") if f then t.GetNetworked2Int = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetNetworked2String") if f then t.GetNetworked2String = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetNetworked2Var") if f then t.GetNetworked2Var = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetNetworked2VarTable") if f then t.GetNetworked2VarTable = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetNetworked2Vector") if f then t.GetNetworked2Vector = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetNetworkedAngle") if f then t.GetNetworkedAngle = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetNetworkedBool") if f then t.GetNetworkedBool = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetNetworkedEntity") if f then t.GetNetworkedEntity = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetNetworkedFloat") if f then t.GetNetworkedFloat = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetNetworkedInt") if f then t.GetNetworkedInt = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetNetworkedString") if f then t.GetNetworkedString = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetNetworkedVar") if f then t.GetNetworkedVar = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetNetworkedVarTable") if f then t.GetNetworkedVarTable = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetNetworkedVector") if f then t.GetNetworkedVector = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetNoDraw") if f then t.GetNoDraw = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetNumBodyGroups") if f then t.GetNumBodyGroups = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetNumPoseParameters") if f then t.GetNumPoseParameters = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetOwner") if f then t.GetOwner = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetParent") if f then t.GetParent = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetParentAttachment") if f then t.GetParentAttachment = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetParentPhysNum") if f then t.GetParentPhysNum = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetParentWorldTransformMatrix") if f then t.GetParentWorldTransformMatrix = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetPersistent") if f then t.GetPersistent = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetPhysicsAttacker") if f then t.GetPhysicsAttacker = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetPhysicsObject") if f then t.GetPhysicsObject = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetPhysicsObjectCount") if f then t.GetPhysicsObjectCount = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetPhysicsObjectNum") if f then t.GetPhysicsObjectNum = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "GetPlaybackRate") if f then t.GetPlaybackRate = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetPos") if f then t.GetPos = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetPoseParameter") if f then t.GetPoseParameter = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetPoseParameterName") if f then t.GetPoseParameterName = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "GetPoseParameterRange") if f then t.GetPoseParameterRange = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetRagdollOwner") if f then t.GetRagdollOwner = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetRenderFX") if f then t.GetRenderFX = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetRenderMode") if f then t.GetRenderMode = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetRight") if f then t.GetRight = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetRotatedAABB") if f then t.GetRotatedAABB = function(...)
	local a1, a2, a3 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not isV(a2) then argerr(2, "Vector", a2, select("#", ...) >= 2, 2) end
	if not isV(a3) then argerr(3, "Vector", a3, select("#", ...) >= 3, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetSaveTable") if f then t.GetSaveTable = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetSequence") if f then t.GetSequence = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetSequenceActivity") if f then t.GetSequenceActivity = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "GetSequenceActivityName") if f then t.GetSequenceActivityName = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "GetSequenceCount") if f then t.GetSequenceCount = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetSequenceGroundSpeed") if f then t.GetSequenceGroundSpeed = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "GetSequenceInfo") if f then t.GetSequenceInfo = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "GetSequenceList") if f then t.GetSequenceList = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetSequenceMoveDist") if f then t.GetSequenceMoveDist = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "GetSequenceMoveYaw") if f then t.GetSequenceMoveYaw = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "GetSequenceMovement") if f then t.GetSequenceMovement = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "GetSequenceName") if f then t.GetSequenceName = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "GetSequenceVelocity") if f then t.GetSequenceVelocity = function(...)
	local a1, a2, a3 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n3 = num(a3) if not n3 then argerr(3, "number", a3, select("#", ...) >= 3, 2) end a3 = n3
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, a3, select(4, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "GetShouldServerRagdoll") if f then t.GetShouldServerRagdoll = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetSkin") if f then t.GetSkin = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetSolid") if f then t.GetSolid = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetSolidFlags") if f then t.GetSolidFlags = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetSpawnEffect") if f then t.GetSpawnEffect = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetSpawnFlags") if f then t.GetSpawnFlags = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetSubMaterial") if f then t.GetSubMaterial = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "GetSubModels") if f then t.GetSubModels = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetSurroundingBounds") if f then t.GetSurroundingBounds = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetTable") if f then t.GetTable = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetTransmitWithParent") if f then t.GetTransmitWithParent = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetUp") if f then t.GetUp = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetVelocity") if f then t.GetVelocity = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GetWorldTransformMatrix") if f then t.GetWorldTransformMatrix = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GibBreakClient") if f then t.GibBreakClient = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not isV(a2) then argerr(2, "Vector", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "GibBreakServer") if f then t.GibBreakServer = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not isV(a2) then argerr(2, "Vector", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "HasBoneManipulations") if f then t.HasBoneManipulations = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "HasFlexManipulatior") if f then t.HasFlexManipulatior = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "HasSpawnFlags") if f then t.HasSpawnFlags = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "HeadTarget") if f then t.HeadTarget = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "Health") if f then t.Health = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "Ignite") if f then t.Ignite = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "Input") if f then t.Input = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "IsConstraint") if f then t.IsConstraint = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "IsDormant") if f then t.IsDormant = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "IsEFlagSet") if f then t.IsEFlagSet = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "IsEffectActive") if f then t.IsEffectActive = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "IsFlagSet") if f then t.IsFlagSet = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "IsInWorld") if f then t.IsInWorld = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "IsLagCompensated") if f then t.IsLagCompensated = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "IsMarkedForDeletion") if f then t.IsMarkedForDeletion = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "IsOnFire") if f then t.IsOnFire = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "IsOnGround") if f then t.IsOnGround = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "IsPlayerHolding") if f then t.IsPlayerHolding = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "IsPlayingGesture") if f then t.IsPlayingGesture = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "IsPointInBounds") if f then t.IsPointInBounds = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not isV(a2) then argerr(2, "Vector", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "IsRagdoll") if f then t.IsRagdoll = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "IsScripted") if f then t.IsScripted = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "IsSequenceFinished") if f then t.IsSequenceFinished = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "IsSolid") if f then t.IsSolid = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "IsValid") if f then t.IsValid = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "IsValidLayer") if f then t.IsValidLayer = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "IsWorld") if f then t.IsWorld = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "LocalToWorld") if f then t.LocalToWorld = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not isV(a2) then argerr(2, "Vector", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "LocalToWorldAngles") if f then t.LocalToWorldAngles = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not isA(a2) then argerr(2, "Angle", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "LookupAttachment") if f then t.LookupAttachment = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "LookupBone") if f then t.LookupBone = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "LookupPoseParameter") if f then t.LookupPoseParameter = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "LookupSequence") if f then t.LookupSequence = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "MakePhysicsObjectAShadow") if f then t.MakePhysicsObjectAShadow = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "ManipulateBoneAngles") if f then t.ManipulateBoneAngles = function(...)
	local a1, a2, a3 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not isA(a3) then argerr(3, "Angle", a3, select("#", ...) >= 3, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, a3, select(4, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "ManipulateBoneJiggle") if f then t.ManipulateBoneJiggle = function(...)
	local a1, a2, a3 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n3 = num(a3) if not n3 then argerr(3, "number", a3, select("#", ...) >= 3, 2) end a3 = n3
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, a3, select(4, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "ManipulateBonePosition") if f then t.ManipulateBonePosition = function(...)
	local a1, a2, a3 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not isV(a3) then argerr(3, "Vector", a3, select("#", ...) >= 3, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, a3, select(4, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "ManipulateBoneScale") if f then t.ManipulateBoneScale = function(...)
	local a1, a2, a3 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not isV(a3) then argerr(3, "Vector", a3, select("#", ...) >= 3, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, a3, select(4, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "MapCreationID") if f then t.MapCreationID = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "MuzzleFlash") if f then t.MuzzleFlash = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "NearestPoint") if f then t.NearestPoint = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not isV(a2) then argerr(2, "Vector", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "NextThink") if f then t.NextThink = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "OBBCenter") if f then t.OBBCenter = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "OBBMaxs") if f then t.OBBMaxs = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "OBBMins") if f then t.OBBMins = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "ObjectCaps") if f then t.ObjectCaps = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "OnGround") if f then t.OnGround = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "PassesDamageFilter") if f then t.PassesDamageFilter = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "PassesFilter") if f then t.PassesFilter = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "PhysicsFromMesh") if f then t.PhysicsFromMesh = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "PhysicsInit") if f then t.PhysicsInit = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "PhysicsInitBox") if f then t.PhysicsInitBox = function(...)
	local a1, a2, a3 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not isV(a2) then argerr(2, "Vector", a2, select("#", ...) >= 2, 2) end
	if not isV(a3) then argerr(3, "Vector", a3, select("#", ...) >= 3, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "PhysicsInitConvex") if f then t.PhysicsInitConvex = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "PhysicsInitMultiConvex") if f then t.PhysicsInitMultiConvex = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "PhysicsInitShadow") if f then t.PhysicsInitShadow = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "PhysicsInitSphere") if f then t.PhysicsInitSphere = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "PhysicsInitStatic") if f then t.PhysicsInitStatic = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "PlayScene") if f then t.PlayScene = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "PointAtEntity") if f then t.PointAtEntity = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not isEnt(a2) then argerr(2, "Entity", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "PrecacheGibs") if f then t.PrecacheGibs = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "RagdollSolve") if f then t.RagdollSolve = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "RagdollStopControlling") if f then t.RagdollStopControlling = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "RagdollUpdatePhysics") if f then t.RagdollUpdatePhysics = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "RemoveAllDecals") if f then t.RemoveAllDecals = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "RemoveAllGestures") if f then t.RemoveAllGestures = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "RemoveCallback") if f then t.RemoveCallback = function(...)
	local a1, a2, a3 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	local n3 = num(a3) if not n3 then argerr(3, "number", a3, select("#", ...) >= 3, 2) end a3 = n3
	return f(a1, a2, a3, select(4, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "RemoveEFlags") if f then t.RemoveEFlags = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "RemoveEffects") if f then t.RemoveEffects = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "RemoveFlags") if f then t.RemoveFlags = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "RemoveFromMotionController") if f then t.RemoveFromMotionController = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not isPhys(a2) then argerr(2, "PhysObj", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "RemoveGesture") if f then t.RemoveGesture = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "RemoveInternalConstraint") if f then t.RemoveInternalConstraint = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "RemoveLayer") if f then t.RemoveLayer = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "RemoveSolidFlags") if f then t.RemoveSolidFlags = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "ResetSequence") if f then t.ResetSequence = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "ResetSequenceInfo") if f then t.ResetSequenceInfo = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "RestartGesture") if f then t.RestartGesture = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SelectWeightedSequence") if f then t.SelectWeightedSequence = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "SelectWeightedSequenceSeeded") if f then t.SelectWeightedSequenceSeeded = function(...)
	local a1, a2, a3 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	local n3 = num(a3) if not n3 then argerr(3, "number", a3, select("#", ...) >= 3, 2) end a3 = n3
	return f(a1, a2, a3, select(4, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "SendViewModelMatchingSequence") if f then t.SendViewModelMatchingSequence = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SequenceDuration") if f then t.SequenceDuration = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SetAbsVelocity") if f then t.SetAbsVelocity = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not isV(a2) then argerr(2, "Vector", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SetAngles") if f then t.SetAngles = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not isA(a2) then argerr(2, "Angle", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SetAnimation") if f then t.SetAnimation = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SetAttachment") if f then t.SetAttachment = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SetBloodColor") if f then t.SetBloodColor = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SetBodyGroups") if f then t.SetBodyGroups = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SetBodygroup") if f then t.SetBodygroup = function(...)
	local a1, a2, a3 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n3 = num(a3) if not n3 then argerr(3, "number", a3, select("#", ...) >= 3, 2) end a3 = n3
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, a3, select(4, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "SetBoneController") if f then t.SetBoneController = function(...)
	local a1, a2, a3 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n3 = num(a3) if not n3 then argerr(3, "number", a3, select("#", ...) >= 3, 2) end a3 = n3
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, a3, select(4, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "SetCollisionBounds") if f then t.SetCollisionBounds = function(...)
	local a1, a2, a3 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not isV(a2) then argerr(2, "Vector", a2, select("#", ...) >= 2, 2) end
	if not isV(a3) then argerr(3, "Vector", a3, select("#", ...) >= 3, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SetCollisionBoundsWS") if f then t.SetCollisionBoundsWS = function(...)
	local a1, a2, a3 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not isV(a2) then argerr(2, "Vector", a2, select("#", ...) >= 2, 2) end
	if not isV(a3) then argerr(3, "Vector", a3, select("#", ...) >= 3, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SetColor4Part") if f then t.SetColor4Part = function(...)
	local a1, a2, a3, a4, a5 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n5 = num(a5) if not n5 then argerr(5, "number", a5, select("#", ...) >= 5, 2) end a5 = n5
	local n4 = num(a4) if not n4 then argerr(4, "number", a4, select("#", ...) >= 4, 2) end a4 = n4
	local n3 = num(a3) if not n3 then argerr(3, "number", a3, select("#", ...) >= 3, 2) end a3 = n3
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, a3, a4, a5, select(6, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "SetCustomCollisionCheck") if f then t.SetCustomCollisionCheck = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SetCycle") if f then t.SetCycle = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "SetDTAngle") if f then t.SetDTAngle = function(...)
	local a1, a2, a3 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not isA(a3) then argerr(3, "Angle", a3, select("#", ...) >= 3, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, a3, select(4, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "SetDTBool") if f then t.SetDTBool = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "SetDTEntity") if f then t.SetDTEntity = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "SetDTFloat") if f then t.SetDTFloat = function(...)
	local a1, a2, a3 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n3 = num(a3) if not n3 then argerr(3, "number", a3, select("#", ...) >= 3, 2) end a3 = n3
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, a3, select(4, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "SetDTInt") if f then t.SetDTInt = function(...)
	local a1, a2, a3 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n3 = num(a3) if not n3 then argerr(3, "number", a3, select("#", ...) >= 3, 2) end a3 = n3
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, a3, select(4, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "SetDTString") if f then t.SetDTString = function(...)
	local a1, a2, a3 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a3) then argerr(3, "string", a3, select("#", ...) >= 3, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, a3, select(4, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "SetDTVector") if f then t.SetDTVector = function(...)
	local a1, a2, a3 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not isV(a3) then argerr(3, "Vector", a3, select("#", ...) >= 3, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, a3, select(4, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "SetElasticity") if f then t.SetElasticity = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "SetEntity") if f then t.SetEntity = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SetEyeTarget") if f then t.SetEyeTarget = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not isV(a2) then argerr(2, "Vector", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SetFlexScale") if f then t.SetFlexScale = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "SetFlexWeight") if f then t.SetFlexWeight = function(...)
	local a1, a2, a3 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	local n3 = num(a3) if not n3 then argerr(3, "number", a3, select("#", ...) >= 3, 2) end a3 = n3
	return f(a1, a2, a3, select(4, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "SetFriction") if f then t.SetFriction = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "SetGravity") if f then t.SetGravity = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "SetGroundEntity") if f then t.SetGroundEntity = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SetHealth") if f then t.SetHealth = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "SetHitboxSet") if f then t.SetHitboxSet = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "number", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SetIK") if f then t.SetIK = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SetKeyValue") if f then t.SetKeyValue = function(...)
	local a1, a2, a3 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	if not str(a3) then argerr(3, "string", a3, select("#", ...) >= 3, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SetLagCompensated") if f then t.SetLagCompensated = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SetLayerAutokill") if f then t.SetLayerAutokill = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SetLayerBlendIn") if f then t.SetLayerBlendIn = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SetLayerBlendOut") if f then t.SetLayerBlendOut = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SetLayerCycle") if f then t.SetLayerCycle = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SetLayerDuration") if f then t.SetLayerDuration = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SetLayerLooping") if f then t.SetLayerLooping = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SetLayerPlaybackRate") if f then t.SetLayerPlaybackRate = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SetLayerPriority") if f then t.SetLayerPriority = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SetLayerSequence") if f then t.SetLayerSequence = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SetLayerWeight") if f then t.SetLayerWeight = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SetLightingOriginEntity") if f then t.SetLightingOriginEntity = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SetLocalAngles") if f then t.SetLocalAngles = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not isA(a2) then argerr(2, "Angle", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SetLocalAngularVelocity") if f then t.SetLocalAngularVelocity = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not isA(a2) then argerr(2, "Angle", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SetLocalPos") if f then t.SetLocalPos = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not isV(a2) then argerr(2, "Vector", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SetLocalVelocity") if f then t.SetLocalVelocity = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not isV(a2) then argerr(2, "Vector", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SetMaterial") if f then t.SetMaterial = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SetMaxHealth") if f then t.SetMaxHealth = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "SetModel") if f then t.SetModel = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SetModelName") if f then t.SetModelName = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SetModelScale") if f then t.SetModelScale = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "SetMoveCollide") if f then t.SetMoveCollide = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "SetNW2Angle") if f then t.SetNW2Angle = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SetNW2Bool") if f then t.SetNW2Bool = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SetNW2Entity") if f then t.SetNW2Entity = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SetNW2Float") if f then t.SetNW2Float = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SetNW2Int") if f then t.SetNW2Int = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SetNW2String") if f then t.SetNW2String = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SetNW2Var") if f then t.SetNW2Var = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SetNW2Vector") if f then t.SetNW2Vector = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SetNWAngle") if f then t.SetNWAngle = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SetNWBool") if f then t.SetNWBool = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SetNWEntity") if f then t.SetNWEntity = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SetNWFloat") if f then t.SetNWFloat = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SetNWInt") if f then t.SetNWInt = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SetNWString") if f then t.SetNWString = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SetNWVarProxy") if f then t.SetNWVarProxy = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SetNWVector") if f then t.SetNWVector = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SetName") if f then t.SetName = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SetNetworkAngles") if f then t.SetNetworkAngles = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not isA(a2) then argerr(2, "Angle", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SetNetworkOrigin") if f then t.SetNetworkOrigin = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not isV(a2) then argerr(2, "Vector", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SetNetworked2Angle") if f then t.SetNetworked2Angle = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SetNetworked2Bool") if f then t.SetNetworked2Bool = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SetNetworked2Entity") if f then t.SetNetworked2Entity = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SetNetworked2Float") if f then t.SetNetworked2Float = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SetNetworked2Int") if f then t.SetNetworked2Int = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SetNetworked2String") if f then t.SetNetworked2String = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SetNetworked2Var") if f then t.SetNetworked2Var = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SetNetworked2Vector") if f then t.SetNetworked2Vector = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SetNetworkedAngle") if f then t.SetNetworkedAngle = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SetNetworkedBool") if f then t.SetNetworkedBool = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SetNetworkedEntity") if f then t.SetNetworkedEntity = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SetNetworkedFloat") if f then t.SetNetworkedFloat = function(...)
	local a1, a2, a3 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n3 = num(a3) if not n3 then argerr(3, "number", a3, select("#", ...) >= 3, 2) end a3 = n3
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(a1, a2, a3, select(4, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "SetNetworkedInt") if f then t.SetNetworkedInt = function(...)
	local a1, a2, a3 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n3 = num(a3) if not n3 then argerr(3, "number", a3, select("#", ...) >= 3, 2) end a3 = n3
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(a1, a2, a3, select(4, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "SetNetworkedNumber") if f then t.SetNetworkedNumber = function(...)
	local a1, a2, a3 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n3 = num(a3) if not n3 then argerr(3, "number", a3, select("#", ...) >= 3, 2) end a3 = n3
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(a1, a2, a3, select(4, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "SetNetworkedString") if f then t.SetNetworkedString = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SetNetworkedVar") if f then t.SetNetworkedVar = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SetNetworkedVarProxy") if f then t.SetNetworkedVarProxy = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SetNetworkedVector") if f then t.SetNetworkedVector = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SetOwner") if f then t.SetOwner = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SetParentPhysNum") if f then t.SetParentPhysNum = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "SetPersistent") if f then t.SetPersistent = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SetPhysConstraintObjects") if f then t.SetPhysConstraintObjects = function(...)
	local a1, a2, a3 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not isPhys(a2) then argerr(2, "PhysObj", a2, select("#", ...) >= 2, 2) end
	if not isPhys(a3) then argerr(3, "PhysObj", a3, select("#", ...) >= 3, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SetPhysicsAttacker") if f then t.SetPhysicsAttacker = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not isEnt(a2) then argerr(2, "Entity", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SetPlaybackRate") if f then t.SetPlaybackRate = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "SetPoseParameter") if f then t.SetPoseParameter = function(...)
	local a1, a2, a3 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	local n3 = num(a3) if not n3 then argerr(3, "number", a3, select("#", ...) >= 3, 2) end a3 = n3
	return f(a1, a2, a3, select(4, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "SetPreventTransmit") if f then t.SetPreventTransmit = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not isEnt(a2) and not isTab(a2) then argerr(2, "Entity", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SetRagdollAng") if f then t.SetRagdollAng = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SetRagdollBuildFunction") if f then t.SetRagdollBuildFunction = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SetRagdollPos") if f then t.SetRagdollPos = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SetRenderFX") if f then t.SetRenderFX = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "SetRenderMode") if f then t.SetRenderMode = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "SetSaveValue") if f then t.SetSaveValue = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SetSequence") if f then t.SetSequence = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SetShouldServerRagdoll") if f then t.SetShouldServerRagdoll = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SetSkin") if f then t.SetSkin = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "SetSolidFlags") if f then t.SetSolidFlags = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "SetSpawnEffect") if f then t.SetSpawnEffect = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SetSubMaterial") if f then t.SetSubMaterial = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SetSurroundingBounds") if f then t.SetSurroundingBounds = function(...)
	local a1, a2, a3 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not isV(a2) then argerr(2, "Vector", a2, select("#", ...) >= 2, 2) end
	if not isV(a3) then argerr(3, "Vector", a3, select("#", ...) >= 3, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SetSurroundingBoundsType") if f then t.SetSurroundingBoundsType = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "SetTable") if f then t.SetTable = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not isTab(a2) then argerr(2, "table", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SetTransmitWithParent") if f then t.SetTransmitWithParent = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SetTrigger") if f then t.SetTrigger = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SetUseType") if f then t.SetUseType = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "SetVelocity") if f then t.SetVelocity = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not isV(a2) then argerr(2, "Vector", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SetWeaponModel") if f then t.SetWeaponModel = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "SkinCount") if f then t.SkinCount = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "StartLoopingSound") if f then t.StartLoopingSound = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "StartMotionController") if f then t.StartMotionController = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "StopMotionController") if f then t.StopMotionController = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "StopParticles") if f then t.StopParticles = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "StopSound") if f then t.StopSound = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "TakeDamage") if f then t.TakeDamage = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "TakeDamageInfo") if f then t.TakeDamageInfo = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not isD(a2) then argerr(2, "CTakeDamageInfo", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "TakePhysicsDamage") if f then t.TakePhysicsDamage = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not isD(a2) then argerr(2, "CTakeDamageInfo", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "TestPVS") if f then t.TestPVS = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not (isEnt(a2) or isV(a2)) then argerr(2, "Entity", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "TranslateBoneToPhysBone") if f then t.TranslateBoneToPhysBone = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "TranslatePhysBoneToBone") if f then t.TranslatePhysBoneToBone = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Entity local f = t and rawget(t, "UpdateBoneFollowers") if f then t.UpdateBoneFollowers = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "Use") if f then t.Use = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not isEnt(a2) then argerr(2, "Entity", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "UseClientSideAnimation") if f then t.UseClientSideAnimation = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "UseTriggerBounds") if f then t.UseTriggerBounds = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "ViewModelIndex") if f then t.ViewModelIndex = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "Visible") if f then t.Visible = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not isEnt(a2) then argerr(2, "Entity", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "VisibleVec") if f then t.VisibleVec = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not isV(a2) then argerr(2, "Vector", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "WaterLevel") if f then t.WaterLevel = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "Weapon_SetActivity") if f then t.Weapon_SetActivity = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "Weapon_TranslateActivity") if f then t.Weapon_TranslateActivity = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "WorldSpaceAABB") if f then t.WorldSpaceAABB = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "WorldSpaceCenter") if f then t.WorldSpaceCenter = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "WorldToLocal") if f then t.WorldToLocal = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not isV(a2) then argerr(2, "Vector", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Entity local f = t and rawget(t, "WorldToLocalAngles") if f then t.WorldToLocalAngles = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not isA(a2) then argerr(2, "Angle", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "AccountID") if f then t.AccountID = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "AddDeaths") if f then t.AddDeaths = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Player local f = t and rawget(t, "AddFrags") if f then t.AddFrags = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Player local f = t and rawget(t, "AddVCDSequenceToGestureSlot") if f then t.AddVCDSequenceToGestureSlot = function(...)
	local a1, a2, a3, a4 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	local n3 = num(a3) if not n3 then argerr(3, "number", a3, select("#", ...) >= 3, 2) end a3 = n3
	local n4 = num(a4) if not n4 then argerr(4, "number", a4, select("#", ...) >= 4, 2) end a4 = n4
	return f(a1, a2, a3, a4, select(5, ...))
end end end
do local t = metas.Player local f = t and rawget(t, "Alive") if f then t.Alive = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "AllowImmediateDecalPainting") if f then t.AllowImmediateDecalPainting = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "AnimResetGestureSlot") if f then t.AnimResetGestureSlot = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Player local f = t and rawget(t, "AnimRestartGesture") if f then t.AnimRestartGesture = function(...)
	local a1, a2, a3 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	local n3 = num(a3) if not n3 then argerr(3, "number", a3, select("#", ...) >= 3, 2) end a3 = n3
	return f(a1, a2, a3, select(4, ...))
end end end
do local t = metas.Player local f = t and rawget(t, "AnimRestartMainSequence") if f then t.AnimRestartMainSequence = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "AnimSetGestureSequence") if f then t.AnimSetGestureSequence = function(...)
	local a1, a2, a3 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	local n3 = num(a3) if not n3 then argerr(3, "number", a3, select("#", ...) >= 3, 2) end a3 = n3
	return f(a1, a2, a3, select(4, ...))
end end end
do local t = metas.Player local f = t and rawget(t, "AnimSetGestureWeight") if f then t.AnimSetGestureWeight = function(...)
	local a1, a2, a3 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	local n3 = num(a3) if not n3 then argerr(3, "number", a3, select("#", ...) >= 3, 2) end a3 = n3
	return f(a1, a2, a3, select(4, ...))
end end end
do local t = metas.Player local f = t and rawget(t, "Armor") if f then t.Armor = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "ChatPrint") if f then t.ChatPrint = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "CrosshairDisable") if f then t.CrosshairDisable = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "CrosshairEnable") if f then t.CrosshairEnable = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "Crouching") if f then t.Crouching = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "Deaths") if f then t.Deaths = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "DetonateTripmines") if f then t.DetonateTripmines = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "DisableWorldClicking") if f then t.DisableWorldClicking = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "DoAnimationEvent") if f then t.DoAnimationEvent = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Player local f = t and rawget(t, "DoAttackEvent") if f then t.DoAttackEvent = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "DoCustomAnimEvent") if f then t.DoCustomAnimEvent = function(...)
	local a1, a2, a3 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	local n3 = num(a3) if not n3 then argerr(3, "number", a3, select("#", ...) >= 3, 2) end a3 = n3
	return f(a1, a2, a3, select(4, ...))
end end end
do local t = metas.Player local f = t and rawget(t, "DoReloadEvent") if f then t.DoReloadEvent = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "DoSecondaryAttack") if f then t.DoSecondaryAttack = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "DrawViewModel") if f then t.DrawViewModel = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "DrawWorldModel") if f then t.DrawWorldModel = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "DropNamedWeapon") if f then t.DropNamedWeapon = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "DropWeapon") if f then t.DropWeapon = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "EquipSuit") if f then t.EquipSuit = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "ExitLadder") if f then t.ExitLadder = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "Flashlight") if f then t.Flashlight = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "FlashlightIsOn") if f then t.FlashlightIsOn = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "Frags") if f then t.Frags = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "GetActiveWeapon") if f then t.GetActiveWeapon = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "GetActivity") if f then t.GetActivity = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "GetAimVector") if f then t.GetAimVector = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "GetAllowFullRotation") if f then t.GetAllowFullRotation = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "GetAllowWeaponsInVehicle") if f then t.GetAllowWeaponsInVehicle = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "GetAmmo") if f then t.GetAmmo = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "GetAmmoCount") if f then t.GetAmmoCount = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "number", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "GetAvoidPlayers") if f then t.GetAvoidPlayers = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "GetCanWalk") if f then t.GetCanWalk = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "GetCanZoom") if f then t.GetCanZoom = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "GetClassID") if f then t.GetClassID = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "GetCrouchedWalkSpeed") if f then t.GetCrouchedWalkSpeed = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "GetCurrentCommand") if f then t.GetCurrentCommand = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "GetCurrentViewOffset") if f then t.GetCurrentViewOffset = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "GetDrivingEntity") if f then t.GetDrivingEntity = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "GetDrivingMode") if f then t.GetDrivingMode = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "GetDuckSpeed") if f then t.GetDuckSpeed = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "GetEntityInUse") if f then t.GetEntityInUse = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "GetFOV") if f then t.GetFOV = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "GetHands") if f then t.GetHands = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "GetHoveredWidget") if f then t.GetHoveredWidget = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "GetHull") if f then t.GetHull = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "GetHullDuck") if f then t.GetHullDuck = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "GetJumpPower") if f then t.GetJumpPower = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "GetLadderClimbSpeed") if f then t.GetLadderClimbSpeed = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "GetLaggedMovementValue") if f then t.GetLaggedMovementValue = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "GetMaxArmor") if f then t.GetMaxArmor = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "GetMaxSpeed") if f then t.GetMaxSpeed = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "GetName") if f then t.GetName = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "GetNoCollideWithTeammates") if f then t.GetNoCollideWithTeammates = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "GetObserverMode") if f then t.GetObserverMode = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "GetObserverTarget") if f then t.GetObserverTarget = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "GetPlayerColor") if f then t.GetPlayerColor = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "GetPlayerInfo") if f then t.GetPlayerInfo = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "GetPreferredCarryAngles") if f then t.GetPreferredCarryAngles = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not isEnt(a2) then argerr(2, "Entity", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "GetPressedWidget") if f then t.GetPressedWidget = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "GetPreviousWeapon") if f then t.GetPreviousWeapon = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "GetPunchAngle") if f then t.GetPunchAngle = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "GetRagdollEntity") if f then t.GetRagdollEntity = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "GetRenderAngles") if f then t.GetRenderAngles = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "GetRunSpeed") if f then t.GetRunSpeed = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "GetShootPos") if f then t.GetShootPos = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "GetSlowWalkSpeed") if f then t.GetSlowWalkSpeed = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "GetStepSize") if f then t.GetStepSize = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "GetSuitPower") if f then t.GetSuitPower = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "GetTimeoutSeconds") if f then t.GetTimeoutSeconds = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "GetUnDuckSpeed") if f then t.GetUnDuckSpeed = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "GetUseEntity") if f then t.GetUseEntity = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "GetVehicle") if f then t.GetVehicle = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "GetViewEntity") if f then t.GetViewEntity = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "GetViewModel") if f then t.GetViewModel = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "GetViewOffset") if f then t.GetViewOffset = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "GetViewOffsetDucked") if f then t.GetViewOffsetDucked = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "GetViewPunchAngles") if f then t.GetViewPunchAngles = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "GetViewPunchVelocity") if f then t.GetViewPunchVelocity = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "GetWalkSpeed") if f then t.GetWalkSpeed = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "GetWeapon") if f then t.GetWeapon = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "GetWeaponColor") if f then t.GetWeaponColor = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "GetWeapons") if f then t.GetWeapons = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "Give") if f then t.Give = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "GiveAmmo") if f then t.GiveAmmo = function(...)
	local a1, a2, a3 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	if not str(a3) then argerr(3, "number", a3, select("#", ...) >= 3, 2) end
	return f(a1, a2, a3, select(4, ...))
end end end
do local t = metas.Player local f = t and rawget(t, "HasWeapon") if f then t.HasWeapon = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "IPAddress") if f then t.IPAddress = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "InVehicle") if f then t.InVehicle = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "IsBot") if f then t.IsBot = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "IsConnected") if f then t.IsConnected = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "IsDrivingEntity") if f then t.IsDrivingEntity = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "IsFullyAuthenticated") if f then t.IsFullyAuthenticated = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "IsListenServerHost") if f then t.IsListenServerHost = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "IsPlayingTaunt") if f then t.IsPlayingTaunt = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "IsSpeaking") if f then t.IsSpeaking = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "IsSprinting") if f then t.IsSprinting = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "IsSuitEquipped") if f then t.IsSuitEquipped = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "IsTimingOut") if f then t.IsTimingOut = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "IsTyping") if f then t.IsTyping = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "IsWalking") if f then t.IsWalking = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "IsWorldClicking") if f then t.IsWorldClicking = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "IsWorldClickingDisabled") if f then t.IsWorldClickingDisabled = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "KeyDown") if f then t.KeyDown = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Player local f = t and rawget(t, "KeyDownLast") if f then t.KeyDownLast = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Player local f = t and rawget(t, "KeyPressed") if f then t.KeyPressed = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Player local f = t and rawget(t, "KeyReleased") if f then t.KeyReleased = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Player local f = t and rawget(t, "LagCompensation") if f then t.LagCompensation = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "LastHitGroup") if f then t.LastHitGroup = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "LocalEyeAngles") if f then t.LocalEyeAngles = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "MotionSensorPos") if f then t.MotionSensorPos = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Player local f = t and rawget(t, "Name") if f then t.Name = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "Nick") if f then t.Nick = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "OwnerSteamID64") if f then t.OwnerSteamID64 = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "PacketLoss") if f then t.PacketLoss = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "PickupWeapon") if f then t.PickupWeapon = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not isEnt(a2) then argerr(2, "Entity", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "Ping") if f then t.Ping = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "PlayStepSound") if f then t.PlayStepSound = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "PrintMessage") if f then t.PrintMessage = function(...)
	local a1, a2, a3 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a3) then argerr(3, "string", a3, select("#", ...) >= 3, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, a3, select(4, ...))
end end end
do local t = metas.Player local f = t and rawget(t, "RemoveAllAmmo") if f then t.RemoveAllAmmo = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "RemoveAmmo") if f then t.RemoveAmmo = function(...)
	local a1, a2, a3 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a3) then argerr(3, "number", a3, select("#", ...) >= 3, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, a3, select(4, ...))
end end end
do local t = metas.Player local f = t and rawget(t, "RemoveSuit") if f then t.RemoveSuit = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "ResetHull") if f then t.ResetHull = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "RunConsoleCommand") if f then t.RunConsoleCommand = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "Say") if f then t.Say = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "ScreenFade") if f then t.ScreenFade = function(...)
	local a1, a2, a3, a4, a5 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	local n5 = num(a5) if not n5 then argerr(5, "number", a5, select("#", ...) >= 5, 2) end a5 = n5
	local n4 = num(a4) if not n4 then argerr(4, "number", a4, select("#", ...) >= 4, 2) end a4 = n4
	return f(a1, a2, a3, a4, a5, select(6, ...))
end end end
do local t = metas.Player local f = t and rawget(t, "SelectWeapon") if f then t.SelectWeapon = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "SetActivity") if f then t.SetActivity = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Player local f = t and rawget(t, "SetAllowFullRotation") if f then t.SetAllowFullRotation = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "SetAllowWeaponsInVehicle") if f then t.SetAllowWeaponsInVehicle = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "SetAmmo") if f then t.SetAmmo = function(...)
	local a1, a2, a3 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a3) then argerr(3, "number", a3, select("#", ...) >= 3, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, a3, select(4, ...))
end end end
do local t = metas.Player local f = t and rawget(t, "SetArmor") if f then t.SetArmor = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Player local f = t and rawget(t, "SetAvoidPlayers") if f then t.SetAvoidPlayers = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "SetCanWalk") if f then t.SetCanWalk = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "SetCanZoom") if f then t.SetCanZoom = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "SetClassID") if f then t.SetClassID = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Player local f = t and rawget(t, "SetCrouchedWalkSpeed") if f then t.SetCrouchedWalkSpeed = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Player local f = t and rawget(t, "SetCurrentViewOffset") if f then t.SetCurrentViewOffset = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not isV(a2) then argerr(2, "Vector", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "SetDSP") if f then t.SetDSP = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Player local f = t and rawget(t, "SetDeaths") if f then t.SetDeaths = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Player local f = t and rawget(t, "SetDuckSpeed") if f then t.SetDuckSpeed = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Player local f = t and rawget(t, "SetEyeAngles") if f then t.SetEyeAngles = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not isA(a2) then argerr(2, "Angle", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "SetFOV") if f then t.SetFOV = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Player local f = t and rawget(t, "SetFrags") if f then t.SetFrags = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Player local f = t and rawget(t, "SetHands") if f then t.SetHands = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not isEnt(a2) then argerr(2, "Entity", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "SetHoveredWidget") if f then t.SetHoveredWidget = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "SetJumpPower") if f then t.SetJumpPower = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Player local f = t and rawget(t, "SetLadderClimbSpeed") if f then t.SetLadderClimbSpeed = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Player local f = t and rawget(t, "SetLastHitGroup") if f then t.SetLastHitGroup = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Player local f = t and rawget(t, "SetMaxArmor") if f then t.SetMaxArmor = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Player local f = t and rawget(t, "SetMaxSpeed") if f then t.SetMaxSpeed = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Player local f = t and rawget(t, "SetNoCollideWithTeammates") if f then t.SetNoCollideWithTeammates = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "SetNoTarget") if f then t.SetNoTarget = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "SetPlayerColor") if f then t.SetPlayerColor = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not isV(a2) then argerr(2, "Vector", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "SetPressedWidget") if f then t.SetPressedWidget = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "SetRenderAngles") if f then t.SetRenderAngles = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not isA(a2) then argerr(2, "Angle", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "SetRunSpeed") if f then t.SetRunSpeed = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Player local f = t and rawget(t, "SetSlowWalkSpeed") if f then t.SetSlowWalkSpeed = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Player local f = t and rawget(t, "SetStepSize") if f then t.SetStepSize = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Player local f = t and rawget(t, "SetSuitPower") if f then t.SetSuitPower = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Player local f = t and rawget(t, "SetSuppressPickupNotices") if f then t.SetSuppressPickupNotices = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "SetTeam") if f then t.SetTeam = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Player local f = t and rawget(t, "SetUnDuckSpeed") if f then t.SetUnDuckSpeed = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Player local f = t and rawget(t, "SetViewOffset") if f then t.SetViewOffset = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not isV(a2) then argerr(2, "Vector", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "SetViewOffsetDucked") if f then t.SetViewOffsetDucked = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not isV(a2) then argerr(2, "Vector", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "SetViewPunchAngles") if f then t.SetViewPunchAngles = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not isA(a2) then argerr(2, "Angle", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "SetViewPunchVelocity") if f then t.SetViewPunchVelocity = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not isA(a2) then argerr(2, "Angle", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "SetWalkSpeed") if f then t.SetWalkSpeed = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Player local f = t and rawget(t, "SetWeaponColor") if f then t.SetWeaponColor = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not isV(a2) then argerr(2, "Vector", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "ShouldDropWeapon") if f then t.ShouldDropWeapon = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "SprayDecal") if f then t.SprayDecal = function(...)
	local a1, a2, a3 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not isV(a3) then argerr(3, "Vector", a3, select("#", ...) >= 3, 2) end
	if not isV(a2) then argerr(2, "Vector", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "SprintDisable") if f then t.SprintDisable = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "SprintEnable") if f then t.SprintEnable = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "StartSprinting") if f then t.StartSprinting = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "StartWalking") if f then t.StartWalking = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "SteamID") if f then t.SteamID = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "SteamID64") if f then t.SteamID64 = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "StopSprinting") if f then t.StopSprinting = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "StopWalking") if f then t.StopWalking = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "StopZooming") if f then t.StopZooming = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "StripAmmo") if f then t.StripAmmo = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "StripWeapon") if f then t.StripWeapon = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "Team") if f then t.Team = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "TimeConnected") if f then t.TimeConnected = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "TraceHullAttack") if f then t.TraceHullAttack = function(...)
	local a1, a2, a3, a4, a5, a6, a7, a8 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n8 = num(a8) if not n8 then argerr(8, "number", a8, select("#", ...) >= 8, 2) end a8 = n8
	local n7 = num(a7) if not n7 then argerr(7, "number", a7, select("#", ...) >= 7, 2) end a7 = n7
	local n6 = num(a6) if not n6 then argerr(6, "number", a6, select("#", ...) >= 6, 2) end a6 = n6
	if not isV(a5) then argerr(5, "Vector", a5, select("#", ...) >= 5, 2) end
	if not isV(a4) then argerr(4, "Vector", a4, select("#", ...) >= 4, 2) end
	if not isV(a3) then argerr(3, "Vector", a3, select("#", ...) >= 3, 2) end
	if not isV(a2) then argerr(2, "Vector", a2, select("#", ...) >= 2, 2) end
	return f(a1, a2, a3, a4, a5, a6, a7, a8, select(9, ...))
end end end
do local t = metas.Player local f = t and rawget(t, "TranslateWeaponActivity") if f then t.TranslateWeaponActivity = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Player local f = t and rawget(t, "UniqueID") if f then t.UniqueID = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "UserID") if f then t.UserID = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "ViewPunch") if f then t.ViewPunch = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not isA(a2) then argerr(2, "Angle", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Player local f = t and rawget(t, "ViewPunchReset") if f then t.ViewPunchReset = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Weapon local f = t and rawget(t, "AllowsAutoSwitchFrom") if f then t.AllowsAutoSwitchFrom = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Weapon local f = t and rawget(t, "AllowsAutoSwitchTo") if f then t.AllowsAutoSwitchTo = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Weapon local f = t and rawget(t, "CallOnClient") if f then t.CallOnClient = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Weapon local f = t and rawget(t, "Clip1") if f then t.Clip1 = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Weapon local f = t and rawget(t, "Clip2") if f then t.Clip2 = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Weapon local f = t and rawget(t, "DefaultReload") if f then t.DefaultReload = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Weapon local f = t and rawget(t, "GetActivity") if f then t.GetActivity = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Weapon local f = t and rawget(t, "GetDeploySpeed") if f then t.GetDeploySpeed = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Weapon local f = t and rawget(t, "GetHoldType") if f then t.GetHoldType = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Weapon local f = t and rawget(t, "GetMaxClip1") if f then t.GetMaxClip1 = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Weapon local f = t and rawget(t, "GetMaxClip2") if f then t.GetMaxClip2 = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Weapon local f = t and rawget(t, "GetNextPrimaryFire") if f then t.GetNextPrimaryFire = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Weapon local f = t and rawget(t, "GetNextSecondaryFire") if f then t.GetNextSecondaryFire = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Weapon local f = t and rawget(t, "GetPrimaryAmmoType") if f then t.GetPrimaryAmmoType = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Weapon local f = t and rawget(t, "GetPrintName") if f then t.GetPrintName = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Weapon local f = t and rawget(t, "GetSecondaryAmmoType") if f then t.GetSecondaryAmmoType = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Weapon local f = t and rawget(t, "GetSlot") if f then t.GetSlot = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Weapon local f = t and rawget(t, "GetSlotPos") if f then t.GetSlotPos = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Weapon local f = t and rawget(t, "GetWeaponViewModel") if f then t.GetWeaponViewModel = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Weapon local f = t and rawget(t, "GetWeaponWorldModel") if f then t.GetWeaponWorldModel = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Weapon local f = t and rawget(t, "GetWeight") if f then t.GetWeight = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Weapon local f = t and rawget(t, "HasAmmo") if f then t.HasAmmo = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Weapon local f = t and rawget(t, "IsScripted") if f then t.IsScripted = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Weapon local f = t and rawget(t, "IsWeaponVisible") if f then t.IsWeaponVisible = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Weapon local f = t and rawget(t, "LastShootTime") if f then t.LastShootTime = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Weapon local f = t and rawget(t, "SendWeaponAnim") if f then t.SendWeaponAnim = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Weapon local f = t and rawget(t, "SetActivity") if f then t.SetActivity = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Weapon local f = t and rawget(t, "SetClip1") if f then t.SetClip1 = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Weapon local f = t and rawget(t, "SetClip2") if f then t.SetClip2 = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Weapon local f = t and rawget(t, "SetDeploySpeed") if f then t.SetDeploySpeed = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Weapon local f = t and rawget(t, "SetHoldType") if f then t.SetHoldType = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.Weapon local f = t and rawget(t, "SetLastShootTime") if f then t.SetLastShootTime = function(...)
	local a1 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.Weapon local f = t and rawget(t, "SetNextPrimaryFire") if f then t.SetNextPrimaryFire = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.Weapon local f = t and rawget(t, "SetNextSecondaryFire") if f then t.SetNextSecondaryFire = function(...)
	local a1, a2 = ...
	if not isEnt(a1) then argerr(1, "Entity", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.PhysObj local f = t and rawget(t, "AddAngleVelocity") if f then t.AddAngleVelocity = function(...)
	local a1, a2 = ...
	if not isPhys(a1) then argerr(1, "PhysObj", a1, select("#", ...) >= 1, 2) end
	if not isV(a2) then argerr(2, "Vector", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.PhysObj local f = t and rawget(t, "AddGameFlag") if f then t.AddGameFlag = function(...)
	local a1, a2 = ...
	if not isPhys(a1) then argerr(1, "PhysObj", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.PhysObj local f = t and rawget(t, "AddVelocity") if f then t.AddVelocity = function(...)
	local a1, a2 = ...
	if not isPhys(a1) then argerr(1, "PhysObj", a1, select("#", ...) >= 1, 2) end
	if not isV(a2) then argerr(2, "Vector", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.PhysObj local f = t and rawget(t, "AlignAngles") if f then t.AlignAngles = function(...)
	local a1, a2, a3 = ...
	if not isPhys(a1) then argerr(1, "PhysObj", a1, select("#", ...) >= 1, 2) end
	if not isA(a2) then argerr(2, "Angle", a2, select("#", ...) >= 2, 2) end
	if not isA(a3) then argerr(3, "Angle", a3, select("#", ...) >= 3, 2) end
	return f(...)
end end end
do local t = metas.PhysObj local f = t and rawget(t, "ApplyForceCenter") if f then t.ApplyForceCenter = function(...)
	local a1, a2 = ...
	if not isPhys(a1) then argerr(1, "PhysObj", a1, select("#", ...) >= 1, 2) end
	if not isV(a2) then argerr(2, "Vector", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.PhysObj local f = t and rawget(t, "ApplyForceOffset") if f then t.ApplyForceOffset = function(...)
	local a1, a2, a3 = ...
	if not isPhys(a1) then argerr(1, "PhysObj", a1, select("#", ...) >= 1, 2) end
	if not isV(a2) then argerr(2, "Vector", a2, select("#", ...) >= 2, 2) end
	if not isV(a3) then argerr(3, "Vector", a3, select("#", ...) >= 3, 2) end
	return f(...)
end end end
do local t = metas.PhysObj local f = t and rawget(t, "ApplyTorqueCenter") if f then t.ApplyTorqueCenter = function(...)
	local a1, a2 = ...
	if not isPhys(a1) then argerr(1, "PhysObj", a1, select("#", ...) >= 1, 2) end
	if not isV(a2) then argerr(2, "Vector", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.PhysObj local f = t and rawget(t, "CalculateForceOffset") if f then t.CalculateForceOffset = function(...)
	local a1, a2, a3 = ...
	if not isPhys(a1) then argerr(1, "PhysObj", a1, select("#", ...) >= 1, 2) end
	if not isV(a2) then argerr(2, "Vector", a2, select("#", ...) >= 2, 2) end
	if not isV(a3) then argerr(3, "Vector", a3, select("#", ...) >= 3, 2) end
	return f(...)
end end end
do local t = metas.PhysObj local f = t and rawget(t, "CalculateVelocityOffset") if f then t.CalculateVelocityOffset = function(...)
	local a1, a2, a3 = ...
	if not isPhys(a1) then argerr(1, "PhysObj", a1, select("#", ...) >= 1, 2) end
	if not isV(a2) then argerr(2, "Vector", a2, select("#", ...) >= 2, 2) end
	if not isV(a3) then argerr(3, "Vector", a3, select("#", ...) >= 3, 2) end
	return f(...)
end end end
do local t = metas.PhysObj local f = t and rawget(t, "ClearGameFlag") if f then t.ClearGameFlag = function(...)
	local a1, a2 = ...
	if not isPhys(a1) then argerr(1, "PhysObj", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.PhysObj local f = t and rawget(t, "ComputeShadowControl") if f then t.ComputeShadowControl = function(...)
	local a1, a2 = ...
	if not isPhys(a1) then argerr(1, "PhysObj", a1, select("#", ...) >= 1, 2) end
	if not isTab(a2) then argerr(2, "table", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.PhysObj local f = t and rawget(t, "EnableCollisions") if f then t.EnableCollisions = function(...)
	local a1 = ...
	if not isPhys(a1) then argerr(1, "PhysObj", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.PhysObj local f = t and rawget(t, "EnableDrag") if f then t.EnableDrag = function(...)
	local a1 = ...
	if not isPhys(a1) then argerr(1, "PhysObj", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.PhysObj local f = t and rawget(t, "EnableGravity") if f then t.EnableGravity = function(...)
	local a1 = ...
	if not isPhys(a1) then argerr(1, "PhysObj", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.PhysObj local f = t and rawget(t, "EnableMotion") if f then t.EnableMotion = function(...)
	local a1 = ...
	if not isPhys(a1) then argerr(1, "PhysObj", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.PhysObj local f = t and rawget(t, "GetAABB") if f then t.GetAABB = function(...)
	local a1 = ...
	if not isPhys(a1) then argerr(1, "PhysObj", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.PhysObj local f = t and rawget(t, "GetAngleVelocity") if f then t.GetAngleVelocity = function(...)
	local a1 = ...
	if not isPhys(a1) then argerr(1, "PhysObj", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.PhysObj local f = t and rawget(t, "GetAngles") if f then t.GetAngles = function(...)
	local a1 = ...
	if not isPhys(a1) then argerr(1, "PhysObj", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.PhysObj local f = t and rawget(t, "GetContents") if f then t.GetContents = function(...)
	local a1 = ...
	if not isPhys(a1) then argerr(1, "PhysObj", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.PhysObj local f = t and rawget(t, "GetDamping") if f then t.GetDamping = function(...)
	local a1 = ...
	if not isPhys(a1) then argerr(1, "PhysObj", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.PhysObj local f = t and rawget(t, "GetEnergy") if f then t.GetEnergy = function(...)
	local a1 = ...
	if not isPhys(a1) then argerr(1, "PhysObj", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.PhysObj local f = t and rawget(t, "GetEntity") if f then t.GetEntity = function(...)
	local a1 = ...
	if not isPhys(a1) then argerr(1, "PhysObj", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.PhysObj local f = t and rawget(t, "GetFrictionSnapshot") if f then t.GetFrictionSnapshot = function(...)
	local a1 = ...
	if not isPhys(a1) then argerr(1, "PhysObj", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.PhysObj local f = t and rawget(t, "GetIndex") if f then t.GetIndex = function(...)
	local a1 = ...
	if not isPhys(a1) then argerr(1, "PhysObj", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.PhysObj local f = t and rawget(t, "GetInertia") if f then t.GetInertia = function(...)
	local a1 = ...
	if not isPhys(a1) then argerr(1, "PhysObj", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.PhysObj local f = t and rawget(t, "GetInvInertia") if f then t.GetInvInertia = function(...)
	local a1 = ...
	if not isPhys(a1) then argerr(1, "PhysObj", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.PhysObj local f = t and rawget(t, "GetInvMass") if f then t.GetInvMass = function(...)
	local a1 = ...
	if not isPhys(a1) then argerr(1, "PhysObj", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.PhysObj local f = t and rawget(t, "GetMass") if f then t.GetMass = function(...)
	local a1 = ...
	if not isPhys(a1) then argerr(1, "PhysObj", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.PhysObj local f = t and rawget(t, "GetMassCenter") if f then t.GetMassCenter = function(...)
	local a1 = ...
	if not isPhys(a1) then argerr(1, "PhysObj", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.PhysObj local f = t and rawget(t, "GetMaterial") if f then t.GetMaterial = function(...)
	local a1 = ...
	if not isPhys(a1) then argerr(1, "PhysObj", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.PhysObj local f = t and rawget(t, "GetMesh") if f then t.GetMesh = function(...)
	local a1 = ...
	if not isPhys(a1) then argerr(1, "PhysObj", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.PhysObj local f = t and rawget(t, "GetMeshConvexes") if f then t.GetMeshConvexes = function(...)
	local a1 = ...
	if not isPhys(a1) then argerr(1, "PhysObj", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.PhysObj local f = t and rawget(t, "GetName") if f then t.GetName = function(...)
	local a1 = ...
	if not isPhys(a1) then argerr(1, "PhysObj", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.PhysObj local f = t and rawget(t, "GetPos") if f then t.GetPos = function(...)
	local a1 = ...
	if not isPhys(a1) then argerr(1, "PhysObj", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.PhysObj local f = t and rawget(t, "GetPositionMatrix") if f then t.GetPositionMatrix = function(...)
	local a1 = ...
	if not isPhys(a1) then argerr(1, "PhysObj", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.PhysObj local f = t and rawget(t, "GetRotDamping") if f then t.GetRotDamping = function(...)
	local a1 = ...
	if not isPhys(a1) then argerr(1, "PhysObj", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.PhysObj local f = t and rawget(t, "GetShadowAngles") if f then t.GetShadowAngles = function(...)
	local a1 = ...
	if not isPhys(a1) then argerr(1, "PhysObj", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.PhysObj local f = t and rawget(t, "GetShadowPos") if f then t.GetShadowPos = function(...)
	local a1 = ...
	if not isPhys(a1) then argerr(1, "PhysObj", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.PhysObj local f = t and rawget(t, "GetSpeedDamping") if f then t.GetSpeedDamping = function(...)
	local a1 = ...
	if not isPhys(a1) then argerr(1, "PhysObj", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.PhysObj local f = t and rawget(t, "GetStress") if f then t.GetStress = function(...)
	local a1 = ...
	if not isPhys(a1) then argerr(1, "PhysObj", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.PhysObj local f = t and rawget(t, "GetSurfaceArea") if f then t.GetSurfaceArea = function(...)
	local a1 = ...
	if not isPhys(a1) then argerr(1, "PhysObj", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.PhysObj local f = t and rawget(t, "GetVelocity") if f then t.GetVelocity = function(...)
	local a1 = ...
	if not isPhys(a1) then argerr(1, "PhysObj", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.PhysObj local f = t and rawget(t, "GetVelocityAtPoint") if f then t.GetVelocityAtPoint = function(...)
	local a1, a2 = ...
	if not isPhys(a1) then argerr(1, "PhysObj", a1, select("#", ...) >= 1, 2) end
	if not isV(a2) then argerr(2, "Vector", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.PhysObj local f = t and rawget(t, "GetVolume") if f then t.GetVolume = function(...)
	local a1 = ...
	if not isPhys(a1) then argerr(1, "PhysObj", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.PhysObj local f = t and rawget(t, "HasGameFlag") if f then t.HasGameFlag = function(...)
	local a1, a2 = ...
	if not isPhys(a1) then argerr(1, "PhysObj", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.PhysObj local f = t and rawget(t, "IsAsleep") if f then t.IsAsleep = function(...)
	local a1 = ...
	if not isPhys(a1) then argerr(1, "PhysObj", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.PhysObj local f = t and rawget(t, "IsCollisionEnabled") if f then t.IsCollisionEnabled = function(...)
	local a1 = ...
	if not isPhys(a1) then argerr(1, "PhysObj", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.PhysObj local f = t and rawget(t, "IsDragEnabled") if f then t.IsDragEnabled = function(...)
	local a1 = ...
	if not isPhys(a1) then argerr(1, "PhysObj", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.PhysObj local f = t and rawget(t, "IsGravityEnabled") if f then t.IsGravityEnabled = function(...)
	local a1 = ...
	if not isPhys(a1) then argerr(1, "PhysObj", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.PhysObj local f = t and rawget(t, "IsMotionEnabled") if f then t.IsMotionEnabled = function(...)
	local a1 = ...
	if not isPhys(a1) then argerr(1, "PhysObj", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.PhysObj local f = t and rawget(t, "IsMoveable") if f then t.IsMoveable = function(...)
	local a1 = ...
	if not isPhys(a1) then argerr(1, "PhysObj", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.PhysObj local f = t and rawget(t, "IsPenetrating") if f then t.IsPenetrating = function(...)
	local a1 = ...
	if not isPhys(a1) then argerr(1, "PhysObj", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.PhysObj local f = t and rawget(t, "IsValid") if f then t.IsValid = function(...)
	local a1 = ...
	if not isPhys(a1) then argerr(1, "PhysObj", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.PhysObj local f = t and rawget(t, "LocalToWorld") if f then t.LocalToWorld = function(...)
	local a1, a2 = ...
	if not isPhys(a1) then argerr(1, "PhysObj", a1, select("#", ...) >= 1, 2) end
	if not isV(a2) then argerr(2, "Vector", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.PhysObj local f = t and rawget(t, "LocalToWorldVector") if f then t.LocalToWorldVector = function(...)
	local a1, a2 = ...
	if not isPhys(a1) then argerr(1, "PhysObj", a1, select("#", ...) >= 1, 2) end
	if not isV(a2) then argerr(2, "Vector", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.PhysObj local f = t and rawget(t, "OutputDebugInfo") if f then t.OutputDebugInfo = function(...)
	local a1 = ...
	if not isPhys(a1) then argerr(1, "PhysObj", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.PhysObj local f = t and rawget(t, "RecheckCollisionFilter") if f then t.RecheckCollisionFilter = function(...)
	local a1 = ...
	if not isPhys(a1) then argerr(1, "PhysObj", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.PhysObj local f = t and rawget(t, "RotateAroundAxis") if f then t.RotateAroundAxis = function(...)
	local a1, a2, a3 = ...
	if not isPhys(a1) then argerr(1, "PhysObj", a1, select("#", ...) >= 1, 2) end
	if not isV(a2) then argerr(2, "Vector", a2, select("#", ...) >= 2, 2) end
	local n3 = num(a3) if not n3 then argerr(3, "number", a3, select("#", ...) >= 3, 2) end a3 = n3
	return f(a1, a2, a3, select(4, ...))
end end end
do local t = metas.PhysObj local f = t and rawget(t, "SetAngleDragCoefficient") if f then t.SetAngleDragCoefficient = function(...)
	local a1, a2 = ...
	if not isPhys(a1) then argerr(1, "PhysObj", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.PhysObj local f = t and rawget(t, "SetAngleVelocity") if f then t.SetAngleVelocity = function(...)
	local a1, a2 = ...
	if not isPhys(a1) then argerr(1, "PhysObj", a1, select("#", ...) >= 1, 2) end
	if not isV(a2) then argerr(2, "Vector", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.PhysObj local f = t and rawget(t, "SetAngleVelocityInstantaneous") if f then t.SetAngleVelocityInstantaneous = function(...)
	local a1, a2 = ...
	if not isPhys(a1) then argerr(1, "PhysObj", a1, select("#", ...) >= 1, 2) end
	if not isV(a2) then argerr(2, "Vector", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.PhysObj local f = t and rawget(t, "SetAngles") if f then t.SetAngles = function(...)
	local a1, a2 = ...
	if not isPhys(a1) then argerr(1, "PhysObj", a1, select("#", ...) >= 1, 2) end
	if not isA(a2) then argerr(2, "Angle", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.PhysObj local f = t and rawget(t, "SetBuoyancyRatio") if f then t.SetBuoyancyRatio = function(...)
	local a1, a2 = ...
	if not isPhys(a1) then argerr(1, "PhysObj", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.PhysObj local f = t and rawget(t, "SetContents") if f then t.SetContents = function(...)
	local a1, a2 = ...
	if not isPhys(a1) then argerr(1, "PhysObj", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.PhysObj local f = t and rawget(t, "SetDamping") if f then t.SetDamping = function(...)
	local a1, a2, a3 = ...
	if not isPhys(a1) then argerr(1, "PhysObj", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	local n3 = num(a3) if not n3 then argerr(3, "number", a3, select("#", ...) >= 3, 2) end a3 = n3
	return f(a1, a2, a3, select(4, ...))
end end end
do local t = metas.PhysObj local f = t and rawget(t, "SetDragCoefficient") if f then t.SetDragCoefficient = function(...)
	local a1, a2 = ...
	if not isPhys(a1) then argerr(1, "PhysObj", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.PhysObj local f = t and rawget(t, "SetInertia") if f then t.SetInertia = function(...)
	local a1, a2 = ...
	if not isPhys(a1) then argerr(1, "PhysObj", a1, select("#", ...) >= 1, 2) end
	if not isV(a2) then argerr(2, "Vector", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.PhysObj local f = t and rawget(t, "SetMass") if f then t.SetMass = function(...)
	local a1, a2 = ...
	if not isPhys(a1) then argerr(1, "PhysObj", a1, select("#", ...) >= 1, 2) end
	local n2 = num(a2) if not n2 then argerr(2, "number", a2, select("#", ...) >= 2, 2) end a2 = n2
	return f(a1, a2, select(3, ...))
end end end
do local t = metas.PhysObj local f = t and rawget(t, "SetMaterial") if f then t.SetMaterial = function(...)
	local a1, a2 = ...
	if not isPhys(a1) then argerr(1, "PhysObj", a1, select("#", ...) >= 1, 2) end
	if not str(a2) then argerr(2, "string", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.PhysObj local f = t and rawget(t, "SetVelocity") if f then t.SetVelocity = function(...)
	local a1, a2 = ...
	if not isPhys(a1) then argerr(1, "PhysObj", a1, select("#", ...) >= 1, 2) end
	if not isV(a2) then argerr(2, "Vector", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.PhysObj local f = t and rawget(t, "SetVelocityInstantaneous") if f then t.SetVelocityInstantaneous = function(...)
	local a1, a2 = ...
	if not isPhys(a1) then argerr(1, "PhysObj", a1, select("#", ...) >= 1, 2) end
	if not isV(a2) then argerr(2, "Vector", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.PhysObj local f = t and rawget(t, "Sleep") if f then t.Sleep = function(...)
	local a1 = ...
	if not isPhys(a1) then argerr(1, "PhysObj", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.PhysObj local f = t and rawget(t, "UpdateShadow") if f then t.UpdateShadow = function(...)
	local a1, a2, a3, a4 = ...
	if not isPhys(a1) then argerr(1, "PhysObj", a1, select("#", ...) >= 1, 2) end
	if not isV(a2) then argerr(2, "Vector", a2, select("#", ...) >= 2, 2) end
	if not isA(a3) then argerr(3, "Angle", a3, select("#", ...) >= 3, 2) end
	local n4 = num(a4) if not n4 then argerr(4, "number", a4, select("#", ...) >= 4, 2) end a4 = n4
	return f(a1, a2, a3, a4, select(5, ...))
end end end
do local t = metas.PhysObj local f = t and rawget(t, "Wake") if f then t.Wake = function(...)
	local a1 = ...
	if not isPhys(a1) then argerr(1, "PhysObj", a1, select("#", ...) >= 1, 2) end
	return f(...)
end end end
do local t = metas.PhysObj local f = t and rawget(t, "WorldToLocal") if f then t.WorldToLocal = function(...)
	local a1, a2 = ...
	if not isPhys(a1) then argerr(1, "PhysObj", a1, select("#", ...) >= 1, 2) end
	if not isV(a2) then argerr(2, "Vector", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
do local t = metas.PhysObj local f = t and rawget(t, "WorldToLocalVector") if f then t.WorldToLocalVector = function(...)
	local a1, a2 = ...
	if not isPhys(a1) then argerr(1, "PhysObj", a1, select("#", ...) >= 1, 2) end
	if not isV(a2) then argerr(2, "Vector", a2, select("#", ...) >= 2, 2) end
	return f(...)
end end end
