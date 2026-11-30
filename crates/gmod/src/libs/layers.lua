local I = __lemni_int
local IDX, E, SCRIPTED, TABLES, call_ent = I.IDX, I.E, I.SCRIPTED, I.TABLES, I.call_ent
local metas = __lemni_metas
local EntityMeta = metas.Entity
local minfo = __lemni_model_info
local floor = math.floor

local MAX_OVERLAYS = 15
local F_ACTIVE, F_AUTOKILL, F_KILLME, F_DONTRESTORE, F_DYING = 1, 2, 4, 8, 32
local ACT_INVALID = -1
local LAYERS = {}

local function act_num(a)
	if type(a) == "string" then return _G[a] or -1 end
	return floor(tonumber(a) or -1)
end

local function seqinfo(e, seq)
	local m = minfo(e:GetModel() or "")
	return m and m.sequences[(seq or -1) + 1], m
end

local function cycle_rate(e, seq)
	local s = seqinfo(e, seq)
	if not s then return 0 end
	local d = s.duration or 0
	if d > 0 then return 1 / d end
	return 10
end

local function seq_duration(e, seq)
	local s = seqinfo(e, seq)
	if not s then return 0 end
	local d = s.duration or 0
	if d <= 0 then return 0.1 end
	return d
end

local function new_layer()
	return { flags = 0, weight = 0, cycle = 0, prevcycle = 0, finished = false, act = ACT_INVALID, seq = 0, priority = 0, order = MAX_OVERLAYS, blendin = 0, blendout = 0, killrate = 100, killdelay = 0, rate = 1, lastcheck = 0, lastaccess = CurTime(), looping = false }
end

local function init_layer(l)
	l.flags = 0
	l.weight = 0
	l.cycle = 0
	l.prevcycle = 0
	l.finished = false
	l.act = ACT_INVALID
	l.seq = 0
	l.priority = 0
	l.order = MAX_OVERLAYS
	l.blendin = 0
	l.blendout = 0
	l.killrate = 100
	l.killdelay = 0
	l.rate = 1
	l.lastcheck = 0
	l.lastaccess = CurTime()
end

local function state_of(e, create)
	local i = IDX[e]
	if not i or i <= 0 then return nil end
	local s = LAYERS[i]
	if s and s.e ~= e then s = nil LAYERS[i] = nil end
	if not s and create then
		s = { e = e, idx = i, list = {}, net = {}, netn = -1 }
		LAYERS[i] = s
	end
	return s
end

local function active(l) return l and bit.band(l.flags, F_ACTIVE) ~= 0 end

local function sync(s)
	local i = s.idx
	local n = #s.list
	if s.netn ~= n then
		s.netn = n
		E.setint(i, "prop:lengthprop15", n)
	end
	for k = 1, n do
		local l = s.list[k]
		local c = s.net[k]
		if not c then c = {} s.net[k] = c end
		local pre = string.format("prop:m_AnimOverlay.%03d.", k - 1)
		local seq = floor(l.seq)
		if c.seq ~= seq then c.seq = seq E.setint(i, pre .. "m_nSequence", seq) end
		if c.cycle ~= l.cycle then c.cycle = l.cycle E.setnum(i, pre .. "m_flCycle", math.Clamp(l.cycle, 0, 1)) end
		if c.prev ~= l.prevcycle then c.prev = l.prevcycle E.setnum(i, pre .. "m_flPrevCycle", math.Clamp(l.prevcycle, 0, 1)) end
		if c.weight ~= l.weight then c.weight = l.weight E.setnum(i, pre .. "m_flWeight", math.Clamp(l.weight, 0, 1)) end
		if c.order ~= l.order then c.order = l.order E.setint(i, pre .. "m_nOrder", math.Clamp(floor(l.order), 0, MAX_OVERLAYS)) end
	end
end

local function valid_layer(s, k)
	if not s then return false end
	local l = s.list[(k or -1) + 1]
	return active(l), l
end

