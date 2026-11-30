local net = net
local wv, wa, wn = net.__WriteVectorRaw, net.__WriteAngleRaw, net.__WriteNormalRaw
local rv, ra, rn = net.__ReadVectorRaw, net.__ReadAngleRaw, net.__ReadNormalRaw
net.__WriteVectorRaw, net.__WriteAngleRaw, net.__WriteNormalRaw, net.__ReadVectorRaw, net.__ReadAngleRaw, net.__ReadNormalRaw = nil, nil, nil, nil, nil, nil
local started, reading = __lemni_net_started, __lemni_net_reading
local select = select
do
	local ff, net_id, set_prev = net.__ffi, net.__id, net.__setprev
	net.__ffi, net.__id, net.__setprev = nil, nil, nil
	local raw_start, raw_wuint, raw_wint, raw_bcast = net.Start, net.WriteUInt, net.WriteInt, net.Broadcast
	local raw_started = started
	local c_start, c_started, c_wuint, c_bcast
	function __lemni_net_ffibind(cf)
		c_start = cf(ff.start, "int(*)(uint32_t, int)")
		c_started = cf(ff.started, "int(*)(void)")
		c_wuint = cf(ff.wuint, "void(*)(double, double, int)")
		c_bcast = cf(ff.broadcast, "void(*)(void)")
	end
	started = function() if c_started then return c_started() ~= 0 end return raw_started() end
	local NID = {}
	local type = type
	local cur
	function net.Start(name, unrel)
		local id = NID[name]
		if id and c_start and c_start(id, (unrel and unrel ~= 0) and 1 or 0) ~= 0 then cur = name return true end
		if cur and c_started and c_started() ~= 0 then set_prev(cur) end
		local r = raw_start(name, unrel)
		cur = name
		if not id and type(name) == "string" then NID[name] = net_id(name) end
		return r
	end
	function net.WriteUInt(v, bits)
		if c_wuint and type(v) == "number" and type(bits) == "number" then c_wuint(v, bits, 0) return end
		return raw_wuint(v, bits)
	end
	function net.WriteInt(v, bits)
		if c_wuint and type(v) == "number" and type(bits) == "number" then c_wuint(v, bits, 1) return end
		return raw_wint(v, bits)
	end
	function net.Broadcast() if c_bcast then return c_bcast() end return raw_bcast() end
end

function net.WriteVector(...)
	if not started() then return end
	local v = ...
	if not isvector(v) then __lemni_argerr(1, "Vector", v, select("#", ...) > 0, 2) end
	wv(v.x, v.y, v.z)
end
function net.WriteAngle(...)
	if not started() then return end
	local a = ...
	if not isangle(a) then __lemni_argerr(1, "Angle", a, select("#", ...) > 0, 2) end
	wa(a.p, a.y, a.r)
end
function net.WriteNormal(...)
	if not started() then return end
	local v = ...
	if not isvector(v) then __lemni_argerr(1, "Vector", v, select("#", ...) > 0, 2) end
	wn(v.x, v.y, v.z)
end
function net.ReadVector()
	if not reading() then return end
	return Vector(rv())
end
function net.ReadAngle()
	if not reading() then return end
	return Angle(ra())
end
function net.ReadNormal()
	if not reading() then return end
	return Vector(rn())
end

function __lemni_entindex(v)
	if v == nil then return nil end
	if IsEntity and IsEntity(v) then
		local ok, i = pcall(v.EntIndex, v)
		if ok and i and i > 0 then return i end
	end
	return nil
end

local um = __lemni_um
__lemni_um = nil
__lemni_um_raw = um

umsg = umsg or {}
local function target_of(filter)
	if filter == nil then return nil end
	if IsEntity and IsEntity(filter) then return filter:EntIndex() end
	return filter
end
function umsg.Start(name, filter)
	um.start(23, target_of(filter), true)
	um.string(tostring(name))
