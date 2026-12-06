local I = __lemni_int
local IDX, E, state, wrap, call_ent, SCRIPTED, CLASSES, TABLES, STATE = I.IDX, I.E, I.state, I.wrap, I.call_ent, I.SCRIPTED, I.CLASSES, I.TABLES, I.STATE
local EntityMeta = __lemni_metas.Entity
local PlayerMeta = __lemni_metas.Player
local band, bor, bnot = bit.band, bit.bor, bit.bnot
local floor, abs, min, max, sqrt = math.floor, math.abs, math.min, math.max, math.sqrt
local lower, format = string.lower, string.format

local EF_NOSHADOW, EF_NODRAW = 16, 32
local FSOLID_NOT_SOLID, FSOLID_TRIGGER, FSOLID_USE_TRIGGER_BOUNDS = 4, 8, 128
local SOLID_NONE, SOLID_BSP, SOLID_BBOX, SOLID_VPHYSICS = 0, 1, 2, 6
local SND_CHANGE_VOL, SND_CHANGE_PITCH, SND_STOP, SND_SPAWNING = 1, 2, 4, 8
local CHAN_STATIC = 6
local DMG_GENERIC, DMG_CRUSH, DMG_BULLET, DMG_BURN, DMG_BLAST, DMG_SHOCK = 0, 1, 2, 8, 64, 256
local TS_AT_TOP, TS_AT_BOTTOM, TS_GOING_UP, TS_GOING_DOWN = 0, 1, 2, 3
local USE_OFF, USE_ON, USE_SET, USE_TOGGLE = 0, 1, 2, 3

local MC = {}
__lemni_mapclasses = MC
local NAMES = {}
local QUEUE = {}
local QSEQ = 0
local THINK = {}
local MOVING = {}
local CONT = {}

local function now() return CurTime() end
local function eid(e) return IDX[e] end
local function valid(e) return e ~= nil and e ~= NULL and IsValid(e) end
local function isvalid(e) return e ~= nil and e ~= NULL and IsValid(e) end

local function vparse(s)
	local x, y, z = tostring(s or ""):match("(%S+)%s+(%S+)%s+(%S+)")
	return Vector(tonumber(x) or 0, tonumber(y) or 0, tonumber(z) or 0)
end
local function aparse(s)
	local x, y, z = tostring(s or ""):match("(%S+)%s+(%S+)%s+(%S+)")
	return Angle(tonumber(x) or 0, tonumber(y) or 0, tonumber(z) or 0)
end
local function cparse(s, a)
	local r, g, b, al = tostring(s or ""):match("(%S+)%s+(%S+)%s+(%S+)%s*(%S*)")
	return tonumber(r) or 255, tonumber(g) or 255, tonumber(b) or 255, tonumber(a or al) or 255
end

local function lkv(e) local s = STATE[e] return s and s.lkv or {} end
local function kn(kv, k, d) local v = tonumber(kv[k]) if v == nil then return d end return v end
local function kb(kv, k, d) local v = kv[k] if v == nil then return d end return (tonumber(v) or 0) ~= 0 end
local function ks(kv, k, d) local v = kv[k] if v == nil or v == "" then return d end return v end
local function sf(s) return s.sf or 0 end
local function hasf(s, f) return band(s.sf or 0, f) ~= 0 end

local function lpos(e) local i = IDX[e] local x, y, z = E.get(i, "prop:m_vecOrigin") return Vector(x or 0, y or 0, z or 0) end
local function lang(e) local i = IDX[e] local x, y, z = E.get(i, "prop:m_angRotation") if x == nil and i then local a = e:GetLocalAngles() return Angle(a.p, a.y, a.r) end return Angle(x or 0, y or 0, z or 0) end
local function setprop(e, k, v)
	local i = IDX[e]
	if not i then return false end
	if type(v) == "number" then
		if floor(v) == v then return E.setint(i, "prop:" .. k, v) or E.setnum(i, "prop:" .. k, v) end
		return E.setnum(i, "prop:" .. k, v)
	elseif type(v) == "boolean" then return E.setint(i, "prop:" .. k, v and 1 or 0)
	elseif isvector(v) then return E.setvec(i, "prop:" .. k, v.x, v.y, v.z)
	elseif isangle(v) then return E.setvec(i, "prop:" .. k, v.p, v.y, v.r)
	elseif type(v) == "string" then return E.setstr(i, "prop:" .. k, v) end
	return false
end
local function setfloat(e, k, v) local i = IDX[e] if i then return E.setnum(i, "prop:" .. k, tonumber(v) or 0) end end
local function getprop(e, k, d) local i = IDX[e] if not i then return d end local v = E.get(i, "prop:" .. k) if v == nil then return d end return v end
local function addfx(e, f) setprop(e, "m_fEffects", bor(getprop(e, "m_fEffects", 0), f)) end
local function remfx(e, f) setprop(e, "m_fEffects", band(getprop(e, "m_fEffects", 0), bnot(f))) end
local function addsf(e, f) setprop(e, "m_usSolidFlags", bor(getprop(e, "m_usSolidFlags", 0), f)) end
local function remsf(e, f) setprop(e, "m_usSolidFlags", band(getprop(e, "m_usSolidFlags", 0), bnot(f))) end

