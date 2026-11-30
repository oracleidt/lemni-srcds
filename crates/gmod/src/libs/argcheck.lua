local S = {
	["ColorToHSL"] = { "table", order = { 1 } },
	["ColorToHSV"] = { "table", order = { 1 } },
	["EmitSentence"] = { "string", order = { 1 } },
	["EmitSound"] = { "string","Vector", order = { 1,2 } },
	["Entity"] = { "number", order = { 1 } },
	["GetGlobal2Angle"] = { "string", order = { 1 } },
	["GetGlobal2Bool"] = { "string", order = { 1 } },
	["GetGlobal2Entity"] = { "string", order = { 1 } },
	["GetGlobal2Float"] = { "string", order = { 1 } },
	["GetGlobal2Int"] = { "string", order = { 1 } },
	["GetGlobal2String"] = { "string", order = { 1 } },
	["GetGlobal2Var"] = { "string", order = { 1 } },
	["GetGlobal2Vector"] = { "string", order = { 1 } },
	["GetGlobalAngle"] = { "string", order = { 1 } },
	["GetGlobalBool"] = { "string", order = { 1 } },
	["GetGlobalEntity"] = { "string", order = { 1 } },
	["GetGlobalFloat"] = { "string", order = { 1 } },
	["GetGlobalInt"] = { "string", order = { 1 } },
	["GetGlobalString"] = { "string", order = { 1 } },
	["GetGlobalVar"] = { "string", order = { 1 } },
	["GetGlobalVector"] = { "string", order = { 1 } },
	["HTTP"] = { "table", order = { 1 } },
	["LerpAngle"] = { "number","Angle","Angle", order = { 1,2,3 } },
	["LerpVector"] = { "number","Vector","Vector", order = { 1,2,3 } },
	["LocalToWorld"] = { "Vector","Angle","Vector","Angle", order = { 1,2,3,4 } },
	["MakeEmitter"] = { "","","string", order = { 3 } },
	["Material"] = { "string", order = { 1 } },
	["Model"] = { "string", order = { 1 } },
	["OrderVectors"] = { "Vector","Vector", order = { 1,2 } },
	["ParticleEffect"] = { "string","Vector","Angle", order = { 3,2,1 } },
	["ParticleEffectAttach"] = { "string","number","","number", order = { 4,2,1 } },
	["Path"] = { "string", order = { 1 } },
	["Player"] = { "number", order = { 1 } },
	["PrecacheScene"] = { "string", order = { 1 } },
	["PrecacheSentenceFile"] = { "string", order = { 1 } },
	["PrecacheSentenceGroup"] = { "string", order = { 1 } },
	["RegisterMetaTable"] = { "string","table", order = { 2,1 } },
	["SendUserMessage"] = { "string", order = { 1 } },
	["SentenceDuration"] = { "string", order = { 1 } },
	["Sound"] = { "string", order = { 1 } },
	["SoundDuration"] = { "string", order = { 1 } },
	["WorldToLocal"] = { "Vector","Angle","Vector","Angle", order = { 1,2,3,4 } },
	["ai.GetSquadLeader"] = { "string", order = { 1 } },
	["ai.GetSquadMemberCount"] = { "string", order = { 1 } },
	["ai.GetSquadMembers"] = { "string", order = { 1 } },
	["ai.GetTaskID"] = { "string", order = { 1 } },
	["ents.FindAlongRay"] = { "Vector","Vector", order = { 1,2 } },
	["ents.FindByModel"] = { "string", order = { 1 } },
	["ents.FindByName"] = { "string", order = { 1 } },
	["ents.FindInBox"] = { "Vector","Vector", order = { 1,2 } },
	["ents.FindInCone"] = { "Vector","Vector","number","number", order = { 1,2,3,4 } },
	["ents.FindInPVS"] = { "EntityOrVector", order = { 1 } },
	["ents.FindInSphere"] = { "Vector","number", order = { 1,2 } },
	["ents.FireTargets"] = { "string","Entity","Entity","number","number", order = { 4,5,3,2,1 } },
	["ents.GetByIndex"] = { "number", order = { 1 } },
	["ents.GetMapCreatedEntity"] = { "number", order = { 1 } },
	["file.AsyncRead"] = { "string","string","function", order = { 1,2,3 } },
	["file.Exists"] = { "string","string", order = { 1,2 } },
	["file.Find"] = { "string","string", order = { 1,2 } },
	["file.IsDir"] = { "string","string", order = { 1,2 } },
	["file.Size"] = { "string","string", order = { 1,2 } },
	["file.Time"] = { "string","string", order = { 1,2 } },
	["game.GetAmmoDamageType"] = { "number", order = { 1 } },
	["game.GetAmmoData"] = { "number", order = { 1 } },
	["game.GetAmmoForce"] = { "number", order = { 1 } },
	["game.GetAmmoID"] = { "string", order = { 1 } },
	["game.GetAmmoMax"] = { "number", order = { 1 } },
	["game.GetAmmoNPCDamage"] = { "number", order = { 1 } },
	["game.GetAmmoName"] = { "number", order = { 1 } },
	["game.GetAmmoPlayerDamage"] = { "number", order = { 1 } },
	["math.randomseed"] = { "number", order = { 1 } },
	["navmesh.Find"] = { "Vector","number","number","number", order = { 1,2,3,4 } },
	["navmesh.FindInBox"] = { "Vector","Vector", order = { 1,2 } },
	["navmesh.GetGroundHeight"] = { "Vector", order = { 1 } },
	["navmesh.GetNavArea"] = { "Vector","number", order = { 2,1 } },
	["navmesh.GetNavAreaByID"] = { "number", order = { 1 } },
	["navmesh.GetNavLadderByID"] = { "number", order = { 1 } },
	["navmesh.GetNearestNavArea"] = { "Vector", order = { 1 } },
	["net.Incoming"] = { "number", order = { 1 } },
	["net.ReadColor"] = { "number", order = { 1 } },
	["net.ReadPlayer"] = { "number", order = { 1 } },
	["player.GetByID"] = { "number", order = { 1 } },
	["player_manager.RemoveValidModel"] = { "rawstring", order = { 1 } },
	["sound.Add"] = { "table", order = { 1 } },
	["sound.AddSoundOverrides"] = { "string", order = { 1 } },
	["sound.EmitHint"] = { "number","Vector","number","number", order = { 4,3,2,1 } },
	["sound.GetLoudestSoundHint"] = { "number","Vector", order = { 2,1 } },
	["sound.GetProperties"] = { "string", order = { 1 } },
	["sound.Play"] = { "string","Vector", order = { 1,2 } },
	["sound.SetActorGender"] = { "string","string", order = { 1,2 } },
	["umsg.Start"] = { "string", order = { 1 } },
	["util.AimVector"] = { "Angle","number","number","number","number","number", order = { 1,2,3,4,5,6 } },
	["util.DistanceToLine"] = { "Vector","Vector","Vector", order = { 2,1,3 } },
	["util.GetModelMeshes"] = { "string", order = { 1 } },
	["util.GetSurfaceData"] = { "number", order = { 1 } },
	["util.GetSurfaceIndex"] = { "string", order = { 1 } },
	["util.GetSurfacePropName"] = { "number", order = { 1 } },
	["util.IntersectRayWithOBB"] = { "Vector","Vector","Vector","Angle","Vector","Vector", order = { 1,2,3,4,5,6 } },
	["util.IntersectRayWithPlane"] = { "Vector","Vector","Vector","Vector", order = { 1,2,3,4 } },
	["util.IntersectRayWithSphere"] = { "Vector","Vector","Vector","number", order = { 1,2,3,4 } },
	["util.IntersectRayWithTriangle"] = { "Vector","Vector","Vector","Vector","Vector", order = { 1,2,3,4,5 } },
	["util.IsBoxIntersectingBox"] = { "Vector","Vector","Vector","Vector", order = { 1,2,3,4 } },
	["util.IsBoxIntersectingSphere"] = { "Vector","Vector","Vector","number", order = { 4,3,2,1 } },
	["util.IsOBBIntersectingOBB"] = { "Vector","Angle","Vector","Vector","Vector","Angle","Vector","Vector", order = { 8,7,6,5,4,3,2,1 } },
	["util.IsPointInCone"] = { "Vector","Vector","Vector","number","number", order = { 5,4,3,2,1 } },
	["util.IsRayIntersectingRay"] = { "Vector","Vector","Vector","Vector", order = { 1,2,3,4 } },
	["util.IsSphereIntersectingCone"] = { "Vector","number","Vector","Vector","number","number", order = { 6,5,4,3,2,1 } },
	["util.IsSphereIntersectingSphere"] = { "Vector","number","Vector","number", order = { 4,3,2,1 } },
	["util.IsValidModel"] = { "string", order = { 1 } },
	["util.IsValidProp"] = { "string", order = { 1 } },
	["util.IsValidRagdoll"] = { "string", order = { 1 } },
	["util.NetworkIDToString"] = { "number", order = { 1 } },
	["util.PointContents"] = { "Vector", order = { 1 } },
	["util.PrecacheModel"] = { "string", order = { 1 } },
	["util.PrecacheSound"] = { "string", order = { 1 } },
	["util.SharedRandom"] = { "string","number","number", order = { 3,2,1 } },
	["util.SpriteTrail"] = { "Entity","number","","","number","number","number","number","string", order = { 1,2,5,6,7,8,9 } },
	["util.SteamIDFrom64"] = { "string", order = { 1 } },
	["util.IsBinaryModuleInstalled"] = { "rawstring", order = { 1 } },
	["util.TableToJSON"] = { "table", order = { 1 } },
	["util.TraceEntity"] = { "table","Entity", order = { 1,2 } },
	["util.TraceEntityHull"] = { "table","Entity", order = { 1,2 } },
	["util.TraceHull"] = { "table", order = { 1 } },
	["util.TraceLine"] = { "table", order = { 1 } },
}

