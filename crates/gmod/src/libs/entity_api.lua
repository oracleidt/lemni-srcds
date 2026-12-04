local I = __lemni_int
local IDX, E, state, STATE, wrap, num, call_ent = I.IDX, I.E, I.state, I.STATE, I.wrap, I.num, I.call_ent
local SCRIPTED, CLASSES, TABLES, valid, emdl, minfo = I.SCRIPTED, I.CLASSES, I.TABLES, I.valid, I.emdl, I.minfo
local metas = __lemni_metas
local EntityMeta, PlayerMeta, WeaponMeta = metas.Entity, metas.Player, metas.Weapon
local V, A = Vector, Angle
local floor, min, max, abs, sqrt = math.floor, math.min, math.max, math.abs, math.sqrt
local band, bor, bnot = bit.band, bit.bor, bit.bnot
local fmt = string.format

local function ix(e)
	local i = IDX[e]
	if i and i >= 0 and valid(e) then return i end
end
I.ix = ix

local function n3(t) return t[1] or 0, t[2] or 0, t[3] or 0 end

local HIDDEN = {}
I.HIDDEN = HIDDEN
E.HIDDEN = HIDDEN
local raw_list = E.list
E.list = function()
	local l = raw_list()
	if next(HIDDEN) == nil then return l end
	local out, n = {}, 0
	for k = 1, #l, 3 do
		if HIDDEN[l[k]] ~= l[k + 1] then
			out[n + 1], out[n + 2], out[n + 3] = l[k], l[k + 1], l[k + 2]
			n = n + 3
		end
	end
	return out
end