local function index_name(e, old, new)
	if old and old ~= "" then
		local t = NAMES[lower(old)]
		if t then t[e] = nil end
	end
	if new and new ~= "" then
		local k = lower(new)
		local t = NAMES[k]
		if not t then t = setmetatable({}, { __mode = "k" }) NAMES[k] = t end
		t[e] = true
	end
end
local base_setname = EntityMeta.SetName
function EntityMeta:SetName(n)
	local s = state(self)
	local old = s.name
	base_setname(self, n)
	index_name(self, old, s.name)
end

local function sorted(set)
	local out = {}
	for e in pairs(set) do if valid(e) then out[#out + 1] = e end end
	table.sort(out, function(a, b) return (IDX[a] or 0) < (IDX[b] or 0) end)
	return out
end

local function find_by_name(name)
	if not name or name == "" then return {} end
	local k = lower(name)
	if k:sub(-1) == "*" then
		local p = k:sub(1, -2)
		local out = {}
		for n, set in pairs(NAMES) do
			if n:sub(1, #p) == p then for _, e in ipairs(sorted(set)) do out[#out + 1] = e end end
		end
		return out
	end
	local set = NAMES[k]
	if not set then return {} end
	return sorted(set)
end
__lemni_find_by_name = find_by_name
function ents.FindByName(name) return find_by_name(tostring(name or "")) end

local function first_player()
	for _, p in ipairs(player.GetAll()) do return p end
	return NULL
end

local function resolve(target, activator, caller, self_ent)
	if type(target) ~= "string" then
		if isvalid(target) or target == game.GetWorld() then return { target } end
		return {}
	end
	local t = lower(target)
	if t:sub(1, 1) == "!" then
		if t == "!activator" then return isvalid(activator) and { activator } or {} end
		if t == "!caller" then return isvalid(caller) and { caller } or {} end
		if t == "!self" then return isvalid(self_ent or caller) and { self_ent or caller } or {} end
		if t == "!player" or t == "!pvsplayer" then local p = first_player() return isvalid(p) and { p } or {} end
		if t == "!picker" then
			local p = first_player()
			if isvalid(p) then local tr = p:GetEyeTrace() if tr and isvalid(tr.Entity) then return { tr.Entity } end end
			return {}
		end
		return {}
	end
	local list = find_by_name(target)
	if #list > 0 then return list end
	return ents.FindByClass(target)
end
__lemni_io_resolve = resolve

local function parse_output(v)
	v = tostring(v or "")
	local sep = v:find("\27", 1, true) and "\27" or ","
	local p = string.Explode(sep, v, false)
	if #p < 2 then return nil end
	return { target = p[1] or "", input = p[2] or "", param = p[3] or "", delay = tonumber(p[4]) or 0, times = tonumber(p[5]) or -1 }
end

local function looks_output(k, v)
	local lk = lower(k)
	if lk:sub(1, 2) ~= "on" and lk:sub(1, 3) ~= "out" then return false end
	v = tostring(v or "")
	if v:find("\27", 1, true) then return true end
	local _, n = v:gsub(",", "")
	return n >= 2
end

local function add_output(e, k, v)
	local o = parse_output(v)
	if not o then return false end
	local s = state(e)
	s.outputs = s.outputs or {}
	local lk = lower(k)
	s.outputs[lk] = s.outputs[lk] or {}
	table.insert(s.outputs[lk], o)
	return true
end

local function qpush(t, target, input, param, activator, caller, self_ent)
	QSEQ = QSEQ + 1
	QUEUE[#QUEUE + 1] = { t = t, seq = QSEQ, target = target, input = input, param = param, activator = activator, caller = caller, self_ent = self_ent }
end

local function valstr(v)
	if v == nil then return "" end
	if type(v) == "number" then
		if floor(v) == v then return tostring(v) end
		return format("%g", v)
	end
	if isvector(v) then return format("%g %g %g", v.x, v.y, v.z) end
	if isangle(v) then return format("%g %g %g", v.p, v.y, v.r) end
	if IsEntity and IsEntity(v) then return isvalid(v) and v:GetName() or "" end
	if type(v) == "boolean" then return v and "1" or "0" end
	return tostring(v)
end

local function fire_output(e, name, activator, value, caller)
	local s = STATE[e]
	local list = s and s.outputs and s.outputs[lower(name)]
	if not list then return end
	caller = caller or e
	local t = now()
	for i = #list, 1, -1 do
		local o = list[i]
		if o.times ~= 0 then
			if o.times > 0 then o.times = o.times - 1 end
			local p = o.param
			if p == "" and value ~= nil then p = valstr(value) end
			qpush(t + o.delay, o.target, o.input, p, activator, caller, e)
		end
	end
end
__lemni_fire_output = fire_output
function __lemni_fire_output(ent, name, activator, value) fire_output(ent, name, activator, value) end

local function max_delay(e, name)
	local s = STATE[e]
	local list = s and s.outputs and s.outputs[lower(name)]
	local m = 0
	if list then for _, o in ipairs(list) do if o.times ~= 0 and o.delay > m then m = o.delay end end end
	return m
end

function EntityMeta:Fire(input, param, delay, activator, caller)
	local i = IDX[self]
	if not i or i < 0 then return end
	qpush(now() + (tonumber(delay) or 0), self, tostring(input or ""), tostring(param or ""), activator, caller or activator, self)
end
function __lemni_take_fires() return nil end

function EntityMeta:SetMapTriggerOutputs() end

local function set_think(e, s, t) s.nt = t THINK[e] = true end

local function sound_name(v, def)
	if v == nil or v == "" then return def end
	return v
end
local function esound(e, name, vol, level, pitch, flags, chan)
	if not name or name == "" or name == "0" then return end
	local i = IDX[e]
	if not i then return end
	E.sound({ name = name, entity = i, level = level or 75, pitch = pitch or 100, volume = vol or 1, channel = chan or -1, flags = flags or 0, dsp = 0 })
end
local function estop(e, name)
	if not name or name == "" or name == "0" then return end
	local i = IDX[e]
	if not i then return end
	E.sound({ name = name, entity = i, flags = SND_STOP, volume = 0, level = 0, channel = -1 })
end

local function apply_basetoggle(e, dest, kind, dur)
	local i = IDX[e]
	if not i then return end
	if isvector(dest) then E.setvec(i, "prop:m_vecFinalDest", dest.x, dest.y, dest.z) elseif isangle(dest) then E.setvec(i, "prop:m_vecFinalDest", dest.p, dest.y, dest.r) end
	E.setint(i, "prop:m_movementType", kind)
	E.setnum(i, "prop:m_flMoveTargetTime", now() + (dur or 0))
end

local function move_linear(e, s, dest, speed, done)
	local cur = lpos(e)
	local d = dest - cur
	local dist = d:Length()
	speed = tonumber(speed) or 0
	if dist < 0.001 or speed <= 0 then
		s.mv = nil
		MOVING[e] = nil
		if dist >= 0.001 then E.setstr(IDX[e], "pushmove", format("%f %f %f %f %f %f", dest.x, dest.y, dest.z, lang(e).p, lang(e).y, lang(e).r)) end
		if done then done(e, s) end
		return
	end
	s.mv = { lin = true, dest = dest, speed = speed, done = done }
	MOVING[e] = true
	apply_basetoggle(e, dest, 1, dist / speed)
end

local function move_angular(e, s, dest, speed, done)
	local cur = lang(e)
	local dv = Vector(dest.p - cur.p, dest.y - cur.y, dest.r - cur.r)
	local dist = dv:Length()
	speed = tonumber(speed) or 0
	if dist < 0.001 or speed <= 0 then
		s.mv = nil
		MOVING[e] = nil
		if done then done(e, s) end
		return
	end
	s.mv = { lin = false, dest = Angle(dest.p, dest.y, dest.r), speed = speed, done = done }
	MOVING[e] = true
	apply_basetoggle(e, dest, 2, dist / speed)
end

local function stop_move(e, s)
	s.mv = nil
	MOVING[e] = nil
end

local function push_to(e, pos, ang)
	local i = IDX[e]
	local ok = E.setstr(i, "pushmove", format("%f %f %f %f %f %f", pos.x, pos.y, pos.z, ang.p, ang.y, ang.r))
	if ok then return nil end
	local b = E.get(i, "pushblocked")
	if b and b >= 0 then return wrap(b) end
	return NULL
end

local function mover_step(e, s, dt)
	local m = s.mv
	local pos, ang = lpos(e), lang(e)
	local npos, nang, done = pos, ang, false
	if m.lin then
		local d = m.dest - pos
		local dist = d:Length()
		local step = m.speed * dt
		if dist <= step then npos = m.dest done = true else npos = pos + d * (step / dist) end
		if m.adest then
			local av = Vector(m.adest.p - ang.p, m.adest.y - ang.y, m.adest.r - ang.r)
			local ad = av:Length()
			local astep = (m.aspeed or 0) * dt
			if done or ad <= astep then nang = Angle(m.adest.p, m.adest.y, m.adest.r) elseif ad > 0 then local k = astep / ad nang = Angle(ang.p + av.x * k, ang.y + av.y * k, ang.r + av.z * k) end
		end
	else
		local dv = Vector(m.dest.p - ang.p, m.dest.y - ang.y, m.dest.r - ang.r)
		local dist = dv:Length()
		local step = m.speed * dt
		if dist <= step then nang = Angle(m.dest.p, m.dest.y, m.dest.r) done = true else local k = step / dist nang = Angle(ang.p + dv.x * k, ang.y + dv.y * k, ang.r + dv.z * k) end
	end
	local blocker = push_to(e, npos, nang)
	if blocker then
		local def = s.def
		if not s.mvblocked then s.mvblocked = true if def and def.blockstart then def.blockstart(e, s, blocker) end end
		if def and def.blocked then def.blocked(e, s, blocker) end
		return
	end
	if s.mvblocked then
		s.mvblocked = nil
		if s.def and s.def.blockend then s.def.blockend(e, s) end
	end
	if done and s.mv == m then
		s.mv = nil
		MOVING[e] = nil
		if m.done then m.done(e, s) end
	end
end

local function lock_sound(e, s, locked)
	if locked then esound(e, s.snd_locked) else esound(e, s.snd_unlocked) end
end

local function passes_filter(fname, caller, ent)
	if not fname or fname == "" then return true end
	local f = find_by_name(fname)[1]
	if not isvalid(f) then return true end
	local fs = STATE[f]
	local d = fs and fs.def
	if not d or not d.passes then return true end
	local r = d.passes(f, fs, caller, ent)
	if kb(fs.lkv, "negated", false) then r = not r end
	return r
end
__lemni_passes_filter = passes_filter

local function hurt(ent, amount, dtype, attacker, inflictor, force)
	if not isvalid(ent) then return end
	local d = __lemni_newdmg()
	d:SetDamage(amount)
	d:SetDamageType(dtype or 0)
	d:SetAttacker(isvalid(attacker) and attacker or game.GetWorld())
	d:SetInflictor(isvalid(inflictor) and inflictor or (isvalid(attacker) and attacker or game.GetWorld()))
	d:SetDamagePosition(ent:GetPos())
	if force then d:SetDamageForce(force) end
	ent:TakeDamageInfo(d)
end

local function all_player_idx()
	local t = {}
	for _, p in ipairs(player.GetAll()) do t[#t + 1] = p:EntIndex() end
	return t
end

local function ent_use(e, activator, caller, usetype, value)
	local s = STATE[e]
	if SCRIPTED[IDX[e] or -1] then call_ent(e, "Use", activator, caller, usetype or USE_TOGGLE, value or 0) return true end
	local d = s and s.def
	if d and d.use then d.use(e, s, activator, caller, usetype or USE_TOGGLE, value or 0) return true end
	return false
end

local UNIVERSAL = {}
UNIVERSAL.kill = function(e) if e:IsPlayer() then return true end e:Remove() return true end
UNIVERSAL.killhierarchy = function(e)
	if e:IsPlayer() then return true end
	for _, c in ipairs(ents.GetAll()) do if c ~= e and c:GetParent() == e and not c:IsPlayer() then c:Remove() end end
	e:Remove()
	return true
end
UNIVERSAL.use = function(e, s, p, act, caller) ent_use(e, act, caller, USE_TOGGLE, 0) return true end
UNIVERSAL.alpha = function(e, s, p) local c = e:GetColor() c.a = math.Clamp(tonumber(p) or 255, 0, 255) e:SetColor(c) return true end
UNIVERSAL.color = function(e, s, p) local r, g, b = cparse(p) local c = e:GetColor() e:SetColor(Color(r, g, b, c.a)) return true end
UNIVERSAL.setparent = function(e, s, p, act, caller)
	local t = resolve(p, act, caller, e)[1]
	if isvalid(t) then e:SetParent(t) else e:SetParent(NULL) end
	return true
end
UNIVERSAL.setparentattachment = function(e, s, p)
	local par = e:GetParent()
	if isvalid(par) then
		local a = par:LookupAttachment(p)
		if a and a > 0 then
			e:SetParent(par, a)
			e:SetLocalPos(Vector(0, 0, 0))
			e:SetLocalAngles(Angle(0, 0, 0))
		end
	end
	return true
end
UNIVERSAL.setparentattachmentmaintainoffset = function(e, s, p)
	local par = e:GetParent()
	if isvalid(par) then
		local a = par:LookupAttachment(p)
		if a and a > 0 then
			local wp, wa = e:GetPos(), e:GetAngles()
			local at = par:GetAttachment(a)
			e:SetParent(par, a)
			if at then
				local lp, la = WorldToLocal(wp, wa, at.Pos, at.Ang)
				e:SetLocalPos(lp)
				e:SetLocalAngles(la)
			end
		end
	end
	return true
end
UNIVERSAL.clearparent = function(e) e:SetParent(NULL) return true end
UNIVERSAL.addoutput = function(e, s, p)
	local k, v = tostring(p or ""):match("^%s*(%S+)%s+(.*)$")
	if not k then return true end
	if looks_output(k, (v or ""):gsub(":", ",")) and add_output(e, k, (v or ""):gsub(":", ",")) then return true end
	e:SetKeyValue(k, v or "")
	return true
end
for n = 1, 4 do UNIVERSAL["fireuser" .. n] = function(e, s, p, act, caller) fire_output(e, "OnUser" .. n, act, nil, caller) return true end end
UNIVERSAL.addhealth = function(e, s, p) e:SetHealth(e:Health() + (tonumber(p) or 0)) return true end
UNIVERSAL.removehealth = function(e, s, p, act) local n = tonumber(p) or 0 if e:IsPlayer() then hurt(e, n, DMG_GENERIC, act, act) else e:SetHealth(e:Health() - n) end return true end
UNIVERSAL.sethealth = function(e, s, p) e:SetHealth(tonumber(p) or 0) return true end
UNIVERSAL.disableshadow = function(e) addfx(e, EF_NOSHADOW) return true end
UNIVERSAL.enableshadow = function(e) remfx(e, EF_NOSHADOW) return true end
UNIVERSAL.skin = function(e, s, p) e:SetSkin(tonumber(p) or 0) return true end
UNIVERSAL.setbodygroup = function(e, s, p) e:SetBodygroup(0, tonumber(p) or 0) return true end
UNIVERSAL.ignite = function(e) if e.Ignite then e:Ignite(30) end return true end
UNIVERSAL.ignitelifetime = function(e, s, p) if e.Ignite then e:Ignite(tonumber(p) or 30) end return true end
UNIVERSAL.dispatcheffect = function(e, s, p) local d = EffectData() d:SetOrigin(e:GetPos()) d:SetEntity(e) d:SetAngles(e:GetAngles()) util.Effect(p, d) return true end
UNIVERSAL.setdamagefilter = function(e, s, p) state(e).damagefilter = p return true end
UNIVERSAL.enabledamageforces = function(e) state(e).nodmgforce = nil return true end
UNIVERSAL.disabledamageforces = function(e) state(e).nodmgforce = true return true end
UNIVERSAL.runscriptcode = function() return true end
UNIVERSAL.dispatchresponse = function() return true end
UNIVERSAL.addcontext = function() return true end
UNIVERSAL.removecontext = function() return true end
UNIVERSAL.clearcontext = function() return true end

local prev_accept = __lemni_accept_input
local function accept(e, input, param, activator, caller)
	if not valid(e) and e ~= game.GetWorld() then return false end
	local idx = IDX[e]
	if prev_accept(idx, input, param, activator, caller, true) then return true end
	local li = lower(tostring(input))
	local s = STATE[e]
	local d = s and s.def
	if d and d.input then
		local f = d.input[li]
		if f and f(e, s, param, activator, caller) ~= false then return true end
	end
	local u = UNIVERSAL[li]
	if u and idx ~= 0 then u(e, s or state(e), param, activator, caller) return true end
	if idx and idx > 0 then return E.setstr(idx, "input:" .. tostring(input), tostring(param or "")) end
	return false
end
function __lemni_accept_input(idx, input, param, activator, caller, direct)
	local e = wrap(idx)
	if idx == 0 then e = game.GetWorld() end
	return accept(e, tostring(input or ""), tostring(param or ""), activator or NULL, caller or NULL)
end
EntityMeta.Input = function(self, input, activator, caller, param) return accept(self, tostring(input or ""), tostring(param or ""), activator or NULL, caller or NULL) end

local IOCTL = { paused = false, step = 0 }
local function service_queue()
	local t = now()
	local guard = 0
	while #QUEUE > 0 and guard < 20000 do
		if IOCTL.paused then
			if IOCTL.step <= 0 then break end
			IOCTL.step = IOCTL.step - 1
		end
		local best, bi = nil, nil
		for i, ev in ipairs(QUEUE) do
			if ev.t <= t and (not best or ev.t < best.t or (ev.t == best.t and ev.seq < best.seq)) then best, bi = ev, i end
		end
		if not best then break end
		table.remove(QUEUE, bi)
		guard = guard + 1
		local targets = resolve(best.target, best.activator, best.caller, best.self_ent)
		for _, tg in ipairs(targets) do
			local ok, err = pcall(accept, tg, best.input, best.param, best.activator, best.caller)
			if not ok then ErrorNoHalt("map I/O " .. tostring(best.input) .. ": " .. tostring(err) .. "\n") end
		end
	end
end

local function cancel_pending(e)
	for i = #QUEUE, 1, -1 do if QUEUE[i].caller == e then table.remove(QUEUE, i) end end
end

local function def_for(cls)
	local d = MC[cls]
	if d then return d end
	for _, p in ipairs(MC.__prefix or {}) do
		if cls:sub(1, #p[1]) == p[1] then return p[2] end
	end
end

local function map_init(e, kvlist)
	local s = state(e)
	if s.mapinit then return end
	s.mapinit = true
	s.kvlist = s.kvlist or {}
	s.lkv = s.lkv or {}
	if kvlist then
		s.kvlist = {}
		for _, p in ipairs(kvlist) do
			s.kvlist[#s.kvlist + 1] = { p[1], p[2] }
			s.lkv[lower(p[1])] = p[2]
			if looks_output(p[1], p[2]) then add_output(e, p[1], p[2]) end
		end
	end
	if s.name and s.name ~= "" then index_name(e, nil, s.name) end
	s.sf = tonumber(s.lkv.spawnflags or "0") or 0
	local cls = CLASSES[e] or ""
	local d = def_for(cls)
	s.def = d
	if d and d.init then
		local ok, err = pcall(d.init, e, s, s.lkv)
		if not ok then ErrorNoHalt("map entity " .. cls .. " init: " .. tostring(err) .. "\n") end
	end
	if d and d.think and not s.nt then set_think(e, s, now()) end
	if d and d.wantstouch and d.wantstouch(e, s) then E.setint(IDX[e], "wanttouch", 1) end
end

local MAPINIT_PENDING = nil
local prev_created = __lemni_map_ent_created
function __lemni_map_ent_created(idx, kv)
	prev_created(idx, kv)
	local e = wrap(idx)
	if not IsValid(e) then return end
	MAPINIT_PENDING = MAPINIT_PENDING or {}
	MAPINIT_PENDING[#MAPINIT_PENDING + 1] = { e, kv }
end

local MAPDATA = {}
local function run_pending_inits()
	local p = MAPINIT_PENDING
	if not p then return end
	MAPINIT_PENDING = nil
	for _, x in ipairs(p) do
		local e = x[1]
		local s = state(e)
		local copy = {}
		for _, kv in ipairs(x[2]) do copy[#copy + 1] = { kv[1], kv[2] } end
		MAPDATA[#MAPDATA + 1] = { cls = CLASSES[e], kvlist = copy, mcid = E.MCID[e], ent = not E.MCID[e] and e or nil }
		s.mapent = true
		s.kvlist = {}
		s.lkv = {}
		for _, kv in ipairs(x[2]) do
			s.kvlist[#s.kvlist + 1] = { kv[1], kv[2] }
			s.lkv[lower(kv[1])] = kv[2]
			if looks_output(kv[1], kv[2]) then add_output(e, kv[1], kv[2]) end
		end
		if s.name and s.name ~= "" then index_name(e, nil, s.name) end
	end
	if E.resolve_map_parents then E.resolve_map_parents() end
	for _, x in ipairs(p) do
		if valid(x[1]) then map_init(x[1], nil) end
	end
	for _, x in ipairs(p) do
		local e = x[1]
		local s = STATE[e]
		if valid(e) and s and s.def and s.def.activate then
			local ok, err = pcall(s.def.activate, e, s, s.lkv)
			if not ok then ErrorNoHalt("map entity " .. tostring(CLASSES[e]) .. " activate: " .. tostring(err) .. "\n") end
		end
	end
end

local base_skv = EntityMeta.SetKeyValue
function EntityMeta:SetKeyValue(k, v)
	local s = state(self)
	k = tostring(k) v = tostring(v)
	s.kvlist = s.kvlist or {}
	s.lkv = s.lkv or {}
	s.kvlist[#s.kvlist + 1] = { k, v }
	s.lkv[lower(k)] = v
	if not SCRIPTED[IDX[self] or -1] and looks_output(k, v) then add_output(self, k, v) end
	if lower(k) == "targetname" then local old = s.name base_skv(self, k, v) index_name(self, old, s.name) return end
	base_skv(self, k, v)
	if s.mapinit and s.def and s.def.keyvalue then s.def.keyvalue(self, s, lower(k), v) end
	if lower(k) == "spawnflags" then s.sf = tonumber(v) or 0 end
end

local function serialize_kv(s)
	local parts = {}
	for _, p in ipairs(s.kvlist or {}) do parts[#parts + 1] = tostring(p[1]):gsub("\1", "") parts[#parts + 1] = tostring(p[2]):gsub("\1", "") end
	return table.concat(parts, "\1")
end

local BATCH = nil
local base_spawn = EntityMeta.Spawn
function EntityMeta:Spawn()
	local i = IDX[self]
	local s = state(self)
	local first = not s.spawned
	local cls = CLASSES[self] or ""
	local d = (first and i and not SCRIPTED[i]) and def_for(cls) or nil
	if d and not s.mapinit then
		E.setstr(i, "mapspawn", serialize_kv(s))
		if d.brushphys ~= false then E.setint(i, "physinit_map", 1) end
	end
	base_spawn(self)
	if first and i and SCRIPTED[i] and valid(self) then
		local t = I.TABLES[self]
		if t and (t.StartTouch or t.Touch or t.EndTouch) then E.setint(i, "wanttouch", 1) end
	end
	if d and not s.mapinit and valid(self) then
		map_init(self, nil)
		if d.activate then
			if BATCH then BATCH[#BATCH + 1] = self else d.activate(self, s, s.lkv) end
		end
	end
end

local function remove_cleanup(e)
	local i = IDX[e]
	if i and i > 0 then E.setint(i, "wanttouch", 0) end
	THINK[e] = nil
	MOVING[e] = nil
	CONT[e] = nil
	local s = STATE[e]
	if s and s.name and s.name ~= "" then index_name(e, s.name, nil) end
end
local base_remove = EntityMeta.Remove
function EntityMeta:Remove()
	local s = STATE[self]
	if s and s.def and s.def.remove and not s.mremoved then s.mremoved = true pcall(s.def.remove, self, s) end
	remove_cleanup(self)
	base_remove(self)
end

local function touch_dispatch(kind, t, o)
	if not valid(t) or not valid(o) then return end
	local ti = IDX[t]
	local s = STATE[t]
	if t:IsWeapon() then
		if kind ~= 2 and o:IsPlayer() and __lemni_weapon_touch then __lemni_weapon_touch(t, o) end
	elseif SCRIPTED[ti] then
		local tb = TABLES[t]
		local pf = tb and rawget(tb, "PassesTriggerFilters")
		if kind == 0 then
			if type(pf) == "function" then
				local ok, r = pcall(pf, t, o)
				if ok and r == false then state(t).tfilt = state(t).tfilt or {} STATE[t].tfilt[o] = true return end
			end
			call_ent(t, "StartTouch", o)
		elseif kind == 1 then
			if s and s.tfilt and s.tfilt[o] then return end
			call_ent(t, "Touch", o)
		else
			if s and s.tfilt and s.tfilt[o] then s.tfilt[o] = nil return end
			call_ent(t, "EndTouch", o)
		end
	elseif s and s.def then
		local d = s.def
		local f = (kind == 0 and d.start) or (kind == 1 and d.touch) or (kind == 2 and d.stop)
		if f then
			local ok, err = pcall(f, t, s, o)
			if not ok then ErrorNoHalt("touch " .. tostring(CLASSES[t]) .. ": " .. tostring(err) .. "\n") end
		end
		if kind == 0 and d.touch then pcall(d.touch, t, s, o) end
	end
	if SCRIPTED[IDX[o] or -1] then
		if kind == 0 then call_ent(o, "StartTouch", t) elseif kind == 1 then call_ent(o, "Touch", t) else call_ent(o, "EndTouch", t) end
	end
end

function __lemni_touch(starts, ends, stays)
	for i = 1, #ends, 2 do
		local a, b = ends[i], ends[i + 1]
		if a >= 0 and b >= 0 then touch_dispatch(2, wrap(a), wrap(b))
		elseif a >= 0 then
			local t = wrap(a)
			local s = STATE[t]
			if s and s.def and s.def.purge then pcall(s.def.purge, t, s) end
		end
	end
	for i = 1, #starts, 2 do touch_dispatch(0, wrap(starts[i]), wrap(starts[i + 1])) end
	for i = 1, #stays, 2 do touch_dispatch(1, wrap(stays[i]), wrap(stays[i + 1])) end
end

E.resolve_map_parents = function()
	for _, e in ipairs(ents.GetAll()) do
		if e:MapCreationID() >= 0 and not isvalid(e:GetParent()) then
			local kv = e:GetKeyValues()
			local pn = kv and kv.parentname
			if type(pn) == "string" and pn ~= "" then
				local name, att = pn:match("^([^,]+),(.+)$")
				local par = find_by_name(name or pn)[1]
				if isvalid(par) and par ~= e then
					e:SetParent(par)
					if att then
						local a = par:LookupAttachment(att)
						if a and a > 0 then
							e:SetParent(par, a)
							e:SetLocalPos(Vector(0, 0, 0))
							e:SetLocalAngles(Angle(0, 0, 0))
						end
					end
				end
			end
		end
	end
end
local function root_of(e) local r = e local p = r:GetParent() local g = 0 while isvalid(p) and g < 32 do r = p p = r:GetParent() g = g + 1 end return r end
E.fix_parent_solids = function()
	for _, e in ipairs(ents.GetAll()) do
		local par = e:GetParent()
		if e:MapCreationID() >= 0 and isvalid(par) then
			local i = IDX[e]
			local cls = CLASSES[e] or ""
			local root = root_of(e)
			local rbsp = E.get(IDX[root], "prop:m_nSolidType") == SOLID_BSP
			local st = E.get(i, "prop:m_nSolidType") or 0
			if cls:sub(1, 8) == "trigger_" and st == SOLID_BSP then E.setint(i, "prop:m_nSolidType", SOLID_VPHYSICS)
			elseif cls == "func_button" and st == SOLID_BSP then E.setint(i, "prop:m_nSolidType", SOLID_VPHYSICS)
			elseif (cls == "func_door" or cls == "func_door_rotating") and st ~= SOLID_NONE then E.setint(i, "prop:m_nSolidType", rbsp and SOLID_BSP or SOLID_VPHYSICS) end
			if rbsp then E.setint(i, "prop:m_usSolidFlags", bor(E.get(i, "prop:m_usSolidFlags") or 0, 256)) end
		end
	end
end
__lemni_map_ents_ready = function() run_pending_inits() E.resolve_map_parents() E.fix_parent_solids() end
function __lemni_io_tick(t)
	run_pending_inits()
	local dt = engine.TickInterval()
	for e in pairs(MOVING) do
		local s = STATE[e]
		if not valid(e) or not s or not s.mv then MOVING[e] = nil else
			local ok, err = pcall(mover_step, e, s, dt)
			if not ok then ErrorNoHalt("mover " .. tostring(CLASSES[e]) .. ": " .. tostring(err) .. "\n") MOVING[e] = nil end
		end
	end
	local tn = now()
	for e in pairs(THINK) do
		local s = STATE[e]
		if not valid(e) or not s or not s.nt then THINK[e] = nil
		elseif s.nt <= tn then
			s.nt = nil
			local d = s.def
			if d and d.think then
				local ok, err = pcall(d.think, e, s, tn)
				if not ok then ErrorNoHalt("think " .. tostring(CLASSES[e]) .. ": " .. tostring(err) .. "\n") end
			end
			if not s.nt then THINK[e] = nil end
		end
	end
	for e in pairs(CONT) do
		local s = STATE[e]
		if not valid(e) or not s or not s.def or not s.def.cont then CONT[e] = nil else
			local ok, err = pcall(s.def.cont, e, s, tn, dt)
			if not ok then ErrorNoHalt("think " .. tostring(CLASSES[e]) .. ": " .. tostring(err) .. "\n") CONT[e] = nil end
		end
	end
	service_queue()
	if __lemni_mapents_tick then __lemni_mapents_tick(tn, dt) end
end

local function begin_batch() BATCH = {} end
local function end_batch()
	local b = BATCH
	BATCH = nil
	for _, e in ipairs(b or {}) do
		local s = STATE[e]
		if valid(e) and s and s.def and s.def.activate then
			local ok, err = pcall(s.def.activate, e, s, s.lkv)
			if not ok then ErrorNoHalt("map entity " .. tostring(CLASSES[e]) .. " activate: " .. tostring(err) .. "\n") end
		end
	end
end
local function clear_queue() for i = #QUEUE, 1, -1 do QUEUE[i] = nil end end
function __lemni_map_created_ids(t)
	local M2 = E.MCID
	for idx, id in pairs(t) do
		local e = wrap(idx)
		if IsValid(e) or idx == 0 then M2[e] = id end
	end
	for _, d in ipairs(MAPDATA) do
		if d.ent then
			if M2[d.ent] then d.mcid = M2[d.ent] end
			d.ent = nil
		end
	end
end
local prev_spawn_sent = __lemni_spawn_map_ent
function __lemni_spawn_map_ent(class, kv)
	local copy = {}
	for _, p in ipairs(kv) do copy[#copy + 1] = { p[1], p[2] } end
	local d = { cls = class, kvlist = copy, sent = true }
	MAPDATA[#MAPDATA + 1] = d
	local idx = prev_spawn_sent(class, kv)
	if idx and idx >= 0 then local e = wrap(idx) if IsValid(e) then state(e).mapent = true d.ent = e end end
	return idx
end

local M = {
	MAPDATA = MAPDATA, begin_batch = begin_batch, end_batch = end_batch, clear_queue = clear_queue, QUEUE = QUEUE, IOCTL = IOCTL,
	MC = MC, NAMES = NAMES, THINK = THINK, MOVING = MOVING, CONT = CONT,
	vparse = vparse, aparse = aparse, cparse = cparse, kn = kn, kb = kb, ks = ks, hasf = hasf,
	lpos = lpos, lang = lang, setprop = setprop, setfloat = setfloat, getprop = getprop, addfx = addfx, remfx = remfx, addsf = addsf, remsf = remsf,
	find_by_name = find_by_name, resolve = resolve, fire_output = fire_output, add_output = add_output, max_delay = max_delay, qpush = qpush,
	set_think = set_think, esound = esound, estop = estop, move_linear = move_linear, move_angular = move_angular, stop_move = stop_move, push_to = push_to,
	lock_sound = lock_sound, passes_filter = passes_filter, hurt = hurt, all_player_idx = all_player_idx, ent_use = ent_use, accept = accept,
	cancel_pending = cancel_pending, map_init = map_init, valid = valid, isvalid = isvalid, now = now, valstr = valstr, serialize_kv = serialize_kv,
	looks_output = looks_output, parse_output = parse_output, index_name = index_name, def_for = def_for, apply_basetoggle = apply_basetoggle,
}
__lemni_mapapi = M
