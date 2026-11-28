local I = __lemni_int
local IDX, E, state, wrap, num, call_ent = I.IDX, I.E, I.state, I.wrap, I.num, I.call_ent
local SCRIPTED, TABLES, emdl = I.SCRIPTED, I.TABLES, I.emdl
local N = __gnav
__gnav = nil
local metas = __lemni_metas
local EntityMeta = metas.Entity
local NextBotMeta = metas.NextBot
local AreaMeta = metas.CNavArea
local LadderMeta = metas.CNavLadder
local LocoMeta = metas.CLuaLocomotion
local PathMeta = metas.PathFollower
local dsetmt = debug.setmetatable
local floor, sqrt, abs, min, max, atan2, deg = math.floor, math.sqrt, math.abs, math.min, math.max, math.atan2, math.deg

local MASK_NPCSOLID = 33701899
local STUCK_RADIUS = 100

local function V(x, y, z) return Vector(x or 0, y or 0, z or 0) end
local function tick() return engine.TickInterval and engine.TickInterval() or 0.015 end

local function valid(e)
	local i = IDX[e]
	if not i or i < 0 then return false end
	return IsValid(e)
end

local AID = setmetatable({}, { __mode = "k" })
local ACACHE = setmetatable({}, { __mode = "v" })
local LID = setmetatable({}, { __mode = "k" })
local LCACHE = setmetatable({}, { __mode = "v" })

AreaMeta.MetaName = "CNavArea"
AreaMeta.MetaID = 37
AreaMeta.__index = AreaMeta
AreaMeta.__tostring = function(a) return "CNavArea [" .. tostring(AID[a] or 0) .. "]" end
AreaMeta.__eq = function(a, b) return AID[a] ~= nil and AID[a] == AID[b] end
LadderMeta.MetaName = "CNavLadder"
LadderMeta.MetaID = 39
LadderMeta.__index = LadderMeta
LadderMeta.__tostring = function(l) return "CNavLadder [" .. tostring(LID[l] or 0) .. "]" end
LadderMeta.__eq = function(a, b) return LID[a] ~= nil and LID[a] == LID[b] end

local function area(id)
	if not id or id == 0 then return nil end
	local p = ACACHE[id]
	if p then return p end
	p = newproxy(false)
	dsetmt(p, AreaMeta)
	AID[p] = id
	ACACHE[id] = p
	return p
end

local function ladder(id)
	if not id or id == 0 then return nil end
	local p = LCACHE[id]
	if p then return p end
	p = newproxy(false)
	dsetmt(p, LadderMeta)
	LID[p] = id
	LCACHE[id] = p
	return p
end

local function areas(list)
	local out = {}
	for i, id in ipairs(list) do out[i] = area(id) end
	return out
end

local function aid(a) return a and AID[a] or 0 end
local function lid(l) return l and LID[l] or 0 end
local function vec3(x, y, z) if x == nil then return nil end return V(x, y, z) end

__lemni_navarea = area
__lemni_navladder = ladder

function AreaMeta:IsValid() local i = AID[self] return i ~= nil and N.valid(i) end
function AreaMeta:GetID() return AID[self] or 0 end
function AreaMeta:GetCenter() return vec3(N.center(aid(self))) or V() end
function AreaMeta:GetCorner(c) return vec3(N.corner(aid(self), tonumber(c) or 0)) or V() end
function AreaMeta:GetClosestPointOnArea(p) return vec3(N.closest(aid(self), p.x, p.y, p.z)) end
function AreaMeta:GetRandomPoint() return vec3(N.random(aid(self))) or V() end
function AreaMeta:GetZ(p, y)
	if type(p) == "number" then return N.z(aid(self), p, tonumber(y) or 0) or 0 end
	return N.z(aid(self), p.x, p.y) or 0
end
function AreaMeta:GetSizeX() local _, _, _, _, _, _, sx = N.extent(aid(self)) return sx or 0 end
function AreaMeta:GetSizeY() local _, _, _, _, _, _, _, sy = N.extent(aid(self)) return sy or 0 end
function AreaMeta:GetExtentInfo()
	local lx, ly, lz, hx, hy, hz, sx, sy = N.extent(aid(self))
	if not lx then return { lo = V(), hi = V(), SizeX = 0, SizeY = 0, SizeZ = 0 } end
	return { lo = V(lx, ly, lz), hi = V(hx, hy, hz), SizeX = sx, SizeY = sy, SizeZ = hz - lz }