local MANIP = setmetatable({}, { __mode = "k" })
local MANIP_LIST = {}
local function manip(e, kind, create)
	local i = ix(e)
	if not i then return nil end
	local m = MANIP[e]
	if not m then m = {} MANIP[e] = m end
	local cur = m[kind]
	if cur and E.serial(cur[1]) == cur[2] then return cur[1] end
	if not create then return nil end
	local bone = kind == "bone"
	local mi, ms = E.create(bone and "gmod_bonemanipulator" or "gmod_flexmanipulator", bone and "CBoneManipulate" or "CFlexManipulate", nil)
	if not mi then return nil end
	HIDDEN[mi] = ms
	m[kind] = { mi, ms }
	MANIP_LIST[#MANIP_LIST + 1] = { mi, ms, i, E.serial(i) }
	E.setint(mi, "parent", i)
	E.setint(i, bone and "handle:m_pBoneManipulator" or "handle:m_pFlexManipulator", mi)
	if bone then
		for b = 0, 255 do E.setvec(mi, fmt("prop:m_BoneScale.%03d", b), 1, 1, 1) end
	else
		E.setnum(mi, "prop:m_flexScale", 1)
	end
	return mi
end

local function drop_manips(e)
	local m = MANIP[e]
	if not m then return end
	for _, cur in pairs(m) do
		if E.serial(cur[1]) == cur[2] then E.remove(cur[1]) end
		HIDDEN[cur[1]] = nil
	end
	MANIP[e] = nil
end

local function sweep_manips()
	local keep = {}
	for _, r in ipairs(MANIP_LIST) do
		local alive = E.serial(r[1]) == r[2]
		local owner = E.serial(r[3]) == r[4]
		if alive and not owner then E.remove(r[1]) alive = false end
		if alive then keep[#keep + 1] = r else if HIDDEN[r[1]] == r[2] then HIDDEN[r[1]] = nil end end
	end
	MANIP_LIST = keep
end

local BONES = setmetatable({}, { __mode = "k" })
local function bones(e) local b = BONES[e] if not b then b = { pos = {}, ang = {}, scale = {}, jiggle = {} } BONES[e] = b end return b end
local function bone_id(b) b = tonumber(b) if not b then return nil end b = floor(b) if b < 0 or b > 255 then return nil end return b end

function EntityMeta:ManipulateBonePosition(b, v)
	b = bone_id(b)
	if not b or not v or not ix(self) then return end
	bones(self).pos[b] = V(v.x, v.y, v.z)
	local mi = manip(self, "bone", true)
	if mi then E.setvec(mi, fmt("prop:m_BonePos.%03d", b), v.x, v.y, v.z) end
end
function EntityMeta:ManipulateBoneAngles(b, a)
	b = bone_id(b)
	if not b or not a or not ix(self) then return end
	bones(self).ang[b] = A(a.p, a.y, a.r)
	local mi = manip(self, "bone", true)
	if mi then E.setvec(mi, fmt("prop:m_BoneAng.%03d", b), a.p, a.y, a.r) end
end
function EntityMeta:ManipulateBoneScale(b, v)
	b = bone_id(b)
	if not b or not v or not ix(self) then return end
	bones(self).scale[b] = V(v.x, v.y, v.z)
	local mi = manip(self, "bone", true)
	if mi then E.setvec(mi, fmt("prop:m_BoneScale.%03d", b), v.x, v.y, v.z) end
end
function EntityMeta:ManipulateBoneJiggle(b, j)
	b = bone_id(b)
	if not b or not ix(self) then return end
	j = floor(tonumber(j) or 0)
	bones(self).jiggle[b] = j
	local mi = manip(self, "bone", true)
	if mi then E.setint(mi, fmt("prop:m_BoneJiggle.%03d", b), j) end
end
function EntityMeta:GetManipulateBonePosition(b) local t = BONES[self] local v = t and t.pos[bone_id(b) or -1] return v and V(v.x, v.y, v.z) or V(0, 0, 0) end
function EntityMeta:GetManipulateBoneAngles(b) local t = BONES[self] local v = t and t.ang[bone_id(b) or -1] return v and A(v.p, v.y, v.r) or A(0, 0, 0) end
function EntityMeta:GetManipulateBoneScale(b) local t = BONES[self] local v = t and t.scale[bone_id(b) or -1] return v and V(v.x, v.y, v.z) or V(1, 1, 1) end
function EntityMeta:GetManipulateBoneJiggle(b) local t = BONES[self] return t and t.jiggle[bone_id(b) or -1] or 0 end
function EntityMeta:HasBoneManipulations()
	local t = BONES[self]
	if not t then return false end
	for _, v in pairs(t.pos) do if v.x ~= 0 or v.y ~= 0 or v.z ~= 0 then return true end end
	for _, v in pairs(t.ang) do if v.p ~= 0 or v.y ~= 0 or v.r ~= 0 then return true end end
	for _, v in pairs(t.scale) do if v.x ~= 1 or v.y ~= 1 or v.z ~= 1 then return true end end
	for _, v in pairs(t.jiggle) do if v ~= 0 then return true end end
	return false
end

local FLEX = setmetatable({}, { __mode = "k" })
local function flexes(e) local m = emdl(e) return m and m.flex or {} end
function EntityMeta:SetFlexWeight(i, w)
	i = tonumber(i)
	if not i or not ix(self) then return end
	i = floor(i)
	if i < 0 or i > 95 then return end
	w = tonumber(w) or 0
	local t = FLEX[self] or { w = {}, scale = 1 }
	FLEX[self] = t
	t.w[i] = w
	local mi = manip(self, "flex", true)
	if mi then E.setnum(mi, fmt("prop:m_iFlexWeights.%03d", i), w) end
end
function EntityMeta:GetFlexWeight(i) local t = FLEX[self] return t and t.w[floor(tonumber(i) or -1)] or 0 end
function EntityMeta:SetFlexScale(s)
	if not ix(self) then return end
	s = tonumber(s) or 1
	local t = FLEX[self] or { w = {}, scale = 1 }
	FLEX[self] = t
	t.scale = s
	local mi = manip(self, "flex", true)
	if mi then E.setnum(mi, "prop:m_flexScale", s) end
end
function EntityMeta:GetFlexScale() local t = FLEX[self] return t and t.scale or 1 end
function EntityMeta:HasFlexManipulatior() return manip(self, "flex", false) ~= nil end
function EntityMeta:GetFlexNum() return #flexes(self) end
function EntityMeta:GetFlexIDByName(name)
	name = string.lower(tostring(name))
	for i, f in ipairs(flexes(self)) do if string.lower(f.name) == name then return i - 1 end end
	return nil
end
function EntityMeta:GetFlexName(i) local f = flexes(self)[(tonumber(i) or -1) + 1] return f and f.name or nil end
function EntityMeta:GetFlexBounds(i) local f = flexes(self)[(tonumber(i) or -1) + 1] if not f then return 0, 1 end return f.start, f["end"] end
function EntityMeta:GetFlexType() local m = emdl(self) return m and m.name or "" end
function EntityMeta:SetEyeTarget(v)
	local i = ix(self)
	if not i or not v then return end
	state(self).eyetarget = V(v.x, v.y, v.z)
	if E.setvec(i, "prop:m_viewtarget", v.x, v.y, v.z) then return end
	local mi = manip(self, "flex", true)
	if mi then E.setvec(mi, "prop:m_EyesLocalTarget", v.x, v.y, v.z) end
end
function EntityMeta:GetEyeTarget() local s = STATE[self] local v = s and s.eyetarget return v and V(v.x, v.y, v.z) or V(0, 0, 0) end

local function blocked_material(m) return string.find(string.lower(m), "pp/copy", 1, true) ~= nil end
function EntityMeta:SetMaterial(m)
	local i = ix(self)
	if not i then return end
	m = tostring(m or "")
	if blocked_material(m) then return end
	state(self).material = m
	E.setint(i, "prop:m_OverrideMaterial", m == "" and 0 or E.pool(m))
end
function EntityMeta:GetMaterial()
	local s = STATE[self]
	if s and s.material then return s.material end
	local i = IDX[self]
	if not i or i < 0 then return "" end
	local id = num(self, "prop:m_OverrideMaterial", 0)
	if id and id > 0 and valid(self) then return E.pooled(id) or "" end
	return ""
end
local function push_submats(e, i)
	local t = state(e).submat
	if not t or next(t) == nil then E.setstr(i, "arr:m_OverrideSubMaterials", "") return end
	local parts = {}
	for k = 0, 31 do parts[k + 1] = t[k] and E.pool(t[k]) or 0 end
	E.setstr(i, "arr:m_OverrideSubMaterials", table.concat(parts, ","))
end
function EntityMeta:SetSubMaterial(idx, m)
	local i = ix(self)
	if not i then return end
	local s = state(self)
	if idx == nil then s.submat = nil push_submats(self, i) return end
	idx = floor(tonumber(idx) or -1)
	if idx < 0 or idx > 31 then return end
	m = m ~= nil and tostring(m) or ""
	if blocked_material(m) then return end
	s.submat = s.submat or {}
	s.submat[idx] = m ~= "" and m or nil
	push_submats(self, i)
end
function EntityMeta:GetSubMaterial(idx) local s = STATE[self] return s and s.submat and s.submat[floor(tonumber(idx) or -1)] or "" end

function EntityMeta:SetColor4Part(r, g, b, a)
	local i = ix(self)
	if not i then return end
	local v = band(floor(tonumber(r) or 255), 255) + band(floor(tonumber(g) or 255), 255) * 256 + band(floor(tonumber(b) or 255), 255) * 65536 + band(floor(tonumber(a) or 255), 255) * 16777216
	local mv = E.MV
	if mv and i < 8192 then
		local sl = E.MSLOT["prop:m_clrRender"]
		if sl == nil then sl = E.mslot("prop:m_clrRender") end
		if sl and band(mv[i * 2 + (sl >= 32 and 1 or 0)], bit.lshift(1, sl % 32)) ~= 0 and E.MIR[i * 64 + sl] == (v >= 2147483648 and v - 4294967296 or v) then I.COLORSET[self] = true return end
	end
	I.COLORSET[self] = true
	E.setint(i, "color", v)
end

local SCALE_ANIM = {}
local function apply_scale(e, i, s)
	E.setnum(i, "modelscale", s)
	if e:IsPlayer() then
		if __lemni_player_hull then __lemni_player_hull(e) end
		return
	end
	local a, b, c = E.get(i, "prop:m_vecMinsPreScaled")
	local d, f, g = E.get(i, "prop:m_vecMaxsPreScaled")
	if a and d then
		E.setvec(i, "prop:m_vecMins", a * s, b * s, c * s)
		E.setvec(i, "prop:m_vecMaxs", d * s, f * s, g * s)
	end
end
function EntityMeta:SetModelScale(s, dt)
	local i = ix(self)
	if not i then return end
	s = tonumber(s) or 1
	dt = tonumber(dt) or 0
	if dt > 0 then
		SCALE_ANIM[self] = { from = self:GetModelScale(), to = s, t0 = CurTime(), dur = dt }
	else
		SCALE_ANIM[self] = nil
		apply_scale(self, i, s)
	end
end
function EntityMeta:GetModelScale()
	local i, hp = IDX[self], E.HOTP
	if hp and i and i >= 0 and i < 8192 and hp[i * 32] ~= 0 and band(hp[i * 32 + 30], 128) ~= 0 then return E.HOTF[i * 8 + 7] end
	return num(self, "modelscale", 1)
end

function EntityMeta:SetHitboxSet(set)
	local i = ix(self)
	if not i then return end
	if type(set) == "string" then
		local m = emdl(self)
		if not m then return end
		local found
		for k, hs in ipairs(m.hitboxsets) do if string.lower(hs.name) == string.lower(set) then found = k - 1 break end end
		if not found then return end
		set = found
	end
	E.setint(i, "prop:m_nHitboxSet", floor(tonumber(set) or 0))
end
function EntityMeta:GetHitboxSet()
	local id = num(self, "prop:m_nHitboxSet", 0)
	local m = emdl(self)
	local hs = m and m.hitboxsets[id + 1]
	return id, hs and hs.name or ""
end
function EntityMeta:GetHitboxSetCount() local m = emdl(self) return m and #m.hitboxsets or 0 end
local function hbset(e, set)
	local m = emdl(e)
	if not m then return nil end
	set = tonumber(set) or num(e, "prop:m_nHitboxSet", 0)
	return m.hitboxsets[floor(set) + 1]
end
function EntityMeta:GetHitBoxCount(set) local hs = hbset(self, set) return hs and #hs.boxes or 0 end
function EntityMeta:GetHitBoxBone(hb, set) local hs = hbset(self, set) local b = hs and hs.boxes[floor(tonumber(hb) or -1) + 1] return b and b.bone or nil end
EntityMeta.GetHitboxBone = EntityMeta.GetHitBoxBone
function EntityMeta:GetHitBoxBounds(hb, set)
	local hs = hbset(self, set)
	local b = hs and hs.boxes[floor(tonumber(hb) or -1) + 1]
	if not b then return nil end
	return V(n3(b.min)), V(n3(b.max))
end
function EntityMeta:GetHitBoxHitGroup(hb, set) local hs = hbset(self, set) local b = hs and hs.boxes[floor(tonumber(hb) or -1) + 1] return b and b.group or nil end
function EntityMeta:GetHitBoxGroupCount() local m = emdl(self) return m and #m.hitboxsets or 0 end

local NW2 = setmetatable({}, { __mode = "k" })
local NW2KIND = { Angle = "angle", Bool = "bool", Entity = "entity", Float = "float", Int = "int", String = "string", Vector = "vector" }
local NW2TYPE = { Angle = TYPE_ANGLE or 11, Bool = TYPE_BOOL or 1, Entity = TYPE_ENTITY or 9, Float = TYPE_NUMBER or 3, Int = TYPE_NUMBER or 3, String = TYPE_STRING or 4, Vector = TYPE_VECTOR or 10 }
local DEFAULTS = { Angle = function() return A(0, 0, 0) end, Bool = function() return false end, Entity = function() return NULL end, Float = function() return 0 end, Int = function() return 0 end, String = function() return "" end, Vector = function() return V(0, 0, 0) end, Var = function() return nil end }

local function infer(v)
	local t = type(v)
	if t == "boolean" then return "Bool" end
	if t == "number" then return "Float" end
	if t == "string" then return "String" end
	if isvector(v) then return "Vector" end
	if isangle(v) then return "Angle" end
	if IsEntity(v) then return "Entity" end
end

local function conv(kind, v)
	if v == nil then return nil end
	if kind == "Int" then return bit.tobit(floor(tonumber(v) or 0)) end
	if kind == "Float" then return tonumber(v) or 0 end
	if kind == "Bool" then return v and v ~= 0 and true or false end
	if kind == "String" then return tostring(v) end
	if kind == "Vector" then return isvector(v) and V(v.x, v.y, v.z) or V(0, 0, 0) end
	if kind == "Angle" then return isangle(v) and A(v.p, v.y, v.r) or A(0, 0, 0) end
	if kind == "Entity" then return IsEntity(v) and v or NULL end
	return v
end

local NW2KEYS = {}
local function nw2push(i, kind, k, v)
	if v == nil then E.setbool(i, "nw2:del:" .. k, false) return end
	local kt = NW2KEYS[kind]
	if not kt then kt = {} NW2KEYS[kind] = kt end
	local key = kt[k]
	if not key then key = "nw2:" .. NW2KIND[kind] .. ":" .. k kt[k] = key end
	if kind == "Angle" then E.setvec(i, key, v.p, v.y, v.r)
	elseif kind == "Vector" then E.setvec(i, key, v.x, v.y, v.z)
	elseif kind == "Bool" then E.setbool(i, key, v)
	elseif kind == "Entity" then E.setint(i, key, (IsValid(v) and IDX[v]) or -1)
	elseif kind == "Int" then E.setint(i, key, v)
	elseif kind == "Float" then E.setnum(i, key, v)
	elseif kind == "String" then E.setstr(i, key, v) end
end

local function nw2hook(e, k, o, v) hook.Run("EntityNetworkedVarChanged", e, k, o, v) end
local function nw2set(self, kind, k, v)
	local i = ix(self)
	if not i then return end
	k = tostring(k)
	if kind == "Var" then kind = infer(v) if v ~= nil and not kind then return end end
	v = conv(kind, v)
	local t = NW2[self]
	if not t then t = {} NW2[self] = t end
	local old = t[k]
	local oldv = old and old.v
	if old and old.kind == kind and oldv == v then return end
	if hook and hook.Run then
		local ok, err = pcall(nw2hook, self, k, oldv, v)
		if not ok then ErrorNoHalt(tostring(err) .. "\n") end
	end
	if v == nil then t[k] = nil elseif old then old.kind, old.v = kind, v else t[k] = { kind = kind, v = v } end
	nw2push(i, kind or (old and old.kind) or "Float", k, v)
end

local function nw2get(self, kind, k, def)
	local t = NW2[self]
	local e = t and t[tostring(k)]
	if e == nil then
		if def ~= nil then return def end
		return DEFAULTS[kind]()
	end
	local v = e.v
	if kind == "Entity" and not IsValid(v) then return def or NULL end
	if kind == "Int" or kind == "Float" then if type(v) ~= "number" then return def or DEFAULTS[kind]() end end
	if kind == "Int" then return floor(v) end
	if kind == "Vector" or kind == "Angle" or kind == "Var" then
		if isvector(v) then return V(v.x, v.y, v.z) end
		if isangle(v) then return A(v.p, v.y, v.r) end
	end
	return v
end

for kind in pairs(DEFAULTS) do
	EntityMeta["SetNW2" .. kind] = function(self, k, v) nw2set(self, kind, k, v) end
	EntityMeta["GetNW2" .. kind] = function(self, k, def) return nw2get(self, kind, k, def) end
	EntityMeta["SetNetworked2" .. kind] = EntityMeta["SetNW2" .. kind]
	EntityMeta["GetNetworked2" .. kind] = EntityMeta["GetNW2" .. kind]
	_G["SetGlobal2" .. kind] = function(k, v) local w = game.GetWorld() if IsValid(w) or (IDX[w] == 0) then nw2set(w, kind, k, v) end end
	_G["GetGlobal2" .. kind] = function(k, def) return nw2get(game.GetWorld(), kind, k, def) end
end
function EntityMeta:SetNW2VarProxy(k, fn)
	local t = TABLES[self]
	if not t then return end
	t.NWVarProxies = t.NWVarProxies or {}
	t.NWVarProxies[k] = fn
end
function EntityMeta:GetNW2VarProxy(k) local t = TABLES[self] local p = t and t.NWVarProxies return p and type(p[k]) == "function" and p[k] or nil end
EntityMeta.SetNetworked2VarProxy = EntityMeta.SetNW2VarProxy
EntityMeta.GetNetworked2VarProxy = EntityMeta.GetNW2VarProxy
function EntityMeta:GetNW2VarTable()
	local out = {}
	local t = NW2[self]
	if t then for k, e in pairs(t) do out[k] = { type = NW2TYPE[e.kind] or TypeID(e.v), value = e.v } end end
	return out
end
EntityMeta.GetNetworked2VarTable = EntityMeta.GetNW2VarTable
function __lemni_nw2_reset(e) NW2[e] = nil end

local NWVARS = I.NWVARS
local NWP = setmetatable({}, { __mode = "k" })
for _, kind in ipairs({ "Angle", "Bool", "Entity", "Float", "Int", "String", "Vector", "Var" }) do
	local base = EntityMeta["SetNW" .. kind]
	local setter = function(self, k, v)
		k = tostring(k)
		if kind ~= "Var" then v = conv(kind, v) end
		local t = NWVARS[self]
		local old = t and t[k]
		local p = NWP[self] and NWP[self][k]
		if p and old ~= v then local ok, err = pcall(p, self, k, old, v) if not ok then ErrorNoHalt(tostring(err) .. "\n") end end
		base(self, k, v)
	end
	EntityMeta["SetNW" .. kind] = setter
	EntityMeta["SetNetworked" .. kind] = setter
end
local getint = EntityMeta.GetNWInt
function EntityMeta:GetNWInt(k, def) local v = getint(self, k, def) if type(v) == "number" then return floor(v) end return v end
EntityMeta.GetNetworkedInt = EntityMeta.GetNWInt
EntityMeta.SetNetworkedNumber = EntityMeta.SetNWFloat
EntityMeta.GetNetworkedNumber = EntityMeta.GetNWFloat
function EntityMeta:SetNWVarProxy(k, fn)
	local t = NWP[self]
	if not t then t = {} NWP[self] = t end
	t[tostring(k)] = type(fn) == "function" and fn or nil
end
function EntityMeta:GetNWVarProxy(k) local t = NWP[self] return t and t[tostring(k)] end
EntityMeta.SetNetworkedVarProxy = EntityMeta.SetNWVarProxy
EntityMeta.GetNetworkedVarProxy = EntityMeta.GetNWVarProxy
function EntityMeta:GetNWVarTable() local t = NWVARS[self] return t and table.Copy(t) or {} end
EntityMeta.GetNetworkedVarTable = EntityMeta.GetNWVarTable
function BuildNetworkedVarsTable()
	local out = {}
	for e, t in pairs(NWVARS) do
		if IsValid(e) or IDX[e] == 0 then
			local c = {}
			for k, v in pairs(t) do c[k] = v end
			out[e] = c
		end
	end
	return out
end

function EntityMeta:GetMoveParent() return self:GetParent() end
function EntityMeta:SetMoveParent(p) self:SetParent(p) end
function EntityMeta:GetParentAttachment() return num(self, "prop:m_iParentAttachment", 0) end
function EntityMeta:SetParentPhysNum(n) state(self).parentphys = floor(tonumber(n) or 0) end
function EntityMeta:GetParentPhysNum() local s = STATE[self] return s and s.parentphys or 0 end
function EntityMeta:FollowBone(ent, bone)
	if not IsValid(ent) then self:SetParent(NULL) self:RemoveEffects(EF_FOLLOWBONE or 1024) return end
	self:SetParent(ent)
	self:AddEffects(EF_FOLLOWBONE or 1024)
	local i = ix(self)
	if i then E.setint(i, "prop:m_iParentAttachment", floor(tonumber(bone) or 0)) end
	state(self).followbone = floor(tonumber(bone) or 0)
end
function EntityMeta:GetWorldTransformMatrix()
	local m = Matrix()
	m:SetTranslation(self:GetPos())
	m:SetAngles(self:GetAngles())
	return m
end
function EntityMeta:GetParentWorldTransformMatrix()
	local p = self:GetParent()
	if IsValid(p) then return p:GetWorldTransformMatrix() end
	return Matrix()
end
function EntityMeta:SetNetworkOrigin(v) self:SetPos(v) end
function EntityMeta:SetNetworkAngles(a) self:SetAngles(a) end
function EntityMeta:SetLocalVelocity(v) self:SetVelocity(v) end
function EntityMeta:SetAbsVelocity(v) self:SetVelocity(v) end
function EntityMeta:GetBaseVelocity()
	local i = ix(self)
	if not i then return V(0, 0, 0) end
	local a, b, c = E.get(i, "prop:m_vecBaseVelocity")
	if c then return V(a, b, c) end
	local s = STATE[self]
	return s and s.basevel and V(s.basevel.x, s.basevel.y, s.basevel.z) or V(0, 0, 0)
end
function EntityMeta:SetLocalAngularVelocity(a) state(self).angvel = A(a.p, a.y, a.r) end
function EntityMeta:GetLocalAngularVelocity() local s = STATE[self] local a = s and s.angvel return a and A(a.p, a.y, a.r) or A(0, 0, 0) end
function EntityMeta:GetMoveCollide() return num(self, "prop:movecollide", 0) end
function EntityMeta:SetMoveCollide(m) local i = ix(self) if i then E.setint(i, "prop:movecollide", floor(tonumber(m) or 0)) end end

local function ground_handle(e)
	local i = ix(e)
	if not i then return nil end
	local h = E.get(i, "prop:m_hGroundEntity")
	if h == nil then return nil end
	h = band(h, 0x7fffff)
	if h == 0x7fffff then return -1 end
	return band(h, 0x1fff)
end
function EntityMeta:GetGroundEntity()
	local s = STATE[self]
	if s and s.ground ~= nil then
		if s.ground == false then return NULL end
		if IsValid(s.ground) or IDX[s.ground] == 0 then return s.ground end
	end
	local g = ground_handle(self)
	if g == nil then
		if self:IsPlayer() or self:GetMoveType() == MOVETYPE_STEP or self:GetMoveType() == MOVETYPE_WALK then
			local p = self:GetPos()
			local tr = util.TraceHull({ start = p + V(0, 0, 2), endpos = p - V(0, 0, 2), mins = self:OBBMins(), maxs = self:OBBMaxs(), filter = self, mask = MASK_PLAYERSOLID })
			if tr.Hit and tr.HitNormal.z >= 0.7 then return tr.Entity end
		end
		return NULL
	end
	if g < 0 then return NULL end
	if g == 0 then return game.GetWorld() end
	return wrap(g)
end
function EntityMeta:SetGroundEntity(e)
	local i = ix(self)
	if not i then return end
	local s = state(self)
	if IsValid(e) or IDX[e] == 0 then
		s.ground = e
		E.setint(i, "handle:m_hGroundEntity", IDX[e])
		if self:IsPlayer() then self:AddFlags(FL_ONGROUND or 1) end
	else
		s.ground = false
		E.setint(i, "handle:m_hGroundEntity", -1)
		if self:IsPlayer() then self:RemoveFlags(FL_ONGROUND or 1) end
	end
	s.groundtick = engine.TickCount()
end

local raw_getflags, raw_addflags, raw_remflags = EntityMeta.GetFlags, EntityMeta.AddFlags, EntityMeta.RemoveFlags
local function has_fflags(e) local i = ix(e) return i and E.get(i, "prop:m_fFlags") ~= nil end
function EntityMeta:GetFlags()
	local i, hp = ix(self), E.HOTP
	if hp and i and i >= 0 and i < 8192 then
		local m = hp[i * 32]
		if m ~= 0 then
			if band(m, 2) ~= 0 then return hp[i * 32 + 1] end
			local s = STATE[self]
			return s and s.fflags or 0
		end
	end
	if has_fflags(self) then return raw_getflags(self) end
	local s = STATE[self]
	return s and s.fflags or 0
end
function EntityMeta:AddFlags(f)
	if has_fflags(self) then return raw_addflags(self, f) end
	local s = state(self)
	s.fflags = bor(s.fflags or 0, floor(tonumber(f) or 0))
end
function EntityMeta:RemoveFlags(f)
	if has_fflags(self) then return raw_remflags(self, f) end
	local s = state(self)
	s.fflags = band(s.fflags or 0, bnot(floor(tonumber(f) or 0)))
end
function EntityMeta:IsFlagSet(f) return band(self:GetFlags(), f) ~= 0 end
function EntityMeta:IsOnGround()
	local i, hp = ix(self), E.HOTP
	if hp and i and i >= 0 and i < 8192 then
		local m = hp[i * 32]
		if m ~= 0 and band(m, 2) ~= 0 then return band(hp[i * 32 + 1], 1) ~= 0 end
	end
	return band(self:GetFlags(), FL_ONGROUND or 1) ~= 0
end
EntityMeta.OnGround = EntityMeta.IsOnGround

function EntityMeta:GetEFlags() local s = STATE[self] return s and s.eflags or 0 end
function EntityMeta:AddEFlags(f) local s = state(self) s.eflags = bor(s.eflags or 0, floor(tonumber(f) or 0)) end
function EntityMeta:RemoveEFlags(f) local s = state(self) s.eflags = band(s.eflags or 0, bnot(floor(tonumber(f) or 0))) end
function EntityMeta:IsEFlagSet(f) return band(self:GetEFlags(), floor(tonumber(f) or 0)) ~= 0 end

function EntityMeta:GetCreationTime() return num(self, "prop:m_CreationTime", 0) end
function EntityMeta:IsScripted() local i = IDX[self] return i ~= nil and SCRIPTED[i] ~= nil end
function EntityMeta:GetTransmitWithParent() local s = STATE[self] return s ~= nil and s.twp == true end
function EntityMeta:SetLightingOriginEntity(e) local i = ix(self) if i then E.setint(i, "handle:m_hLightingOrigin", IsValid(e) and IDX[e] or -1) state(self).lightorigin = IsValid(e) and e or nil end end
function EntityMeta:GetLightingOriginEntity() local s = STATE[self] return s and IsValid(s.lightorigin) and s.lightorigin or NULL end
function EntityMeta:GetMomentaryRotButtonPos()
	local s = STATE[self]
	if not s then return 0 end
	if s.rotpos then return s.rotpos end
	local kv = s.kv or {}
	local dist = tonumber(kv.distance or "") or 0
	if dist == 0 then return 0 end
	local start = s.startang or self:GetAngles()
	s.startang = s.startang or A(start.p, start.y, start.r)
	local d = self:GetAngles() - start
	local moved = abs(d.p) + abs(d.y) + abs(d.r)
	return math.Clamp(moved / abs(dist), 0, 1)
end
function EntityMeta:SetModelName(n) state(self).modelname = tostring(n or "") E.MNGEN = (E.MNGEN or 0) + 1 end
local raw_getmodel = EntityMeta.GetModel
local MLOW = setmetatable({}, { __index = function(t, k) local v = string.lower(k) t[k] = v return v end })
function EntityMeta:GetModel()
	local s = STATE[self]
	local m
	if s and s.modelname then m = s.modelname else
		local t = TABLES[self]
		if t and t.WorldModel == "" and t.Primary then return "" end
		m = raw_getmodel(self)
	end
	if m == nil then return end
	if type(m) == "string" then return MLOW[m] end
	return m
end
local raw_setmodel = EntityMeta.SetModel
function EntityMeta:SetModel(m) local s = STATE[self] if s then s.modelname = nil end raw_setmodel(self, m) end
function EntityMeta:GetSubModels()
	local m = emdl(self)
	local out = {}
	if not m then return out end
	for k, inc in ipairs(m.includes or {}) do out[k] = { id = k - 1, name = inc } end
	return out
end

local function rot_aabb(mn, mx, ang)
	local f, r, u = ang:Forward(), ang:Right() * -1, ang:Up()
	local omin, omax = V(math.huge, math.huge, math.huge), V(-math.huge, -math.huge, -math.huge)
	for _, x in ipairs({ mn.x, mx.x }) do for _, y in ipairs({ mn.y, mx.y }) do for _, z in ipairs({ mn.z, mx.z }) do
		local p = f * x + r * y + u * z
		omin.x, omin.y, omin.z = min(omin.x, p.x), min(omin.y, p.y), min(omin.z, p.z)
		omax.x, omax.y, omax.z = max(omax.x, p.x), max(omax.y, p.y), max(omax.z, p.z)
	end end end
	return omin, omax
end
function EntityMeta:GetRotatedAABB(mn, mx) return rot_aabb(mn, mx, self:GetAngles()) end
function EntityMeta:GetSurroundingBounds()
	local s = STATE[self]
	if s and s.surround then return s.surround[1] + self:GetPos(), s.surround[2] + self:GetPos() end
	local mn, mx = rot_aabb(self:OBBMins(), self:OBBMaxs(), self:GetAngles())
	local p = self:GetPos()
	return p + mn, p + mx
end
function EntityMeta:SetSurroundingBounds(mn, mx)
	local i = ix(self)
	if not i then return end
	state(self).surround = { V(mn.x, mn.y, mn.z), V(mx.x, mx.y, mx.z) }
	E.setvec(i, "prop:m_vecSpecifiedSurroundingMins", mn.x, mn.y, mn.z)
	E.setvec(i, "prop:m_vecSpecifiedSurroundingMaxs", mx.x, mx.y, mx.z)
	E.setvec(i, "prop:m_vecSpecifiedSurroundingMinsPreScaled", mn.x, mn.y, mn.z)
	E.setvec(i, "prop:m_vecSpecifiedSurroundingMaxsPreScaled", mx.x, mx.y, mx.z)
	E.setint(i, "prop:m_nSurroundType", 5)
end
function EntityMeta:SetSurroundingBoundsType(t)
	local i = ix(self)
	if not i then return end
	t = floor(tonumber(t) or 0)
	if t ~= 5 then state(self).surround = nil end
	E.setint(i, "prop:m_nSurroundType", t)
end
function EntityMeta:IsPointInBounds(v)
	local l = self:WorldToLocal(v)
	local mn, mx = self:OBBMins(), self:OBBMaxs()
	return l.x >= mn.x and l.y >= mn.y and l.z >= mn.z and l.x <= mx.x and l.y <= mx.y and l.z <= mx.z
end

function EntityMeta:TestPVS(x)
	local p = isvector(x) and x or (IsValid(x) and x:GetPos()) or nil
	if not p then return false end
	local a = self:IsPlayer() and self:EyePos() or self:GetPos()
	return E.pvs({ a.x, a.y, a.z }, { p.x, p.y, p.z }, false)
end
local function los(a, b, filter)
	local tr = util.TraceLine({ start = a, endpos = b, filter = filter, mask = MASK_BLOCKLOS or 16449 })
	return tr.Fraction >= 1, tr
end
function EntityMeta:IsLineOfSightClear(x)
	local p = isvector(x) and x or (IsEntity(x) and IsValid(x) and x:WorldSpaceCenter()) or nil
	if not p then return false end
	local ok, tr = los(self:EyePos(), p, { self })
	if ok then return true end
	return IsEntity(x) and tr.Entity == x
end
function EntityMeta:BodyTarget() return self:WorldSpaceCenter() end
function EntityMeta:HeadTarget() return self:EyePos() end
function EntityMeta:Alive()
	if self:IsPlayer() then return PlayerMeta.Alive(self) end
	local ls = num(self, "prop:m_lifeState", 0)
	return ls == 0
end
function EntityMeta:Blocked(other) call_ent(self, "Blocked", other) end

local EFLAMES = setmetatable({}, { __mode = "k" })
local function flame_alive(f) return f and E.serial(f.idx) == f.serial end
function EntityMeta:IsOnFire()
	local f = EFLAMES[self]
	if flame_alive(f) then return true end
	return num(self, "prop:m_bOnFire", 0) ~= 0
end
function EntityMeta:Extinguish()
	local i = ix(self)
	if not i then return end
	local f = EFLAMES[self]
	EFLAMES[self] = nil
	if f and E.serial(f.idx) == f.serial then
		HIDDEN[f.idx] = nil
		E.remove(f.idx)
	end
	E.setint(i, "prop:m_bOnFire", 0)
	self:RemoveFlags(FL_ONFIRE or 268435456)
	if f then self:StopSound("General.BurningObject") end
end
function EntityMeta:Ignite(len, radius)
	local i = ix(self)
	if not i or i == 0 then return end
	len = tonumber(len) or 0
	radius = tonumber(radius) or 0
	if self:WaterLevel() > 1 then return end
	local f = EFLAMES[self]
	if flame_alive(f) then
		f.dieat = CurTime() + len
		f.radius = radius
		return
	end
	local fi, fs = E.create("entityflame", "CEntityFlame", nil)
	if not fi then return end
	E.setint(fi, "handle:m_hEntAttached", i)
	E.setint(fi, "parent", i)
	local mn, mx = self:OBBMins(), self:OBBMaxs()
	local c = (mn + mx) * 0.5
	E.setvec(fi, "origin", c.x, c.y, c.z)
	local ti = engine.TickInterval()
	f = { idx = fi, serial = fs, dieat = CurTime() + len, radius = radius, nexttick = engine.TickCount() + math.floor(0.5 + 0.1 / ti), attacker = self }
	EFLAMES[self] = f
	E.setint(i, "prop:m_bOnFire", 1)
	self:AddFlags(FL_ONFIRE or 268435456)
	self:EmitSound("General.BurningObject")
end
local function flames_think(now)
	for e, f in pairs(EFLAMES) do
		if not IsValid(e) then
			if E.serial(f.idx) == f.serial then E.remove(f.idx) end
			EFLAMES[e] = nil
		elseif not flame_alive(f) or now >= f.dieat or e:WaterLevel() > 1 then
			e:Extinguish()
		elseif engine.TickCount() >= (f.nexttick or 0) then
			f.nexttick = engine.TickCount() + math.floor(0.5 + 0.2 / engine.TickInterval())
			local flame = Entity(f.idx)
			if not IsValid(flame) then flame = e end
			local d = __lemni_newdmg()
			d:SetDamage(1)
			d:SetDamageType(bor(DMG_BURN or 8, DMG_DIRECT or 268435456))
			d:SetAttacker(flame)
			d:SetInflictor(flame)
			d:SetDamagePosition(e:GetPos())
			e:TakeDamageInfo(d)
			if f.radius > 0 then
				for _, o in ipairs(ents.FindInSphere(e:GetPos(), f.radius)) do
					if o ~= e and IsValid(o) and (o:IsPlayer() or o:IsNPC()) then
						local r = __lemni_newdmg()
						r:SetDamage(0.8)
						r:SetDamageType(DMG_BURN or 8)
						local fl = Entity(f.idx)
						r:SetAttacker(IsValid(fl) and fl or e)
						r:SetInflictor(IsValid(fl) and fl or e)
						r:SetDamagePosition(o:GetPos())
						o:TakeDamageInfo(r)
					end
				end
			end
		end
	end
end

local DISSOLVING = {}
function EntityMeta:Dissolve(dtype, magnitude, origin)
	local i = ix(self)
	if not i or i == 0 or self:IsPlayer() then return NULL end
	if self:IsEFlagSet(EFL_NO_DISSOLVE or 134217728) then return NULL end
	if DISSOLVING[self] then return NULL end
	local di, ds = E.create("env_entity_dissolver", "CEntityDissolve", nil)
	if not di then return NULL end
	local now = CurTime()
	dtype = floor(tonumber(dtype) or 0)
	E.setnum(di, "prop:m_flStartTime", now)
	E.setnum(di, "prop:m_flFadeInStart", 0)
	E.setnum(di, "prop:m_flFadeInLength", 1)
	E.setnum(di, "prop:m_flFadeOutModelStart", 1.9)
	E.setnum(di, "prop:m_flFadeOutModelLength", 0.1)
	E.setnum(di, "prop:m_flFadeOutStart", 2)
	E.setnum(di, "prop:m_flFadeOutLength", 2)
	if dtype == 3 then
		E.setnum(di, "prop:m_flFadeInLength", 0)
		E.setnum(di, "prop:m_flFadeOutModelStart", 0.5)
		E.setnum(di, "prop:m_flFadeOutModelLength", 0.1)
		E.setnum(di, "prop:m_flFadeOutStart", 0.6)
		E.setnum(di, "prop:m_flFadeOutLength", 0.4)
	end
	E.setint(di, "prop:m_nDissolveType", dtype)
	E.setint(di, "prop:m_nMagnitude", floor(tonumber(magnitude) or 0))
	local o = isvector(origin) and origin or self:GetPos()
	E.setvec(di, "prop:m_vDissolverOrigin", o.x, o.y, o.z)
	E.setint(di, "parent", i)
	E.setvec(di, "origin", 0, 0, 0)
	self:AddFlags(FL_DISSOLVING or 536870912)
	local phys = self.GetPhysicsObject and self:GetPhysicsObject()
	if IsValid(phys) then phys:EnableGravity(false) phys:SetVelocity(phys:GetVelocity() * 0.1) end
	DISSOLVING[self] = { idx = di, serial = ds, removeat = now + (dtype == 3 and 1 or 4) }
	return wrap(di, ds)
end
local function dissolve_think(now)
	for e, d in pairs(DISSOLVING) do
		if not IsValid(e) then
			if E.serial(d.idx) == d.serial then E.remove(d.idx) end
			DISSOLVING[e] = nil
		elseif now >= d.removeat then
			DISSOLVING[e] = nil
			if E.serial(d.idx) == d.serial then E.remove(d.idx) end
			e:Remove()
		end
	end
end

local BLOOD = setmetatable({}, { __mode = "k" })
function EntityMeta:SetElasticity(e) local i = ix(self) if i then E.setnum(i, "prop:m_flElasticity", tonumber(e) or 1) end end
function EntityMeta:GetElasticity() return num(self, "prop:m_flElasticity", 1) end
function EntityMeta:SetFriction(f) state(self).friction = tonumber(f) or 1 end
function EntityMeta:GetFriction() local s = STATE[self] return s and s.friction or 1 end

local function mbone(e, b) local m = emdl(e) return m and m.bones[floor(tonumber(b) or -1) + 1], m end
function EntityMeta:GetBoneContents(b) local bn = mbone(self, b) return bn and bn.contents or 0 end
function EntityMeta:GetBoneSurfaceProp(b) local bn = mbone(self, b) return bn and bn.surfaceprop or "" end
function EntityMeta:BoneHasFlag(b, f) local bn = mbone(self, b) return bn ~= nil and band(bn.flags or 0, floor(tonumber(f) or 0)) ~= 0 end

local function m34_inv(m)
	local r00, r01, r02, tx = m[1], m[2], m[3], m[4]
	local r10, r11, r12, ty = m[5], m[6], m[7], m[8]
	local r20, r21, r22, tz = m[9], m[10], m[11], m[12]
	local det = r00 * (r11 * r22 - r12 * r21) - r01 * (r10 * r22 - r12 * r20) + r02 * (r10 * r21 - r11 * r20)
	if det == 0 then return { 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0 } end
	local id = 1 / det
	local a00 = (r11 * r22 - r12 * r21) * id
	local a01 = (r02 * r21 - r01 * r22) * id
	local a02 = (r01 * r12 - r02 * r11) * id
	local a10 = (r12 * r20 - r10 * r22) * id
	local a11 = (r00 * r22 - r02 * r20) * id
	local a12 = (r02 * r10 - r00 * r12) * id
	local a20 = (r10 * r21 - r11 * r20) * id
	local a21 = (r01 * r20 - r00 * r21) * id
	local a22 = (r00 * r11 - r01 * r10) * id
	return { a00, a01, a02, -(a00 * tx + a01 * ty + a02 * tz), a10, a11, a12, -(a10 * tx + a11 * ty + a12 * tz), a20, a21, a22, -(a20 * tx + a21 * ty + a22 * tz) }
end
local function m34_mul(a, b)
	local o = {}
	for r = 0, 2 do
		for c = 0, 3 do
			local v = a[r * 4 + 1] * b[c + 1] + a[r * 4 + 2] * b[4 + c + 1] + a[r * 4 + 3] * b[8 + c + 1]
			if c == 3 then v = v + a[r * 4 + 4] end
			o[r * 4 + c + 1] = v
		end
	end
	return o
end
local DEG2RAD = math.pi / 180
local msin, mcos, matan2, msqrt = math.sin, math.cos, math.atan2, math.sqrt
local function ent_m34(e)
	local p, a = e:GetPos(), e:GetAngles()
	local pr, yr, rr = a.p * DEG2RAD, a.y * DEG2RAD, a.r * DEG2RAD
	local sp, cp, sy, cy, sr, cr = msin(pr), mcos(pr), msin(yr), mcos(yr), msin(rr), mcos(rr)
	return { cp * cy, sr * sp * cy - cr * sy, cr * sp * cy + sr * sy, p.x, cp * sy, sr * sp * sy + cr * cy, cr * sp * sy - sr * cy, p.y, -sp, sr * cp, cr * cp, p.z }
end
local RAD2DEG = 180 / math.pi
local function m34_angles(m)
	local fx, fy, fz = m[1], m[5], m[9]
	local xy = msqrt(fx * fx + fy * fy)
	if xy > 0.001 then
		return A(matan2(-fz, xy) * RAD2DEG, matan2(fy, fx) * RAD2DEG, matan2(m[10], m[11]) * RAD2DEG)
	end
	return A(matan2(-fz, xy) * RAD2DEG, matan2(-m[2], m[6]) * RAD2DEG, 0)
end
local function m34_to_vm(m)
	return Matrix({ { m[1], m[2], m[3], m[4] }, { m[5], m[6], m[7], m[8] }, { m[9], m[10], m[11], m[12] }, { 0, 0, 0, 1 } })
end
local POSECACHE = setmetatable({}, { __mode = "k" })
local function manip_table(e)
	local t = BONES[e]
	if not t then return nil end
	local out
	local function slot(b) out = out or {} local v = out[b] if not v then v = { 0, 0, 0, 0, 0, 0, 1, 1, 1 } out[b] = v end return v end
	for b, v in pairs(t.pos) do if v.x ~= 0 or v.y ~= 0 or v.z ~= 0 then local x = slot(b) x[1], x[2], x[3] = v.x, v.y, v.z end end
	for b, v in pairs(t.ang) do if v.p ~= 0 or v.y ~= 0 or v.r ~= 0 then local x = slot(b) x[4], x[5], x[6] = v.p, v.y, v.r end end
	for b, v in pairs(t.scale) do if v.x ~= 1 or v.y ~= 1 or v.z ~= 1 then local x = slot(b) x[7], x[8], x[9] = v.x, v.y, v.z end end
	return out
end
local function pose_flat(e, seq, cycle, nomanip)
	local m = emdl(e)
	if not m then return nil end
	local tick = engine.TickCount()
	local c = POSECACHE[e]
	if not c or c.tick ~= tick then c = { tick = tick } POSECACHE[e] = c end
	local key
	if seq == nil and cycle == nil and not nomanip then
		local d = c.default
		if d then return d end
		key = "default"
	else
		key = (seq or -1) .. ":" .. (cycle or -1) .. (nomanip and "n" or "")
		local v = c[key]
		if v then return v end
	end
	local poses = {}
	if not seq then for k, p in ipairs(m.pose) do poses[p.name] = e:GetPoseParameter(k - 1) end end
	local flat = __lemni_bone_pose(e:GetModel() or "", seq or e:GetSequence(), cycle or e:GetCycle(), poses, (not nomanip) and manip_table(e) or nil)
	c[key] = flat
	return flat
end
local function flat_bone(flat, b)
	local o = b * 12
	if not flat or not flat[o + 12] then return nil end
	return { flat[o + 1], flat[o + 2], flat[o + 3], flat[o + 4], flat[o + 5], flat[o + 6], flat[o + 7], flat[o + 8], flat[o + 9], flat[o + 10], flat[o + 11], flat[o + 12] }
end
local function phys_m34(ph)
	local p, a = ph:GetPos(), ph:GetAngles()
	local f, r, u = a:Forward(), a:Right(), a:Up()
	return { f.x, -r.x, u.x, p.x, f.y, -r.y, u.y, p.y, f.z, -r.z, u.z, p.z }
end
local function ragdoll_bone(e, m, b)
	local cur = b
	local guard = 0
	while cur and cur >= 0 and guard < 256 do
		guard = guard + 1
		local bn = m.bones[cur + 1]
		if not bn then return nil end
		local pb = bn.physbone
		if pb and pb >= 0 and e:TranslatePhysBoneToBone(pb) == cur then
			local ph = e:GetPhysicsObjectNum(pb)
			if IsValid(ph) then
				local w = phys_m34(ph)
				if cur == b then return w end
				local ref = pose_flat(e, 0, 0, true)
				local ra, rb = flat_bone(ref, cur), flat_bone(ref, b)
				if not ra or not rb then return w end
				return m34_mul(w, m34_mul(m34_inv(ra), rb))
			end
		end
		cur = bn.parent
	end
	return nil
end
local function pa_m34(px, py, pz, ap, ay, ar)
	local pr, yr, rr = ap * DEG2RAD, ay * DEG2RAD, ar * DEG2RAD
	local sp, cp, sy, cy, sr, cr = msin(pr), mcos(pr), msin(yr), mcos(yr), msin(rr), mcos(rr)
	return { cp * cy, sr * sp * cy - cr * sy, cr * sp * cy + sr * sy, px, cp * sy, sr * sp * sy + cr * cy, cr * sp * sy - sr * cy, py, -sp, sr * cp, cr * cp, pz }
end
local function bone_world(e, b)
	local m = emdl(e)
	if not m or not m.bones[b + 1] then return nil end
	if CLASSES[e] == "prop_ragdoll" then
		local w = ragdoll_bone(e, m, b)
		if w then return w end
	elseif e:IsEffectActive(EF_BONEMERGE or 1) and IsValid(e:GetParent()) then
		local i = IDX[e]
		local x, y, z = E.get(i, "bone:pos:" .. b)
		if x then
			local ap, ay, ar = E.get(i, "bone:ang:" .. b)
			return pa_m34(x, y, z, ap, ay, ar)
		end
	end
	local bp = flat_bone(pose_flat(e), b)
	if not bp then return nil end
	local s = e:GetModelScale()
	if s ~= 1 then
		for k = 1, 12 do bp[k] = bp[k] * s end
	end
	return m34_mul(ent_m34(e), bp)
end
I.bone_world = bone_world
local function wcache(e, kind, id)
	local tick = engine.TickCount()
	local c = POSECACHE[e]
	if not c or c.tick ~= tick then c = { tick = tick } POSECACHE[e] = c end
	local t = c[kind]
	if not t then t = {} c[kind] = t end
	local px, py, pz, ap, ay, ar
	local i, hp, pf, af = IDX[e], E.HOTP, E.POSF, E.ANGF
	if i and hp and pf and af and i > 0 and i < 8192 and hp[i * 32] ~= 0 and band(hp[i * 32 + 31], 7) == 5 then
		local o = i * 3
		px, py, pz, ap, ay, ar = pf[o], pf[o + 1], pf[o + 2], af[o], af[o + 1], af[o + 2]
	else
		local p, a = e:GetPos(), e:GetAngles()
		px, py, pz, ap, ay, ar = p.x, p.y, p.z, a.p, a.y, a.r
	end
	local s = e:GetModelScale()
	local v = t[id]
	if v and v[1] == px and v[2] == py and v[3] == pz and v[4] == ap and v[5] == ay and v[6] == ar and v[7] == s then return v, t end
	return nil, t, { px, py, pz, ap, ay, ar, s }
end
local BONEOVR = setmetatable({}, { __mode = "k" })
function EntityMeta:GetBoneMatrix(b)
	b = floor(tonumber(b) or -1)
	local o = BONEOVR[self] and BONEOVR[self][b]
	if o then return Matrix(o:ToTable()) end
	local w = bone_world(self, b)
	if not w then return nil end
	return m34_to_vm(w)
end
function EntityMeta:SetAttachment(ent, att)
	local i = ix(self)
	if not i or CLASSES[self] ~= "env_sprite" or not IsValid(ent) then return end
	att = floor(tonumber(att) or 0)
	E.setint(i, "handle:m_hAttachedToEntity", IDX[ent])
	E.setint(i, "prop:m_nAttachment", att)
	self:SetParent(ent)
	self:SetMoveType(MOVETYPE_NONE or 0)
	self:AddSolidFlags(FSOLID_NOT_SOLID or 4)
	self:AddEffects(EF_BONEMERGE or 1)
	E.setvec(i, "origin", 0, 0, 0)
	E.setvec(i, "angles", 0, 0, 0)
end
local FOLLOWERS = setmetatable({}, { __mode = "k" })
local function phy_solids(model)
	local info = util.GetModelInfo(model or "")
	local kv = info and info.KeyValues
	local out = {}
	if not kv then return out end
	for block in string.gmatch(kv, "solid%s*{(.-)}") do
		local idx = tonumber(string.match(block, '"index"%s*"([^"]+)"') or "")
		local name = string.match(block, '"name"%s*"([^"]+)"')
		if idx then out[#out + 1] = { index = idx, name = name or "" } end
	end
	return out
end
function EntityMeta:CreateBoneFollowers()
	local i = ix(self)
	if not i then return end
	local t = TABLES[self]
	local kind = t and rawget(t, "Type")
	if not SCRIPTED[i] or not (kind == "anim" or kind == "nextbot" or kind == "ai") then return end
	self:DestroyBoneFollowers()
	local model = self:GetModel()
	local list = {}
	for _, sd in ipairs(phy_solids(model)) do
		local bone = self:LookupBone(sd.name)
		local fi, fs = E.create("phys_bone_follower", nil, nil)
		if fi and bone then
			local f = wrap(fi, fs, "phys_bone_follower")
			HIDDEN[fi] = nil
			E.setstr(fi, "model", model)
			E.setint(fi, "owner", i)
			local w = bone_world(self, bone)
			if w then
				E.setvec(fi, "origin", w[4], w[8], w[12])
				local a = m34_to_vm(w):GetAngles()
				E.setvec(fi, "angles", a.p, a.y, a.r)
			end
			E.setint(fi, "prop:m_nSolidType", SOLID_VPHYSICS or 6)
			E.setstr(fi, "physinit_solid", model .. "|" .. sd.index)
			state(f).follower_of = self
			if constraint and constraint.NoCollide and IsValid(self:GetPhysicsObject()) then pcall(constraint.NoCollide, f, self, 0, 0) end
			list[#list + 1] = { follower = f, physbone = sd.index, bone = bone }
		elseif fi then
			E.remove(fi)
		end
	end
	FOLLOWERS[self] = list
end
function EntityMeta:UpdateBoneFollowers()
	local list = FOLLOWERS[self]
	if not list then return end
	for _, f in ipairs(list) do
		local fi = ix(f.follower)
		if fi then
			local w = bone_world(self, f.bone)
			if w then
				local a = m34_to_vm(w):GetAngles()
				f.follower:SetPos(V(w[4], w[8], w[12]))
				f.follower:SetAngles(a)
			end
		end
	end
end
function EntityMeta:DestroyBoneFollowers()
	local list = FOLLOWERS[self]
	if list then for _, f in ipairs(list) do local fi = ix(f.follower) if fi then E.remove(fi) end end end
	FOLLOWERS[self] = nil
end
function EntityMeta:GetBoneFollowers()
	local out = {}
	for _, f in ipairs(FOLLOWERS[self] or {}) do if IsValid(f.follower) then out[#out + 1] = { follower = f.follower, physbone = f.physbone } end end
	return out
end
local RAGB = setmetatable({}, { __mode = "k" })
local function ragb(e) local r = RAGB[e] if not r then r = { pos = {}, ang = {} } RAGB[e] = r end return r end
function EntityMeta:SetRagdollBuildFunction(fn)
	local r = ragb(self)
	r.fn = type(fn) == "function" and fn or nil
	if not r.fn then RAGB[self] = nil end
end
function EntityMeta:SetRagdollPos(pb, pos)
	if not isvector(pos) then return end
	ragb(self).pos[floor(tonumber(pb) or 0)] = V(pos.x, pos.y, pos.z)
end
function EntityMeta:SetRagdollAng(pb, ang)
	if not isangle(ang) then return end
	ragb(self).ang[floor(tonumber(pb) or 0)] = A(ang.p, ang.y, ang.r)
end
function EntityMeta:RagdollStopControlling()
	local r = RAGB[self]
	if r then r.pos, r.ang, r.stopped = {}, {}, true end
end
local function physbone_parent(e, m, pb)
	local b = e:TranslatePhysBoneToBone(pb)
	local bn = b and b >= 0 and m.bones[b + 1]
	local cur = bn and bn.parent or -1
	while cur and cur >= 0 do
		local p = m.bones[cur + 1]
		if not p then return -1, -1 end
		local ppb = e:TranslateBoneToPhysBone(cur)
		if ppb and ppb >= 0 and e:TranslatePhysBoneToBone(ppb) == cur then return ppb, b end
		cur = p.parent
	end
	return -1, b
end
function EntityMeta:RagdollSolve()
	local r = RAGB[self]
	local m = emdl(self)
	if not r or not m then return end
	local ref = pose_flat(self, 0, 0, true)
	local n = self:GetPhysicsObjectCount()
	for pb = 0, n - 1 do
		local ppb, b = physbone_parent(self, m, pb)
		if ppb >= 0 and b and b >= 0 then
			local pbone = self:TranslatePhysBoneToBone(ppb)
			local rp, rc = flat_bone(ref, pbone), flat_bone(ref, b)
			local parent_ph = self:GetPhysicsObjectNum(ppb)
			local ppos = r.pos[ppb] or (IsValid(parent_ph) and parent_ph:GetPos())
			local pang = r.ang[ppb] or (IsValid(parent_ph) and parent_ph:GetAngles())
			if rp and rc and ppos and pang then
				local f, rt, u = pang:Forward(), pang:Right(), pang:Up()
				local wp = { f.x, -rt.x, u.x, ppos.x, f.y, -rt.y, u.y, ppos.y, f.z, -rt.z, u.z, ppos.z }
				local w = m34_mul(wp, m34_mul(m34_inv(rp), rc))
				r.pos[pb] = V(w[4], w[8], w[12])
				if not r.ang[pb] then r.ang[pb] = m34_to_vm(w):GetAngles() end
			end
		end
	end
end
local function drive_phys(ph, pos, ang)
	ph:Wake()
	local k = 0.08
	if pos then
		local v = (pos - ph:GetPos()) / k
		if v:Length() > 4000 then v = v:GetNormalized() * 4000 end
		ph:SetVelocity(v)
	end
	if ang then
		local _, la = WorldToLocal(V(0, 0, 0), ang, V(0, 0, 0), ph:GetAngles())
		local want = V(la.r, la.p, la.y) / k
		ph:AddAngleVelocity(want - ph:GetAngleVelocity())
	end
end
function EntityMeta:RagdollUpdatePhysics()
	local r = RAGB[self]
	if not r then return end
	local done = {}
	for pb, pos in pairs(r.pos) do
		local ph = self:GetPhysicsObjectNum(pb)
		if IsValid(ph) then drive_phys(ph, pos, r.ang[pb]) end
		done[pb] = true
	end
	for pb, ang in pairs(r.ang) do
		if not done[pb] then
			local ph = self:GetPhysicsObjectNum(pb)
			if IsValid(ph) then drive_phys(ph, nil, ang) end
		end
	end
end
local function ragbuild_think()
	for e, r in pairs(RAGB) do
		if not IsValid(e) then
			RAGB[e] = nil
		elseif r.fn then
			r.pos, r.ang, r.stopped = {}, {}, nil
			local ok, err = pcall(r.fn, e)
			if not ok then ErrorNoHalt(tostring(err) .. "\n") end
		end
	end
end
I.ragbuild_think = ragbuild_think
function EntityMeta:CopyBoneMatrix(b, out)
	if not ismatrix(out) then return end
	local m = self:GetBoneMatrix(b)
	if m then out:Set(m) end
end
function EntityMeta:SetBoneMatrix(b, m)
	if not ismatrix(m) then return end
	local t = BONEOVR[self] or {}
	BONEOVR[self] = t
	t[floor(tonumber(b) or -1)] = Matrix(m:ToTable())
end
function EntityMeta:GetBonePosition(b)
	b = floor(tonumber(b) or -1)
	local o = BONEOVR[self] and BONEOVR[self][b]
	if o then return o:GetTranslation(), o:GetAngles() end
	local v, t, k = wcache(self, "bw", b)
	if v then
		if v[8] == false then return self:GetPos(), self:GetAngles() end
		return V(v[8], v[9], v[10]), A(v[11], v[12], v[13])
	end
	local w = bone_world(self, b)
	if not w then
		k[8] = false
		t[b] = k
		return self:GetPos(), self:GetAngles()
	end
	local an = m34_angles(w)
	k[8], k[9], k[10], k[11], k[12], k[13] = w[4], w[8], w[12], an.p, an.y, an.r
	t[b] = k
	return V(w[4], w[8], w[12]), an
end
function EntityMeta:BoneLength(b)
	local bn, m = mbone(self, b)
	if not bn or bn.parent < 0 then return 0 end
	local ref = pose_flat(self, 0, 0, true)
	local a, c = flat_bone(ref, floor(b)), flat_bone(ref, bn.parent)
	if not a or not c then return 0 end
	return V(a[4] - c[4], a[8] - c[8], a[12] - c[12]):Length()
end
function EntityMeta:GetAttachment(id)
	local m = emdl(self)
	local a = m and m.attachments[floor(tonumber(id) or 0)]
	if not a then return nil end
	local aid = floor(tonumber(id) or 0)
	local v, t, k = wcache(self, "aw", aid)
	if v then return { Pos = V(v[8], v[9], v[10]), Ang = A(v[11], v[12], v[13]), Bone = a.bone } end
	local base = bone_world(self, a.bone) or ent_m34(self)
	local am = a.m
	if not am then
		am = { 1, 0, 0, a.pos[1], 0, 1, 0, a.pos[2], 0, 0, 1, a.pos[3] }
		a.m = am
	end
	local w = m34_mul(base, am)
	local an = m34_angles(w)
	k[8], k[9], k[10], k[11], k[12], k[13] = w[4], w[8], w[12], an.p, an.y, an.r
	t[aid] = k
	return { Pos = V(w[4], w[8], w[12]), Ang = an, Bone = a.bone }
end
function EntityMeta:SetBoneController(i, v)
	local x = ix(self)
	if not x then return end
	i = floor(tonumber(i) or 0)
	if i < 0 or i > 3 then return end
	state(self).bonectl = state(self).bonectl or {}
	state(self).bonectl[i] = tonumber(v) or 0
	E.setnum(x, fmt("prop:m_flEncodedController.%03d", i), tonumber(v) or 0)
end
function EntityMeta:GetBoneController(i) local s = STATE[self] return s and s.bonectl and s.bonectl[floor(tonumber(i) or 0)] or 0 end


local function seqinfo(e, seq)
	local m = emdl(e)
	if not m then return nil end
	if seq == nil then seq = num(e, "prop:m_nSequence", 0) end
	return m.sequences[floor(tonumber(seq) or -1) + 1], m
end
local function seq_move_at(s, cycle)
	local mv = s.movements
	if not mv or #mv == 0 or s.frames <= 1 then return 0, 0, 0, 0 end
	local frame = cycle * (s.frames - 1)
	local px, py, pz, yaw = 0, 0, 0, 0
	local prev = 0
	for _, m in ipairs(mv) do
		if frame <= m.endframe then
			local seg = m.endframe - prev
			local f = seg > 0 and (frame - prev) / seg or 1
			return px + (m.pos[1] - px) * f, py + (m.pos[2] - py) * f, pz + (m.pos[3] - pz) * f, yaw + (m.angle - yaw) * f
		end
		px, py, pz, yaw = m.pos[1], m.pos[2], m.pos[3], m.angle
		prev = m.endframe
	end
	return px, py, pz, yaw
end
function EntityMeta:GetSequenceMovement(seq, c0, c1)
	local s = seqinfo(self, seq)
	if not s then return false, V(0, 0, 0), A(0, 0, 0) end
	c0, c1 = tonumber(c0) or 0, tonumber(c1) or 1
	local ax, ay, az, aa = seq_move_at(s, c0)
	local bx, by, bz, ba = seq_move_at(s, c1)
	return true, V(bx - ax, by - ay, bz - az), A(0, ba - aa, 0)
end
function EntityMeta:GetSequenceMoveYaw(seq)
	local ok, d = self:GetSequenceMovement(seq, 0, 1)
	if not ok or (d.x == 0 and d.y == 0) then return 0 end
	return math.deg(math.atan2(d.y, d.x))
end
function EntityMeta:GetSequenceVelocity(seq, cycle)
	local s = seqinfo(self, seq)
	if not s or s.duration <= 0 then return V(0, 0, 0) end
	cycle = tonumber(cycle) or 0
	local dc = 0.01
	local c0, c1 = max(0, cycle - dc), min(1, cycle + dc)
	local _, d = self:GetSequenceMovement(seq, c0, c1)
	local dt = (c1 - c0) * s.duration
	if dt <= 0 then return V(0, 0, 0) end
	return d / dt
end
function EntityMeta:GetGroundSpeedVelocity()
	local sp = self:GetSequenceGroundSpeed(self:GetSequence())
	local a = self:GetAngles()
	local yaw = self:GetSequenceMoveYaw(self:GetSequence())
	local dir = A(0, a.y + yaw, 0):Forward()
	return dir * sp * self:GetPlaybackRate()
end
function EntityMeta:GetSequenceInfo(i)
	local s = seqinfo(self, i)
	if not s then return nil end
	local nev = s.events and #s.events or 0
	local fl = s.flags or 0
	if (s.act or "") ~= "" then fl = bit.bor(fl, 0x1000) end
	if nev > 0 then fl = bit.bor(fl, 0x2000) end
	return { label = s.name, activityname = s.act, activity = (s.actid and s.actid >= 0) and s.actid or self:GetSequenceActivity(i), actweight = s.weight, flags = fl, numevents = nev, numblends = s.blends or 1, bbmin = V(n3(s.bbmin or {})), bbmax = V(n3(s.bbmax or {})), fadeintime = s.fadein or 0.2, fadeouttime = s.fadeout or 0.2, localentrynode = s.entry or 0, localexitnode = s.exit or 0, nodeflags = s.nodeflags or 0, lastframe = (s.frames or 1) - 1, nextseq = -1, pose = 0, cycleposeindex = -1, anims = s.anims and #s.anims > 0 and { unpack(s.anims) } or { floor(tonumber(i) or num(self, "prop:m_nSequence", 0)) }, groupsize = { 1, 1 }, paramindex = { -1, -1 }, paramstart = { 0, 0 }, paramend = { 0, 0 }, paramparent = 0 }
end
function EntityMeta:FindTransitionSequence(cur, goal)
	local m = emdl(self)
	if not m then return goal end
	local a, b = m.sequences[(tonumber(cur) or -1) + 1], m.sequences[(tonumber(goal) or -1) + 1]
	if not a or not b then return goal end
	if a.exit == b.entry or (a.exit or 0) == 0 or (b.entry or 0) == 0 then return goal end
	for k, s in ipairs(m.sequences) do
		if s.entry == a.exit and s.exit == b.entry then return k - 1 end
	end
	return goal
end

function EntityMeta:GetAnimTimeInterval() return engine.TickInterval() end
function EntityMeta:GetAnimCount() local m = emdl(self) return m and #(m.anims or m.sequences) or 0 end
function EntityMeta:GetAnimInfo(i)
	local m = emdl(self)
	if not m then return nil end
	local list = m.anims or m.sequences
	local a = list[floor(tonumber(i) or -1) + 1]
	if not a then return nil end
	return { label = a.name, fps = a.fps or 30, flags = a.animflags or a.flags or 0, numframes = a.frames or 1 }
end
function EntityMeta:UseClientSideAnimation() local i = ix(self) if i then E.setint(i, "prop:m_bClientSideAnimation", 1) end end
function EntityMeta:SetIK(b) state(self).ik = b and true or false end

local LAYERS = setmetatable({}, { __mode = "k" })
local MAX_LAYERS = 15
local function layers(e) local l = LAYERS[e] if not l then l = {} LAYERS[e] = l end return l end
local function new_layer(e, seq, prio, autokill)
	local l = layers(e)
	local slot
	for k = 0, MAX_LAYERS - 1 do if not l[k] then slot = k break end end
	if not slot then
		local lowest, li = math.huge, nil
		for k = 0, MAX_LAYERS - 1 do if l[k].priority < lowest then lowest, li = l[k].priority, k end end
		if li and lowest <= (prio or 0) then slot = li else return -1 end
	end
	local s = seqinfo(e, seq)
	l[slot] = { seq = seq, cycle = 0, prev = 0, weight = 1, rate = 1, priority = prio or 0, autokill = autokill ~= false, looping = s and band(s.flags, 1) ~= 0 or false, duration = s and s.duration or 0, blendin = 0, blendout = 0, killat = nil, start = CurTime(), order = slot }
	return slot
end
local function layer(e, i) local l = LAYERS[e] return l and l[floor(tonumber(i) or -1)] end
function EntityMeta:AddGestureSequence(seq, autokill)
	seq = floor(tonumber(seq) or -1)
	if seq < 0 then return -1 end
	return new_layer(self, seq, 0, autokill)
end
function EntityMeta:AddGesture(act, autokill)
	local seq = self:SelectWeightedSequence(act)
	if seq < 0 then return -1 end
	local slot = new_layer(self, seq, 0, autokill)
	if slot >= 0 then layers(self)[slot].act = act end
	return slot
end
function EntityMeta:AddLayeredSequence(seq, prio)
	seq = floor(tonumber(seq) or -1)
	if seq < 0 then return -1 end
	return new_layer(self, seq, tonumber(prio) or 0, true)
end
function EntityMeta:RestartGesture(act, addifmissing, autokill)
	local l = layers(self)
	for _, ly in pairs(l) do
		if ly.act == act then ly.cycle = 0 ly.prev = 0 ly.start = CurTime() return end
	end
	if addifmissing ~= false then self:AddGesture(act, autokill) end
end
function EntityMeta:RemoveGesture(act) local l = layers(self) for k, ly in pairs(l) do if ly.act == act then l[k] = nil end end end
function EntityMeta:RemoveAllGestures() LAYERS[self] = nil end
function EntityMeta:FindGestureLayer(act) local l = LAYERS[self] if l then for k, ly in pairs(l) do if ly.act == act then return k end end end return -1 end
function EntityMeta:FindGestureSequenceLayer(seq) local l = LAYERS[self] if l then for k, ly in pairs(l) do if ly.seq == seq then return k end end end return -1 end
function EntityMeta:IsPlayingGesture(act) return self:FindGestureLayer(act) >= 0 end
function EntityMeta:IsValidLayer(i) return layer(self, i) ~= nil end
function EntityMeta:RemoveLayer(i) local l = LAYERS[self] if l then l[floor(tonumber(i) or -1)] = nil end end
function EntityMeta:GetLayerCycle(i) local ly = layer(self, i) return ly and ly.cycle or 0 end
function EntityMeta:SetLayerCycle(i, c) local ly = layer(self, i) if ly then ly.prev = ly.cycle ly.cycle = math.Clamp(tonumber(c) or 0, 0, 1) end end
function EntityMeta:GetLayerDuration(i) local ly = layer(self, i) if not ly then return 0 end return ly.rate ~= 0 and ly.duration / abs(ly.rate) or 0 end
function EntityMeta:SetLayerDuration(i, d) local ly = layer(self, i) d = tonumber(d) or 0 if ly and d > 0 and ly.duration > 0 then ly.rate = ly.duration / d end end
function EntityMeta:GetLayerPlaybackRate(i) local ly = layer(self, i) return ly and ly.rate or 0 end
function EntityMeta:SetLayerPlaybackRate(i, r) local ly = layer(self, i) if ly then ly.rate = tonumber(r) or 1 end end
function EntityMeta:GetLayerSequence(i) local ly = layer(self, i) return ly and ly.seq or -1 end
function EntityMeta:SetLayerSequence(i, seq)
	local ly = layer(self, i)
	if not ly then return end
	ly.seq = floor(tonumber(seq) or 0)
	local s = seqinfo(self, ly.seq)
	ly.duration = s and s.duration or 0
	ly.looping = s and band(s.flags, 1) ~= 0 or false
end
function EntityMeta:GetLayerWeight(i) local ly = layer(self, i) return ly and ly.weight or 0 end
function EntityMeta:SetLayerWeight(i, w) local ly = layer(self, i) if ly then ly.weight = math.Clamp(tonumber(w) or 0, 0, 1) end end
function EntityMeta:SetLayerPriority(i, p) local ly = layer(self, i) if ly then ly.priority = tonumber(p) or 0 end end
function EntityMeta:SetLayerAutokill(i, b) local ly = layer(self, i) if ly then ly.autokill = b and true or false end end
function EntityMeta:SetLayerLooping(i, b) local ly = layer(self, i) if ly then ly.looping = b and true or false end end
function EntityMeta:SetLayerBlendIn(i, t) local ly = layer(self, i) if ly then ly.blendin = tonumber(t) or 0 end end
function EntityMeta:SetLayerBlendOut(i, t) local ly = layer(self, i) if ly then ly.blendout = tonumber(t) or 0 end end
local NETL = setmetatable({}, { __mode = "k" })
local function net_layers(e, l)
	local i = ix(e)
	if not i or e:IsPlayer() then return end
	if E.get(i, "prop:m_AnimOverlay.000.m_nSequence") == nil then return end
	local top = -1
	for k = 0, MAX_LAYERS - 1 do
		local ly = l and l[k]
		local base = fmt("prop:m_AnimOverlay.%03d.", k)
		if ly then
			top = k
			local w = ly.weight
			if ly.blendin > 0 and ly.cycle < ly.blendin then w = w * ly.cycle / ly.blendin end
			if ly.blendout > 0 and 1 - ly.cycle < ly.blendout then w = w * (1 - ly.cycle) / ly.blendout end
			E.setint(i, base .. "m_nSequence", ly.seq)
			E.setnum(i, base .. "m_flCycle", math.Clamp(ly.cycle, 0, 1))
			E.setnum(i, base .. "m_flPrevCycle", math.Clamp(ly.prev, 0, 1))
			E.setnum(i, base .. "m_flWeight", math.Clamp(w, 0, 1))
			E.setint(i, base .. "m_nOrder", k)
		elseif NETL[e] then
			E.setnum(i, base .. "m_flWeight", 0)
			E.setint(i, base .. "m_nOrder", MAX_LAYERS)
		end
	end
	E.setint(i, "prop:lengthprop15", top + 1)
	NETL[e] = top >= 0 or nil
end
local function layers_think(dt)
	for e in pairs(NETL) do if not LAYERS[e] then if IsValid(e) then net_layers(e, nil) end NETL[e] = nil end end
	for e, l in pairs(LAYERS) do
		if not IsValid(e) then
			LAYERS[e] = nil
		else
			for k, ly in pairs(l) do
				if ly.duration > 0 and ly.rate ~= 0 then
					ly.prev = ly.cycle
					ly.cycle = ly.cycle + dt * ly.rate / ly.duration
					if ly.cycle >= 1 then
						if ly.looping then ly.cycle = ly.cycle - floor(ly.cycle)
						elseif ly.autokill then l[k] = nil
						else ly.cycle = 1 end
					end
				elseif ly.autokill and ly.duration <= 0 then
					l[k] = nil
				end
			end
			net_layers(e, l)
			if next(l) == nil then LAYERS[e] = nil end
		end
	end
end

function EntityMeta:SetAnimation(a) if self:IsPlayer() then return PlayerMeta.SetAnimation(self, a) end state(self).playeranim = a end
function EntityMeta:ViewModelIndex() return num(self, "prop:m_nViewModelIndex", 0) end
function EntityMeta:Weapon_TranslateActivity(act)
	local w = self.GetActiveWeapon and self:GetActiveWeapon()
	if IsValid(w) then
		local t = TABLES[w]
		local f = t and rawget(t, "TranslateActivity")
		if type(f) == "function" then
			local ok, r = pcall(f, w, act)
			if ok and r and r ~= -1 then return r end
		end
	end
	return act
end
function EntityMeta:Weapon_SetActivity(act, dur)
	local w = self.GetActiveWeapon and self:GetActiveWeapon()
	if IsValid(w) and w.SetActivity then w:SetActivity(act) end
	state(self).wepact = { act = act, untilt = CurTime() + (tonumber(dur) or 0) }
end
function EntityMeta:SetWeaponModel(model, wep)
	local w = IsEntity(wep) and IsValid(wep) and wep or (self.GetActiveWeapon and self:GetActiveWeapon())
	local wi = w and ix(w)
	if wi then E.setstr(wi, "weaponmodels", "|" .. tostring(model or "")) end
end

local LOOPS = setmetatable({}, { __mode = "k" })
local loop_id = 0
function EntityMeta:StartLoopingSound(snd)
	local t = LOOPS[self] or {}
	LOOPS[self] = t
	loop_id = loop_id + 1
	local p = CreateSound(self, tostring(snd or ""))
	if p then p:Play() end
	t[loop_id] = p
	return loop_id
end
function EntityMeta:StopLoopingSound(id)
	local t = LOOPS[self]
	local p = t and t[tonumber(id) or -1]
	if p then p:Stop() t[tonumber(id)] = nil end
end
function EntityMeta:StopParticles()
	local i = ix(self)
	if not i then return end
	E.effect({ name = "ParticleEffectStop", entindex = i, origin = { 0, 0, 0 }, start = { 0, 0, 0 }, normal = { 0, 0, 0 }, angles = { 0, 0, 0 } })
end
function EntityMeta:StopParticlesNamed(name)
	local i = ix(self)
	if not i then return end
	local id = E.precache_table("ParticleEffectNames", tostring(name or ""))
	E.effect({ name = "ParticleEffectStop", entindex = i, hitbox = id, flags = 1, origin = { 0, 0, 0 }, start = { 0, 0, 0 }, normal = { 0, 0, 0 }, angles = { 0, 0, 0 } })
end
function EntityMeta:StopParticlesWithNameAndAttachment(name, att)
	local i = ix(self)
	if not i then return end
	local id = E.precache_table("ParticleEffectNames", tostring(name or ""))
	E.effect({ name = "ParticleEffectStop", entindex = i, hitbox = id, attachment = floor(tonumber(att) or 0), flags = 3, origin = { 0, 0, 0 }, start = { 0, 0, 0 }, normal = { 0, 0, 0 }, angles = { 0, 0, 0 } })
end
function EntityMeta:RemoveAllDecals() local i = ix(self) if i then E.entmsg(i, string.char(1)) end end

local function phy_breaks(model)
	local info = util.GetModelInfo(model or "")
	local kv = info and info.KeyValues
	local out = {}
	if not kv then return out end
	for block in string.gmatch(kv, "break%s*{(.-)}") do
		local m = string.match(block, '"model"%s*"([^"]+)"')
		if m then
			m = string.gsub(m, "\\", "/")
			if not string.find(m, "^models/") then m = "models/" .. m end
			if not string.find(m, "%.mdl$") then m = m .. ".mdl" end
			local health = tonumber(string.match(block, '"health"%s*"([^"]+)"') or "")
			local fade = tonumber(string.match(block, '"fadetime"%s*"([^"]+)"') or "") or 20
			out[#out + 1] = { model = m, health = health, fade = fade }
		end
	end
	return out
end
function EntityMeta:PrecacheGibs()
	local list = phy_breaks(self:GetModel())
	for _, g in ipairs(list) do util.PrecacheModel(g.model) end
	return #list
end
function EntityMeta:GibBreakServer(force)
	local list = phy_breaks(self:GetModel())
	local pos, ang = self:GetPos(), self:GetAngles()
	local col = self:GetColor()
	local skin = self:GetSkin()
	local mat = self:GetMaterial()
	force = isvector(force) and force or V(0, 0, 0)
	local out = {}
	for _, g in ipairs(list) do
		local e = ents.Create("prop_physics")
		if IsValid(e) then
			e:SetModel(g.model)
			e:SetPos(pos)
			e:SetAngles(ang)
			e:SetSkin(skin)
			e:SetColor(col)
			if mat ~= "" then e:SetMaterial(mat) end
			e:Spawn()
			e:SetCollisionGroup(COLLISION_GROUP_DEBRIS or 1)
			local p = e:GetPhysicsObject()
			if IsValid(p) then p:ApplyForceCenter(force + VectorRand() * 50) end
			if g.fade and g.fade > 0 then SafeRemoveEntityDelayed(e, g.fade) end
			out[#out + 1] = e
		end
	end
	return out
end
function EntityMeta:GibBreakClient(force, color)
	local list = phy_breaks(self:GetModel())
	local pos, ang = self:GetPos(), self:GetAngles()
	force = isvector(force) and force or V(0, 0, 0)
	for _, g in ipairs(list) do
		local mi = util.PrecacheModel(g.model) or 0
		E.tempent("CTEBreakModel", { m_vecOrigin = { pos.x, pos.y, pos.z }, ["m_angRotation[0]"] = ang.p, ["m_angRotation[1]"] = ang.y, ["m_angRotation[2]"] = ang.r, m_vecSize = { 1, 1, 1 }, m_vecVelocity = { force.x, force.y, force.z }, m_nModelIndex = mi, m_nRandomization = 10, m_nCount = 1, m_fTime = g.fade or 20, m_nFlags = 0 }, { pos.x, pos.y, pos.z }, nil)
	end
end

function EntityMeta:PointAtEntity(e)
	if not IsValid(e) then return end
	self:SetAngles((e:GetPos() - self:GetPos()):Angle())
end
function EntityMeta:AlignAngles(from, to)
	local cur = Matrix()
	cur:SetAngles(self:GetAngles())
	local mf, mt = Matrix(), Matrix()
	mf:SetAngles(from)
	mt:SetAngles(to)
	local r = mt * mf:GetInverseTR() * cur
	self:SetAngles(r:GetAngles())
end

local CONSTRAINT_CLASSES = { phys_constraint = true, phys_ballsocket = true, phys_hinge = true, phys_slideconstraint = true, phys_lengthconstraint = true, phys_ragdollconstraint = true, phys_pulleyconstraint = true, phys_spring = true, phys_keepupright = true, phys_constraintsystem = false, logic_collision_pair = true, phys_torque = false }
function EntityMeta:IsConstraint() return CONSTRAINT_CLASSES[CLASSES[self] or ""] == true end
function EntityMeta:GetConstrainedEntities()
	local t = TABLES[self] or {}
	local s = STATE[self] or {}
	local a = s.cons_a or t.Ent1 or rawget(t, "Ent1")
	local b = s.cons_b or t.Ent2 or rawget(t, "Ent2")
	return IsValid(a) and a or (a == game.GetWorld() and a or NULL), IsValid(b) and b or (b == game.GetWorld() and b or NULL)
end
function EntityMeta:GetConstrainedPhysObjects()
	local a, b = self:GetConstrainedEntities()
	local t = TABLES[self] or {}
	local pa = (IsValid(a) or IDX[a] == 0) and a:GetPhysicsObjectNum(t.Bone1 or 0) or nil
	local pb = (IsValid(b) or IDX[b] == 0) and b:GetPhysicsObjectNum(t.Bone2 or 0) or nil
	return pa, pb
end
local raw_spco = EntityMeta.SetPhysConstraintObjects
if raw_spco then
	function EntityMeta:SetPhysConstraintObjects(p1, p2)
		local s = state(self)
		s.cons_a = p1 and p1.GetEntity and p1:GetEntity() or nil
		s.cons_b = p2 and p2.GetEntity and p2:GetEntity() or nil
		return raw_spco(self, p1, p2)
	end
end

function EntityMeta:GetTouchTrace()
	local s = STATE[self]
	if s and s.touchtrace then return s.touchtrace end
	if not IsEntity(self) then return util.TraceLine({ start = Vector(0, 0, 0), endpos = Vector(0, 0, 0) }) end
	local p = self:WorldSpaceCenter()
	return util.TraceLine({ start = p, endpos = p, filter = self })
end
function EntityMeta:SetPhysicsAttacker(ply, t)
	if not IsValid(ply) or not ply:IsPlayer() then return end
	local s = state(self)
	s.physattacker = ply
	s.physattacker_t = CurTime()
	s.physattacker_dur = tonumber(t) or 5
end
function EntityMeta:GetPhysicsAttacker(t)
	local s = STATE[self]
	if not s or not IsValid(s.physattacker) then return NULL end
	t = tonumber(t) or s.physattacker_dur or 5
	if CurTime() - s.physattacker_t > t then return NULL end
	return s.physattacker
end

local USE_CLASSES = { func_button = 32, func_rot_button = 32, momentary_rot_button = 64, func_door = 32, func_door_rotating = 32, prop_door_rotating = 32, prop_physics = 0, item_healthcharger = 64, item_suitcharger = 64 }
function EntityMeta:ObjectCaps()
	local caps = 0
	local c = CLASSES[self] or ""
	if USE_CLASSES[c] then caps = bor(caps, USE_CLASSES[c]) end
	local t = TABLES[self]
	if t and type(rawget(t, "Use")) == "function" then
		local ut = __lemni_ehidden.GetUseType(self) or 0
		caps = bor(caps, ut == (CONTINUOUS_USE or 0) and 64 or 32)
	end
	if self:IsPlayer() or self:IsWeapon() then caps = bor(caps, 8) end
	return caps
end

local function filter_pass(f, caller, ent)
	if not IsValid(f) then return true end
	local c = CLASSES[f] or ""
	local kv = (STATE[f] and STATE[f].kv) or {}
	local neg = tonumber(kv.Negated or kv.negated or "0") == 1
	local r = true
	local t = TABLES[f]
	local pf = t and rawget(t, "PassesFilter")
	if type(pf) == "function" then
		local ok, v = pcall(pf, f, caller, ent)
		return ok and v ~= false
	end
	if c == "filter_activator_name" then r = IsValid(ent) and ent:GetName() == (kv.filtername or "")
	elseif c == "filter_activator_class" then r = IsValid(ent) and ent:GetClass() == (kv.filterclass or "")
	elseif c == "filter_activator_team" then r = IsValid(ent) and __lemni_eteam(ent) == tonumber(kv.filterteam or "0")
	elseif c == "filter_activator_model" then r = IsValid(ent) and string.lower(ent:GetModel() or "") == string.lower(kv.model or "")
	elseif c == "filter_activator_mass_greater" then local p = IsValid(ent) and ent:GetPhysicsObject() r = IsValid(p) and p:GetMass() > (tonumber(kv.filtermass or "0") or 0)
	elseif c == "filter_multi" then
		local ftype = tonumber(kv.FilterType or kv.filtertype or "0") or 0
		local any, all = false, true
		for k = 1, 10 do
			local n = kv[fmt("Filter%02d", k)] or kv[fmt("filter%02d", k)]
			if n and n ~= "" then
				local sub = ents.FindByName(n)[1]
				local p = filter_pass(sub, caller, ent)
				any = any or p
				all = all and p
			end
		end
		r = ftype == 0 and all or any
	elseif c == "filter_damage_type" then r = true
	end
	if neg then r = not r end
	return r
end
function EntityMeta:PassesFilter(caller, ent) return filter_pass(self, caller, ent) end
function EntityMeta:PassesDamageFilter(dmg)
	local s = STATE[self]
	local name = s and (s.damagefilter or (s.kv and (s.kv.damagefilter or s.kv.DamageFilter)))
	if not name or name == "" then return true end
	local f = ents.FindByName(name)[1]
	if not IsValid(f) then return true end
	if CLASSES[f] == "filter_damage_type" then
		local kv = (STATE[f] and STATE[f].kv) or {}
		local want = tonumber(kv.damagetype or "0") or 0
		local r = band(dmg:GetDamageType(), want) ~= 0
		if tonumber(kv.Negated or kv.negated or "0") == 1 then r = not r end
		return r
	end
	return filter_pass(f, self, dmg:GetAttacker())
end

function EntityMeta:Respawn()
	local s = STATE[self]
	if s then s.spawned = nil end
	self:Spawn()
	self:Activate()
end

local CALLBACKS = setmetatable({}, { __mode = "k" })
local cb_id = 0
function EntityMeta:AddCallback(name, fn)
	if type(fn) ~= "function" then return end
	local t = CALLBACKS[self] or {}
	CALLBACKS[self] = t
	t[name] = t[name] or {}
	cb_id = cb_id + 1
	t[name][cb_id] = fn
	return cb_id
end
function EntityMeta:RemoveCallback(name, id) local t = CALLBACKS[self] if t and t[name] then t[name][tonumber(id) or -1] = nil end end
function EntityMeta:GetCallbacks(name)
	local t = CALLBACKS[self]
	local out = {}
	if t and t[name] then for id, fn in pairs(t[name]) do out[id] = fn end end
	return out
end
local function run_callbacks(e, name, ...)
	local t = CALLBACKS[e]
	local list = t and t[name]
	if not list then return end
	for _, fn in pairs(list) do
		local ok, err = pcall(fn, e, ...)
		if not ok then ErrorNoHalt(tostring(err) .. "\n") end
	end
end
I.run_callbacks = run_callbacks
local raw_collide = __lemni_phys_collide
if raw_collide then
	function __lemni_phys_collide(a, b, ...)
		local r = raw_collide(a, b, ...)
		if select("#", ...) > 0 then
			local ea = type(a) == "number" and wrap(a) or a
			if IsValid(ea) and CALLBACKS[ea] and CALLBACKS[ea].PhysicsCollide then
				local data = ...
				if type(data) == "table" then run_callbacks(ea, "PhysicsCollide", data, data.PhysObject) end
			end
		end
		return r
	end
end
local raw_setangles = EntityMeta.SetAngles
function EntityMeta:SetAngles(a)
	local t = CALLBACKS[self]
	if t and t.OnAngleChange and a then
		local old = self:GetAngles()
		raw_setangles(self, a)
		if old ~= a then run_callbacks(self, "OnAngleChange", A(a.p, a.y, a.r)) end
		return
	end
	return raw_setangles(self, a)
end

function EntityMeta:GetMaterialType()
	local m = emdl(self)
	local sp = m and m.surfaceprop or "default"
	local d = util.GetSurfaceData and util.GetSurfaceData(util.GetSurfaceIndex(sp))
	return d and d.material or (MAT_DEFAULT or 88)
end
function EntityMeta:GetModelContents()
	local m = emdl(self)
	if not m then return 0 end
	if m.contents and m.contents ~= 0 then return m.contents end
	return CONTENTS_SOLID or 1
end

function EntityMeta:MakePhysicsObjectAShadow(allowmove, allowrot)
	local s = state(self)
	s.shadow = { move = allowmove and true or false, rot = allowrot and true or false }
	local p = self:GetPhysicsObject()
	if IsValid(p) then p:EnableGravity(false) end
end
function EntityMeta:PhysicsFromMesh(verts)
	if type(verts) ~= "table" then return false end
	local pts = {}
	for _, v in ipairs(verts) do
		local p = v.pos or v
		if isvector(p) then pts[#pts + 1] = p end
	end
	if #pts < 4 then return false end
	return self:PhysicsInitConvex(pts)
end

local MOTION = setmetatable({}, { __mode = "k" })
function EntityMeta:StartMotionController() local m = MOTION[self] or { objs = {} } m.on = true MOTION[self] = m end
function EntityMeta:StopMotionController() local m = MOTION[self] if m then m.on = false end end
function EntityMeta:AddToMotionController(p)
	if not p then return end
	local m = MOTION[self] or { objs = {}, on = false }
	MOTION[self] = m
	for _, o in ipairs(m.objs) do if o == p then return end end
	m.objs[#m.objs + 1] = p
	m.ownt = nil
end
function EntityMeta:RemoveFromMotionController(p)
	local m = MOTION[self]
	if not m then return end
	m.ownt = nil
	for k, o in ipairs(m.objs) do if o == p then table.remove(m.objs, k) return end end
end
local function motion_think(dt)
	for e, m in pairs(MOTION) do
		if not IsValid(e) then
			MOTION[e] = nil
		elseif m.on then
			local t = TABLES[e]
			local f = t and rawget(t, "PhysicsSimulate")
			local objs = m.objs
			local own = e:GetPhysicsObject()
			if IsValid(own) then
				local c = m.ownt
				if not c or c[1] ~= own or c.n ~= #objs or c.src ~= objs then
					c = { own, n = #objs, src = objs }
					for _, o in ipairs(objs) do if o ~= own then c[#c + 1] = o end end
					m.ownt = c
				end
				objs = c
			end
			if type(f) == "function" then
				for _, p in ipairs(objs) do
					if IsValid(p) and p:IsMotionEnabled() and not p:IsAsleep() then
						local ok, a, l, mode = pcall(f, e, p, dt)
						if not ok then
							ErrorNoHalt(tostring(a) .. "\n")
						elseif mode and mode ~= (SIM_NOTHING or 0) then
							local ang, lin = isvector(a) and a or V(0, 0, 0), isvector(l) and l or V(0, 0, 0)
							if mode == (SIM_LOCAL_ACCELERATION or 1) or mode == (SIM_LOCAL_FORCE or 2) then
								local pa = p:GetAngles()
								lin = pa:Forward() * lin.x - pa:Right() * lin.y + pa:Up() * lin.z
							end
							if mode == (SIM_LOCAL_FORCE or 2) or mode == (SIM_GLOBAL_FORCE or 4) then
								local mass = p:GetMass()
								if mass > 0 then lin = lin / mass end
								local inertia = p:GetInertia()
								ang = V(inertia.x > 0 and ang.x / inertia.x or 0, inertia.y > 0 and ang.y / inertia.y or 0, inertia.z > 0 and ang.z / inertia.z or 0)
							end
							local hl, ha = lin.x ~= 0 or lin.y ~= 0 or lin.z ~= 0, ang.x ~= 0 or ang.y ~= 0 or ang.z ~= 0
							if (hl or ha) and not (__lemni_motion_accel and __lemni_motion_accel(p, hl and lin or nil, ha and ang or nil)) then
								if hl then p:AddVelocity(lin * dt) end
								if ha then p:AddAngleVelocity(ang * dt) end
							end
						end
					end
				end
			end
		end
	end
end

function EntityMeta:CollisionRulesChanged()
	local p = self:GetPhysicsObject()
	if IsValid(p) and p.RecheckCollisionFilter then p:RecheckCollisionFilter() end
end
function EntityMeta:EnableConstraints(b) state(self).constraints_off = not b end
function EntityMeta:RemoveInternalConstraint(i) state(self).internal_removed = (tonumber(i) or -1) end
function EntityMeta:EnableCustomCollisions(b) state(self).customcoll = b and true or false end
function EntityMeta:SetCustomCollisionCheck(b)
	local i = ix(self)
	state(self).ccc = b and true or false
	if i then
		local f = num(self, "prop:m_iGModFlags", 0)
		E.setint(i, "prop:m_iGModFlags", b and bor(f, 1) or band(f, bnot(1)))
	end
end
function EntityMeta:GetCustomCollisionCheck() local s = STATE[self] return s ~= nil and s.ccc == true end
function EntityMeta:SetLagCompensated(b) state(self).lagcomp = b and true or false end
function EntityMeta:IsLagCompensated() local s = STATE[self] if s and s.lagcomp ~= nil then return s.lagcomp end return self:IsPlayer() end
function EntityMeta:UseTriggerBounds(b, bloat)
	local i = ix(self)
	if not i then return end
	if b then
		self:AddSolidFlags(FSOLID_USE_TRIGGER_BOUNDS or 128)
		E.setint(i, "prop:m_triggerBloat", floor(math.Clamp(tonumber(bloat) or 0, 0, 127)))
	else
		self:RemoveSolidFlags(FSOLID_USE_TRIGGER_BOUNDS or 128)
		E.setint(i, "prop:m_triggerBloat", 0)
	end
end
function EntityMeta:EmitStepSound(vol)
	local p = self:GetPos()
	local tr = util.TraceLine({ start = p + V(0, 0, 4), endpos = p - V(0, 0, 32), filter = self, mask = MASK_PLAYERSOLID or 33636363 })
	local snd = "Concrete.StepLeft"
	if tr.Hit and util.GetSurfaceData then
		local d = util.GetSurfaceData(tr.SurfaceProps or 0)
		local s = state(self)
		s.stepleft = not s.stepleft
		if d then snd = (s.stepleft and d.stepLeftSound or d.stepRightSound) or snd end
	end
	self:EmitSound(snd, 75, 100, tonumber(vol) or 1)
end

local GENERIC_INPUTS = {}
GENERIC_INPUTS.extinguish = function(e) e:Extinguish() return true end
I.GENERIC_INPUTS = GENERIC_INPUTS
local raw_accept = __lemni_accept_input
function __lemni_accept_input(idx, input, param, activator, caller, direct)
	if raw_accept(idx, input, param, activator, caller, direct) then return true end
	local e = wrap(idx)
	if not IsValid(e) then return false end
	local h = GENERIC_INPUTS[string.lower(tostring(input or ""))]
	if h then
		local ok, r = pcall(h, e, param, activator or NULL, caller or NULL)
		if not ok then ErrorNoHalt(tostring(r) .. "\n") return false end
		return r == true
	end
	return false
end
EntityMeta.Input = function(self, input, activator, caller, param) return __lemni_accept_input(IDX[self] or -1, input, param, activator, caller, true) end

function EntityMeta:Use(activator, caller, usetype, value)
	if not IsValid(self) then return end
	activator = activator or NULL
	caller = caller or activator
	local t = TABLES[self]
	local f = t and rawget(t, "Use")
	if type(f) == "function" then
		local ok, err = pcall(f, self, activator, caller, usetype or USE_TOGGLE or 3, value or 0)
		if not ok then ErrorNoHalt(tostring(err) .. "\n") end
		return
	end
	if __lemni_entity_use then __lemni_entity_use(self, activator, caller, usetype, value) return end
	self:Fire("Use", "", 0, activator, caller)
end

function EntityMeta:ClearAllOutputs()
	local s = STATE[self]
	if s then
		for k in pairs(s.kv) do if string.find(string.lower(k), "^on") then s.kv[k] = nil end end
	end
	local t = TABLES[self]
	if t and rawget(t, "m_tOutputs") then t.m_tOutputs = {} end
end

local DATADESC = {
	m_iName = function(e) return e:GetName() end,
	m_iClassname = function(e) return e:GetClass() end,
	classname = function(e) return e:GetClass() end,
	m_ModelName = function(e) return e:GetModel() end,
	model = function(e) return e:GetModel() end,
	m_vecAbsOrigin = function(e) return e:GetPos() end,
	m_vecOrigin = function(e) return e:GetPos() end,
	origin = function(e) return e:GetPos() end,
	m_angAbsRotation = function(e) return e:GetAngles() end,
	m_angRotation = function(e) return e:GetAngles() end,
	angles = function(e) return e:GetAngles() end,
	m_vecVelocity = function(e) return e:GetVelocity() end,
	m_vecAbsVelocity = function(e) return e:GetVelocity() end,
	m_vecAngVelocity = function(e) local a = e:GetLocalAngularVelocity() return V(a.p, a.y, a.r) end,
	m_vecSmoothedVelocity = function(e) if e:IsPlayer() then return e:GetVelocity() end end,
	m_hParent = function(e) return e:GetParent() end,
	m_pParent = function(e) return e:GetParent() end,
	m_hMoveParent = function(e) return e:GetParent() end,
	m_hOwnerEntity = function(e) return e:GetOwner() end,
	m_hGroundEntity = function(e) return e:GetGroundEntity() end,
	m_MoveType = function(e) return e:GetMoveType() end,
	m_MoveCollide = function(e) return e:GetMoveCollide() end,
	m_iEFlags = function(e) return e:GetEFlags() end,
	m_fFlags = function(e) return e:GetFlags() end,
	m_flGravity = function(e) return e:GetGravity() end,
	m_flFriction = function(e) return e:GetFriction() end,
	m_flElasticity = function(e) return e:GetElasticity() end,
	m_nWaterLevel = function(e) return e:WaterLevel() end,
	m_spawnflags = function(e) return e:GetSpawnFlags() end,
	spawnflags = function(e) return e:GetSpawnFlags() end,
	m_iHealth = function(e) return e:Health() end,
	health = function(e) return e:Health() end,
	m_iMaxHealth = function(e) return e:GetMaxHealth() end,
	max_health = function(e) return e:GetMaxHealth() end,
	m_flModelScale = function(e) return e:GetModelScale() end,
	m_nSkin = function(e) return e:GetSkin() end,
	skin = function(e) return e:GetSkin() end,
	m_nBody = function(e) return num(e, "prop:m_nBody", 0) end,
	m_clrRender = function(e) return e:GetColor() end,
	m_nRenderMode = function(e) return e:GetRenderMode() end,
	m_nRenderFX = function(e) return e:GetRenderFX() end,
	m_fEffects = function(e) return e:GetEffects() end,
	m_CollisionGroup = function(e) return e:GetCollisionGroup() end,
	m_iTeamNum = function(e) return __lemni_eteam(e) end,
	m_nSequence = function(e) return e:GetSequence() end,
	m_flCycle = function(e) return e:GetCycle() end,
	m_flPlaybackRate = function(e) return e:GetPlaybackRate() end,
	m_bSequenceFinished = function(e) return e:IsSequenceFinished() end,
	m_bSequenceLoops = function(e) local s = seqinfo(e) return s ~= nil and band(s.flags, 1) ~= 0 end,
	m_flGroundSpeed = function(e) return e:GetSequenceGroundSpeed() end,
	m_nHitboxSet = function(e) return (e:GetHitboxSet()) end,
	m_flSimulationTime = function(e) return CurTime() end,
	m_flAnimTime = function(e) return CurTime() end,
	m_flLocalTime = function(e) return CurTime() end,
	m_bOnFire = function(e) return e:IsOnFire() end,
	m_takedamage = function(e) return num(e, "prop:m_takedamage", 0) end,
	m_lifeState = function(e) return num(e, "prop:m_lifeState", 0) end,
	m_flCreateTime = function(e) return e:GetCreationTime() end,
	m_target = function(e) local s = STATE[e] return s and s.kv.target or "" end,
	target = function(e) local s = STATE[e] return s and s.kv.target or "" end,
	m_iParent = function(e) local s = STATE[e] return s and s.kv.parentname or "" end,
	m_iGlobalname = function(e) local s = STATE[e] return s and s.kv.globalname or "" end,
	m_nNextThinkTick = function(e) local t = I.THINK_NEXT[IDX[e] or -1] return t and floor(t / engine.TickInterval()) or -1 end,
	m_hLightingOrigin = function(e) return e:GetLightingOriginEntity() end,
	m_bClientSideAnimation = function(e) return num(e, "prop:m_bClientSideAnimation", 0) ~= 0 end,
	m_flPoseParameter = function(e) local out = {} for k = 0, e:GetNumPoseParameters() - 1 do out[k] = e:GetPoseParameter(k) end return out end,
	m_vecMins = function(e) return e:OBBMins() end,
	m_vecMaxs = function(e) return e:OBBMaxs() end,
	m_nSolidType = function(e) return e:GetSolid() end,
	m_usSolidFlags = function(e) return e:GetSolidFlags() end,
	m_Collision = function(e) return { m_vecMins = e:OBBMins(), m_vecMaxs = e:OBBMaxs(), m_nSolidType = e:GetSolid(), m_usSolidFlags = e:GetSolidFlags() } end,
}
local DATADESC_SET = {
	m_iName = function(e, v) e:SetName(tostring(v)) end,
	targetname = function(e, v) e:SetName(tostring(v)) end,
	m_vecAbsOrigin = function(e, v) e:SetPos(v) end,
	m_vecOrigin = function(e, v) e:SetPos(v) end,
	m_angAbsRotation = function(e, v) e:SetAngles(v) end,
	m_angRotation = function(e, v) e:SetAngles(v) end,
	m_vecVelocity = function(e, v) e:SetVelocity(v) end,
	m_vecAbsVelocity = function(e, v) e:SetVelocity(v) end,
	m_hOwnerEntity = function(e, v) e:SetOwner(v) end,
	m_hGroundEntity = function(e, v) e:SetGroundEntity(v) end,
	m_MoveType = function(e, v) e:SetMoveType(tonumber(v) or 0) end,
	m_MoveCollide = function(e, v) e:SetMoveCollide(v) end,
	m_iEFlags = function(e, v) state(e).eflags = floor(tonumber(v) or 0) end,
	m_fFlags = function(e, v) local f = floor(tonumber(v) or 0) e:RemoveFlags(e:GetFlags()) e:AddFlags(f) end,
	m_flGravity = function(e, v) e:SetGravity(tonumber(v) or 1) end,
	m_flFriction = function(e, v) e:SetFriction(v) end,
	m_flElasticity = function(e, v) e:SetElasticity(v) end,
	m_spawnflags = function(e, v) e:RemoveSpawnFlags(e:GetSpawnFlags()) e:AddSpawnFlags(floor(tonumber(v) or 0)) end,
	m_iHealth = function(e, v) e:SetHealth(tonumber(v) or 0) end,
	m_iMaxHealth = function(e, v) e:SetMaxHealth(tonumber(v) or 0) end,
	m_flModelScale = function(e, v) e:SetModelScale(tonumber(v) or 1) end,
	m_nSkin = function(e, v) e:SetSkin(tonumber(v) or 0) end,
	m_nBody = function(e, v) local i = ix(e) if i then E.setint(i, "prop:m_nBody", floor(tonumber(v) or 0)) end end,
	m_clrRender = function(e, v) if IsColor and IsColor(v) or type(v) == "table" then e:SetColor(v) end end,
	m_nRenderMode = function(e, v) e:SetRenderMode(tonumber(v) or 0) end,
	m_nRenderFX = function(e, v) e:SetRenderFX(v) end,
	m_fEffects = function(e, v) __lemni_ehidden.SetEffects(e, tonumber(v) or 0) end,
	m_CollisionGroup = function(e, v) e:SetCollisionGroup(tonumber(v) or 0) end,
	m_iTeamNum = function(e, v) local i = ix(e) if i then E.setint(i, "team", floor(tonumber(v) or 0)) end end,
	m_nSequence = function(e, v) e:SetSequence(v) end,
	m_flCycle = function(e, v) e:SetCycle(v) end,
	m_flPlaybackRate = function(e, v) e:SetPlaybackRate(v) end,
	m_nHitboxSet = function(e, v) e:SetHitboxSet(v) end,
	m_bOnFire = function(e, v) if v and v ~= 0 then e:Ignite(30) else e:Extinguish() end end,
	m_takedamage = function(e, v) local i = ix(e) if i then E.setint(i, "prop:m_takedamage", floor(tonumber(v) or 2)) end end,
	m_lifeState = function(e, v) local i = ix(e) if i then E.setint(i, "prop:m_lifeState", floor(tonumber(v) or 0)) end end,
	m_target = function(e, v) state(e).kv.target = tostring(v) end,
	m_bClientSideAnimation = function(e, v) local i = ix(e) if i then E.setint(i, "prop:m_bClientSideAnimation", (v and v ~= 0) and 1 or 0) end end,
}
I.DATADESC, I.DATADESC_SET = DATADESC, DATADESC_SET
local prev_giv, prev_gst = EntityMeta.GetInternalVariable, EntityMeta.GetSaveTable
local own_giv
local NPC_SAVE_DEFAULTS = { m_iDamageCount = 0, m_flLastDamageTime = 0, m_flLastAttackTime = 0, m_flLastEnemyTime = 0, m_flNextWeaponSearchTime = 0, m_iInteractionState = 0, m_flSumDamage = 0, m_flLastSawPlayerTime = 0 }
function EntityMeta:GetInternalVariable(k)
	k = tostring(k)
	local r = own_giv(self, k)
	if r ~= nil then return r end
	local ms = STATE[self]
	if ms and ms.def and prev_giv then return prev_giv(self, k) end
	return nil
end
own_giv = function(self, k)
	local f = DATADESC[k]
	if f then return f(self) end
	local i = ix(self)
	if i then
		local a, b, c = E.get(i, "prop:" .. k)
		if c ~= nil then
			if string.sub(k, 1, 5) == "m_ang" then return A(a, b, c) end
			return V(a, b, c)
		end
		if a ~= nil then
			if (string.sub(k, 1, 3) == "m_h" or string.sub(k, 1, 3) == "m_p") and type(a) == "number" then
				local h = band(a, 0x7fffff)
				if h == 0x7fffff then return NULL end
				return wrap(band(h, 0x1fff))
			end
			if type(a) == "number" and (string.match(k, "^m_b%u") or string.match(k, "^m_fIs%u")) then return a ~= 0 end
			return a
		end
	end
	local s = STATE[self]
	if not s then return NPC_SAVE_DEFAULTS[k] ~= nil and self:IsNPC() and NPC_SAVE_DEFAULTS[k] or nil end
	local v = s.kv[k]
	if v == nil then
		local lk = string.lower(k)
		for kk, vv in pairs(s.kv) do if string.lower(kk) == lk then v = vv break end end
	end
	if s.save and s.save[k] ~= nil then return s.save[k] end
	if v == nil and NPC_SAVE_DEFAULTS[k] ~= nil and self:IsNPC() then return NPC_SAVE_DEFAULTS[k] end
	if type(v) == "string" and tonumber(v) and not string.find(v, "%s") then return tonumber(v) end
	return v
end
function EntityMeta:SetSaveValue(k, v)
	k = tostring(k)
	if not ix(self) then return false end
	local f = DATADESC_SET[k]
	if f then f(self, v) return true end
	local i = ix(self)
	if type(v) == "number" or type(v) == "boolean" then
		local n = type(v) == "boolean" and (v and 1 or 0) or v
		if E.setnum(i, "prop:" .. k, n) or E.setint(i, "prop:" .. k, floor(n)) then return true end
	elseif isvector(v) then
		if E.setvec(i, "prop:" .. k, v.x, v.y, v.z) then return true end
	elseif isangle(v) then
		if E.setvec(i, "prop:" .. k, v.p, v.y, v.r) then return true end
	elseif IsEntity(v) then
		if E.setint(i, "handle:" .. k, IsValid(v) and IDX[v] or -1) then return true end
	elseif type(v) == "string" then
		if E.setstr(i, "prop:" .. k, v) then return true end
	end
	local s = state(self)
	s.save = s.save or {}
	s.save[k] = v
	s.kv[k] = type(v) == "string" and v or tostring(v)
	return true
end
function EntityMeta:GetSaveTable(all)
	local out = {}
	local s = STATE[self]
	if s then
		for k, v in pairs(s.kv) do out[k] = (type(v) == "string" and tonumber(v) and not string.find(v, "%s")) and tonumber(v) or v end
		if s.save then for k, v in pairs(s.save) do out[k] = v end end
	end
	for k, f in pairs(DATADESC) do
		local ok, v = pcall(f, self)
		if ok and v ~= nil then out[k] = v end
	end
	if s and s.def and prev_gst then
		for k, v in pairs(prev_gst(self, all)) do out[k] = v end
	end
	if all then
		local t = TABLES[self]
		if t then for k, v in pairs(t) do if out[k] == nil and type(v) ~= "function" and type(v) ~= "table" then out[k] = v end end end
	end
	return out
end

local RELOADING = setmetatable({}, { __mode = "k" })
function WeaponMeta:DefaultReload(act)
	local o = self:GetOwner()
	if not IsValid(o) or not o:IsPlayer() then return false end
	if RELOADING[self] then return false end
	local id = self:GetPrimaryAmmoType()
	local have = o:GetAmmoCount(id)
	if have <= 0 then return false end
	local max1, clip1 = self:GetMaxClip1(), self:Clip1()
	local max2, clip2 = self:GetMaxClip2(), self:Clip2()
	local need1 = max1 > 0 and clip1 < max1 and have > 0
	local need2 = max2 > 0 and clip2 < max2 and o:GetAmmoCount(self:GetSecondaryAmmoType()) > 0
	if not need1 and not need2 then return false end
	self:SendWeaponAnim(act)
	if o.SetAnimation then o:SetAnimation(PLAYER_RELOAD or 4) end
	local vm = o:GetViewModel(0)
	local dur = 0
	if IsValid(vm) then dur = vm:SequenceDuration() end
	if dur <= 0 then dur = 1 end
	local finish = CurTime() + dur
	local oi = o:EntIndex()
	if oi > 0 then E.setnum(oi, "prop:m_flNextAttack", finish) end
	self:SetNextPrimaryFire(finish)
	self:SetNextSecondaryFire(finish)
	RELOADING[self] = finish
	return true
end
function __lemni_check_reload(w, now)
	if RELOADING[w] and w:GetNextPrimaryFire() <= now then
		__lemni_finish_reload(w)
		w:SetNextPrimaryFire(now)
		w:SetNextSecondaryFire(now)
	end
end
function WeaponMeta:GetInReload() return RELOADING[self] ~= nil end
local function finish_reload(w)
	RELOADING[w] = nil
	local o = w:GetOwner()
	if not IsValid(o) or not o:IsPlayer() then return end
	local max1, clip1 = w:GetMaxClip1(), w:Clip1()
	if max1 > 0 and clip1 < max1 then
		local id = w:GetPrimaryAmmoType()
		local take = math.min(max1 - math.max(clip1, 0), o:GetAmmoCount(id))
		if take > 0 then w:SetClip1(math.max(clip1, 0) + take) o:RemoveAmmo(take, id) end
	end
	local max2, clip2 = w:GetMaxClip2(), w:Clip2()
	if max2 > 0 and clip2 < max2 then
		local id = w:GetSecondaryAmmoType()
		local take = math.min(max2 - math.max(clip2, 0), o:GetAmmoCount(id))
		if take > 0 then w:SetClip2(math.max(clip2, 0) + take) o:RemoveAmmo(take, id) end
	end
end
__lemni_finish_reload = finish_reload
local function reload_think(now)
	for w, t in pairs(RELOADING) do
		if not IsValid(w) then
			RELOADING[w] = nil
		else
			local o = w:GetOwner()
			if not IsValid(o) or not o:IsPlayer() or o:GetActiveWeapon() ~= w then RELOADING[w] = nil end
		end
	end
end

local PROPDATA_BASES
local PROPDATA_CACHE = {}
local function propdata_bases()
	if PROPDATA_BASES then return PROPDATA_BASES end
	PROPDATA_BASES = {}
	local text = file.Read("scripts/propdata.txt", "GAME")
	if not text or not I.kv_parse then return PROPDATA_BASES end
	local function walk(list)
		for _, kv in ipairs(list) do
			if type(kv[2]) == "table" then
				local flat = {}
				local nested = false
				for _, x in ipairs(kv[2]) do if type(x[2]) == "string" then flat[string.lower(x[1])] = x[2] else nested = true end end
				if next(flat) then PROPDATA_BASES[string.lower(kv[1])] = flat end
				if nested then walk(kv[2]) end
			end
		end
	end
	walk(I.kv_parse(text))
	return PROPDATA_BASES
end
local function propdata(model)
	model = string.lower(tostring(model or ""))
	local c = PROPDATA_CACHE[model]
	if c ~= nil then return c or nil end
	local m = minfo(model)
	local out = false
	if m and m.keyvalues and m.keyvalues ~= "" and I.kv_parse then
		for _, root in ipairs(I.kv_parse(m.keyvalues)) do
			if type(root[2]) == "table" then
				for _, blk in ipairs(root[2]) do
					if string.lower(blk[1]) == "prop_data" and type(blk[2]) == "table" then
						local t = {}
						for _, x in ipairs(blk[2]) do if type(x[2]) == "string" then t[string.lower(x[1])] = x[2] end end
						local res = {}
						local depth = 0
						local base = t.base
						local chain = { t }
						while base and depth < 8 do
							local b = propdata_bases()[string.lower(base)]
							if not b then break end
							chain[#chain + 1] = b
							base = b.base
							depth = depth + 1
						end
						for k = #chain, 1, -1 do for kk, vv in pairs(chain[k]) do res[kk] = vv end end
						out = res
					end
				end
			end
		end
	end
	PROPDATA_CACHE[model] = out
	return out or nil
end
I.propdata = propdata
function EntityMeta:GetPropData() return propdata(self:GetModel()) end
local PROP_CLASSES = { prop_physics = true, prop_physics_multiplayer = true, prop_physics_override = true, prop_physics_respawnable = true, prop_dynamic = true, prop_dynamic_override = true }
local GIBS_DONE = {}
local function precache_gibs(model)
	if not model or model == "" or GIBS_DONE[model] then return end
	GIBS_DONE[model] = true
	local info = util.GetModelInfo and util.GetModelInfo(model)
	local kv = info and info.KeyValues
	if type(kv) ~= "string" then return end
	for block in string.gmatch(kv, "break%s*(%b{})") do
		local g = string.match(block, '"model"%s*"([^"]+)"')
		if g then
			g = string.gsub(g, "\\", "/")
			if not string.find(string.lower(g), "^models/") then g = "models/" .. g end
			if not string.find(string.lower(g), "%.mdl$") then g = g .. ".mdl" end
			util.PrecacheModel(g)
		end
	end
end
local raw_spawn = EntityMeta.Spawn
function EntityMeta:Spawn(...)
	local first = not (STATE[self] and STATE[self].spawned)
	local r = raw_spawn(self, ...)
	if first and PROP_CLASSES[CLASSES[self] or ""] then
		precache_gibs(self:GetModel())
		local i = ix(self)
		local pd = propdata(self:GetModel())
		local hp = pd and tonumber(pd.health or "") or 0
		if i and self:Health() <= 0 and hp > 0 then
			E.setint(i, "health", floor(hp))
			E.setint(i, "maxhealth", floor(hp))
		end
		if i and num(self, "prop:m_takedamage", 0) == 0 then E.setint(i, "prop:m_takedamage", self:Health() > 0 and 2 or 1) end
		if i and self:Health() <= 0 and num(self, "maxhealth", 0) == 0 then E.setint(i, "maxhealth", 1) end
	elseif first and not self:IsPlayer() and not self:IsNPC() and not self:IsNextBot() then
		local i = ix(self)
		local m = self:GetModel()
		if i and m and string.sub(m, -4) == ".mdl" and num(self, "prop:m_takedamage", 0) == 0 then E.setint(i, "prop:m_takedamage", 1) end
	end
	return r
end
function I.prop_broken(cls, model, pos, ang, attacker, inflictor, vel, skin, effects, color, scale)
	local pd = propdata(model)
	if pd then
		local dmg = tonumber(pd.explosive_damage or "") or 0
		local rad = tonumber(pd.explosive_radius or "") or 0
		if dmg > 0 and rad > 0 then
			local ed = EffectData()
			ed:SetOrigin(pos)
			ed:SetMagnitude(dmg)
			ed:SetScale(1)
			ed:SetRadius(rad)
			util.Effect("Explosion", ed)
			local att = IsValid(attacker) and attacker or game.GetWorld()
			util.BlastDamage(game.GetWorld(), att, pos, rad, dmg)
		end
	end
	local mi = util.PrecacheModel(model) or 0
	if mi > 0 then
		precache_gibs(model)
		local v = vel or Vector(0, 0, 0)
		E.tempent("CTEPhysicsProp", { m_vecOrigin = { pos.x, pos.y, pos.z }, ["m_angRotation[0]"] = ang.p, ["m_angRotation[1]"] = ang.y, ["m_angRotation[2]"] = ang.r, m_vecVelocity = { v.x, v.y, v.z }, m_nModelIndex = mi, m_nSkin = skin or 0, m_nFlags = 1, m_nEffects = effects or 0, m_clrRender = color or -1, m_fModelScale = scale or 1 }, { pos.x, pos.y, pos.z }, nil)
	end
	local m = minfo(model)
	local sp = m and m.surfaceprop
	if sp and util.GetSurfaceIndex and util.GetSurfaceData then
		local d = util.GetSurfaceData(util.GetSurfaceIndex(sp))
		local bs = d and d.breakSound
		if bs and bs ~= "" then sound.Play(bs, pos, 75, 100, 1) end
	end
end

function __lemni_prop_dmgscale(ent, dmg, amount)
	if not PROP_CLASSES[CLASSES[ent] or ""] then return amount end
	local pd = propdata(ent:GetModel()) or {}
	local t = dmg:GetDamageType()
	if band(t, DMG_BULLET or 2) ~= 0 then
		local m = tonumber(pd["dmg.bullets"] or "") or 1
		if band(t, DMG_BUCKSHOT or 536870912) ~= 0 then amount = amount * m * 2 else amount = amount * m end
	end
	if band(t, DMG_CLUB or 128) ~= 0 then amount = amount * (tonumber(pd["dmg.club"] or "") or 1) end
	if band(t, DMG_BLAST or 64) ~= 0 then amount = amount * (tonumber(pd["dmg.explosive"] or "") or 1) end
	if band(t, DMG_SLASH or 4) ~= 0 and band(t, DMG_CRUSH or 1) ~= 0 then amount = amount * 3 end
	return amount
end

local raw_remove = EntityMeta.Remove
function EntityMeta:Remove()
	if not valid(self) then return end
	local f = EFLAMES[self]
	raw_remove(self)
	drop_manips(self)
	if f and E.serial(f.idx) == f.serial then E.remove(f.idx) end
	EFLAMES[self] = nil
	DISSOLVING[self] = nil
	SCALE_ANIM[self] = nil
	if FOLLOWERS[self] then self:DestroyBoneFollowers() end
	MOTION[self] = nil
	LAYERS[self] = nil
	local loops = LOOPS[self]
	if loops then for _, p in pairs(loops) do if p then p:Stop() end end LOOPS[self] = nil end
end

local last_tick = 0
local last_sweep = 0
local raw_think = __lemni_ent_think
function __lemni_ent_think(now, ...)
	raw_think(now, ...)
	now = CurTime()
	local dt = last_tick > 0 and (now - last_tick) or engine.TickInterval()
	last_tick = now
	for e, a in pairs(SCALE_ANIM) do
		local i = ix(e)
		if not i then
			SCALE_ANIM[e] = nil
		else
			local f = a.dur > 0 and math.Clamp((now - a.t0) / a.dur, 0, 1) or 1
			apply_scale(e, i, a.from + (a.to - a.from) * f)
			if f >= 1 then SCALE_ANIM[e] = nil end
		end
	end
	if next(EFLAMES) then flames_think(now) end
	if next(DISSOLVING) then dissolve_think(now) end
	if next(LAYERS) or next(NETL) then layers_think(dt) end
	if next(MOTION) then motion_think(dt) end
	if next(RELOADING) then reload_think(now) end
	if next(RAGB) then ragbuild_think() end
	if now - last_sweep > 1 then
		last_sweep = now
		sweep_manips()
	end
end