local function allocate(s, priority)
	local new_order, open, num_open = 0, -1, 0
	for k, l in ipairs(s.list) do
		if active(l) then
			if l.priority <= priority then new_order = math.max(new_order, l.order + 1) end
		elseif bit.band(l.flags, F_DYING) ~= 0 then
		elseif open == -1 then
			open = k
		else
			num_open = num_open + 1
		end
	end
	if open == -1 then
		if #s.list >= MAX_OVERLAYS then return -1 end
		s.list[#s.list + 1] = new_layer()
		open = #s.list
	end
	if num_open == 0 and #s.list < MAX_OVERLAYS then
		s.list[#s.list + 1] = new_layer()
	end
	for _, l in ipairs(s.list) do
		if l.order >= new_order and l.order < MAX_OVERLAYS then l.order = l.order + 1 end
	end
	local l = s.list[open]
	l.flags = F_ACTIVE
	l.order = new_order
	l.priority = priority
	l.lastaccess = CurTime()
	return open - 1
end

local function add_layered(e, seq, priority)
	local s = state_of(e, true)
	if not s then return -1 end
	local k = allocate(s, floor(tonumber(priority) or 0))
	if k < 0 then return k end
	local l = s.list[k + 1]
	local si = seqinfo(e, seq)
	l.cycle = 0
	l.prevcycle = 0
	l.rate = 1
	l.act = ACT_INVALID
	l.seq = seq
	l.weight = 1
	l.blendin = 0
	l.blendout = 0
	l.finished = false
	l.lastcheck = 0
	l.looping = si ~= nil and si.looping == true
	sync(s)
	return k
end

local function fast_remove(s, k)
	local ok, l = valid_layer(s, k)
	if not ok then return end
	for _, o in ipairs(s.list) do
		if active(o) and o.order > l.order then o.order = o.order - 1 end
	end
	init_layer(l)
end

local function remove_layer(s, k, killrate, killdelay)
	local ok, l = valid_layer(s, k)
	if not ok then return end
	killrate = tonumber(killrate) or 0.2
	if killrate > 0 then l.killrate = l.weight / killrate else l.killrate = 100 end
	l.killdelay = tonumber(killdelay) or 0
	l.flags = bit.bor(l.flags, F_KILLME)
end

local function find_gesture(s, act)
	if not s then return -1 end
	for k, l in ipairs(s.list) do
		if active(l) and bit.band(l.flags, F_KILLME) == 0 and l.act ~= ACT_INVALID and l.act == act then return k - 1 end
	end
	return -1
end

local function layer_events(s, l)
	local e = s.e
	local si = seqinfo(e, l.seq)
	if not si or not si.events then return end
	local rate = cycle_rate(e, l.seq) * l.rate
	local st, en = l.lastcheck, l.cycle
	if not l.looping then
		local last_visible = 1 - (si.fadeout or 0) * rate
		if en >= last_visible or en < 0 then l.finished = true en = 1 end
	end
	l.lastcheck = en
	if en == st then return end
	local wrapped = en < st
	for _, ev in ipairs(si.events) do
		local c = ev.cycle
		local hit
		if wrapped then hit = c > st or c <= en else hit = c > st and c <= en end
		if hit then
			local i = s.idx
			local r
			if SCRIPTED[i] and TABLES[e] and TABLES[e].HandleAnimEvent then
				r = call_ent(e, "HandleAnimEvent", ev.event, CurTime(), c, ev.type, ev.options)
			end
			if r ~= true and ev.options and ev.options ~= "" then
				if ev.event == 1100 then
					local inp, prm = string.match(ev.options, "^(%S+)%s*(.*)$")
					if inp then __lemni_accept_input(i, inp, prm or "", e, e, true) end
				elseif ev.name == "AE_SV_PLAYSOUND" or ev.event == 1004 or ev.event == 1008 then
					e:EmitSound(ev.options)
				end
			end
		end
	end
end

local function advance(s, dt)
	local e = s.e
	for k = 1, #s.list do
		local l = s.list[k]
		if active(l) then
			local skip = false
			if bit.band(l.flags, F_KILLME) ~= 0 then
				if l.killdelay > 0 then
					l.killdelay = math.Clamp(l.killdelay - dt, 0, 1)
				elseif l.weight ~= 0 then
					l.weight = math.Clamp(l.weight - l.killrate * dt, 0, 1)
				else
					fast_remove(s, k - 1)
					l.flags = bit.bor(l.flags, F_DYING)
					skip = true
				end
			end
			if not skip then
				l.prevcycle = l.cycle
				l.cycle = l.cycle + dt * cycle_rate(e, l.seq) * l.rate
				if l.cycle < 0 then
					if l.looping then l.cycle = l.cycle - math.modf(l.cycle) else l.cycle = 0 end
				elseif l.cycle >= 1 then
					l.finished = true
					if l.looping then l.cycle = l.cycle - floor(l.cycle) else l.cycle = 1 end
				end
				if l.blendin ~= 0 or l.blendout ~= 0 then
					local w = 1
					if l.blendin ~= 0 and l.cycle < l.blendin then w = l.cycle / l.blendin end
					if l.blendout ~= 0 and l.cycle > 1 - l.blendout then w = (1 - l.cycle) / l.blendout end
					w = 3 * w * w - 2 * w * w * w
					if l.seq == 0 then w = 0 end
					l.weight = w
				end
				layer_events(s, l)
				if l.finished and bit.band(l.flags, F_AUTOKILL) ~= 0 then
					l.weight = 0
					l.flags = bit.bor(l.flags, F_KILLME)
				end
			end
		elseif bit.band(l.flags, F_DYING) ~= 0 then
			l.flags = bit.band(l.flags, bit.bnot(F_DYING))
		elseif l.weight > 0 then
			init_layer(l)
			l.flags = bit.bor(l.flags, F_DYING)
		end
	end
	sync(s)
end

local function layers_frame()
	local dt = engine.TickInterval and engine.TickInterval() or 0.015
	for i, s in pairs(LAYERS) do
		if not IsValid(s.e) or IDX[s.e] ~= i then
			LAYERS[i] = nil
		else
			local ok, err = pcall(advance, s, dt)
			if not ok then ErrorNoHalt("[layers] " .. tostring(err) .. "\n") end
		end
	end
end

__lemni_layers = {
	add = add_layered,
	remove = function(e, k, rate, delay) local s = state_of(e) if s then remove_layer(s, k, rate, delay) sync(s) end end,
	fast_remove = function(e, k) local s = state_of(e) if s then fast_remove(s, k) sync(s) end end,
	get = function(e, k) local s = state_of(e) local ok, l = valid_layer(s, k) if ok then return l end return nil end,
	sync = function(e) local s = state_of(e) if s then sync(s) end end,
	set_priority = function(e, k, p)
		local s = state_of(e)
		local ok, l = valid_layer(s, k)
		if not ok or l.priority == p then return end
		for _, o in ipairs(s.list) do if active(o) and o.order > l.order then o.order = o.order - 1 end end
		local new_order = 0
		for j, o in ipairs(s.list) do if j ~= k + 1 and active(o) and o.priority <= p then new_order = math.max(new_order, o.order + 1) end end
		for j, o in ipairs(s.list) do if j ~= k + 1 and active(o) and o.order >= new_order then o.order = o.order + 1 end end
		l.order = new_order
		l.priority = p
		l.lastaccess = CurTime()
		sync(s)
	end,
	seq_duration = seq_duration,
	count = function(e) local s = state_of(e) return s and #s.list or 0 end,
}

local function L(self, k) local s = state_of(self) local ok, l = valid_layer(s, tonumber(k)) if ok then return l, s end return nil, s end

function EntityMeta:AddLayeredSequence(seq, priority)
	seq = floor(tonumber(seq) or -1)
	if seq < 0 then return -1 end
	return add_layered(self, seq, priority)
end
function EntityMeta:AddGestureSequence(seq, autokill)
	seq = floor(tonumber(seq) or -1)
	if seq < 0 then return -1 end
	local k = add_layered(self, seq, 0)
	local l, s = L(self, k)
	if l then
		if autokill ~= false then l.flags = bit.bor(l.flags, F_AUTOKILL) else l.flags = bit.band(l.flags, bit.bnot(F_AUTOKILL)) end
	end
	return k
end
function EntityMeta:AddGesture(act, autokill)
	act = act_num(act)
	local s = state_of(self, true)
	local found = find_gesture(s, act)
	if found ~= -1 then return found end
	local seq = self:SelectWeightedSequence(act)
	if not seq or seq <= 0 then return -1 end
	local k = self:AddGestureSequence(seq, autokill)
	local l = L(self, k)
	if l then l.act = act end
	return k
end
function EntityMeta:IsPlayingGesture(act) return find_gesture(state_of(self), act_num(act)) ~= -1 end
function EntityMeta:RestartGesture(act, addifmissing, autokill)
	act = act_num(act)
	local s = state_of(self, true)
	local k = find_gesture(s, act)
	if k == -1 then
		if addifmissing ~= false then self:AddGesture(act, autokill) end
		return
	end
	local l = s.list[k + 1]
	l.cycle = 0
	l.prevcycle = 0
	l.lastcheck = 0
	sync(s)
end
function EntityMeta:RemoveGesture(act)
	local s = state_of(self)
	local k = find_gesture(s, act_num(act))
	if k == -1 then return end
	remove_layer(s, k, 0.2, 0)
	sync(s)
end
function EntityMeta:RemoveAllGestures()
	local s = state_of(self)
	if not s then return end
	for k = 1, #s.list do remove_layer(s, k - 1, 0.2, 0) end
	sync(s)
end
function EntityMeta:RemoveLayer(k, rate, delay) local s = state_of(self) if s then remove_layer(s, tonumber(k), rate, delay) sync(s) end end
function EntityMeta:FastRemoveLayer(k) local s = state_of(self) if s then fast_remove(s, tonumber(k)) sync(s) end end
function EntityMeta:IsValidLayer(k) local l = L(self, k) return l ~= nil end
function EntityMeta:GetNumLayers() local s = state_of(self) return s and #s.list or 0 end
function EntityMeta:SetNumLayers(n) end
function EntityMeta:SetLayerCycle(k, c)
	local l, s = L(self, k)
	if not l then return end
	c = tonumber(c) or 0
	if not l.looping then c = math.Clamp(c, 0, 1) end
	l.cycle = c
	l.lastaccess = CurTime()
	sync(s)
end
function EntityMeta:GetLayerCycle(k) local l = L(self, k) return l and l.cycle or 0 end
function EntityMeta:SetLayerWeight(k, w) local l, s = L(self, k) if not l then return end l.weight = math.Clamp(tonumber(w) or 0, 0, 1) l.lastaccess = CurTime() sync(s) end
function EntityMeta:GetLayerWeight(k) local l = L(self, k) return l and l.weight or 0 end
function EntityMeta:SetLayerPlaybackRate(k, r) local l = L(self, k) if l then l.rate = tonumber(r) or 1 end end
function EntityMeta:GetLayerPlaybackRate(k) local l = L(self, k) return l and l.rate or 0 end
function EntityMeta:SetLayerDuration(k, d)
	local l = L(self, k)
	d = tonumber(d) or 0
	if l and d > 0 then l.rate = seq_duration(self, l.seq) / d end
end
function EntityMeta:GetLayerDuration(k)
	local l = L(self, k)
	if not l then return 0 end
	if l.rate ~= 0 then return (1 - l.cycle) * seq_duration(self, l.seq) / l.rate end
	return seq_duration(self, l.seq)
end
function EntityMeta:SetLayerPriority(k, p) __lemni_layers.set_priority(self, tonumber(k), floor(tonumber(p) or 0)) end
function EntityMeta:GetLayerPriority(k) local l = L(self, k) return l and l.priority or 0 end
function EntityMeta:SetLayerLooping(k, b) local l = L(self, k) if l then l.looping = b and true or false end end
function EntityMeta:SetLayerBlendIn(k, v) local l = L(self, k) if l then l.blendin = tonumber(v) or 0 end end
function EntityMeta:SetLayerBlendOut(k, v) local l = L(self, k) if l then l.blendout = tonumber(v) or 0 end end
function EntityMeta:SetLayerAutokill(k, b) local l = L(self, k) if l then if b then l.flags = bit.bor(l.flags, F_AUTOKILL) else l.flags = bit.band(l.flags, bit.bnot(F_AUTOKILL)) end end end
function EntityMeta:SetLayerNoRestore(k, b) local l = L(self, k) if l then if b then l.flags = bit.bor(l.flags, F_DONTRESTORE) else l.flags = bit.band(l.flags, bit.bnot(F_DONTRESTORE)) end end end
function EntityMeta:SetLayerSequence(k, seq) local l, s = L(self, k) if l then l.seq = floor(tonumber(seq) or 0) sync(s) end end
function EntityMeta:GetLayerSequence(k) local l = L(self, k) return l and l.seq or -1 end
function EntityMeta:GetLayerActivity(k) local l = L(self, k) return l and l.act or ACT_INVALID end

do
	local base_think = __lemni_ent_think
	function __lemni_ent_think(now)
		base_think(now)
		layers_frame()
	end
end
