local argerr = __lemni_argerr
local select, rawtype, tonumber, tostring, type = select, __lemni_rawtype, tonumber, tostring, type
do
	local EM = __lemni_metas.Entity
	local inner = rawget(EM, "Remove")
	local REM = setmetatable({}, { __mode = "k" })
	if inner then
		EM.Remove = function(self, ...)
			if REM[self] then return end
			if IsValid(self) then REM[self] = true end
			return inner(self, ...)
		end
	end
end

__lemni_timer_dump = timer.__lemni_dump
timer.__lemni_dump = nil
__lemni_shared_random_int = util.__lemni_shared_random_int
util.__lemni_shared_random_int = nil
__lemni_seeded_animation_index = util.__lemni_seeded_animation_index
util.__lemni_seeded_animation_index = nil
sound.GetActorGender = nil
jit.security = nil
debug.setlocal, debug.setupvalue, debug.upvalueid, debug.upvaluejoin = nil, nil, nil, nil
do
	local raw = debug.gethook
	function debug.gethook(...)
		local f, m, c = raw(...)
		if type(f) ~= "function" then return end
		return f, m, c
	end
end

local function isstr(v) local t = rawtype(v) return t == "string" or t == "number" end

do
	local raw_status = jit.status
	function jit.status(...)
		local r = { raw_status(...) }
		if r[2] ~= "SSE2" and r[2] ~= nil then table.insert(r, 2, "SSE2") end
		return unpack(r, 1, table.maxn(r))
	end
	function jit.attach(...) error("vmevent API disabled", 2) end
end

do
	local AE = { [0] = "AE_EMPTY", [1] = "AE_NPC_LEFTFOOT", [2] = "AE_NPC_RIGHTFOOT", [3] = "AE_NPC_BODYDROP_LIGHT", [4] = "AE_NPC_BODYDROP_HEAVY", [5] = "AE_NPC_SWISHSOUND", [6] = "AE_NPC_180TURN", [7] = "AE_NPC_ITEM_PICKUP", [8] = "AE_NPC_WEAPON_DROP", [9] = "AE_NPC_WEAPON_SET_SEQUENCE_NAME", [10] = "AE_NPC_WEAPON_SET_SEQUENCE_NUMBER", [11] = "AE_NPC_WEAPON_SET_ACTIVITY", [12] = "AE_NPC_HOLSTER", [13] = "AE_NPC_DRAW", [14] = "AE_NPC_WEAPON_FIRE", [15] = "AE_CL_PLAYSOUND", [16] = "AE_SV_PLAYSOUND", [17] = "AE_CL_STOPSOUND", [18] = "AE_START_SCRIPTED_EFFECT", [19] = "AE_STOP_SCRIPTED_EFFECT", [20] = "AE_CLIENT_EFFECT_ATTACH", [21] = "AE_MUZZLEFLASH", [22] = "AE_NPC_MUZZLEFLASH", [23] = "AE_THUMPER_THUMP", [24] = "AE_AMMOCRATE_PICKUP_AMMO", [25] = "AE_NPC_RAGDOLL", [26] = "AE_NPC_ADDGESTURE", [27] = "AE_NPC_RESTARTGESTURE", [28] = "AE_NPC_ATTACK_BROADCAST", [29] = "AE_NPC_HURT_INTERACTION_PARTNER", [30] = "AE_NPC_SET_INTERACTION_CANTDIE", [31] = "AE_SV_DUSTTRAIL", [32] = "AE_CL_CREATE_PARTICLE_EFFECT", [33] = "AE_CL_STOP_PARTICLE_EFFECT", [34] = "AE_CL_ADD_PARTICLE_EFFECT_CP", [35] = "AE_RAGDOLL", [36] = "AE_CL_ENABLE_BODYGROUP", [37] = "AE_CL_DISABLE_BODYGROUP", [38] = "AE_CL_BODYGROUP_SET_VALUE", [39] = "AE_CL_BODYGROUP_SET_VALUE_CMODEL_WPN", [40] = "AE_WPN_PRIMARYATTACK", [41] = "AE_WPN_INCREMENTAMMO", [42] = "AE_WPN_HIDE", [43] = "AE_WPN_UNHIDE", [44] = "AE_WPN_PLAYWPNSOUND", [45] = "CL_EVENT_EJECTBRASS1" }
	function util.GetAnimEventNameByID(...)
		local id = ...
		local n = rawtype(id) == "number" and id or (rawtype(id) == "string" and tonumber(id))
		if not n then argerr(1, "number", id, select("#", ...) > 0, 2) end
		return AE[math.floor(n)] or ""
	end
end

do
	local raw = util.IsInWorld
	function util.IsInWorld(v) if not isvector(v) then return false end return raw(v) end
end