end
function AreaMeta:GetAttributes() return N.attr(aid(self)) or 0 end
function AreaMeta:SetAttributes(a) N.setattr(aid(self), floor(tonumber(a) or 0)) end
function AreaMeta:HasAttributes(a) return bit.band(N.attr(aid(self)) or 0, floor(tonumber(a) or 0)) ~= 0 end
function AreaMeta:RemoveAttributes(a) N.setattr(aid(self), bit.band(N.attr(aid(self)) or 0, bit.bnot(floor(tonumber(a) or 0)))) end
function AreaMeta:AddAttributes(a) N.setattr(aid(self), bit.bor(N.attr(aid(self)) or 0, floor(tonumber(a) or 0))) end
local function distances(self, list)
	local out = {}
	local c = self:GetCenter()
	for _, id in ipairs(list) do
		local o = area(id)
		if o then out[#out + 1] = { area = o, dist = c:Distance(o:GetCenter()), dir = self:ComputeDirection(o:GetCenter()) } end
	end
	return out
end
function AreaMeta:GetAdjacentAreaDistances(d)
	if d == nil then return distances(self, N.adj(aid(self))) end
	return distances(self, N.adj(aid(self), floor(tonumber(d) or 0)))
end
function AreaMeta:GetIncomingConnectionDistances(d)
	if d == nil then return distances(self, N.incoming(aid(self))) end
	return distances(self, N.incoming(aid(self), floor(tonumber(d) or 0)))
end
function AreaMeta:GetLightIntensity(p)
	if isvector(p) then return N.light(aid(self), p.x, p.y, p.z) end
	return N.light(aid(self))
end
function AreaMeta:GetSpotEncounters()
	local out = {}
	for _, e in ipairs(N.encounters(aid(self))) do
		local spots = {}
		local s = e.spots
		for i = 1, #s, 4 do spots[#spots + 1] = { pos = V(s[i], s[i + 1], s[i + 2]), flags = s[i + 3] } end
		out[#out + 1] = { from = area(e.from), from_dir = e.from_dir, to = area(e.to), to_dir = e.to_dir, spots = spots }
	end
	return out
end
function AreaMeta:GetAdjacentAreas() return areas(N.adj(aid(self))) end
function AreaMeta:GetAdjacentAreasAtSide(d) return areas(N.adj(aid(self), floor(tonumber(d) or 0))) end
function AreaMeta:GetAdjacentCount() return N.adjcount(aid(self)) end
function AreaMeta:GetAdjacentCountAtSide(d) return N.adjcount(aid(self), floor(tonumber(d) or 0)) end
function AreaMeta:GetIncomingConnections() return areas(N.incoming(aid(self))) end
function AreaMeta:GetIncomingConnectionsAtSide(d) return areas(N.incoming(aid(self), floor(tonumber(d) or 0))) end
function AreaMeta:GetRandomAdjacentAreaAtSide(d)
	local l = N.adj(aid(self), floor(tonumber(d) or 0))
	if #l == 0 then return nil end
	return area(l[math.random(#l)])
end
function AreaMeta:IsConnected(o)
	if LID[o] then
		local tf, tl, tr, tb, b = N.lareas(LID[o])
		local me = aid(self)
		return me ~= 0 and (tf == me or tl == me or tr == me or tb == me or b == me)
	end
	return N.connected(aid(self), aid(o))
end
function AreaMeta:IsConnectedAtSide(o, d) return N.connected(aid(self), aid(o), floor(tonumber(d) or 0)) end
function AreaMeta:ConnectTo(o)
	if LID[o] then N.lconnect(LID[o], aid(self)) return end
	N.connect(aid(self), aid(o))
end
function AreaMeta:Disconnect(o)
	if LID[o] then N.ldisconnect(LID[o], aid(self)) return end
	N.disconnect(aid(self), aid(o))
end
function AreaMeta:Contains(p)
	if AID[p] then
		local a = self:GetExtentInfo()
		local b = p:GetExtentInfo()
		return a.lo.x <= b.lo.x and a.hi.x >= b.hi.x and a.lo.y <= b.lo.y and a.hi.y >= b.hi.y
	end
	return N.contains(aid(self), p.x, p.y, p.z)
end
function AreaMeta:ComputeDirection(p) return N.dir(aid(self), p.x, p.y, p.z) or 0 end
function AreaMeta:ComputeAdjacentConnectionHeightChange(o) return N.heightchange(aid(self), aid(o)) end
function AreaMeta:ComputeGroundHeightChange(o) return N.groundchange(aid(self), aid(o)) end
local function spots(id, flags)
	local f = N.hiding(id, flags)
	local out = {}
	for i = 1, #f, 3 do out[#out + 1] = V(f[i], f[i + 1], f[i + 2]) end
	return out
end
function AreaMeta:GetHidingSpots(t) return spots(aid(self), floor(tonumber(t) or 1)) end
function AreaMeta:GetExposedSpots() return spots(aid(self), 8) end
function AreaMeta:AddHidingSpot(p, flags) N.addhiding(aid(self), p.x, p.y, p.z, floor(tonumber(flags) or 1)) end
function AreaMeta:GetPlace() return N.place(aid(self)) end
function AreaMeta:SetPlace(n) return N.setplace(aid(self), n and tostring(n) or nil) end
function AreaMeta:GetLadders()
	local out = {}
	for i, id in ipairs(N.ladders(aid(self))) do out[i] = ladder(id) end
	return out
end
function AreaMeta:GetLaddersAtSide(d)
	local out = {}
	for i, id in ipairs(N.ladders(aid(self), floor(tonumber(d) or 0))) do out[i] = ladder(id) end
	return out
end
function AreaMeta:GetVisibleAreas() return areas(N.visareas(aid(self))) end
function AreaMeta:IsPotentiallyVisible(o) return bit.band(N.vis(aid(self), aid(o)), 1) ~= 0 end
function AreaMeta:IsPartiallyVisible(o) return bit.band(N.vis(aid(self), aid(o)), 2) ~= 0 end
function AreaMeta:IsCompletelyVisible(o) return bit.band(N.vis(aid(self), aid(o)), 4) ~= 0 end
function AreaMeta:IsVisible(pos)
	local id = aid(self)
	local pts = { self:GetCenter() }
	for c = 0, 3 do pts[#pts + 1] = self:GetCorner(c) end
	for _, p in ipairs(pts) do
		local eye = p + V(0, 0, 62)
		local tr = util.TraceLine({ start = eye, endpos = pos, mask = MASK_BLOCKLOS_AND_NPCS or 33570881 })
		if tr.Fraction >= 1 then return true, eye end
	end
	return false, nil
end
function AreaMeta:IsFlat() return N.flat(aid(self)) end
function AreaMeta:IsCoplanar(o) return N.coplanar(aid(self), aid(o)) end
function AreaMeta:IsRoughlySquare() return N.square(aid(self)) end
function AreaMeta:IsOverlapping(p, tol) return N.overlap(aid(self), p.x, p.y, p.z, tonumber(tol) or 0) end
function AreaMeta:IsOverlappingArea(o) return N.overlaparea(aid(self), aid(o)) end
function AreaMeta:IsUnderwater() local u = N.flags(aid(self)) return u == true end
function AreaMeta:IsBlocked() local _, b = N.flags(aid(self)) return b == true end
function AreaMeta:MarkAsBlocked() N.setflag(aid(self), "blocked", true) end
function AreaMeta:MarkAsUnblocked() N.setflag(aid(self), "blocked", false) end
local DAMAGING = {}
function AreaMeta:IsDamaging()
	local t = DAMAGING[aid(self)]
	return t ~= nil and t > CurTime()
end
function AreaMeta:MarkAsDamaging(dur)
	DAMAGING[aid(self)] = CurTime() + (tonumber(dur) or 0)
	N.setflag(aid(self), "damaging", true)
end
function AreaMeta:Remove() N.remove(aid(self)) end
function AreaMeta:SetCorner(c, p) N.setcorner(aid(self), floor(tonumber(c) or 0), p.x, p.y, p.z) end
function AreaMeta:PlaceOnGround(c) N.placeonground(aid(self), c and floor(tonumber(c) or -1) or -1) end
function AreaMeta:Draw() end
function AreaMeta:DrawSpots() end
function AreaMeta:GetCostSoFar() return N.cost(aid(self)) end
function AreaMeta:SetCostSoFar(v) N.setcost(aid(self), tonumber(v) or 0) end
function AreaMeta:GetTotalCost() return N.total(aid(self)) end
function AreaMeta:SetTotalCost(v) N.settotal(aid(self), tonumber(v) or 0) end
function AreaMeta:GetParent() local p = N.parent(aid(self)) return area(p) end
function AreaMeta:GetParentHow() local _, h = N.parent(aid(self)) return h or 9 end
function AreaMeta:SetParent(p, how) N.setparent(aid(self), p and AID[p] or nil, how and floor(how) or 9) end
function AreaMeta:AddToOpenList() N.open("add", aid(self)) end
function AreaMeta:UpdateOnOpenList() N.open("update", aid(self)) end
function AreaMeta:AddToClosedList() N.open("addclosed", aid(self)) end
function AreaMeta:RemoveFromClosedList() N.open("removeclosed", aid(self)) end
function AreaMeta:IsOpen() return N.open("isopen", aid(self)) == true end
function AreaMeta:IsClosed() return N.open("isclosed", aid(self)) == true end
function AreaMeta:ClearSearchLists() N.open("clear") end
function AreaMeta:IsOpenListEmpty() return N.open("empty") == true end
function AreaMeta:PopOpenList() return area(N.open("pop")) end

function LadderMeta:IsValid() local i = LID[self] return i ~= nil and N.lvalid(i) end
function LadderMeta:GetID() return LID[self] or 0 end
local function linfo(l) return N.linfo(lid(l)) end
function LadderMeta:GetWidth() local w = linfo(self) return w or 0 end
function LadderMeta:GetLength() local _, l = linfo(self) return l or 0 end
function LadderMeta:GetTop() local _, _, x, y, z = linfo(self) return V(x, y, z) end
function LadderMeta:GetBottom() local _, _, _, _, _, x, y, z = linfo(self) return V(x, y, z) end
function LadderMeta:GetNormal() local _, _, _, _, _, _, _, _, x, y, z = linfo(self) return V(x, y, z) end
function LadderMeta:GetPosAtHeight(h) return vec3(N.lposat(lid(self), tonumber(h) or 0)) or V() end
local function lget(l, k) return area((select(k, N.lareas(lid(l))))) end
function LadderMeta:GetTopForwardArea() return lget(self, 1) end
function LadderMeta:GetTopLeftArea() return lget(self, 2) end
function LadderMeta:GetTopRightArea() return lget(self, 3) end
function LadderMeta:GetTopBehindArea() return lget(self, 4) end
function LadderMeta:GetBottomArea() return lget(self, 5) end
function LadderMeta:SetTopForwardArea(a) N.lsetarea(lid(self), 0, a and AID[a] or nil) end
function LadderMeta:SetTopLeftArea(a) N.lsetarea(lid(self), 1, a and AID[a] or nil) end
function LadderMeta:SetTopRightArea(a) N.lsetarea(lid(self), 2, a and AID[a] or nil) end
function LadderMeta:SetTopBehindArea(a) N.lsetarea(lid(self), 3, a and AID[a] or nil) end
function LadderMeta:SetBottomArea(a) N.lsetarea(lid(self), 4, a and AID[a] or nil) end
function LadderMeta:ConnectTo(a) N.lconnect(lid(self), aid(a)) end
function LadderMeta:Disconnect(a) N.ldisconnect(lid(self), aid(a)) end
function LadderMeta:IsConnectedAtSide(a, d)
	local tf, tl, tr, tb, b = N.lareas(lid(self))
	local id = aid(a)
	d = floor(tonumber(d) or 0)
	if d == 0 then return id ~= 0 and (tf == id or tl == id or tr == id or tb == id) end
	return id ~= 0 and b == id
end
function LadderMeta:Remove() N.lremove(lid(self)) end
function LadderMeta:Draw() end

navmesh = navmesh or {}
function navmesh.IsLoaded() return N.loaded() end
function navmesh.GetNavAreaCount() return N.count() end
function navmesh.GetAllNavAreas() return areas(N.all()) end
function navmesh.GetBlockedAreas() return areas(N.blocked_list()) end
function navmesh.GetNavArea(pos, beneath) return area(N.getarea(pos.x, pos.y, pos.z, tonumber(beneath) or 120)) end
function navmesh.GetNearestNavArea(pos, anyz, maxdist, los, ground)
	if ground == nil then ground = true end
	return area(N.nearest(pos.x, pos.y, pos.z, anyz == true, tonumber(maxdist) or 10000, los == true, ground == true))
end
function navmesh.GetNavAreaByID(id) id = floor(tonumber(id) or 0) if N.valid(id) then return area(id) end return nil end
function navmesh.GetNavLadderByID(id) id = floor(tonumber(id) or 0) if N.lvalid(id) then return ladder(id) end return nil end
function navmesh.Find(pos, radius, stepdown, stepup) return areas(N.find(pos.x, pos.y, pos.z, tonumber(radius) or 0, tonumber(stepdown) or 0, tonumber(stepup) or 0)) end
function navmesh.FindInBox(a, b) return areas(N.findbox(a.x, a.y, a.z, b.x, b.y, b.z)) end
function navmesh.GetMarkedArea() return area(N.marked()) end
function navmesh.SetMarkedArea(...) local a = ... if a == nil or not AID[a] then __lemni_argerr(1, "CNavArea", a, select("#", ...) > 0, 2) end N.setmarked(AID[a]) end
function navmesh.GetMarkedLadder() return ladder(N.markedladder()) end
function navmesh.SetMarkedLadder(...) local l = ... if l == nil or not LID[l] then __lemni_argerr(1, "CNavLadder", l, select("#", ...) > 0, 2) end N.setmarkedladder(LID[l]) end
function navmesh.GetGroundHeight(pos)
	local r = N.cmd("ground", { pos.x, pos.y, pos.z })
	if not r then return nil end
	local z, nx, ny, nz = string.match(r, "(%S+) (%S+) (%S+) (%S+)")
	return tonumber(z), V(tonumber(nx), tonumber(ny), tonumber(nz))
end
function navmesh.CreateNavArea(a, b) return area(N.create(a.x, a.y, a.z, b.x, b.y, b.z)) end
function navmesh.CreateNavLadder(top, bottom, width, dir)
	dir = dir or V(1, 0, 0)
	return ladder(N.createladder(top.x, top.y, top.z, bottom.x, bottom.y, bottom.z, tonumber(width) or 20, dir.x, dir.y))
end
function navmesh.Load() N.cmd("load") end
function navmesh.Save() N.cmd("save") end
function navmesh.Reset() N.cmd("reset") end
function navmesh.BeginGeneration()
	local r = N.cmd("generate")
	if r then MsgN(r) end
end
function navmesh.IsGenerating() return N.cmd("generating") == "1" end
function navmesh.GetEditCursorPosition() return V() end
function navmesh.GetPlayerSpawnName() return N.spawnname() or "info_player_start" end
function navmesh.SetPlayerSpawnName(...) local n = ... local t = __lemni_rawtype(n) if t ~= "string" and t ~= "number" then __lemni_argerr(1, "string", n, select("#", ...) > 0, 2) end N.spawnname(tostring(n)) end
function navmesh.AddWalkableSeed(pos) N.cmd("seed", { pos.x, pos.y, pos.z }) end
function navmesh.ClearWalkableSeeds() N.cmd("clearseeds") end

local OP_INIT, OP_SET, OP_UPDATE, OP_APPROACH, OP_FACE, OP_JUMP, OP_JUMPGAP, OP_SETVEL, OP_CLEARSTUCK = 1, 2, 3, 4, 5, 6, 7, 8, 9
local OP_PATH_SET, OP_PATH_UPDATE, OP_PATH_INVALIDATE, OP_PATH_FREE, OP_PATH_GOAL, OP_PATH_PARAM = 10, 11, 12, 13, 14, 15
local OP_REMOVE, OP_VISION, OP_SEE, OP_SEE_POS, OP_TRAVERSABLE, OP_DOORS, OP_KNOWN, OP_TICK, OP_LASTAREA, OP_GAP = 16, 17, 18, 19, 20, 21, 23, 24, 25, 26
local EV_LEAVE_GROUND, EV_LAND_GROUND, EV_CONTACT, EV_STUCK, EV_UNSTUCK, EV_OTHER_CONTACT, EV_TOUCH, EV_CRUSH, EV_SIGHT, EV_LOST_SIGHT = 1, 2, 3, 4, 5, 6, 7, 8, 9, 10
local nmove = N.move
local unpack = unpack

local L = setmetatable({}, { __mode = "k" })
LocoMeta.MetaName = "CLuaLocomotion"
LocoMeta.MetaID = 35
LocoMeta.__index = LocoMeta
LocoMeta.__tostring = function(l) local s = L[l] return "CLuaLocomotion [" .. tostring(s and IDX[s.bot] or "NULL") .. "]" end

local BOTS = {}
local NB = setmetatable({}, { __mode = "k" })
local BOTLIST = {}

local function newloco(bot)
	local p = newproxy(false)
	dsetmt(p, LocoMeta)
	L[p] = {
		bot = bot, accel = 400, decel = 400, speed = 0, step = 20, jump = 58, drop = 200, gravity = 1000, yawrate = 250,
		avoid = true, climb = true, jumpgaps = true, inited = false,
		vel = V(), onground = false, groundent = -1, normal = V(0, 0, 1), gmv = V(1, 0, 0), acc = V(),
		stuck = false, attempting = false, jumping = false, ladder = false, lastapproach = -1,
	}
	return p
end

local function ls(l) return L[l] end
local function ent_of(i)
	if i == 0 then return game.GetWorld() end
	if i < 0 then return NULL end
	return Entity(i)
end

local dispatch_events

local function apply_state(s, r, base)
	base = base or 0
	if #r < base + 23 then return end
	s.vel = V(r[base + 4], r[base + 5], r[base + 6])
	s.onground = r[base + 7] > 0.5
	s.groundent = r[base + 8]
	s.normal = V(r[base + 9], r[base + 10], r[base + 11])
	s.gmv = V(r[base + 12], r[base + 13], r[base + 14])
	s.stuck = r[base + 15] > 0.5
	s.jumping = r[base + 17] > 0.5
	s.ladder = r[base + 18] > 0.5
	s.acc = V(r[base + 20], r[base + 21], r[base + 22])
	local n = r[base + 23]
	if n > 0 then dispatch_events(s.bot, r, base + 24, n) end
end

local function bot_index(e) local i = IDX[e] if i and i >= 0 then return i end return nil end

local function ensure_init(s)
	if s.inited then return true end
	local e = s.bot
	local i = bot_index(e)
	if not i or not valid(e) then return false end
	s.inited = true
	local mn, mx = e:OBBMins(), e:OBBMaxs()
	local eye = V()
	local m = emdl(e)
	if m and m.eye then eye = V(m.eye[1] or 0, m.eye[2] or 0, m.eye[3] or 0) end
	if eye.z <= 0 then eye = V(0, 0, mx.z * 0.9) end
	local r = { nmove(i, OP_INIT, mn.x, mn.y, mn.z, mx.x, mx.y, mx.z, eye.x, eye.y, eye.z) }
	local nb = NB[e]
	nmove(i, OP_SET, 0, s.accel)
	nmove(i, OP_SET, 1, s.decel)
	nmove(i, OP_SET, 2, s.speed)
	nmove(i, OP_SET, 3, s.step)
	nmove(i, OP_SET, 4, s.jump)
	nmove(i, OP_SET, 5, s.drop)
	nmove(i, OP_SET, 6, s.gravity)
	nmove(i, OP_SET, 7, s.yawrate)
	nmove(i, OP_SET, 8, s.avoid and 1 or 0)
	nmove(i, OP_SET, 9, s.climb and 1 or 0)
	nmove(i, OP_SET, 10, s.jumpgaps and 1 or 0)
	if nb then
		nmove(i, OP_SET, 11, nb.solidmask)
		nmove(i, OP_SET, 15, nb.fov)
		nmove(i, OP_SET, 16, nb.vision)
	end
	nmove(i, OP_SET, 12, e:GetCollisionGroup())
	apply_state(s, r)
	return true
end

local function lset(s, key, val)
	if not s.inited then return end
	local i = bot_index(s.bot)
	if i then nmove(i, OP_SET, key, val) end
end

local function lop(s, ...)
	if not ensure_init(s) then return end
	local i = bot_index(s.bot)
	if not i then return end
	local r = { nmove(i, ...) }
	apply_state(s, r)
end

function LocoMeta:GetNextBot() local s = ls(self) return s and s.bot or NULL end
function LocoMeta:Approach(goal, w)
	local s = ls(self)
	if not s or not valid(s.bot) or not ensure_init(s) then return end
	s.lastapproach = CurTime()
	nmove(IDX[s.bot], OP_APPROACH, goal.x, goal.y, goal.z, tonumber(w) or 1)
end
function LocoMeta:FaceTowards(target)
	local s = ls(self)
	if not s or not valid(s.bot) or not ensure_init(s) then return end
	nmove(IDX[s.bot], OP_FACE, target.x, target.y, target.z)
end
function LocoMeta:Jump() local s = ls(self) if s then lop(s, OP_JUMP) end end
function LocoMeta:JumpAcrossGap(landing, fwd)
	local s = ls(self)
	if not s or not landing then return end
	fwd = fwd or V(1, 0, 0)
	lop(s, OP_JUMPGAP, landing.x, landing.y, landing.z, fwd.x, fwd.y, fwd.z)
end
local function setter(field, key)
	return function(self, v)
		local s = ls(self)
		if not s then return end
		v = tonumber(v) or 0
		s[field] = v
		lset(s, key, v)
	end
end
local function getter(field) return function(self) local s = ls(self) return s and s[field] or 0 end end
LocoMeta.SetDesiredSpeed = setter("speed", 2)
LocoMeta.GetDesiredSpeed = getter("speed")
LocoMeta.SetAcceleration = setter("accel", 0)
LocoMeta.GetAcceleration = getter("accel")
LocoMeta.SetDeceleration = setter("decel", 1)
LocoMeta.GetDeceleration = getter("decel")
LocoMeta.SetStepHeight = setter("step", 3)
LocoMeta.GetStepHeight = getter("step")
LocoMeta.SetJumpHeight = setter("jump", 4)
LocoMeta.GetJumpHeight = getter("jump")
LocoMeta.GetMaxJumpHeight = getter("jump")
LocoMeta.SetDeathDropHeight = setter("drop", 5)
LocoMeta.GetDeathDropHeight = getter("drop")
LocoMeta.SetGravity = setter("gravity", 6)
LocoMeta.GetGravity = getter("gravity")
LocoMeta.SetMaxYawRate = setter("yawrate", 7)
LocoMeta.GetMaxYawRate = getter("yawrate")
function LocoMeta:SetVelocity(v)
	local s = ls(self)
	if not s or not v then return end
	s.vel = V(v.x, v.y, v.z)
	if s.inited then lop(s, OP_SET, 17, v.x, v.y, v.z) end
end
function LocoMeta:GetVelocity() local s = ls(self) return s and V(s.vel.x, s.vel.y, s.vel.z) or V() end
function LocoMeta:GetCurrentAcceleration() local s = ls(self) return s and V(s.acc.x, s.acc.y, s.acc.z) or V() end
function LocoMeta:GetGroundMotionVector() local s = ls(self) return s and V(s.gmv.x, s.gmv.y, s.gmv.z) or V(1, 0, 0) end
function LocoMeta:GetGroundNormal() local s = ls(self) return s and V(s.normal.x, s.normal.y, s.normal.z) or V(0, 0, 1) end
function LocoMeta:IsOnGround() local s = ls(self) return s ~= nil and s.onground end
function LocoMeta:IsStuck() local s = ls(self) return s ~= nil and s.stuck end
function LocoMeta:ClearStuck() local s = ls(self) if s then lop(s, OP_CLEARSTUCK) end end
function LocoMeta:IsClimbingOrJumping() local s = ls(self) return s ~= nil and s.jumping end
function LocoMeta:IsAttemptingToMove() local s = ls(self) return s ~= nil and s.lastapproach >= 0 and CurTime() - s.lastapproach < 0.25 end
function LocoMeta:IsUsingLadder() local s = ls(self) return s ~= nil and s.ladder end
function LocoMeta:IsAscendingOrDescendingLadder() local s = ls(self) return s ~= nil and s.ladder end
function LocoMeta:SetAvoidAllowed(b) local s = ls(self) if s then s.avoid = b == true lset(s, 8, s.avoid and 1 or 0) end end
function LocoMeta:GetAvoidAllowed() local s = ls(self) return s ~= nil and s.avoid end
function LocoMeta:SetClimbAllowed(b) local s = ls(self) if s then s.climb = b == true lset(s, 9, s.climb and 1 or 0) end end
function LocoMeta:GetClimbAllowed() local s = ls(self) return s ~= nil and s.climb end
function LocoMeta:SetJumpGapsAllowed(b) local s = ls(self) if s then s.jumpgaps = b == true lset(s, 10, s.jumpgaps and 1 or 0) end end
function LocoMeta:GetJumpGapsAllowed() local s = ls(self) return s ~= nil and s.jumpgaps end
function LocoMeta:IsAreaTraversable(a)
	local s = ls(self)
	if not s or not a or not a:IsValid() then return false end
	return not a:IsBlocked()
end

local function nbs(e)
	local s = NB[e]
	if not s then
		s = { activity = -1, solidmask = MASK_NPCSOLID, fov = 90, vision = 20000, started = false, lastupdate = -999, flagged = false, comp = {} }
		NB[e] = s
	end
	return s
end

local function bot_mask(e) local s = NB[e] return s and s.solidmask or MASK_NPCSOLID end

local function loco_state(e)
	local t = TABLES[e]
	local l = t and rawget(t, "loco")
	return l and L[l]
end

dispatch_events = function(e, r, at, n)
	for k = 0, n - 1 do
		local code, arg = r[at + k * 2], r[at + k * 2 + 1]
		if code == EV_LEAVE_GROUND then
			call_ent(e, "OnLeaveGround", ent_of(arg))
		elseif code == EV_LAND_GROUND then
			call_ent(e, "OnLandOnGround", ent_of(arg))
		elseif code == EV_CONTACT then
			call_ent(e, "OnContact", ent_of(arg))
		elseif code == EV_OTHER_CONTACT then
			local o = ent_of(arg)
			if IsValid(o) and valid(e) then call_ent(o, "OnContact", e) end
		elseif code == EV_TOUCH then
			local o = ent_of(arg)
			if IsValid(o) and valid(e) then
				local ot = TABLES[o]
				if ot and type(ot.Touch) == "function" then call_ent(o, "Touch", e) end
			end
		elseif code == EV_CRUSH then
			local o = ent_of(arg)
			if IsValid(o) and valid(e) then
				local d = __lemni_newdmg()
				d:SetAttacker(e)
				d:SetInflictor(e)
				d:SetDamage(100)
				d:SetDamageType(DMG_CRUSH or 1)
				local s = loco_state(e)
				local dir = s and s.gmv or V(1, 0, 0)
				d:SetDamagePosition(o:GetPos())
				d:SetDamageForce(dir * (100 * 75 * 4))
				o:TakeDamageInfo(d)
			end
		elseif code == EV_STUCK then
			call_ent(e, "OnStuck")
		elseif code == EV_UNSTUCK then
			call_ent(e, "OnUnStuck")
		elseif code == EV_SIGHT then
			local o = ent_of(arg)
			if IsValid(o) then call_ent(e, "OnEntitySight", o) end
		elseif code == EV_LOST_SIGHT then
			local o = ent_of(arg)
			if IsValid(o) then call_ent(e, "OnEntitySightLost", o) end
		end
		if not valid(e) then return end
	end
end

local function comp_interval(c, now)
	if c.last then
		local iv = now - c.last
		if iv > 0.0001 then
			c.interval = iv
			c.last = now
			return true
		end
		return false
	end
	c.interval = 0.033
	c.last = now - 0.033
	return true
end

local CV = {}
local function cvar(name, def)
	local c = CV[name]
	if c == nil then
		c = GetConVar and GetConVar(name) or nil
		if not c and CreateConVar then c = CreateConVar(name, def, FCVAR_CHEAT or 16384) end
		CV[name] = c or false
	end
	if not c then return tonumber(def) or 0 end
	return c:GetFloat()
end

local function bot_update(e, s, now)
	local i = IDX[e]
	local la = { nmove(i, OP_LASTAREA) }
	if la[1] == 1 then
		s.lastarea = la[3]
		call_ent(e, "OnNavAreaChanged", area(la[2]), area(la[3]))
		if not valid(e) then return end
	end
	if cvar("nb_stop", "0") ~= 0 or bit.band(e:GetFlags(), FL_FROZEN or 64) ~= 0 then return end
	local t = TABLES[e]
	local l = t and rawget(t, "loco")
	local lstate = l and L[l]
	if lstate and ensure_init(lstate) then
		local r = { nmove(i, OP_UPDATE, 0) }
		apply_state(lstate, r)
		if not valid(e) then return end
	end
	call_ent(e, "BodyUpdate")
	if not valid(e) then return end
	s.comp.intention = s.comp.intention or {}
	if comp_interval(s.comp.intention, now) then
		if not s.started then
			s.started = true
			call_ent(e, "BehaveStart")
		else
			call_ent(e, "BehaveUpdate", s.comp.intention.interval)
		end
		if not valid(e) then return end
	end
	if lstate and lstate.inited then
		local r = { nmove(i, OP_VISION, cvar("nb_blind", "0") ~= 0 and 1 or 0) }
		if #r > 0 then dispatch_events(e, r, 1, #r / 2) end
	end
end

local function list_remove(e)
	for k = #BOTLIST, 1, -1 do if BOTLIST[k] == e then table.remove(BOTLIST, k) end end
end

local function is_dead(e) local s = NB[e] return s ~= nil and s.dead == true end

local DOOR_CLASSES = { "prop_door_rotating", "prop_door", "func_brush" }
local function push_doors()
	local args = {}
	for _, c in ipairs(DOOR_CLASSES) do
		for _, d in ipairs(ents.FindByClass(c)) do
			local di = IDX[d]
			if di then
				if c == "func_brush" then
					local sol = d.GetInternalVariable and d:GetInternalVariable("Solidity") or 0
					args[#args + 1] = di
					args[#args + 1] = 1
					args[#args + 1] = tonumber(sol) or 0
				else
					local st = d.GetInternalVariable and d:GetInternalVariable("m_eDoorState") or 0
					args[#args + 1] = di
					args[#args + 1] = 0
					args[#args + 1] = (tonumber(st) or 0) ~= 0 and 1 or 0
				end
			end
		end
	end
	nmove(0, OP_DOORS, unpack(args))
end

local frame_sum = 0
local next_doors = 0
local function nb_tick(now)
	if next(BOTS) == nil then return end
	local ti = engine.TickInterval and engine.TickInterval() or 0.015
	local tickcount = engine.TickCount and engine.TickCount() or floor(now / ti + 0.5)
	nmove(0, OP_TICK, now, cvar("nb_allow_avoiding", "1") ~= 0 and 1 or 0, cvar("nb_allow_climbing", "1") ~= 0 and 1 or 0, cvar("nb_allow_gap_jumping", "1") ~= 0 and 1 or 0, 0)
	if now >= next_doors then
		next_doors = now + 0.1
		push_doors()
	end
	for k = #BOTLIST, 1, -1 do
		local e = BOTLIST[k]
		if not valid(e) then table.remove(BOTLIST, k) end
	end
	frame_sum = 0
	local rate = floor(0.5 + cvar("nb_update_frequency", ".1") / ti)
	if rate < 0 then rate = 0 end
	if rate > 0 then
		local dead = 0
		for _, e in ipairs(BOTLIST) do if is_dead(e) then dead = dead + 1 end end
		local target = math.ceil((#BOTLIST - dead) / rate)
		for _, e in ipairs(BOTLIST) do
			if target <= 0 then break end
			local s = nbs(e)
			if not s.flagged then
				if tickcount - s.lastupdate < rate then break end
				if not is_dead(e) then
					s.flagged = true
					target = target - 1
				end
			end
		end
	end
	local limit = cvar("nb_update_framelimit", "15")
	local maxslide = cvar("nb_update_maxslide", "2")
	local order = {}
	for idx in pairs(BOTS) do order[#order + 1] = idx end
	table.sort(order)
	for _, idx in ipairs(order) do
		local e = BOTS[idx]
		if not valid(e) then
			BOTS[idx] = nil
			list_remove(e)
		elseif state(e).spawned then
			local s = nbs(e)
			local run = false
			if rate < 1 then
				run = true
			else
				local sum = frame_sum * 1000
				if s.flagged then
					s.flagged = false
					if limit > 0 and sum < limit then run = true end
				end
				if not run then
					local slid = (tickcount - s.lastupdate) - rate
					if slid >= maxslide and (limit == 0 or sum < limit * 2) then run = true end
				end
			end
			if run then
				list_remove(e)
				BOTLIST[#BOTLIST + 1] = e
				s.lastupdate = tickcount
				local t0 = SysTime()
				bot_update(e, s, now)
				frame_sum = frame_sum + (SysTime() - t0)
			end
		end
	end
end

local base_think = __lemni_ent_think
function __lemni_ent_think(now)
	base_think(now)
	nb_tick(now)
end

local others_killed
local hooked = false
local function ensure_hooks()
	if hooked or type(hook) ~= "table" or not hook.Add then return end
	hooked = true
	__lemni_ihook_add("PlayerDeath", function(ply, inflictor, attacker)
		if next(BOTS) == nil then return end
		local d = __lemni_newdmg()
		d:SetAttacker(IsValid(attacker) and attacker or game.GetWorld())
		d:SetInflictor(IsValid(inflictor) and inflictor or game.GetWorld())
		d:SetDamage(0)
		others_killed(ply, d)
	end)

	__lemni_ihook_add("OnNPCKilled", function(npc, attacker, inflictor)
		if next(BOTS) == nil or not IsValid(npc) or npc:IsNextBot() then return end
		local d = __lemni_newdmg()
		d:SetAttacker(IsValid(attacker) and attacker or game.GetWorld())
		d:SetInflictor(IsValid(inflictor) and inflictor or game.GetWorld())
		others_killed(npc, d)
	end)

	__lemni_ihook_add("EntityRemoved", function(e)
		local i = IDX[e]
		if i and BOTS[i] == e then
			BOTS[i] = nil
			list_remove(e)
			nmove(i, OP_REMOVE)
		end
	end)
end

local base_create = ents.Create
function ents.Create(class)
	local e = base_create(class)
	if IsValid(e) and e:IsNextBot() then
		ensure_hooks()
		local t = TABLES[e]
		if t then t.loco = newloco(e) end
		nbs(e)
		BOTS[IDX[e]] = e
		e:SetSolid(2)
		e:SetMoveType(11)
		e:SetCollisionGroup(5)
		local i = IDX[e]
		E.setint(i, "prop:m_takedamage", 2)
		E.setint(i, "prop:m_lifeState", 0)
		E.setint(i, "prop:m_bloodColor", 0)
	end
	return e
end

function NextBotMeta:GetVelocity()
	local l = self.loco
	if l and L[l] then return l:GetVelocity() end
	return EntityMeta.GetVelocity(self)
end
function NextBotMeta:SetVelocity(v)
	local l = self.loco
	if l and L[l] then l:SetVelocity(v) return end
	EntityMeta.SetVelocity(self, v)
end
function NextBotMeta:IsOnGround()
	local l = self.loco
	return l ~= nil and L[l] ~= nil and L[l].onground
end
function NextBotMeta:GetGroundEntity()
	local l = self.loco
	local s = l and L[l]
	if s and s.onground then return ent_of(s.groundent >= 0 and s.groundent or 0) end
	return NULL
end
function NextBotMeta:EyePos()
	local m = emdl(self)
	if m and m.eye and (m.eye[3] or 0) > 0 then return self:LocalToWorld(V(m.eye[1], m.eye[2], m.eye[3])) end
	return self:GetPos() + V(0, 0, self:OBBMaxs().z * 0.9)
end
function NextBotMeta:GetRangeTo(t)
	local p = isvector(t) and t or (IsValid(t) and t:GetPos() or self:GetPos())
	return self:GetPos():Distance(p)
end
function NextBotMeta:GetRangeSquaredTo(t)
	local p = isvector(t) and t or (IsValid(t) and t:GetPos() or self:GetPos())
	return self:GetPos():DistToSqr(p)
end
local function nbset(e, key, val)
	local ls_ = loco_state(e)
	if ls_ and ls_.inited then nmove(IDX[e], OP_SET, key, val) end
end
function NextBotMeta:GetSolidMask() return nbs(self).solidmask end
function NextBotMeta:SetSolidMask(m) local s = nbs(self) s.solidmask = floor(tonumber(m) or MASK_NPCSOLID) nbset(self, 11, s.solidmask) end
function NextBotMeta:GetFOV() return nbs(self).fov end
function NextBotMeta:SetFOV(f) local s = nbs(self) s.fov = tonumber(f) or 90 nbset(self, 15, s.fov) end
function NextBotMeta:GetMaxVisionRange() return nbs(self).vision end
function NextBotMeta:SetMaxVisionRange(r) local s = nbs(self) s.vision = tonumber(r) or 0 nbset(self, 16, s.vision) end
function NextBotMeta:IsAbleToSee(ent, usefov)
	if not IsValid(ent) or not valid(self) then return false end
	local ls_ = loco_state(self)
	if not ls_ or not ensure_init(ls_) then return false end
	local r = nmove(IDX[self], OP_SEE, IDX[ent] or -1, usefov == false and 0 or 1)
	return r == 1
end
function NextBotMeta:GetActivity() return nbs(self).activity end
function NextBotMeta:StartActivity(act)
	act = floor(tonumber(act) or -1)
	local s = nbs(self)
	s.activity = act
	local seq = self:SelectWeightedSequence(act)
	if seq and seq >= 0 then
		self:ResetSequence(seq)
		state(self).seqfinished = false
		state(self).animtime = CurTime()
	end
end
function NextBotMeta:BodyMoveXY()
	local l = self.loco
	local s = l and L[l]
	if s then
		local v = s.vel
		local speed = sqrt(v.x * v.x + v.y * v.y)
		local mx, my = 0, 0
		if speed > 0.01 then
			local a = self:GetAngles()
			local fwd = a:Forward()
			local right = a:Right()
			local dir = V(v.x / speed, v.y / speed, 0)
			mx = fwd:Dot(dir)
			my = -right:Dot(dir)
		end
		local hasx = self:LookupPoseParameter("move_x") >= 0
		if hasx then self:SetPoseParameter("move_x", mx) end
		if self:LookupPoseParameter("move_y") >= 0 then self:SetPoseParameter("move_y", my) end
		if not hasx and self:LookupPoseParameter("move_yaw") >= 0 then
			local yaw = 0
			if speed > 0.01 then yaw = math.NormalizeAngle(deg(atan2(v.y, v.x)) - self:GetAngles().y) end
			self:SetPoseParameter("move_yaw", yaw)
		end
		local gs = self:GetSequenceGroundSpeed(self:GetSequence())
		if gs > 0.01 and speed > 0.01 then
			self:SetPlaybackRate(math.Clamp(speed / gs, 0, 4))
		elseif speed <= 0.01 then
			self:SetPlaybackRate(1)
		end
	end
	self:FrameAdvance()
end
function NextBotMeta:BecomeRagdoll(dmg)
	local s = nbs(self)
	if s.ragdolled then return NULL end
	s.ragdolled = true
	return __lemni_become_server_ragdoll(self, dmg, { velocity = self:GetVelocity() })
end
function NextBotMeta:ClearLastKnownArea() nbs(self).lastarea = nil end
function NextBotMeta:GetLastKnownArea() return area(nbs(self).lastarea) end
function NextBotMeta:PlaySequenceAndMove(name, opts)
	opts = opts or {}
	local len = self:SetSequence(name) or 0
	local speed = tonumber(opts.speed) or 1
	self:ResetSequenceInfo()
	self:SetCycle(0)
	self:SetPlaybackRate(speed)
	local gs = self:GetSequenceGroundSpeed(self:GetSequence())
	local endt = CurTime() + len / max(speed, 0.001)
	while CurTime() < endt do
		if gs > 0 then
			local fwd = self:GetForward()
			self.loco:Approach(self:GetPos() + fwd * 100, 1)
		end
		coroutine.yield()
	end
end

others_killed = function(victim, dmg)
	for _, b in pairs(BOTS) do
		if b ~= victim and valid(b) then call_ent(b, "OnOtherKilled", victim, dmg) end
	end
end

local base_tdi = EntityMeta.TakeDamageInfo
function EntityMeta:TakeDamageInfo(dmg)
	if not self:IsNextBot() then return base_tdi(self, dmg) end
	if not valid(self) then return end
	local s = nbs(self)
	if s.dead then return end
	if hook.Run("EntityTakeDamage", self, dmg) == true then return end
	local r = call_ent(self, "OnTakeDamage", dmg)
	if r ~= nil then return end
	local amount = dmg:GetDamage()
	if amount <= 0 then return end
	local acc = (s.dmgacc or 0) + amount
	local whole = floor(acc)
	s.dmgacc = acc - whole
	local hp = self:Health() - whole
	E.setint(IDX[self], "health", hp)
	call_ent(self, "OnInjured", dmg)
	if hp <= 0 and valid(self) and not s.dead then
		s.dead = true
		E.setint(IDX[self], "prop:m_lifeState", 1)
		others_killed(self, dmg)
		call_ent(self, "OnKilled", dmg)
	end
end

local function seqinfo(e, seq)
	local m = emdl(e)
	if not m then return nil end
	return m.sequences[(tonumber(seq) or 0) + 1]
end

local npc_frameadvance, npc_seqfinished = EntityMeta.FrameAdvance, EntityMeta.IsSequenceFinished
local function npc_anim(e, i) local N = __lemni_npc local st = N and N.ANIM and N.ANIM[i] return st ~= nil and st.e == e end
function EntityMeta:FrameAdvance(interval)
	local i = IDX[self]
	if not i or i < 0 then return 0 end
	if npc_frameadvance and npc_anim(self, i) then return npc_frameadvance(self, interval) end
	local st = state(self)
	local now = CurTime()
	interval = tonumber(interval) or 0
	if interval <= 0 then
		interval = now - (st.animtime or now)
		if interval <= 0.001 then st.animtime = st.animtime or now return 0 end
	end
	st.animtime = now
	interval = min(interval, 0.2)
	local sq = seqinfo(self, num(self, "prop:m_nSequence"))
	if not sq or (sq.duration or 0) <= 0 then return interval end
	local rate = num(self, "prop:m_flPlaybackRate", 1)
	local c = num(self, "prop:m_flCycle") + interval * rate / sq.duration
	if bit.band(sq.flags or 0, 1) ~= 0 then
		c = c - floor(c)
		st.seqfinished = false
	elseif c >= 1 then
		c = 1
		st.seqfinished = true
	elseif c < 0 then
		c = 0
		st.seqfinished = true
	end
	E.setnum(i, "prop:m_flCycle", c)
	return interval
end
function EntityMeta:IsSequenceFinished() local i = IDX[self] if npc_seqfinished and i and npc_anim(self, i) then return npc_seqfinished(self) end return state(self).seqfinished == true end
function EntityMeta:ResetSequenceInfo()
	local st = state(self)
	st.seqfinished = false
	st.animtime = CurTime()
end
function EntityMeta:GetSequenceGroundSpeed(seq)
	local sq = seqinfo(self, seq == nil and num(self, "prop:m_nSequence") or seq)
	return sq and sq.groundspeed or 0
end
function EntityMeta:GetSequenceMoveDist(seq)
	local sq = seqinfo(self, seq == nil and num(self, "prop:m_nSequence") or seq)
	if not sq then return 0 end
	return (sq.groundspeed or 0) * (sq.duration or 0)
end
local base_setseq = EntityMeta.SetSequence
EntityMeta.SetSequence = function(self, seq)
	base_setseq(self, seq)
	local sq = seqinfo(self, num(self, "prop:m_nSequence"))
	return sq and sq.duration or 0
end
local base_resetseq = EntityMeta.ResetSequence
function EntityMeta:ResetSequence(seq)
	base_resetseq(self, seq)
	local st = state(self)
	st.seqfinished = false
	st.animtime = CurTime()
end
local base_setpose = EntityMeta.SetPoseParameter
function EntityMeta:SetPoseParameter(name, v)
	base_setpose(self, name, v)
	local i = IDX[self]
	if not i or i < 0 or self:IsPlayer() then return end
	local idx = type(name) == "number" and name or self:LookupPoseParameter(name)
	if not idx or idx < 0 or idx > 23 then return end
	local m = emdl(self)
	local p = m and m.pose[idx + 1]
	if not p then return end
	local range = p["end"] - p.start
	local n = range ~= 0 and ((tonumber(v) or 0) - p.start) / range or 0
	E.setnum(i, string.format("prop:m_flPoseParameter.%03d", idx), math.Clamp(n, 0, 1))
end
if rawget(EntityMeta, "PlayScene") == nil then
	function EntityMeta:PlayScene(scene, delay) return 0 end
end

local P = setmetatable({}, { __mode = "k" })
PathMeta.MetaName = "PathFollower"
PathMeta.MetaID = 36
PathMeta.__index = PathMeta
PathMeta.__tostring = function() return "PathFollower" end
local PATH_ID = 0
PathMeta.__gc = function(p)
	local s = P[p]
	if s and s.id then nmove(0, OP_PATH_FREE, s.id) end
end

function Path(kind)
	local p = newproxy(false)
	dsetmt(p, PathMeta)
	PATH_ID = PATH_ID + 1
	P[p] = { id = PATH_ID, kind = tostring(kind or "Follow"), segs = {}, valid = false, born = CurTime(), gi = 1, lookahead = -1, tolerance = 25, cursor = 0, hindrance = -1 }
	return p
end

local function build_segs(flat)
	local segs = {}
	for k = 1, #flat, 18 do
		local lad = flat[k + 12]
		segs[#segs + 1] = {
			area = area(flat[k]),
			how = flat[k + 1],
			type = flat[k + 2],
			pos = V(flat[k + 3], flat[k + 4], flat[k + 5]),
			forward = V(flat[k + 6], flat[k + 7], flat[k + 8]),
			length = flat[k + 9],
			distanceFromStart = flat[k + 10],
			curvature = flat[k + 11],
			ladder = lad ~= 0 and ladder(lad) or nil,
			m_portalCenter = V(flat[k + 13], flat[k + 14], flat[k + 15]),
			m_portalHalfWidth = flat[k + 16],
		}
	end
	return segs
end

local function path_invalidate(s)
	s.valid = false
	s.segs = {}
	s.gi = 1
	s.hindrance = -1
	nmove(0, OP_PATH_INVALIDATE, s.id)
end

local function path_compute(self, s, bot, goal, gen)
	s.segs = {}
	s.valid = false
	s.gi = 1
	s.born = CurTime()
	s.goal = goal
	nmove(0, OP_PATH_INVALIDATE, s.id)
	if not IsValid(bot) or not goal then return false end
	local pos = bot:GetPos()
	local l = bot.loco
	local opts = { step = 20, jump = 58, drop = 200, hull = 26 }
	if l and L[l] then
		local ll = L[l]
		opts.step, opts.jump, opts.drop = ll.step, ll.jump, ll.drop
	end
	local mn, mx = bot:OBBMins(), bot:OBBMaxs()
	if mx.x - mn.x > 1 then opts.hull = mx.x - mn.x end
	local cost
	if type(gen) == "function" then
		cost = function(to, from, lad, len)
			local r = gen(area(to), from and area(from) or nil, lad and ladder(lad) or nil, nil, len)
			return tonumber(r) or -1
		end
	end
	local start = NB[bot] and NB[bot].lastarea or nil
	local flat, complete = N.path(pos.x, pos.y, pos.z, goal.x, goal.y, goal.z, start, opts, cost)
	if not flat or #flat < 36 then return false end
	s.segs = build_segs(flat)
	s.valid = true
	s.complete = complete
	nmove(0, OP_PATH_SET, s.id, unpack(flat))
	nmove(0, OP_PATH_PARAM, s.id, 0, s.lookahead)
	nmove(0, OP_PATH_PARAM, s.id, 1, s.tolerance)
	return complete == true
end

function PathMeta:Compute(bot, goal, gen)
	local s = P[self]
	if not s then return false end
	return path_compute(self, s, bot, goal, gen)
end

function PathMeta:IsValid() local s = P[self] return s ~= nil and s.valid end
function PathMeta:Invalidate()
	local s = P[self]
	if not s then return end
	if s.kind == "Chase" then s.throttle = nil s.lifetime = nil end
	path_invalidate(s)
end
function PathMeta:GetAge() local s = P[self] return s and CurTime() - s.born or 0 end
function PathMeta:ResetAge() local s = P[self] if s then s.born = CurTime() nmove(0, OP_PATH_PARAM, s.id, 2, 0) end end
function PathMeta:GetLength() local s = P[self] local l = s and s.segs[#s.segs] return l and l.distanceFromStart or 0 end
function PathMeta:GetStart() local s = P[self] local l = s and s.segs[1] return l and l.pos or nil end
function PathMeta:GetEnd() local s = P[self] local l = s and s.segs[#s.segs] return l and l.pos or nil end
function PathMeta:FirstSegment() local s = P[self] return s and s.segs[1] or nil end
function PathMeta:LastSegment() local s = P[self] return s and s.segs[#s.segs] or nil end
function PathMeta:GetAllSegments()
	local s = P[self]
	local out = {}
	if s then for i, g in ipairs(s.segs) do out[i] = g end end
	return out
end
local function seg_index(s, seg)
	for i, g in ipairs(s.segs) do if g == seg then return i end end
end
function PathMeta:NextSegment(seg) local s = P[self] local i = s and seg_index(s, seg) return i and s.segs[i + 1] or nil end
function PathMeta:PriorSegment(seg) local s = P[self] local i = s and seg_index(s, seg) return i and s.segs[i - 1] or nil end
function PathMeta:GetCurrentGoal() local s = P[self] return s and s.valid and s.segs[s.gi] or nil end
function PathMeta:GetGoalTolerance() local s = P[self] return s and s.tolerance or 0 end
function PathMeta:SetGoalTolerance(t) local s = P[self] if s then s.tolerance = tonumber(t) or 25 nmove(0, OP_PATH_PARAM, s.id, 1, s.tolerance) end end
function PathMeta:GetMinLookAheadDistance() local s = P[self] return s and s.lookahead or 0 end
function PathMeta:SetMinLookAheadDistance(d) local s = P[self] if s then s.lookahead = tonumber(d) or -1 nmove(0, OP_PATH_PARAM, s.id, 0, s.lookahead) end end
function PathMeta:GetHindrance()
	local s = P[self]
	if not s or not s.hindrance or s.hindrance < 0 then return NULL end
	return Entity(s.hindrance)
end
function PathMeta:Draw() end
function PathMeta:GetPositionOnPath(dist)
	local s = P[self]
	if not s or #s.segs == 0 then return nil end
	dist = tonumber(dist) or 0
	local segs = s.segs
	if dist <= 0 then return segs[1].pos end
	for i = 1, #segs - 1 do
		local a, b = segs[i], segs[i + 1]
		if dist <= b.distanceFromStart then
			local t = a.length > 0 and (dist - a.distanceFromStart) / a.length or 0
			return a.pos + (b.pos - a.pos) * math.Clamp(t, 0, 1)
		end
	end
	return segs[#segs].pos
end
local function closest_on(s, near)
	local best, bd, bdist
	local segs = s.segs
	for i = 1, #segs - 1 do
		local a, b = segs[i].pos, segs[i + 1].pos
		local ab = b - a
		local l2 = ab:LengthSqr()
		local t = l2 > 0 and math.Clamp((near - a):Dot(ab) / l2, 0, 1) or 0
		local p = a + ab * t
		local d = p:DistToSqr(near)
		if not bd or d < bd then bd, best, bdist = d, p, segs[i].distanceFromStart + sqrt(l2) * t end
	end
	if not best and segs[1] then return segs[1].pos, 0 end
	return best, bdist
end
function PathMeta:GetClosestPosition(p) local s = P[self] if not s then return nil end local r = closest_on(s, p) return r end
function PathMeta:MoveCursorToStart() local s = P[self] if s then s.cursor = 0 end end
function PathMeta:MoveCursorToEnd() local s = P[self] if s then s.cursor = self:GetLength() end end
function PathMeta:MoveCursorTo(d) local s = P[self] if s then s.cursor = math.Clamp(tonumber(d) or 0, 0, self:GetLength()) end end
function PathMeta:MoveCursor(d) local s = P[self] if s then s.cursor = math.Clamp(s.cursor + (tonumber(d) or 0), 0, self:GetLength()) end end
function PathMeta:MoveCursorToClosestPosition(p)
	local s = P[self]
	if not s then return end
	local _, d = closest_on(s, p)
	s.cursor = d or 0
end
function PathMeta:GetCursorPosition() local s = P[self] return s and s.cursor or 0 end
function PathMeta:GetCursorData()
	local s = P[self]
	if not s or #s.segs == 0 then return { pos = V(), forward = V(), curvature = 0 } end
	local pos = self:GetPositionOnPath(s.cursor)
	local seg = s.segs[1]
	for i = 1, #s.segs do if s.segs[i].distanceFromStart <= s.cursor then seg = s.segs[i] end end
	return { pos = pos, forward = seg.forward, curvature = seg.curvature }
end

local function follow_update(s, bot)
	if not s.valid or not valid(bot) then return end
	local ls_ = loco_state(bot)
	if not ls_ or not ensure_init(ls_) then return end
	local r = { nmove(IDX[bot], OP_PATH_UPDATE, s.id, bot:GetModelScale() or 1) }
	if #r < 2 then return end
	s.valid = r[2] > 0.5
	if not s.valid then s.segs = {} end
	if r[1] > 0 then s.gi = floor(r[1]) end
	if r[3] then
		if s.valid then ls_.lastapproach = CurTime() end
		apply_state(ls_, r, 2)
	end
	local h = { nmove(0, OP_PATH_GOAL, s.id) }
	s.hindrance = h[2] or -1
end

function PathMeta:Update(bot)
	local s = P[self]
	if not s or not IsValid(bot) then return end
	follow_update(s, bot)
end

function PathMeta:Chase(bot, ent)
	local s = P[self]
	if not s or not IsValid(bot) then return end
	local now = CurTime()
	local ls_ = loco_state(bot)
	local refresh = true
	if s.valid and ls_ and ls_.ladder then
		s.throttle = now + 1
		refresh = false
	end
	if refresh and not IsValid(ent) then refresh = false end
	if refresh and s.failuntil and now <= s.failuntil then refresh = false end
	if refresh then
		if ent ~= s.lastsubject then
			s.throttle = nil
			s.lifetime = nil
			path_invalidate(s)
			s.failuntil = nil
		end
		local skip = s.valid and s.throttle and now <= s.throttle
		if not skip then
			local tp = ent:GetPos()
			local need = not s.valid
			if not need then
				local to = tp - bot:GetPos()
				local tol = 0.33 * to:Length()
				local endp = s.segs[#s.segs] and s.segs[#s.segs].pos or tp
				need = (tp - endp):Length() > tol
			end
			if need then
				local ok = path_compute(self, s, bot, tp)
				if ok then
					s.lastsubject = ent
					s.throttle = now + 0.5
				else
					s.failuntil = now + 0.005 * bot:GetPos():Distance(tp)
					path_invalidate(s)
				end
			end
		end
	end
	follow_update(s, bot)
end