local rawtype, select, error, tonumber, tostring, type, getinfo = type, select, error, tonumber, tostring, type, debug.getinfo
local ENTTYPES = { Entity = true, Player = true, Weapon = true, NPC = true, Vehicle = true, NextBot = true, CSEnt = true }
local dgetmt = debug.getmetatable
local function isent(v)
	if rawtype(v) ~= "userdata" then return false end
	local mt = dgetmt(v)
	return mt ~= nil and rawget(mt, "MetaID") == 9
end
local BASE = { ["nil"] = true, boolean = true, number = true, string = true, table = true, ["function"] = true, thread = true, userdata = true }
local function typename(v)
	local t = rawtype(v)
	if BASE[t] then return t end
	return "userdata"
end
local function ok(expected, v)
	if expected == "" then return true, v end
	local t = rawtype(v)
	if expected == "number" then
		if t == "number" then return true, v end
		if t == "string" then local n = tonumber(v) if n then return true, n end end
		return false
	elseif expected == "string" then
		if t == "string" then return true, v end
		if t == "number" then return true, tostring(v) end
		return false
	elseif expected == "rawstring" then
		return t == "string", v
	elseif expected == "EntityOrVector" then
		return isent(v) or type(v) == "Vector", v
	elseif expected == "table" or expected == "function" or expected == "boolean" then
		return t == expected, v
	elseif expected == "Entity" then
		return isent(v), v
	else
		return type(v) == expected, v
	end