do
	local raw = util.GetModelMeshes
	function util.GetModelMeshes(...)
		local m = ...
		if not isstr(m) then argerr(1, "string", m, select("#", ...) > 0, 2) end
		local lod, bg = select(2, ...)
		if lod ~= nil and not tonumber(lod) then argerr(2, "number", lod, true, 2) end
		if bg ~= nil and not tonumber(bg) then argerr(3, "number", bg, true, 2) end
		if not util.IsValidModel(tostring(m)) then return end
		return raw(...)
	end
end

for _, n in ipairs({ "BeamRingPoint", "BubbleTrail", "Bubbles" }) do
	local f = effects[n]
	if f then
		effects[n] = function(...)
			local v = ...
			if not isvector(v) then argerr(1, "Vector", v, select("#", ...) > 0, 2) end
			return f(...)
		end
	end
end

do
	function game.GetWindSpeed(...)
		local v = ...
		if v ~= nil and not isvector(v) then argerr(1, "Vector", v, true, 2) end
		return Vector(0, 0, 0)
	end
end

do
	local function strwrap(name, onmissing)
		local raw = timer[name]
		timer[name] = function(...)
			local n = ...
			if not isstr(n) then argerr(1, "string", n, select("#", ...) > 0, 2) end
			if onmissing and not timer.Exists(n) then return end
			return raw(...)
		end
	end
	strwrap("Exists")
	strwrap("IsPaused", true)
	strwrap("RepsLeft", true)
	strwrap("TimeLeft", true)
end

do
	local raw_info = steamworks.FileInfo
	function steamworks.FileInfo(...)
		local id, cb = ...
		if not isstr(id) then argerr(1, "string", id, select("#", ...) > 0, 2) end
		if not tonumber(id) then return end
		if type(cb) ~= "function" then argerr(2, "function", cb, select("#", ...) >= 2, 2) end
		return raw_info(...)
	end
	local raw_list = steamworks.GetList
	function steamworks.GetList(...)
		local c = select("#", ...)
		local a = { ... }
		if not isstr(a[1]) then argerr(1, "string", a[1], c >= 1, 2) end
		for _, i in ipairs({ 3, 4, 5 }) do
			local v = a[i]
			if rawtype(v) ~= "number" and not (rawtype(v) == "string" and tonumber(v)) then argerr(i, "number", v, c >= i, 2) end
		end
		if type(a[7]) ~= "function" then argerr(7, "function", a[7], c >= 7, 2) end
		return raw_list(...)
	end
end

do
	local raw = ents.FindByClass
	function ents.FindByClass(...)
		local p = ...
		if not isstr(p) then argerr(1, "string", p, select("#", ...) > 0, 2) end
		return raw(tostring(p))
	end
	local rawn = ents.FindByName
	function ents.FindByName(...)
		local n = ...
		if select("#", ...) == 0 then argerr(1, "string", {}, true, 2) end
		if not isstr(n) then argerr(1, "string", n, true, 2) end
		return rawn(tostring(n))
	end
	local rawm = ents.GetMapCreatedEntity
	function ents.GetMapCreatedEntity(...)
		local id = ...
		if rawtype(id) ~= "number" and not (rawtype(id) == "string" and tonumber(id)) then argerr(1, "number", id, select("#", ...) > 0, 2) end
		local e = rawm(...)
		if not IsValid(e) then return end
		return e
	end
end

do
	function ai.GetScheduleID(...)
		local n = ...
		if not isstr(n) then argerr(1, "string", n, select("#", ...) > 0, 2) end
		n = tostring(n)
		local v = n:find("^SCHED_") and rawget(_G, n)
		if rawtype(v) == "number" then return v end
		return -1
	end
	local rl, rm = ai.GetSquadLeader, ai.GetSquadMembers
	function ai.GetSquadMembers(...)
		local n = ...
		if not isstr(n) then argerr(1, "string", n, select("#", ...) > 0, 2) end
		local t = rm(...)
		if type(t) ~= "table" or #t == 0 then return end
		return t
	end
	function ai.GetSquadLeader(...)
		local n = ...
		if not isstr(n) then argerr(1, "string", n, select("#", ...) > 0, 2) end
		local t = rm(...)
		if type(t) ~= "table" or #t == 0 then return end
		return rl(...)
	end
end