end
local um_active = um.active
function umsg.Char(v) if not um_active() then return end um.char(tonumber(v) or 0) end
function umsg.Short(v) if not um_active() then return end um.short(tonumber(v) or 0) end
function umsg.Long(v) if not um_active() then return end um.long(tonumber(v) or 0) end
function umsg.Float(v) if not um_active() then return end um.float(tonumber(v) or 0) end
function umsg.Bool(v) if not um_active() then return end um.bool(v and true or false) end
function umsg.String(v) if not um_active() then return end um.string(tostring(v or "")) end
function umsg.Vector(v) if not um_active() then return end um.vector(v.x, v.y, v.z) end
function umsg.VectorNormal(v) if not um_active() then return end um.normal(v.x, v.y, v.z) end
function umsg.Angle(a) if not um_active() then return end um.vector(a.p, a.y, a.r) end
function umsg.Entity(e)
	if not um_active() then return end
	local h = 0x7fffff
	if IsValid(e) then h = e:EntIndex() + __lemni_ehidden.GetSerialNumber(e) * 8192 end
	um.long(h)
end
function umsg.End() um.send() end

local NW_TYPES = { Bool = 1, Float = 3, Int = 3, String = 4, Entity = 9, Vector = 10, Angle = 11 }
local function nw_handle(e)
	if e == nil then return 0x7fffff end
	return e:EntIndex() + __lemni_ehidden.GetSerialNumber(e) * 8192
end
local function send_nwvar_now(target, ent, kind, name, value)
	local t = NW_TYPES[kind]
	if not t then
		if isbool(value) then kind, t = "Bool", 1
		elseif isnumber(value) then kind, t = "Float", 3
		elseif isstring(value) then kind, t = "String", 4
		elseif isvector(value) then kind, t = "Vector", 10
		elseif isangle(value) then kind, t = "Angle", 11
		elseif IsEntity(value) then kind, t = "Entity", 9
		else return end
	end
	um.start(27, target, true)
	um.long(nw_handle(ent))
	um.char(t)
	um.string(tostring(name))
	if t == 1 then um.bool(value and true or false)
	elseif t == 3 then um.float(tonumber(value) or 0)
	elseif t == 4 then um.string(tostring(value or ""))
	elseif t == 9 then um.long(IsValid(value) and nw_handle(value) or 0x7fffff)
	elseif t == 10 then um.vector(value.x, value.y, value.z)
	elseif t == 11 then um.vector(value.p, value.y, value.r)
	end
	um.send()
end
local NW_PENDING, NW_ORDER = {}, {}
function __lemni_send_nwvar(target, ent, kind, name, value)
	if target ~= nil or ent == nil then
		return send_nwvar_now(target, ent, kind, name, value)
	end
	if isvector(value) then value = Vector(value.x, value.y, value.z) elseif isangle(value) then value = Angle(value.p, value.y, value.r) end
	local q = NW_PENDING[ent]
	if not q then
		q = {}
		NW_PENDING[ent] = q
		NW_ORDER[#NW_ORDER + 1] = ent
	end
	local slot = q[name]
	if slot then
		slot[1], slot[2] = kind, value
	else
		q[name] = { kind, value }
		q[#q + 1] = name
	end
end
function __lemni_nw_flush()
	if __lemni_remove_flush then __lemni_remove_flush() end
	local n = #NW_ORDER
	if n == 0 then return end
	local order, pending = NW_ORDER, NW_PENDING
	NW_ORDER, NW_PENDING = {}, {}
	local born, now = __lemni_born, engine.TickCount()
	for i = 1, n do
		local ent = order[i]
		local q = pending[ent]
		if q and born and IsValid(ent) then
			local bo = born[ent:EntIndex()]
			local hold = bo ~= nil and bo >= now - 1
			if not hold then
				for j = 1, #q do
					local v = q[q[j]][2]
					if type(v) ~= "number" and type(v) ~= "string" and type(v) ~= "boolean" and IsEntity(v) and IsValid(v) and (born[v:EntIndex()] or -10) >= now - 1 then
						hold = true
						break
					end
				end
			end
			if hold then
				NW_PENDING[ent] = q
				NW_ORDER[#NW_ORDER + 1] = ent
				q = nil
			end
		end
		if q and IsValid(ent) then
			for j = 1, #q do
				local name = q[j]
				local slot = q[name]
				send_nwvar_now(nil, ent, slot[1], name, slot[2])
			end
		end
	end
end