end
function __lemni_argerr(narg, expected, v, present, level, mm)
	local info = getinfo(level or 2, "n")
	local name = info and info.name
	if info and info.namewhat == "metamethod" and name then
		if name:sub(1, 2) ~= "__" then name = "__" .. name end
	elseif not name and mm then
		local up = getinfo((level or 2) + 1, "S")
		if up and up.what ~= "C" then name = mm end
	end
	name = name or "?"
	local got = present and typename(v) or "no value"
	local extra = expected .. " expected, got " .. got
	if info and info.namewhat == "method" then
		narg = narg - 1
		if narg == 0 then error("calling '" .. name .. "' on bad self (" .. extra .. ")", (level or 2) + 1) end
	end
	error("bad argument #" .. narg .. " to '" .. name .. "' (" .. extra .. ")", (level or 2) + 1)
end
local argerr = __lemni_argerr
local isV, isA = isvector, isangle
local CK = {}
local function checker(e)
	local c = CK[e]
	if c then return c end
	if e == "number" then
		c = function(v) local t = rawtype(v) if t == "number" then return true, v end if t == "string" then local n = tonumber(v) if n then return true, n end end return false end
	elseif e == "string" then
		c = function(v) local t = rawtype(v) if t == "string" then return true, v end if t == "number" then return true, tostring(v) end return false end
	elseif e == "rawstring" then
		c = function(v) return rawtype(v) == "string", v end
	elseif e == "Vector" and isV then
		c = function(v) return isV(v), v end
	elseif e == "Angle" and isA then
		c = function(v) return isA(v), v end
	elseif e == "Entity" then
		c = function(v) return isent(v), v end
	elseif e == "table" or e == "function" or e == "boolean" then
		c = function(v) return rawtype(v) == e, v end
	else
		c = function(v) return ok(e, v) end
	end
	CK[e] = c
	return c
end
local gen = __lemni_loadstring
__lemni_loadstring = nil
local function wrap(f, sig)
	local n = #sig
	local order = sig.order
	local args = {}
	for i = 1, n do args[i] = "a" .. i end
	local al = table.concat(args, ", ")
	local cks, body = {}, {}
	for _, i in ipairs(order) do
		local e = sig[i]
		if e and e ~= "" then
			cks[#cks + 1] = checker(e)
			local nm = (e == "rawstring" and "string") or (e == "EntityOrVector" and "Entity") or e
			body[#body + 1] = string.format("do local g, v = C%d(a%d) if not g then argerr(%d, %q, a%d, %d <= c, 2) end a%d = v end", #cks, i, i, nm, i, i, i)
		end
	end
	local cn = {}
	for k = 1, #cks do cn[k] = "C" .. k end
	local src
	if n == 0 then
		src = "local f = ... return function(...) return f(...) end"
	else
		src = "local f, argerr, select" .. (#cn > 0 and (", " .. table.concat(cn, ", ")) or "") .. " = ... "
			.. "return function(...) local c = select('#', ...) local " .. al .. " = ... "
			.. table.concat(body, " ") .. " "
			.. "if c > " .. n .. " then return f(" .. al .. ", select(" .. (n + 1) .. ", ...)) end "
			.. "return f(" .. al .. ") end"
	end
	local chunk = gen(src, "=lemni_argcheck_gen")
	return chunk(f, argerr, select, unpack(cks))
end
for name, sig in pairs(S) do
	local lib, k = name:match("^([^%.]+)%.(.+)$")
	local t = lib and _G[lib] or _G
	local key = k or name
	local f = rawget(t, key)
	if type(f) == "function" then rawset(t, key, wrap(f, sig)) end
end