do
	local EM, PM = FindMetaTable("Entity"), FindMetaTable("Player")
	local function isent(v) return IsEntity(v) end
	local r_los = EM.IsLineOfSightClear
	function EM.IsLineOfSightClear(...)
		local e = ...
		if not isent(e) then argerr(1, "entity", e, select("#", ...) >= 1, 2) end
		return r_los(...)
	end
	local r_pt = EM.SetPreventTransmit
	function EM.SetPreventTransmit(...)
		local e, p = ...
		if not isent(e) then argerr(1, "Entity", e, select("#", ...) >= 1, 2) end
		if rawtype(p) == "table" then return r_pt(...) end
		if not isent(p) then argerr(2, "Entity", p, select("#", ...) >= 2, 2) end
		if not IsValid(p) or not p:IsPlayer() then error("Player entity is NULL or not a player (!?)", 2) end
		return r_pt(...)
	end
	local r_sls = EM.StopLoopingSound
	function EM.StopLoopingSound(...)
		local e, id = ...
		if rawtype(id) ~= "number" and not (rawtype(id) == "string" and tonumber(id)) then argerr(2, "number", id, select("#", ...) >= 2, 2) end
		if not isent(e) then argerr(1, "Entity", e, select("#", ...) >= 1, 2) end
		return r_sls(...)
	end
	local r_gi = PM.GetInfo
	function PM.GetInfo(...)
		local p, k = ...
		if not isstr(k) then argerr(2, "string", k, select("#", ...) >= 2, 2) end
		if not isent(p) then argerr(1, "Entity", p, select("#", ...) >= 1, 2) end
		return r_gi(...)
	end
	local r_gin = PM.GetInfoNum
	function PM.GetInfoNum(...)
		local p, k, d = ...
		if not isstr(k) then argerr(2, "string", k, select("#", ...) >= 2, 2) end
		if rawtype(d) ~= "number" and not (rawtype(d) == "string" and tonumber(d)) then argerr(3, "number", d, select("#", ...) >= 3, 2) end
		if not isent(p) then argerr(1, "Entity", p, select("#", ...) >= 1, 2) end
		return r_gin(...)
	end
	local r_pw = PM.PickupWeapon
	function PM.PickupWeapon(...)
		local p, w = ...
		if not isent(p) then argerr(1, "Entity", p, select("#", ...) >= 1, 2) end
		if not isent(w) then argerr(2, "Entity", w, select("#", ...) >= 2, 2) end
		if not IsValid(w) or not w:IsWeapon() then error("Weapon is NULL/Not a Weapon", 2) end
		return r_pw(...)
	end
end

do
	local EM, PM = FindMetaTable("Entity"), FindMetaTable("Player")
	local WM = FindMetaTable("Weapon")
	__lemni_ehidden = {}
	for _, k in ipairs({ "Team", "GetUseType", "GetSerialNumber", "BecomeRagdollOnClient", "SetEffects", "AddVCDSequenceToGestureSlot", "AddGestureSequenceDuration", "BecomeRagdoll", "FastRemoveLayer", "GetEyeTarget", "GetLayerActivity", "GetLayerPriority", "GetModelKeyValues", "GetNWVar", "GetNWVarProxy", "GetNetworkedNumber", "GetNetworkedVarProxy", "GetNumAnimOverlays", "GetNumLayers", "GetPropData", "GetTrigger", "InvalidateBoneCache", "IsPlayingScene", "SetLayerNoRestore", "SetMapTriggerOutputs", "SetNWVar", "SetNumAnimOverlays", "SetNumLayers", "SetupBones", "StopParticlesNamed", "StopParticlesWithNameAndAttachment" }) do
		__lemni_ehidden[k] = rawget(EM, k)
		EM[k] = nil
	end
	for _, k in ipairs({ "GetDeathTime", "GetSuppressPickupNotices", "IsMuted", "IsObserver", "SnapEyeAngles", "VoiceVolume" }) do
		PM[k] = nil
	end
	if WM then WM.GetInReload = nil end
	for _, k in ipairs({ "SetAnimation", "EyeAngles", "EyePos" }) do
		local pf, ef = rawget(PM, k), rawget(EM, k)
		if pf and ef then
			EM[k] = function(self, ...)
				if IsEntity(self) and self:IsPlayer() then return pf(self, ...) end
				return ef(self, ...)
			end
			PM[k] = nil
		end
	end
	local pteam = rawget(PM, "Team")
	local eteam = __lemni_ehidden.Team
	function __lemni_eteam(e)
		if not IsValid(e) then return 0 end
		if e:IsPlayer() and pteam then return pteam(e) end
		return eteam and eteam(e) or 0
	end
	local fns = {}
	for k, f in pairs(__lemni_ehidden) do fns[k] = f end
	setmetatable(__lemni_ehidden, { __index = function(_, k) return function() return 0 end end })
end

do
	local dgetmt = debug.getmetatable
	local fgetmt = __lemni_rawgetmt
	local function isEnt(v)
		if rawtype(v) ~= "userdata" then return false end
		local mt = fgetmt(v)
		if rawtype(mt) == "table" and rawget(mt, "MetaID") == 9 then return true end
		mt = dgetmt(v)
		return mt ~= nil and rawget(mt, "MetaID") == 9
	end
	local function isnum(v) local t = rawtype(v) return t == "number" or (t == "string" and tonumber(v) ~= nil) end
	local CHK = {
		n = isnum,
		["n?"] = function(v) return v == nil or isnum(v) end,
		s = isstr,
		["s?"] = function(v) return v == nil or isstr(v) end,
		["t?"] = function(v) return v == nil or rawtype(v) == "table" end,
		["E?"] = function(v) return v == nil or isEnt(v) end,
		V = isvector,
	}
	local NAVMT, RFMT = FindMetaTable("CNavArea"), FindMetaTable("CRecipientFilter")
	local function isNav(v) return v ~= nil and dgetmt(v) == NAVMT end
	CHK.N = isNav
	CHK["N?"] = function(v) return v == nil or isNav(v) end
	CHK["V?"] = function(v) return v == nil or isvector(v) end
	CHK.VN = function(v) return isvector(v) or isNav(v) end
	CHK.R = function(v) return rawtype(v) == "table" or (v ~= nil and dgetmt(v) == RFMT) end
	local EXP = { n = "number", ["n?"] = "number", s = "string", ["s?"] = "string", ["t?"] = "table", ["E?"] = "Entity", V = "Vector", ["V?"] = "Vector", VN = "Vector", N = "CNavArea", ["N?"] = "CNavArea", R = "CRecipientFilter" }
	local function anyself() return true end
	local function wrapg(meta, name, selfchk, selfname, p1, k1, p2, k2)
		local f = meta and rawget(meta, name)
		if not f then return end
		local c1, e1 = CHK[k1], EXP[k1]
		local c2, e2 = k2 and CHK[k2], k2 and EXP[k2]
		if c2 then
			meta[name] = function(...)
				local n = select("#", ...)
				local s = ...
				if not selfchk(s) then argerr(1, selfname, s, n >= 1, 2) end
				local v = (select(p1, ...))
				if not c1(v) then argerr(p1, e1, v, n >= p1, 2) end
				v = (select(p2, ...))
				if not c2(v) then argerr(p2, e2, v, n >= p2, 2) end
				return f(...)
			end
		else
			meta[name] = function(...)
				local n = select("#", ...)
				local s = ...
				if not selfchk(s) then argerr(1, selfname, s, n >= 1, 2) end
				local v = (select(p1, ...))
				if not c1(v) then argerr(p1, e1, v, n >= p1, 2) end
				return f(...)
			end
		end
	end
	local function wrapm(meta, name, ...) return wrapg(meta, name, isEnt, "Entity", ...) end
	local NM = NAVMT
	for _, k in ipairs({ "AddAttributes", "GetAdjacentAreasAtSide", "GetAdjacentCountAtSide", "GetCorner", "GetIncomingConnectionsAtSide", "GetLaddersAtSide", "GetRandomAdjacentAreaAtSide", "HasAttributes", "MarkAsDamaging", "PlaceOnGround", "RemoveAttributes", "SetAttributes", "SetCostSoFar", "SetTotalCost" }) do wrapg(NM, k, isNav, "CNavArea", 2, "n") end
	for _, k in ipairs({ "GetAdjacentAreaDistances", "GetHidingSpots", "GetIncomingConnectionDistances", "IsBlocked", "MarkAsBlocked", "MarkAsUnblocked" }) do wrapg(NM, k, isNav, "CNavArea", 2, "n?") end
	for _, k in ipairs({ "AddHidingSpot", "ComputeDirection", "GetClosestPointOnArea", "GetZ", "IsOverlapping", "IsPartiallyVisible", "IsVisible" }) do wrapg(NM, k, isNav, "CNavArea", 2, "V") end
	for _, k in ipairs({ "ComputeAdjacentConnectionHeightChange", "ComputeGroundHeightChange", "ConnectTo", "IsCompletelyVisible", "IsConnected", "IsConnectedAtSide", "IsCoplanar", "IsOverlappingArea", "IsPotentiallyVisible" }) do wrapg(NM, k, isNav, "CNavArea", 2, "N") end
	wrapg(NM, "Contains", isNav, "CNavArea", 2, "VN")
	wrapg(NM, "GetLightIntensity", isNav, "CNavArea", 2, "V?")
	wrapg(NM, "SetParent", isNav, "CNavArea", 2, "N?")
	wrapg(NM, "SetPlace", isNav, "CNavArea", 2, "s")
	wrapg(NM, "SetCorner", isNav, "CNavArea", 2, "n", 3, "V")
	wrapg(FindMetaTable("ConVar"), "IsFlagSet", anyself, "ConVar", 2, "n")
	wrapg(FindMetaTable("CEffectData"), "SetEntity", anyself, "CEffectData", 2, "E?")
	wrapg(RFMT, "AddPlayers", anyself, "CRecipientFilter", 2, "R")
	wrapg(RFMT, "RemovePlayers", anyself, "CRecipientFilter", 2, "R")
	wrapg(FindMetaTable("Vector"), "Random", isvector, "Vector", 2, "n?", 3, "n?")
	wrapg(FindMetaTable("Angle"), "Random", isangle, "Angle", 2, "n?", 3, "n?")
	local EM, PM = FindMetaTable("Entity"), FindMetaTable("Player")
	wrapm(EM, "ClearAllOutputs", 2, "s?")
	wrapm(EM, "CreateBoneFollowers", 2, "t?")
	wrapm(EM, "Dissolve", 2, "n?", 3, "n?")
	wrapm(EM, "DropToFloor", 2, "n?", 3, "E?")
	wrapm(EM, "EmitStepSound", 3, "n?")
	wrapm(EM, "GetPhysicsAttacker", 2, "n?")
	wrapm(EM, "GetSequenceMovement", 2, "n", 3, "n?")
	wrapm(EM, "SetCollisionGroup", 2, "n")
	wrapm(EM, "SetDTEntity", 3, "E?", 2, "n")
	wrapm(EM, "SetEntity", 3, "E?", 2, "s")
	wrapm(EM, "SetGroundEntity", 2, "E?")
	wrapm(EM, "SetLightingOriginEntity", 2, "E?")
	wrapm(EM, "SetOwner", 2, "E?")
	wrapm(EM, "SetMaterial", 2, "s?")
	wrapm(EM, "SetMoveType", 2, "n")
	wrapm(EM, "SetSolid", 2, "n")
	wrapm(EM, "SetPos", 2, "V")
	wrapm(EM, "SetSubMaterial", 2, "n?")
	wrapm(PM, "PlayStepSound", 2, "n?")
	wrapm(PM, "SetFOV", 2, "n", 3, "n?")
	wrapm(PM, "SetHoveredWidget", 2, "E?")
	wrapm(PM, "SetPressedWidget", 2, "E?")
	wrapm(PM, "SetHull", 2, "V", 3, "V")
	wrapm(PM, "SetHullDuck", 2, "V", 3, "V")
	wrapm(PM, "SetLaggedMovementValue", 2, "n")
	local DMGMT, LADMT = FindMetaTable("CTakeDamageInfo"), FindMetaTable("CNavLadder")
	CHK.E = isEnt
	CHK.D = function(v) return v ~= nil and dgetmt(v) == DMGMT end
	CHK.b = function(v) return rawtype(v) == "boolean" end
	CHK.t = function(v) return rawtype(v) == "table" end
	EXP.E, EXP.D, EXP.b, EXP.t = "Entity", "CTakeDamageInfo", "boolean", "table"
	local function wrapl(meta, name, selfchk, selfname, spec)
		local f = meta and rawget(meta, name)
		if not f then return end
		local n = #spec
		local pos, chk, exp, nb = {}, {}, {}, {}
		for k = 1, n do
			local kind = spec[k][2]
			pos[k] = spec[k][1]
			if kind == "NB" then
				nb[k] = true
				chk[k], exp[k] = isEnt, "Entity"
			else
				chk[k], exp[k] = CHK[kind], EXP[kind]
			end
		end
		if n == 1 then
			local p1, c1, x1, b1 = pos[1], chk[1], exp[1], nb[1]
			meta[name] = function(...)
				local s = ...
				if not selfchk(s) then argerr(1, selfname, s, select("#", ...) >= 1, 2) end
				local v = (select(p1, ...))
				if b1 and v == nil then error("Tried to use a NULL nextbot!", 2) end
				if not c1(v) then argerr(p1, x1, v, select("#", ...) >= p1, 2) end
				return f(...)
			end
			return
		end
		if n == 2 then
			local p1, c1, x1, b1 = pos[1], chk[1], exp[1], nb[1]
			local p2, c2, x2, b2 = pos[2], chk[2], exp[2], nb[2]
			meta[name] = function(...)
				local s = ...
				if not selfchk(s) then argerr(1, selfname, s, select("#", ...) >= 1, 2) end
				local v = (select(p1, ...))
				if b1 and v == nil then error("Tried to use a NULL nextbot!", 2) end
				if not c1(v) then argerr(p1, x1, v, select("#", ...) >= p1, 2) end
				v = (select(p2, ...))
				if b2 and v == nil then error("Tried to use a NULL nextbot!", 2) end
				if not c2(v) then argerr(p2, x2, v, select("#", ...) >= p2, 2) end
				return f(...)
			end
			return
		end
		meta[name] = function(...)
			local c = select("#", ...)
			local s = ...
			if not selfchk(s) then argerr(1, selfname, s, c >= 1, 2) end
			for k = 1, n do
				local p = pos[k]
				local v = (select(p, ...))
				if nb[k] and v == nil then error("Tried to use a NULL nextbot!", 2) end
				if not chk[k](v) then argerr(p, exp[k], v, c >= p, 2) end
			end
			return f(...)
		end
	end
	local function isLad(v) return v ~= nil and dgetmt(v) == LADMT end
	for _, k in ipairs({ "ConnectTo", "IsConnectedAtSide", "SetBottomArea", "SetTopBehindArea", "SetTopForwardArea", "SetTopLeftArea", "SetTopRightArea" }) do wrapl(LADMT, k, isLad, "CNavLadder", { { 2, "N" } }) end
	wrapl(LADMT, "GetPosAtHeight", isLad, "CNavLadder", { { 2, "n" } })
	if LADMT then LADMT.Draw = nil end
	local SPMT = FindMetaTable("CSoundPatch")
	for _, k in ipairs({ "ChangePitch", "ChangeVolume", "FadeOut", "SetDSP", "SetSoundLevel" }) do wrapl(SPMT, k, anyself, "CSoundPatch", { { 2, "n" } }) end
	wrapl(SPMT, "PlayEx", anyself, "CSoundPatch", { { 3, "n" }, { 2, "n" } })
	local FMT = FindMetaTable("File")
	for _, k in ipairs({ "WriteDouble", "WriteFloat", "WriteLong", "WriteShort", "WriteULong", "WriteUShort" }) do
		local f = FMT and rawget(FMT, k)
		if f then FMT[k] = function(self, v, ...) return f(self, tonumber(v) or 0, ...) end end
	end
	wrapl(FMT, "Read", anyself, "File", { { 2, "n?" } })
	for _, k in ipairs({ "Seek", "Skip", "WriteByte" }) do wrapl(FMT, k, anyself, "File", { { 2, "n" } }) end
	wrapl(FMT, "WriteUInt64", anyself, "File", { { 2, "s" } })
	local NPCM = FindMetaTable("NPC")
	local function npc(k, spec) wrapl(NPCM, k, isEnt, "Entity", spec) end
	for _, k in ipairs({ "CapabilitiesAdd", "CapabilitiesHas", "CapabilitiesRemove", "ClearCondition", "ConditionName", "HasCondition", "IsCurrentSchedule", "SetActivity", "SetArrivalActivity", "SetArrivalDistance", "SetArrivalSequence", "SetArrivalSpeed", "SetCondition", "SetCurrentWeaponProficiency", "SetFOV", "SetHullType", "SetIdealActivity", "SetIdealSequence", "SetIdealYaw", "SetMaxLookDistance", "SetMoveDelay", "SetMoveInterval", "SetMovementActivity", "SetMovementSequence", "SetNPCState", "SetNavType", "SetSchedule", "SetTaskStatus" }) do npc(k, { { 2, "n" } }) end
	for _, k in ipairs({ "SetIdealYawAndUpdate", "StartEngineTask" }) do npc(k, { { 2, "n" }, { 3, "n?" } }) end
	for _, k in ipairs({ "ClearEnemyMemory", "DropWeapon", "GetEnemyFirstTimeSeen", "GetEnemyLastKnownPos", "GetEnemyLastSeenPos", "GetEnemyLastTimeSeen", "GetLastTimeTookDamageFromEnemy", "GetTimeEnemyLastReacquired", "HasEnemyEluded", "HasEnemyMemory", "MarkEnemyAsEluded", "SetEnemy" }) do npc(k, { { 2, "E?" } }) end
	for _, k in ipairs({ "AddRelationship", "ConditionID", "GetWeapon", "Give", "SetExpression", "TaskFail" }) do npc(k, { { 2, "s" } }) end
	for _, k in ipairs({ "Disposition", "IsUnforgettable", "IsUnreachable", "SetTarget", "SetUnforgettable", "TargetOrder" }) do npc(k, { { 2, "E" } }) end
	for _, k in ipairs({ "GetBestSoundHint", "GetMinMoveStopDist", "UpdateYaw" }) do npc(k, { { 2, "n?" } }) end
	for _, k in ipairs({ "MoveOrder", "SetArrivalDirection", "SetLastPosition", "SetMoveVelocity", "SetViewOffset" }) do npc(k, { { 2, "V" } }) end
	for _, k in ipairs({ "AddEntityRelationship", "IgnoreEnemyUntil" }) do npc(k, { { 3, "n" }, { 2, "E" } }) end
	npc("AutoMovement", { { 2, "n" }, { 3, "E?" } })
	npc("BecomeRagdoll", { { 2, "D" } })
	npc("MoveClimbExec", { { 6, "n" } })
	npc("SetForceCrouch", { { 2, "b" } })
	npc("SetIgnoreConditions", { { 2, "t" } })
	npc("SetSquad", { { 2, "s?" } })
	npc("UpdateEnemyMemory", { { 3, "V" } })
	if NPCM then
		for _, k in ipairs({ "FindCoverPos", "GetHintGroup", "GetHintNode", "GetSquadSlot", "IsStrategySlotRangeOccupied", "OccupyStrategySlot", "OccupyStrategySlotRange", "SetHintGroup", "VacateStrategySlot" }) do NPCM[k] = nil end
	end
	local PFM = FindMetaTable("PathFollower")
	for _, k in ipairs({ "Chase", "Compute", "Update" }) do wrapl(PFM, k, anyself, "PathFollower", { { 2, "NB" } }) end
	wrapl(PFM, "GetClosestPosition", anyself, "PathFollower", { { 2, "V" } })
	for _, k in ipairs({ "GetPositionOnPath", "MoveCursor", "MoveCursorTo", "SetGoalTolerance", "SetMinLookAheadDistance" }) do wrapl(PFM, k, anyself, "PathFollower", { { 2, "n" } }) end
	wrapl(PFM, "MoveCursorToClosestPosition", anyself, "PathFollower", { { 3, "n?" }, { 2, "V" } })
end

if jit and jit.util then
	local ju = jit.util
	local fi, fbc = ju.funcinfo, ju.funcbc
	local rshift = bit.rshift
	local function internal(f)
		if rawtype(f) ~= "function" then return false end
		local r = fi(f)
		local src = r and r.source
		return rawtype(src) == "string" and src:sub(1, 6) == "=lemni"
	end
	local function beta3(id)
		if id < 22 then return id end
		if id <= 25 then return nil end
		if id <= 121 then return id - 4 end
		if id <= 127 then return id - 10 end
		if id <= 147 then return id - 11 end
		return id - 12
	end
	local MAP = {}
	local t = {}
	for k, v in pairs(ju) do t[k] = v end
	t.funck = function() return nil end
	t.funcuvname = function() return nil end
	t.traceinfo = function() return nil end
	t.traceir = function() return nil end
	t.tracek = function() return nil end
	t.tracesnap = function() return nil end
	t.ircalladdr = function() return 0 end
	t.traceexitstub = function() return 0 end
	t.tracemc = function() return 0, 0 end
	t.funcinfo = function(f, pc)
		local e = MAP[f]
		if e then return { addr = 0, ffid = e[1], upvalues = e[2] } end
		if internal(f) then return { addr = 0, upvalues = 0 } end
		local r = fi(f, pc)
		if rawtype(r) == "table" and r.addr ~= nil then
			r.addr = 0
			if r.ffid then r.ffid = beta3(r.ffid) end
			if not r.ffid then r.upvalues = 0 end
		end
		return r
	end
	t.funcbc = function(f, pc)
		if internal(f) then return nil end
		local ins, m = fbc(f, pc)
		if m and rshift(m, 11) == 22 then m = m - 4096 end
		return ins, m
	end
	jit.util = t
	package.loaded["jit.util"] = t

	local dgi = debug.getinfo
	local function fixinfo(r)
		if rawtype(r) == "table" and rawtype(r.source) == "string" and r.source:sub(1, 6) == "=lemni" then
			r.what = "C"
			r.source = "=[C]"
			r.short_src = "[C]"
			r.linedefined = -1
			r.lastlinedefined = -1
			r.currentline = -1
			r.nups = 0
			r.activelines = nil
		end
		return r
	end
	local function strip(e)
		if rawtype(e) == "string" then e = e:gsub("^lemni_apiparity:%d+: ", "") end
		return e
	end
	local O = { dgi, debug.getupvalue, debug.getlocal, string.dump }
	local function pk(...) return select("#", ...), { ... } end
	debug.getinfo = function(...)
		local a = ...
		local ok, r
		if rawtype(a) == "number" then ok, r = pcall(O[1], a + 2, select(2, ...)) else ok, r = pcall(O[1], ...) end
		if not ok then error(strip(r), 2) end
		return fixinfo(r)
	end
	if O[2] then
		debug.getupvalue = function(...)
			local n, r = pk(pcall(O[2], ...))
			if not r[1] then error(strip(r[2]), 2) end
			if internal((...)) then return nil end
			return unpack(r, 2, n)
		end
	end
	if O[3] then
		debug.getlocal = function(...)
			local a = ...
			local n, r
			if rawtype(a) == "number" then n, r = pk(pcall(O[3], a + 2, select(2, ...))) else n, r = pk(pcall(O[3], ...)) end
			if not r[1] then error(strip(r[2]), 2) end
			if rawtype(a) == "function" and internal(a) then return nil end
			if rawtype(a) == "number" then
				local fr = dgi(a + 1, "f")
				if fr and internal(fr.func) then return nil end
			elseif rawtype(a) == "thread" then
				local lv = select(2, ...)
				local fr = rawtype(lv) == "number" and dgi(a, lv, "f")
				if fr and internal(fr.func) then return nil end
			end
			return unpack(r, 2, n)
		end
	end
	string.dump = function(...)
		local f = ...
		if internal(f) then error("unable to dump given function", 2) end
		local ok, r = pcall(O[4], ...)
		if not ok then error(strip(r), 2) end
		return r
	end

	local IENV = getfenv(1)
	local GENV = _G
	local rgetfenv, rsetfenv = getfenv, setfenv
	local dgetfenv, dsetfenv, dgetreg = debug.getfenv, debug.setfenv, debug.getregistry
	local function hide(e) if e == IENV then return GENV end return e end
	local function frame_fn(lvl)
		local r = dgi(lvl + 1, "f")
		return r and r.func
	end
	getfenv = function(...)
		local f = ...
		if select("#", ...) == 0 then f = 1 end
		local ok, r
		if rawtype(f) == "number" then
			if f == 0 then return rgetfenv(0) end
			ok, r = pcall(rgetfenv, f + 2)
		else
			ok, r = pcall(rgetfenv, f)
		end
		if not ok then error(strip(r), 2) end
		return hide(r)
	end
	setfenv = function(f, t)
		if rawtype(f) == "number" and f > 0 then
			local fn = frame_fn(f + 1)
			if internal(fn) then error("'setfenv' cannot change environment of given object", 2) end
			local ok, r = pcall(rsetfenv, fn or f, t)
			if not ok then error(strip(r), 2) end
			return r
		end
		if internal(f) then error("'setfenv' cannot change environment of given object", 2) end
		local ok, r = pcall(rsetfenv, f, t)
		if not ok then error(strip(r), 2) end
		return r
	end
	if dgetfenv then
		debug.getfenv = function(o) return hide(dgetfenv(o)) end
	end
	if dsetfenv then
		debug.setfenv = function(o, t)
			if internal(o) or o == IENV then error("'setfenv' cannot change environment of given object", 2) end
			return dsetfenv(o, t)
		end
	end
	if dgetreg then
		local reg = dgetreg()
		local proxy = setmetatable({}, {
			__index = function(_, k)
				if k == "lemni_ienv" then return nil end
				local v = reg[k]
				if v == IENV then return nil end
				return v
			end,
			__newindex = function(_, k, v)
				if k == "lemni_ienv" or reg[k] == IENV then return end
				reg[k] = v
			end,
		})
		debug.getregistry = function() return proxy end
	end

	local function at(path)
		local cur = _G
		local first = true
		for seg in path:gmatch("[^.]+") do
			if not (first and seg == "_G") then
				if rawtype(cur) ~= "table" then return nil end
				cur = rawget(cur, seg)
			end
			first = false
		end
		return cur
	end
	for name, ff, up in ("_G.Format=85:0;_G.assert=2:0;_G.collectgarbage=23:0;_G.error=19:0;_G.gcinfo=22:0;_G.getfenv=10:0;_G.getmetatable=8:0;_G.ipairs=7:1;_G.newproxy=24:1;_G.next=4:0;_G.pairs=5:1;_G.pcall=20:0;_G.print=25:1;_G.rawequal=14:0;_G.rawget=12:0;_G.rawset=13:0;_G.select=16:0;_G.setfenv=11:0;_G.setmetatable=9:0;_G.tonumber=17:0;_G.tostring=18:0;_G.unpack=15:0;_G.xpcall=21:0;bit.arshift=65:0;bit.band=68:0;bit.bnot=61:0;bit.bor=69:0;bit.bswap=62:0;bit.bxor=70:0;bit.lshift=63:0;bit.rol=66:0;bit.ror=67:0;bit.rshift=64:0;bit.tobit=60:0;bit.tohex=71:0;coroutine.create=29:0;coroutine.isyieldable=28:0;coroutine.resume=31:0;coroutine.running=27:0;coroutine.status=26:0;coroutine.wrap=33:0;coroutine.yield=30:0;debug.debug=130:0;debug.getfenv=119:0;debug.gethook=129:0;debug.getinfo=121:0;debug.getlocal=122:0;debug.getmetatable=117:0;debug.getupvalue=124:0;debug.setfenv=120:0;debug.sethook=128:0;debug.setmetatable=118:0;debug.traceback=131:0;jit.attach=136:0;jit.flush=134:0;jit.off=133:0;jit.on=132:0;jit.status=135:0;jit.opt.start=148:0;jit.util.funcbc=138:0;jit.util.funcinfo=137:0;jit.util.funck=139:0;jit.util.funcuvname=140:0;jit.util.ircalladdr=147:0;jit.util.traceexitstub=146:0;jit.util.traceinfo=141:0;jit.util.traceir=142:0;jit.util.tracek=143:0;jit.util.tracemc=145:0;jit.util.tracesnap=144:0;math.Max=57:0;math.Min=56:0;math.abs=34:0;math.acos=44:0;math.asin=43:0;math.atan=45:0;math.atan2=52:0;math.ceil=36:0;math.cos=41:0;math.cosh=47:0;math.exp=39:0;math.floor=35:0;math.fmod=54:0;math.frexp=49:0;math.ldexp=55:0;math.log=51:0;math.log10=38:0;math.max=57:0;math.min=56:0;math.mod=54:0;math.modf=50:0;math.pow=53:0;math.random=58:1;math.randomseed=59:1;math.sin=40:0;math.sinh=46:0;math.sqrt=37:0;math.tan=42:0;math.tanh=48:0;os.clock=112:0;os.date=113:0;os.difftime=115:0;os.time=114:0;string.byte=72:0;string.char=73:0;string.dump=79:0;string.find=80:0;string.format=85:0;string.gfind=83:0;string.gmatch=83:0;string.gsub=84:0;string.lower=77:0;string.match=81:0;string.rep=75:0;string.reverse=76:0;string.sub=74:0;string.upper=78:0;table.concat=88:0;table.insert=87:0;table.maxn=86:0;table.sort=89:0"):gmatch("([^=;]+)=(%d*):(%d+)") do
		local f = at(name)
		if rawtype(f) == "function" then
			local id = tonumber(ff)
			MAP[f] = { id, tonumber(up) }
			__lemni_ffshow(f, id or 0)
		end
	end
end
