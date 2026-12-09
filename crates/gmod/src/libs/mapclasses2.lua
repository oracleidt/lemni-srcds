local M = __lemni_mapapi
local I = __lemni_int
local IDX, E, state, wrap, call_ent, SCRIPTED, CLASSES, STATE, TABLES = I.IDX, I.E, I.state, I.wrap, I.call_ent, I.SCRIPTED, I.CLASSES, I.STATE, I.TABLES
local EntityMeta = __lemni_metas.Entity
local PlayerMeta = __lemni_metas.Player
local MC = M.MC
local band, bor, bnot = bit.band, bit.bor, bit.bnot
local floor, abs, min, max, sqrt = math.floor, math.abs, math.min, math.max, math.sqrt
local lower, format = string.lower, string.format
local vparse, aparse, cparse, kn, kb, ks, hasf = M.vparse, M.aparse, M.cparse, M.kn, M.kb, M.ks, M.hasf
local lpos, lang, setprop, setfloat, getprop, addfx, remfx, addsf, remsf = M.lpos, M.lang, M.setprop, M.setfloat, M.getprop, M.addfx, M.remfx, M.addsf, M.remsf
local find_by_name, resolve, fire, max_delay, set_think, qpush = M.find_by_name, M.resolve, M.fire_output, M.max_delay, M.set_think, M.qpush
local esound, estop = M.esound, M.estop
local valid, isvalid, now, hurt = M.valid, M.isvalid, M.now, M.hurt

local EF_NOSHADOW, EF_NODRAW = 16, 32
local FSOLID_NOT_SOLID, FSOLID_TRIGGER, FSOLID_USE_TRIGGER_BOUNDS = 4, 8, 128
local SND_CHANGE_VOL, SND_CHANGE_PITCH, SND_STOP, SND_SPAWNING = 1, 2, 4, 8
local DMG_GENERIC, DMG_CRUSH, DMG_BURN, DMG_BLAST = 0, 1, 8, 64
local MOVETYPE_VPHYSICS = 6
local IN_ATTACK, IN_JUMP, IN_DUCK, IN_FORWARD, IN_BACK, IN_USE, IN_MOVELEFT, IN_MOVERIGHT, IN_ATTACK2 = 1, 2, 4, 8, 16, 32, 512, 1024, 2048
local UM_HUDTEXT, UM_HUDMSG, UM_ITEMPICKUP, UM_SHAKE, UM_FADE = 2, 5, 8, 9, 10

local function inherit(base, t) local d = {} for k, v in pairs(base) do d[k] = v end if t then for k, v in pairs(t) do d[k] = v end end if base.input then d.input = {} for k, v in pairs(base.input) do d.input[k] = v end if t and t.input then for k, v in pairs(t.input) do d.input[k] = v end end end return d end

local function send_um(id, target, writer)
	local um = __lemni_um_raw
	if not um then return end
	um.start(id, target, true)
	writer(um)
	um.send()
end

local function players_list() return player.GetAll() end

local function screen_shake(pos, amp, freq, dur, radius, cmd, airshake)
	cmd = cmd or 0
	if amp > 16 then amp = 16 end
	if amp <= 0 and cmd ~= 1 then return end
	for _, p in ipairs(players_list()) do
		if cmd == 0 and not airshake and not p:IsOnGround() then goto skip end
		do
		local local_amp = amp
		if radius and radius > 0 then
			local d = p:WorldSpaceCenter():Distance(pos)
			if d <= radius then local_amp = amp * (1 - d / radius) else local_amp = 0 end
		end
		if local_amp > 0 or cmd == 1 then
			send_um(UM_SHAKE, p:EntIndex(), function(w)
				w.char(cmd)
				w.float(local_amp)
				w.float(freq)
				w.float(dur)
			end)
		end
		end
		::skip::
	end
end
function util.ScreenShake(pos, amp, freq, dur, radius, airshake)
	screen_shake(pos or Vector(0, 0, 0), tonumber(amp) or 0, tonumber(freq) or 0, tonumber(dur) or 0, tonumber(radius) or 0, 0, airshake ~= false)
end

local function fixed16(v) return math.Clamp(floor(v * 512 + 0.5), 0, 65535) end
local function screen_fade(target, r, g, b, a, dur, hold, flags)
	send_um(UM_FADE, target, function(w)
		w.short(fixed16(dur))
		w.short(fixed16(hold))
		w.short(flags)
		w.char(r) w.char(g) w.char(b) w.char(a)
	end)
end
function PlayerMeta:ScreenFade(flags, clr, fadetime, holdtime)
	clr = clr or Color(0, 0, 0, 255)
	screen_fade(self:EntIndex(), clr.r, clr.g, clr.b, clr.a, tonumber(fadetime) or 0, tonumber(holdtime) or 0, tonumber(flags) or 0)
end

local function hud_message(target, p, text)
	send_um(UM_HUDMSG, target, function(w)
		w.char(p.channel)
		w.float(p.x) w.float(p.y)
		w.char(p.r1) w.char(p.g1) w.char(p.b1) w.char(p.a1)
		w.char(p.r2) w.char(p.g2) w.char(p.b2) w.char(p.a2)
		w.char(p.effect)
		w.float(p.fadein) w.float(p.fadeout) w.float(p.hold) w.float(p.fxtime)
		w.string(text)
	end)
end

local AUTO = { input = {} }
AUTO.init = function(e, s) s.roundspawn = __lemni_cleanup_round == true set_think(e, s, now() + 0.1) end
AUTO.think = function(e, s)
	local gs = s.lkv.globalstate
	if gs and gs ~= "" and not (game.GetGlobalState and game.GetGlobalState(gs) == 1) then return end
	fire(e, "OnMapSpawn", nil)
	if s.roundspawn then
		fire(e, "OnMultiNewRound", nil)
	else
		fire(e, "OnNewGame", nil)
		fire(e, "OnMultiNewMap", nil)
	end
	if hasf(s, 1) then timer.Simple(0, function() if isvalid(e) then e:Remove() end end) end
end
MC.logic_auto = AUTO

local RELAY = { input = {} }
RELAY.init = function(e, s, kv) s.disabled = kb(kv, "startdisabled", false) set_think(e, s, now() + 0.01) end
RELAY.think = function(e, s) if not s.spawned then s.spawned = true fire(e, "OnSpawn", nil) end end
RELAY.input.trigger = function(e, s, p, act)
	if s.disabled or s.waitrefire then return end
	fire(e, "OnTrigger", act)
	if hasf(s, 1) then
		s.disabled = true
		timer.Simple(0, function() if isvalid(e) then e:Remove() end end)
	elseif not hasf(s, 2) then
		s.waitrefire = true
		qpush(now() + max_delay(e, "OnTrigger") + 0.001, e, "EnableRefire", "", act, e, e)
	end
end
RELAY.input.enablerefire = function(e, s) s.waitrefire = false end
RELAY.input.enable = function(e, s) s.disabled = false end
RELAY.input.disable = function(e, s) s.disabled = true end
RELAY.input.toggle = function(e, s) s.disabled = not s.disabled end
RELAY.input.cancelpending = function(e, s) M.cancel_pending(e) s.waitrefire = false end
MC.logic_relay = RELAY

local TIMER = { input = {} }
local function timer_next(e, s)
	local d
	if s.random then d = math.Rand(s.lower, s.upper) else d = s.refire end
	if d < 0.01 then d = 0.01 end
	set_think(e, s, now() + d)
end
TIMER.init = function(e, s, kv)
	s.refire = kn(kv, "refiretime", 1)
	s.random = kb(kv, "userandomtime", false)
	s.lower = kn(kv, "lowerrandombound", 1)
	s.upper = kn(kv, "upperrandombound", 5)
	s.disabled = kb(kv, "startdisabled", false)
	s.high = false
	if not s.disabled then timer_next(e, s) end
end
TIMER.think = function(e, s)
	if s.disabled then return end
	if s.random and hasf(s, 1) then
		s.high = not s.high
		if s.high then fire(e, "OnTimerHigh", nil) else fire(e, "OnTimerLow", nil) end
	else
		fire(e, "OnTimer", nil)
	end
	timer_next(e, s)
end
TIMER.input.refiretime = function(e, s, p) s.refire = tonumber(p) or s.refire if not s.disabled then timer_next(e, s) end end
TIMER.input.resettimer = function(e, s) if not s.disabled then timer_next(e, s) end end
TIMER.input.firetimer = function(e, s, p, act) fire(e, "OnTimer", act) if not s.disabled then timer_next(e, s) end end
TIMER.input.enable = function(e, s) if s.disabled then s.disabled = false timer_next(e, s) end end
TIMER.input.disable = function(e, s) s.disabled = true s.nt = nil end
TIMER.input.toggle = function(e, s) if s.disabled then TIMER.input.enable(e, s) else TIMER.input.disable(e, s) end end
TIMER.input.lowerrandombound = function(e, s, p) s.lower = tonumber(p) or s.lower end
TIMER.input.upperrandombound = function(e, s, p) s.upper = tonumber(p) or s.upper end
TIMER.input.addtotimer = function(e, s, p) if s.nt then set_think(e, s, s.nt + (tonumber(p) or 0)) end end
TIMER.input.subtractfromtimer = function(e, s, p) if s.nt then set_think(e, s, max(now(), s.nt - (tonumber(p) or 0))) end end
MC.logic_timer = TIMER

local function veq(a, b)
	local na, nb = tonumber(a), tonumber(b)
	if na and nb then return na == nb end
	return lower(tostring(a)) == lower(tostring(b))
end
local CASE = { input = {} }
CASE.input.invalue = function(e, s, p, act)
	for n = 1, 16 do
		local c = s.lkv[format("case%02d", n)]
		if c and c ~= "" and veq(c, p) then fire(e, format("OnCase%02d", n), act, p) return end
	end
	fire(e, "OnDefault", act, p)
end
local function case_list(e, s)
	local t = {}
	local outs = STATE[e] and STATE[e].outputs or {}
	for n = 1, 16 do if outs[lower(format("OnCase%02d", n))] then t[#t + 1] = n end end
	return t
end
CASE.input.pickrandom = function(e, s, p, act)
	local t = case_list(e, s)
	if #t > 0 then local n = t[math.random(#t)] fire(e, format("OnCase%02d", n), act, s.lkv[format("case%02d", n)]) end
end
CASE.input.pickrandomshuffle = function(e, s, p, act)
	if not s.deck or #s.deck == 0 then
		s.deck = case_list(e, s)
		for i = #s.deck, 2, -1 do local j = math.random(i) s.deck[i], s.deck[j] = s.deck[j], s.deck[i] end
		if s.lastpick and #s.deck > 1 and s.deck[#s.deck] == s.lastpick then s.deck[1], s.deck[#s.deck] = s.deck[#s.deck], s.deck[1] end
	end
	local n = table.remove(s.deck)
	if n then s.lastpick = n fire(e, format("OnCase%02d", n), act, s.lkv[format("case%02d", n)]) end
end
MC.logic_case = CASE

local COMPARE = { input = {} }
COMPARE.init = function(e, s, kv) s.value = kn(kv, "initialvalue", 0) s.cmp = kn(kv, "comparevalue", 0) end
local function do_compare(e, s, act)
	if s.value == s.cmp then fire(e, "OnEqualTo", act, s.value) else fire(e, "OnNotEqualTo", act, s.value) end
	if s.value < s.cmp then fire(e, "OnLessThan", act, s.value) elseif s.value > s.cmp then fire(e, "OnGreaterThan", act, s.value) end
end
COMPARE.input.setvalue = function(e, s, p) s.value = tonumber(p) or 0 end
COMPARE.input.setvaluecompare = function(e, s, p, act) s.value = tonumber(p) or 0 do_compare(e, s, act) end
COMPARE.input.setcomparevalue = function(e, s, p) s.cmp = tonumber(p) or 0 end
COMPARE.input.compare = function(e, s, p, act) do_compare(e, s, act) end
MC.logic_compare = COMPARE

local BRANCH = { input = {} }
local function branch_notify(e, s)
	for _, l in ipairs(ents.FindByClass("logic_branch_listener")) do
		local ls = STATE[l]
		if ls and ls.def and ls.def.update then ls.def.update(l, ls, e) end
	end
end
BRANCH.init = function(e, s, kv) s.value = kb(kv, "initialvalue", false) end
local function branch_test(e, s, act) if s.value then fire(e, "OnTrue", act) else fire(e, "OnFalse", act) end end
local function branch_set(e, s, v) local old = s.value s.value = v if old ~= v then branch_notify(e, s) end end
BRANCH.input.setvalue = function(e, s, p) branch_set(e, s, (tonumber(p) or 0) ~= 0) end
BRANCH.input.setvaluetest = function(e, s, p, act) branch_set(e, s, (tonumber(p) or 0) ~= 0) branch_test(e, s, act) end
BRANCH.input.toggle = function(e, s) branch_set(e, s, not s.value) end
BRANCH.input.toggletest = function(e, s, p, act) branch_set(e, s, not s.value) branch_test(e, s, act) end
BRANCH.input.test = function(e, s, p, act) branch_test(e, s, act) end
MC.logic_branch = BRANCH

local LISTENER = { input = {} }
local function listener_branches(e, s)
	local out = {}
	for n = 1, 16 do
		local b = s.lkv[format("branch%02d", n)]
		if b and b ~= "" then for _, x in ipairs(find_by_name(b)) do if CLASSES[x] == "logic_branch" then out[#out + 1] = x end end end
	end
	return out
end
local function listener_eval(e, s, act, force)
	local t, f = 0, 0
	for _, b in ipairs(listener_branches(e, s)) do local bs = STATE[b] if bs and bs.value then t = t + 1 else f = f + 1 end end
	local st = (f == 0 and t > 0) and 1 or ((t == 0) and 2 or 3)
	if force or st ~= s.last then
		s.last = st
		if st == 1 then fire(e, "OnAllTrue", act) elseif st == 2 then fire(e, "OnAllFalse", act) else fire(e, "OnMixed", act) end
	end
end
LISTENER.update = function(e, s, b)
	for _, x in ipairs(listener_branches(e, s)) do if x == b then listener_eval(e, s, b, false) return end end
end
LISTENER.activate = function(e, s) local t, f = 0, 0 for _, b in ipairs(listener_branches(e, s)) do local bs = STATE[b] if bs and bs.value then t = t + 1 else f = f + 1 end end s.last = (f == 0 and t > 0) and 1 or ((t == 0) and 2 or 3) end
LISTENER.input.test = function(e, s, p, act) listener_eval(e, s, act, true) end
MC.logic_branch_listener = LISTENER

local MULTICMP = { input = {} }
MULTICMP.init = function(e, s, kv) s.ref = kn(kv, "integervalue", 0) s.useref = kb(kv, "shouldcomparetovalue", false) s.values = {} end
MULTICMP.input.inputvalue = function(e, s, p, act, caller) s.values[caller or e] = tonumber(p) or 0 end
MULTICMP.input.setreferencevalue = function(e, s, p) s.ref = tonumber(p) or 0 end
MULTICMP.input.comparevalues = function(e, s, p, act)
	local first, eq = nil, true
	for _, v in pairs(s.values) do
		if first == nil then first = v elseif v ~= first then eq = false end
		if s.useref and v ~= s.ref then eq = false end
	end
	if eq then fire(e, "OnEqualTo", act) else fire(e, "OnNotEqualTo", act) end
end
MC.logic_multicompare = MULTICMP

local COUNTER = { input = {} }
COUNTER.init = function(e, s, kv)
	s.value = kn(kv, "startvalue", 0)
	s.min = kn(kv, "min", 0)
	s.max = kn(kv, "max", 0)
	s.disabled = kb(kv, "startdisabled", false)
	s.hitmin, s.hitmax = false, false
end
local function counter_update(e, s, v, act, nofire)
	if s.max > s.min then v = math.Clamp(v, s.min, s.max) end
	s.value = v
	if not nofire then fire(e, "OutValue", act, v) end
	if s.max > s.min then
		if v >= s.max then if not s.hitmax then s.hitmax = true fire(e, "OnHitMax", act) end else s.hitmax = false end
		if v <= s.min then if not s.hitmin then s.hitmin = true fire(e, "OnHitMin", act) end else s.hitmin = false end
	end
end
COUNTER.input.add = function(e, s, p, act) if not s.disabled then counter_update(e, s, s.value + (tonumber(p) or 0), act) end end
COUNTER.input.subtract = function(e, s, p, act) if not s.disabled then counter_update(e, s, s.value - (tonumber(p) or 0), act) end end
COUNTER.input.multiply = function(e, s, p, act) if not s.disabled then counter_update(e, s, s.value * (tonumber(p) or 0), act) end end
COUNTER.input.divide = function(e, s, p, act) local d = tonumber(p) or 0 if not s.disabled and d ~= 0 then counter_update(e, s, s.value / d, act) end end
COUNTER.input.setvalue = function(e, s, p, act) if not s.disabled then counter_update(e, s, tonumber(p) or 0, act) end end
COUNTER.input.setvaluenofire = function(e, s, p, act) if not s.disabled then counter_update(e, s, tonumber(p) or 0, act, true) end end
COUNTER.input.getvalue = function(e, s, p, act) fire(e, "OnGetValue", act, s.value) end
COUNTER.input.sethitmax = function(e, s, p) s.max = tonumber(p) or s.max end
COUNTER.input.sethitmin = function(e, s, p) s.min = tonumber(p) or s.min end
COUNTER.input.setmaxvaluenofire = COUNTER.input.sethitmax
COUNTER.input.setminvaluenofire = COUNTER.input.sethitmin
COUNTER.input.enable = function(e, s) s.disabled = false end
COUNTER.input.disable = function(e, s) s.disabled = true end
MC.math_counter = COUNTER

MC.math_remap = { input = {
	invalue = function(e, s, p, act)
		local kv = s.lkv
		if kb(kv, "startdisabled", false) and not s.enabled then return end
		local v = tonumber(p) or 0
		local i1, i2, o1, o2 = kn(kv, "in1", 0), kn(kv, "in2", 1), kn(kv, "out1", 0), kn(kv, "out2", 1)
		if hasf(s, 1) and (v < min(i1, i2) or v > max(i1, i2)) then return end
		local f = (i2 ~= i1) and (v - i1) / (i2 - i1) or 0
		if hasf(s, 2) then f = math.Clamp(f, 0, 1) end
		fire(e, "OutValue", act, o1 + (o2 - o1) * f)
	end,
	enable = function(e, s) s.enabled = true end,
	disable = function(e, s) s.enabled = false end,
} }

MC.point_teleport = { input = {
	teleport = function(e, s, p, act, caller)
		for _, t in ipairs(resolve(s.lkv.target or "", act, caller, e)) do
			t:SetPos(e:GetPos())
			if t:IsPlayer() then t:SetEyeAngles(e:GetAngles()) else t:SetAngles(e:GetAngles()) end
			if not hasf(s, 1) then t:SetVelocity(-t:GetVelocity()) end
		end
	end,
	teleportentity = function(e, s, p, act, caller)
		for _, t in ipairs(resolve(p, act, caller, e)) do t:SetPos(e:GetPos()) if t:IsPlayer() then t:SetEyeAngles(e:GetAngles()) else t:SetAngles(e:GetAngles()) end end
	end,
} }

MC.point_clientcommand = { input = { command = function(e, s, p, act)
	local ply = act
	if not (isvalid(ply) and ply:IsPlayer()) then ply = player.GetAll()[1] end
	if isvalid(ply) and ply:IsPlayer() then E.clientcmd(ply:EntIndex(), tostring(p or "")) end
end } }
local OFFICIAL = { gm_construct = true, gm_flatgrass = true }
MC.point_servercommand = { input = { command = function(e, s, p)
	local mode = lower(GetConVarString("sv_allow_point_servercommand") or "official")
	if mode == "always" or ((mode == "official" or mode == "") and OFFICIAL[game.GetMap()]) then game.ConsoleCommand(tostring(p or "") .. "\n")
	else print("point_servercommand usage blocked by sv_allow_point_servercommand setting") end
end } }

local POINTHURT = { input = {} }
POINTHURT.init = function(e, s, kv)
	s.radius = kn(kv, "damageradius", 256)
	s.dmg = kn(kv, "damage", 5)
	s.delay = kn(kv, "damagedelay", 1)
	s.dtype = floor(kn(kv, "damagetype", 0))
	s.on = false
end
local function pointhurt_do(e, s, act)
	local tgt = s.lkv.damagetarget
	if tgt and tgt ~= "" then
		for _, t in ipairs(resolve(tgt, act, e, e)) do hurt(t, s.dmg, s.dtype, isvalid(act) and act or e, e) end
	else
		util.BlastDamage(e, isvalid(act) and act or e, e:GetPos(), s.radius, s.dmg)
	end
end
POINTHURT.think = function(e, s) if s.on then pointhurt_do(e, s, s.activator) set_think(e, s, now() + max(s.delay, 0.01)) end end
POINTHURT.input.hurt = function(e, s, p, act) pointhurt_do(e, s, act) end
POINTHURT.input.turnon = function(e, s, p, act) s.on = true s.activator = act set_think(e, s, now()) end
POINTHURT.input.turnoff = function(e, s) s.on = false end
POINTHURT.input.toggle = function(e, s, p, act) if s.on then s.on = false else POINTHURT.input.turnon(e, s, p, act) end end
MC.point_hurt = POINTHURT

local POINTPUSH = { input = {} }
POINTPUSH.init = function(e, s, kv) s.on = not kb(kv, "startdisabled", false) if s.on then M.CONT[e] = true end end
POINTPUSH.cont = function(e, s, t, dt)
	if not s.on then M.CONT[e] = nil return end
	local mag = kn(s.lkv, "magnitude", 100)
	local radius = kn(s.lkv, "radius", 128)
	local inner = kn(s.lkv, "inner_radius", 0)
	local pos = e:GetPos()
	for _, o in ipairs(ents.FindInSphere(pos, radius)) do
		local isply = o:IsPlayer()
		local skip = o == e or (isply and not hasf(s, 8)) or (not isply and not hasf(s, 16)) or (not isply and o:GetMoveType() ~= MOVETYPE_VPHYSICS)
		local d = o:WorldSpaceCenter() - pos
		local dist = d:Length()
		if not skip and hasf(s, 1) then local tr = util.TraceLine({ start = pos, endpos = o:WorldSpaceCenter(), mask = 16395 }) if tr.Fraction < 1 then skip = true end end
		if not skip then
		local dir = hasf(s, 2) and e:GetAngles():Forward() or (dist > 0 and d / dist or Vector(0, 0, 1))
		local scale = 1
		if not hasf(s, 4) and dist > inner and radius > inner then scale = 1 - (dist - inner) / (radius - inner) end
		local push = dir * mag * scale * dt
		if isply then
			if push.z > 0 and o:IsOnGround() then E.setint(IDX[o], "groundentity_clear", 1) o:SetPos(o:GetPos() + Vector(0, 0, 1)) end
			o:SetVelocity(o:GetVelocity() + push)
		else
			local ph = o:GetPhysicsObject()
			if IsValid(ph) then ph:ApplyForceCenter(push * ph:GetMass()) ph:Wake() end
		end
		end
	end
end
POINTPUSH.input.enable = function(e, s) s.on = true M.CONT[e] = true end
POINTPUSH.input.disable = function(e, s) s.on = false end
POINTPUSH.input.setmagnitude = function(e, s, p) s.lkv.magnitude = p end
MC.point_push = POINTPUSH

local TEMPLATE_COUNTER = 0
local POINT_TEMPLATE = { input = {} }
local function kvl_get(kvl, key) for i = #kvl, 1, -1 do if lower(kvl[i][1]) == key then return kvl[i][2] end end end
POINT_TEMPLATE.activate = function(e, s, kv)
	s.templates = {}
	for n = 1, 16 do
		local name = kv[format("template%02d", n)]
		if name and name ~= "" then
			for _, t in ipairs(find_by_name(name)) do
				local ts = STATE[t]
				if ts and ts.kvlist then
					local kvl = {}
					for _, p in ipairs(ts.kvlist) do kvl[#kvl + 1] = { p[1], p[2] } end
					local cls = CLASSES[t]
					local has_cls = false
					for _, p in ipairs(kvl) do if lower(p[1]) == "classname" then has_cls = true end end
					if not has_cls then table.insert(kvl, 1, { "classname", cls }) end
					s.templates[#s.templates + 1] = { cls = cls, kvl = kvl, pos = t:GetPos(), ang = t:GetAngles() }
					if not hasf(s, 1) then timer.Simple(0, function() if isvalid(t) then t:Remove() end end) end
				end
			end
		end
	end
end
local function spawn_template(e, s, origin, ang)
	local made = {}
	local names = {}
	for _, t in ipairs(s.templates or {}) do local n = kvl_get(t.kvl, "targetname") if n and n ~= "" then names[lower(n)] = true end end
	local fixup = not hasf(s, 2)
	TEMPLATE_COUNTER = TEMPLATE_COUNTER + 1
	local suffix = format("&%04d", TEMPLATE_COUNTER)
	local function fix(v)
		if not fixup then return v end
		if names[lower(v)] then return v .. suffix end
		return v
	end
	for _, t in ipairs(s.templates or {}) do
		local ne = ents.Create(t.cls)
		if isvalid(ne) then
			for _, p in ipairs(t.kvl) do
				local k, v = p[1], p[2]
				local lk = lower(k)
				if lk == "classname" then
				elseif lk == "targetname" then ne:SetKeyValue(k, fix(v))
				elseif lk == "parentname" or lk == "target" or lk == "filtername" then ne:SetKeyValue(k, fix(v))
				elseif M.looks_output(k, v) then
					local o = M.parse_output(v)
					if o then ne:SetKeyValue(k, table.concat({ fix(o.target), o.input, o.param, tostring(o.delay), tostring(o.times) }, ",")) end
				else ne:SetKeyValue(k, v) end
			end
			if origin then
				local lp, la = WorldToLocal(t.pos, t.ang, e:GetPos(), e:GetAngles())
				local wp, wa = LocalToWorld(lp, la, origin, ang or Angle(0, 0, 0))
				ne:SetPos(wp)
				ne:SetAngles(wa)
			end
			made[#made + 1] = ne
		end
	end
	for _, ne in ipairs(made) do ne:Spawn() ne:Activate() end
	for _, ne in ipairs(made) do
		local pn = STATE[ne] and STATE[ne].lkv and STATE[ne].lkv.parentname
		if pn and pn ~= "" then local par = find_by_name(pn)[1] if isvalid(par) then ne:SetParent(par) end end
		fire(e, "OnEntitySpawned", ne)
	end
	return made
end
__lemni_spawn_template = spawn_template
POINT_TEMPLATE.input.forcespawn = function(e, s) spawn_template(e, s, nil, nil) end
MC.point_template = POINT_TEMPLATE

MC.env_entity_maker = { input = { forcespawn = function(e, s)
	local t = find_by_name(s.lkv.entitytemplate or "")[1]
	local ts = t and STATE[t]
	if not ts or not ts.templates then return end
	local made = spawn_template(t, ts, e:GetPos(), e:GetAngles())
	local speed = kn(s.lkv, "postspawnspeed", 0)
	if speed > 0 then
		local dir = aparse(s.lkv.postspawndirection or "0 0 0"):Forward()
		for _, ne in ipairs(made) do local ph = ne:GetPhysicsObject() if IsValid(ph) then ph:SetVelocity(dir * speed) end end
	end
	fire(e, "OnEntitySpawned", made[1])
end, forcespawnatentityorigin = function(e, s, p, act, caller)
	local tgt = resolve(p, act, caller, e)[1]
	local t = find_by_name(s.lkv.entitytemplate or "")[1]
	local ts = t and STATE[t]
	if not ts or not ts.templates or not isvalid(tgt) then return end
	spawn_template(t, ts, tgt:GetPos(), tgt:GetAngles())
end } }

local MAKER = { input = {} }
MAKER.init = function(e, s, kv)
	s.max = kn(kv, "maxnpccount", 1)
	s.freq = kn(kv, "spawnfrequency", 5)
	s.maxlive = kn(kv, "maxlivechildren", 5)
	s.disabled = kb(kv, "startdisabled", false)
	s.made = 0
	s.live = {}
	if not s.disabled and s.freq >= 0 then set_think(e, s, now() + 0.1) end
end
MAKER.activate = function(e, s, kv)
	if CLASSES[e] == "npc_template_maker" then
		local t = find_by_name(kv.templatename or "")[1]
		local ts = t and STATE[t]
		if ts and ts.kvlist then
			s.tkv = {}
			for _, p in ipairs(ts.kvlist) do s.tkv[#s.tkv + 1] = { p[1], p[2] } end
			s.tcls = CLASSES[t]
			timer.Simple(0, function() if isvalid(t) then t:Remove() end end)
		end
	end
end
local function maker_live(s)
	local n = 0
	for c in pairs(s.live) do if isvalid(c) and (not c.Health or c:Health() > 0) then n = n + 1 else s.live[c] = nil end end
	return n
end
local function maker_spawn(e, s)
	if s.max > 0 and s.made >= s.max then return end
	if maker_live(s) >= s.maxlive then return end
	local cls = CLASSES[e] == "npc_template_maker" and s.tcls or s.lkv.npctype
	if not cls or cls == "" then return end
	local n = ents.Create(cls)
	if not isvalid(n) then return end
	if CLASSES[e] == "npc_template_maker" and s.tkv then
		for _, p in ipairs(s.tkv) do local lk = lower(p[1]) if lk ~= "origin" and lk ~= "angles" and lk ~= "classname" then n:SetKeyValue(p[1], p[2]) end end
	else
		if s.lkv.npctargetname and s.lkv.npctargetname ~= "" then n:SetKeyValue("targetname", s.lkv.npctargetname) end
		if s.lkv.npcsquadname and s.lkv.npcsquadname ~= "" then n:SetKeyValue("squadname", s.lkv.npcsquadname) end
		if s.lkv.npchintgroup and s.lkv.npchintgroup ~= "" then n:SetKeyValue("hintgroup", s.lkv.npchintgroup) end
		if s.lkv.additionalequipment and s.lkv.additionalequipment ~= "" and s.lkv.additionalequipment ~= "0" then n:SetKeyValue("additionalequipment", s.lkv.additionalequipment) end
	end
	local pos = e:GetPos()
	local radius = kn(s.lkv, "radius", 0)
	if radius > 0 then pos = pos + Vector(math.Rand(-radius, radius), math.Rand(-radius, radius), 0) end
	n:SetPos(pos)
	n:SetAngles(Angle(0, e:GetAngles().y, 0))
	n:Spawn()
	n:Activate()
	s.made = s.made + 1
	s.live[n] = true
	fire(e, "OnSpawnNPC", n)
	if s.max > 0 and s.made >= s.max then
		fire(e, "OnAllSpawned", n)
		s.alldone = true
	end
end
MAKER.think = function(e, s)
	if s.disabled then return end
	local had = s.prevlive or 0
	local live = maker_live(s)
	if had > 0 and live == 0 then fire(e, "OnAllLiveChildrenDead", nil) if s.alldone then fire(e, "OnAllSpawnedDead", nil) end end
	s.prevlive = live
	if s.freq >= 0 then maker_spawn(e, s) end
	if s.max <= 0 or s.made < s.max or live > 0 then set_think(e, s, now() + max(s.freq, 0.1)) end
end
MAKER.input.spawn = function(e, s) maker_spawn(e, s) s.prevlive = maker_live(s) set_think(e, s, now() + 0.5) end
MAKER.input.enable = function(e, s) s.disabled = false set_think(e, s, now()) end
MAKER.input.disable = function(e, s) s.disabled = true end
MAKER.input.toggle = function(e, s) if s.disabled then MAKER.input.enable(e, s) else MAKER.input.disable(e, s) end end
MAKER.input.setmaxchildren = function(e, s, p) s.max = tonumber(p) or s.max end
MAKER.input.addmaxchildren = function(e, s, p) s.max = s.max + (tonumber(p) or 0) end
MAKER.input.setmaxlivechildren = function(e, s, p) s.maxlive = tonumber(p) or s.maxlive end
MAKER.input.setspawnfrequency = function(e, s, p) s.freq = tonumber(p) or s.freq end
MAKER.input.killchildren = function(e, s) for c in pairs(s.live) do if isvalid(c) then c:Remove() end end s.live = {} end
MC.npc_maker = MAKER
MC.npc_template_maker = MAKER

local SPRITE = { input = {}, brushphys = false }
SPRITE.init = function(e, s, kv)
	local scale = kn(kv, "scale", 0)
	if scale < 0 or scale > 64 then scale = 64 end
	setfloat(e, "m_flSpriteScale", scale)
	setfloat(e, "m_flScaleTime", 0)
	setfloat(e, "m_flSpriteFramerate", kn(kv, "framerate", 10))
	setfloat(e, "m_flGlowProxySize", kn(kv, "glowproxysize", 2))
	setfloat(e, "m_flHDRColorScale", kn(kv, "hdrcolorscale", 1))
	setprop(e, "m_nBrightness", floor(kn(kv, "renderamt", 255)))
	setfloat(e, "m_flBrightnessTime", 0)
	setprop(e, "m_nSolidType", 0)
	addfx(e, EF_NOSHADOW)
	local a = lang(e)
	if a.y ~= 0 and a.r == 0 then e:SetAngles(Angle(a.p, 0, a.y)) end
	if e:GetName() ~= "" and not hasf(s, 1) then addfx(e, EF_NODRAW) s.on = false else remfx(e, EF_NODRAW) s.on = true end
end
SPRITE.input.showsprite = function(e, s) remfx(e, EF_NODRAW) s.on = true end
SPRITE.input.hidesprite = function(e, s) addfx(e, EF_NODRAW) s.on = false end
SPRITE.input.togglesprite = function(e, s) if s.on then SPRITE.input.hidesprite(e, s) else SPRITE.input.showsprite(e, s) end end
SPRITE.input.turnon = SPRITE.input.showsprite
SPRITE.input.turnoff = SPRITE.input.hidesprite
SPRITE.input.toggle = SPRITE.input.togglesprite
SPRITE.input.setscale = function(e, s, p) setfloat(e, "m_flSpriteScale", tonumber(p) or 1) end
SPRITE.input.colorredvalue = function(e, s, p) local c = e:GetColor() c.r = tonumber(p) or 0 e:SetColor(c) end
SPRITE.input.colorgreenvalue = function(e, s, p) local c = e:GetColor() c.g = tonumber(p) or 0 e:SetColor(c) end
SPRITE.input.colorbluevalue = function(e, s, p) local c = e:GetColor() c.b = tonumber(p) or 0 e:SetColor(c) end
SPRITE.input.alpha = function(e, s, p) setprop(e, "m_nBrightness", floor(tonumber(p) or 255)) local c = e:GetColor() c.a = tonumber(p) or 255 e:SetColor(c) end
MC.env_sprite = SPRITE
MC.env_glow = SPRITE
MC.env_sprite_oriented = SPRITE

local STEAM = { input = {}, brushphys = false }
STEAM.init = function(e, s, kv)
	setfloat(e, "m_SpreadSpeed", kn(kv, "spreadspeed", 15))
	setfloat(e, "m_Speed", kn(kv, "speed", 120))
	setfloat(e, "m_StartSize", kn(kv, "startsize", 10))
	setfloat(e, "m_EndSize", kn(kv, "endsize", 25))
	setfloat(e, "m_Rate", kn(kv, "rate", 26))
	setfloat(e, "m_JetLength", kn(kv, "jetlength", 80))
	setfloat(e, "m_flRollSpeed", kn(kv, "rollspeed", 8))
	setprop(e, "m_nType", floor(kn(kv, "type", 0)))
	setprop(e, "m_spawnflags", s.sf or 0)
	s.on = kn(kv, "initialstate", 0) ~= 0
	setprop(e, "m_bEmit", s.on and 1 or 0)
	setprop(e, "m_nSolidType", 0)
end
STEAM.input.turnon = function(e, s) s.on = true setprop(e, "m_bEmit", 1) end
STEAM.input.turnoff = function(e, s) s.on = false setprop(e, "m_bEmit", 0) end
STEAM.input.toggle = function(e, s) if s.on then STEAM.input.turnoff(e, s) else STEAM.input.turnon(e, s) end end
STEAM.input.jetlength = function(e, s, p) setfloat(e, "m_JetLength", tonumber(p) or 0) end
STEAM.input.rate = function(e, s, p) setfloat(e, "m_Rate", tonumber(p) or 0) end
STEAM.input.speed = function(e, s, p) setfloat(e, "m_Speed", tonumber(p) or 0) end
STEAM.input.spreadspeed = function(e, s, p) setfloat(e, "m_SpreadSpeed", tonumber(p) or 0) end
MC.env_steam = STEAM

local SMOKESTACK = { input = {}, brushphys = false }
SMOKESTACK.init = function(e, s, kv)
	setfloat(e, "m_flBaseSpread", kn(kv, "basespread", 20))
	setfloat(e, "m_SpreadSpeed", kn(kv, "spreadspeed", 15))
	setfloat(e, "m_Speed", kn(kv, "speed", 30))
	setfloat(e, "m_StartSize", kn(kv, "startsize", 20))
	setfloat(e, "m_EndSize", kn(kv, "endsize", 30))
	setfloat(e, "m_Rate", kn(kv, "rate", 20))
	setfloat(e, "m_JetLength", kn(kv, "jetlength", 180))
	setfloat(e, "m_flTwist", kn(kv, "twist", 0))
	setfloat(e, "m_flRollSpeed", kn(kv, "roll", 0))
	local wa, ws = kn(kv, "windangle", 0), kn(kv, "windspeed", 0)
	setprop(e, "m_vWind", Angle(0, wa, 0):Forward() * ws)
	local mat = ks(kv, "smokematerial", "particle/SmokeStack.vmt")
	if not mat:find("%.vmt$") then mat = mat .. ".vmt" end
	setprop(e, "m_iMaterialModel", E.precache_model(mat) or 0)
	local r, g, b = cparse(kv.rendercolor or "255 255 255")
	setprop(e, "m_AmbientLight.m_vColor", Vector(r / 255, g / 255, b / 255))
	setfloat(e, "m_AmbientLight.m_flIntensity", 1)
	setprop(e, "m_AmbientLight.m_vPos", e:GetPos())
	setprop(e, "m_DirLight.m_vPos", e:GetPos() + Vector(0, 0, 1000))
	setfloat(e, "m_DirLight.m_flIntensity", 0)
	s.on = kn(kv, "initialstate", 0) ~= 0
	setprop(e, "m_bEmit", s.on and 1 or 0)
	setprop(e, "m_nSolidType", 0)
end
SMOKESTACK.input.turnon = function(e, s) s.on = true setprop(e, "m_bEmit", 1) end
SMOKESTACK.input.turnoff = function(e, s) s.on = false setprop(e, "m_bEmit", 0) end
SMOKESTACK.input.toggle = function(e, s) if s.on then SMOKESTACK.input.turnoff(e, s) else SMOKESTACK.input.turnon(e, s) end end
SMOKESTACK.input.jetlength = function(e, s, p) setfloat(e, "m_JetLength", tonumber(p) or 0) end
SMOKESTACK.input.rate = function(e, s, p) setfloat(e, "m_Rate", tonumber(p) or 0) end
SMOKESTACK.input.speed = function(e, s, p) setfloat(e, "m_Speed", tonumber(p) or 0) end
SMOKESTACK.input.spreadspeed = function(e, s, p) setfloat(e, "m_SpreadSpeed", tonumber(p) or 0) end
MC.env_smokestack = SMOKESTACK

local SPOT = { input = {}, brushphys = false }
local MAX_BEAM_WIDTH = 102.3
local function spot_render(e, s)
	local tg, bm = s.target, s.beam
	if not isvalid(tg) or not isvalid(bm) then return end
	local c = tg:GetColor()
	if s.curlen > 2 * s.maxlen then
		tg:SetColor(Color(c.r, c.g, c.b, 0))
		setfloat(bm, "m_fFadeLength", s.maxlen)
	elseif s.curlen > s.maxlen then
		tg:SetColor(Color(c.r, c.g, c.b, floor(1 - ((s.curlen - s.maxlen) / s.maxlen))))
		setfloat(bm, "m_fFadeLength", s.maxlen)
	else
		tg:SetColor(Color(c.r, c.g, c.b, 1))
		setfloat(bm, "m_fFadeLength", s.curlen)
	end
	local w = math.Clamp(s.goalwidth * (s.curlen / s.maxlen), 0, MAX_BEAM_WIDTH)
	setfloat(bm, "m_fEndWidth", w)
	if hasf(s, 2) then setfloat(tg, "m_flLightScale", 0) else setfloat(tg, "m_flLightScale", 1.8 * w) end
end
local function spot_curpos(e, s, len)
	local o = e:GetPos()
	local dir = e:GetAngles():Forward()
	local endp = o + dir * len
	if s.ignoresolid then return endp end
	local tr = util.TraceLine({ start = o, endpos = endp, mask = MASK_SOLID_BRUSHONLY or 16395, filter = e })
	return tr.HitPos
end
local function spot_relink(bm, a, b)
	local o = bm:GetPos()
	setprop(bm, "m_vecMins", Vector(min(a.x, b.x) - o.x, min(a.y, b.y) - o.y, min(a.z, b.z) - o.z))
	setprop(bm, "m_vecMaxs", Vector(max(a.x, b.x) - o.x, max(a.y, b.y) - o.y, max(a.z, b.z) - o.z))
end
local function spot_create(e, s)
	if isvalid(s.target) then return end
	local o = e:GetPos()
	local tpos = spot_curpos(e, s, s.maxlen)
	local tg = ents.Create("spotlight_end")
	if not isvalid(tg) then return end
	tg:Spawn()
	tg:SetPos(tpos)
	tg:SetOwner(e)
	local c = e:GetColor()
	tg:SetColor(Color(c.r, c.g, c.b, c.a))
	setfloat(tg, "m_Radius", s.maxlen)
	if hasf(s, 2) then setfloat(tg, "m_flLightScale", 0) end
	setprop(tg, "movetype", 4)
	local bm = ents.Create("beam")
	if not isvalid(bm) then tg:Remove() return end
	setprop(bm, "m_nModelIndex", E.precache_model("sprites/glow_test02.vmt") or 0)
	setfloat(bm, "m_fWidth", s.goalwidth)
	setfloat(bm, "m_fEndWidth", s.goalwidth)
	setfloat(bm, "m_flHDRColorScale", s.hdr)
	setprop(bm, "m_spawnflags", 0x8000)
	bm:SetColor(Color(c.r, c.g, c.b, 64))
	setprop(bm, "m_nHaloIndex", s.halo)
	setfloat(bm, "m_fHaloScale", 60)
	setprop(bm, "m_nBeamFlags", 0x80 + 0x200)
	setfloat(bm, "m_fAmplitude", 0)
	setprop(bm, "m_nMinDXLevel", floor(kn(s.lkv, "mindxlevel", 0)))
	setprop(bm, "m_nRenderMode", 2)
	setprop(bm, "m_nBeamType", 0)
	setprop(bm, "m_nNumBeamEnts", 2)
	bm:SetPos(o)
	setprop(bm, "m_vecEndPos", tpos)
	spot_relink(bm, o, tpos)
	s.target, s.beam = tg, bm
	local par = e:GetParent()
	if isvalid(par) then bm:SetParent(par) tg:SetParent(par) end
end
local function spot_destroy(e, s)
	if isvalid(s.beam) then
		fire(e, "OnLightOff", e)
		s.beam:Remove()
		if isvalid(s.target) then s.target:Remove() end
	end
	s.beam, s.target = nil, nil
end
local function spot_efficient(e, s)
	if isvalid(s.target) then return end
	spot_create(e, s)
	if not isvalid(s.target) then return end
	local cur = spot_curpos(e, s, 2 * s.maxlen)
	s.target:SetPos(cur)
	s.curlen = (cur - e:GetPos()):Length()
	setprop(s.target, "movetype", 0)
	setprop(s.beam, "m_vecEndPos", cur)
	spot_relink(s.beam, s.beam:GetPos(), cur)
	spot_render(e, s)
	fire(e, "OnLightOn", e)
end
SPOT.init = function(e, s, kv)
	s.maxlen = kn(kv, "spotlightlength", 500)
	if s.maxlen <= 0 then s.maxlen = 500 end
	s.goalwidth = kn(kv, "spotlightwidth", 50)
	if s.goalwidth <= 0 then s.goalwidth = 10 end
	if s.goalwidth > MAX_BEAM_WIDTH then s.goalwidth = MAX_BEAM_WIDTH end
	s.hdr = kn(kv, "hdrcolorscale", 1)
	s.ignoresolid = kb(kv, "ignoresolid", false)
	s.halo = E.precache_model("sprites/light_glow03.vmt") or 0
	E.precache_model("sprites/glow_test02.vmt")
	s.curlen = s.maxlen
	s.on = hasf(s, 1)
	s.efficient = true
	setprop(e, "m_nSolidType", 0)
	setprop(e, "m_vecMins", Vector(0, 0, 0))
	setprop(e, "m_vecMaxs", Vector(0, 0, 0))
end
SPOT.activate = function(e, s)
	if isvalid(e:GetParent()) then s.efficient = false end
	if s.efficient then
		if s.on then spot_efficient(e, s) end
	else
		set_think(e, s, now() + 0.1)
	end
end
SPOT.think = function(e, s, t)
	if s.efficient then return end
	set_think(e, s, t + (isvalid(e:GetParent()) and engine.TickInterval() or 0.1))
	if not isvalid(s.beam) then
		if s.on then spot_create(e, s) else return end
	elseif not s.on then
		spot_destroy(e, s)
		return
	end
	if not isvalid(s.target) then spot_destroy(e, s) spot_create(e, s) if not isvalid(s.target) then return end end
	local cur = spot_curpos(e, s, 2 * s.maxlen)
	local tg = s.target
	local d = cur - tg:GetPos()
	local dist = d:Length()
	if dist < 1 then tg:SetVelocity(Vector(0, 0, 0)) return end
	local v = d:GetNormalized() * (10 * dist)
	if v:Length() > 200 then v = v:GetNormalized() * 200 tg:SetPos(cur) end
	tg:SetVelocity(v)
	local bl = (tg:GetPos() - e:GetPos()):Length()
	s.curlen = 0.6 * s.curlen + 0.4 * bl
	if isvalid(s.beam) then
		s.beam:SetPos(e:GetPos())
		setprop(s.beam, "m_vecEndPos", tg:GetPos())
		spot_relink(s.beam, e:GetPos(), tg:GetPos())
	end
	spot_render(e, s)
end
SPOT.remove = function(e, s) spot_destroy(e, s) end
SPOT.input.lighton = function(e, s)
	if s.on then return end
	s.on = true
	if s.efficient then spot_efficient(e, s) end
end
SPOT.input.lightoff = function(e, s)
	if not s.on then return end
	s.on = false
	if s.efficient then spot_destroy(e, s) end
end
MC.point_spotlight = SPOT

local BEAM = { input = {}, brushphys = false }
local function beam_tex(kv, def)
	local t = ks(kv, "texture", def)
	if not t:find("%.") then t = t .. ".vmt" end
	return t
end
local function beam_apply(e, s, a, b)
	setprop(e, "m_nBeamType", 0)
	setprop(e, "m_nNumBeamEnts", 0)
	e:SetPos(a)
	setprop(e, "m_vecEndPos", b)
	local i = IDX[e]
	local mn = Vector(min(0, b.x - a.x), min(0, b.y - a.y), min(0, b.z - a.z))
	local mx = Vector(max(0, b.x - a.x), max(0, b.y - a.y), max(0, b.z - a.z))
	setprop(e, "m_vecMins", mn) setprop(e, "m_vecMaxs", mx)
end
BEAM.init = function(e, s, kv)
	local laser = CLASSES[e] == "env_laser"
	local tex = beam_tex(kv, laser and "sprites/laserbeam.vmt" or "sprites/laserbeam.vmt")
	setprop(e, "m_nModelIndex", E.precache_model(tex) or 0)
	setfloat(e, "m_fWidth", kn(kv, laser and "width" or "boltwidth", 2))
	setfloat(e, "m_fEndWidth", kn(kv, laser and "width" or "boltwidth", 2))
	setfloat(e, "m_fAmplitude", kn(kv, "noiseamplitude", 0))
	setfloat(e, "m_fSpeed", kn(kv, "texturescroll", 35) * 0.1)
	setfloat(e, "m_flFrameRate", kn(kv, "framerate", 0))
	setfloat(e, "m_fStartFrame", kn(kv, "framestart", 0))
	setfloat(e, "m_flHDRColorScale", kn(kv, "hdrcolorscale", 1))
	setprop(e, "m_nRenderMode", 2)
	local flags = 0
	if hasf(s, 128) then flags = bor(flags, 0x40) end
	if hasf(s, 256) then flags = bor(flags, 0x80) end
	setprop(e, "m_nBeamFlags", flags)
	local r, g, b = cparse(kv.rendercolor or "255 255 255")
	e:SetColor(Color(r, g, b, kn(kv, "renderamt", 255)))
	s.on = hasf(s, 1) or (laser and hasf(s, 1))
	s.life = kn(kv, "life", 0)
	s.striketime = kn(kv, "striketime", 1)
	s.dmg = kn(kv, "damage", 0)
	if not s.on then addfx(e, EF_NODRAW) end
	set_think(e, s, now() + 0.1)
end
local function beam_update(e, s)
	local laser = CLASSES[e] == "env_laser"
	local a, b
	if laser then
		a = e:GetPos()
		local t = find_by_name(s.lkv.lasertarget or "")[1]
		if not isvalid(t) then return end
		local tr = util.TraceLine({ start = a, endpos = t:GetPos(), filter = e })
		b = tr.HitPos
		if s.dmg > 0 and isvalid(tr.Entity) then hurt(tr.Entity, s.dmg * 0.1, DMG_BURN, e, e) end
	else
		local st = s.lkv.lightningstart and find_by_name(s.lkv.lightningstart)[1]
		local en = s.lkv.lightningend and find_by_name(s.lkv.lightningend)[1]
		a = isvalid(st) and st:GetPos() or e:GetPos()
		if isvalid(en) then b = en:GetPos() else
			local r = kn(s.lkv, "radius", 256)
			local dir = VectorRand():GetNormalized()
			local tr = util.TraceLine({ start = a, endpos = a + dir * r })
			b = tr.HitPos
		end
		if s.dmg > 0 then local tr = util.TraceLine({ start = a, endpos = b }) if isvalid(tr.Entity) then hurt(tr.Entity, s.dmg, DMG_SHOCK or 256, e, e) end end
	end
	beam_apply(e, s, a, b)
end
BEAM.think = function(e, s, t)
	local laser = CLASSES[e] == "env_laser"
	if s.on then
		beam_update(e, s)
		remfx(e, EF_NODRAW)
		if not laser and s.life > 0 then
			s.offat = t + s.life
			if hasf(s, 2) == false and s.striketime > 0 then set_think(e, s, t + s.life + (hasf(s, 4) and math.Rand(0, s.striketime) or s.striketime)) return end
		end
		set_think(e, s, t + 0.1)
	end
	if s.offat and t >= s.offat then s.offat = nil if not laser and s.life > 0 then addfx(e, EF_NODRAW) end end
end
BEAM.input.turnon = function(e, s) s.on = true remfx(e, EF_NODRAW) set_think(e, s, now()) end
BEAM.input.turnoff = function(e, s) s.on = false addfx(e, EF_NODRAW) end
BEAM.input.toggle = function(e, s) if s.on then BEAM.input.turnoff(e, s) else BEAM.input.turnon(e, s) end end
BEAM.input.strikeonce = function(e, s) beam_update(e, s) remfx(e, EF_NODRAW) s.offat = now() + max(s.life, 0.1) set_think(e, s, s.offat) end
BEAM.input.width = function(e, s, p) setfloat(e, "m_fWidth", tonumber(p) or 1) setfloat(e, "m_fEndWidth", tonumber(p) or 1) end
BEAM.input.noise = function(e, s, p) setfloat(e, "m_fAmplitude", tonumber(p) or 0) end
BEAM.input.alpha = function(e, s, p) local c = e:GetColor() c.a = tonumber(p) or 255 e:SetColor(c) end
MC.env_beam = BEAM
MC.env_laser = BEAM

local AMB = { input = {}, brushphys = false }
local ACTIVE_AMBIENTS = setmetatable({}, { __mode = "k" })
local function amb_level(s)
	if hasf(s, 1) then return 0 end
	local r = kn(s.lkv, "radius", 1250)
	if r <= 0 then return 0 end
	return floor(40 + 20 * math.log10(r / 36))
end
local function amb_source(e, s)
	local n = s.lkv.sourceentityname
	if n and n ~= "" then
		local src = s.srcent
		if not isvalid(src) then src = find_by_name(n)[1] s.srcent = src end
		if isvalid(src) then return src:EntIndex(), src:GetPos() end
	end
	return e:EntIndex(), e:GetPos()
end
local function amb_send(e, s, flags, targets)
	local name = s.lkv.message
	if not name or name == "" then return end
	local idx, pos = amb_source(e, s)
	E.sound({ name = name, entity = idx, origin = { pos.x, pos.y, pos.z }, level = amb_level(s), pitch = math.Clamp(s.pitch, 1, 255), volume = math.Clamp(s.vol / 100, 0, 1), channel = 6, flags = flags or 0, dsp = 0, targets = targets or M.all_player_idx() })
end
AMB.init = function(e, s, kv)
	s.looping = not hasf(s, 32)
	s.vol = math.Clamp(kn(kv, "health", 10) * 10, 0, 100)
	s.pitch = math.Clamp(kn(kv, "pitch", 100), 0, 255)
	if s.pitch == 0 then s.pitch = 100 end
	s.active = false
	local msg = kv.message
	if msg and msg ~= "" then E.precache_sound(msg) end
	if s.looping and not hasf(s, 16) and msg and msg ~= "" then
		s.active = true
		ACTIVE_AMBIENTS[e] = true
		set_think(e, s, now() + 0.1)
	end
end
AMB.think = function(e, s)
	if s.active and not s.started then s.started = true amb_send(e, s, SND_SPAWNING) end
	if s.fade then
		local f = s.fade
		local t = now()
		local k = math.Clamp((t - f.t0) / max(f.dur, 0.01), 0, 1)
		s.vol = f.from + (f.to - f.from) * k
		amb_send(e, s, SND_CHANGE_VOL)
		if k >= 1 then
			s.fade = nil
			if f.to <= 0 then s.active = false ACTIVE_AMBIENTS[e] = nil amb_send(e, s, SND_STOP) end
		else
			set_think(e, s, t + 0.1)
		end
	end
end
local function amb_toggle(e, s)
	if s.active then
		s.active = false
		ACTIVE_AMBIENTS[e] = nil
		amb_send(e, s, SND_STOP)
	else
		if s.looping then s.active = true ACTIVE_AMBIENTS[e] = true else amb_send(e, s, SND_STOP) end
		s.vol = math.Clamp(kn(s.lkv, "health", 10) * 10, 0, 100)
		s.started = true
		amb_send(e, s, 0)
	end
end
AMB.input.playsound = function(e, s) if not s.active then amb_send(e, s, SND_STOP) amb_toggle(e, s) end end
AMB.input.stopsound = function(e, s) if s.active then amb_toggle(e, s) end end
AMB.input.togglesound = function(e, s) amb_toggle(e, s) end
AMB.input.pitch = function(e, s, p) s.pitch = math.Clamp(tonumber(p) or 100, 0, 255) amb_send(e, s, SND_CHANGE_PITCH) end
AMB.input.volume = function(e, s, p)
	s.vol = math.Clamp((tonumber(p) or 10) * 10, 0, 100)
	if s.vol <= 0 then if s.active then amb_toggle(e, s) end return end
	if not s.active and s.looping then s.active = true ACTIVE_AMBIENTS[e] = true amb_send(e, s, 0) return end
	amb_send(e, s, SND_CHANGE_VOL)
end
AMB.input.fadein = function(e, s, p)
	if not s.active then s.vol = 0 if s.looping then s.active = true ACTIVE_AMBIENTS[e] = true end amb_send(e, s, 0) end
	s.fade = { from = s.vol, to = math.Clamp(kn(s.lkv, "health", 10) * 10, 0, 100), t0 = now(), dur = tonumber(p) or 1 }
	set_think(e, s, now() + 0.1)
end
AMB.input.fadeout = function(e, s, p)
	if not s.active then return end
	s.fade = { from = s.vol, to = 0, t0 = now(), dur = tonumber(p) or 1 }
	set_think(e, s, now() + 0.1)
end
AMB.remove = function(e, s) if s.active then amb_send(e, s, SND_STOP) end end
MC.ambient_generic = AMB

local SEEN_PLAYERS = {}
local AMB_GEN, AMB_PENDING = nil, true
local function ambient_new_players(t)
	local gp = E.GENP
	local g = gp and gp[0]
	if g and g == AMB_GEN and not AMB_PENDING then return end
	AMB_GEN, AMB_PENDING = g, false
	for _, pi in ipairs(E.players()) do
		local p = wrap(pi)
		local st = SEEN_PLAYERS[p]
		if not st then SEEN_PLAYERS[p] = t + 2 AMB_PENDING = true
		elseif st > 0 and t < st then AMB_PENDING = true
		elseif st > 0 and t >= st then
			SEEN_PLAYERS[p] = -1
			for a in pairs(ACTIVE_AMBIENTS) do
				local s = STATE[a]
				if isvalid(a) and s and s.active and s.started then amb_send(a, s, SND_SPAWNING, { p:EntIndex() }) end
			end
		end
	end
	for p in pairs(SEEN_PLAYERS) do if not isvalid(p) then SEEN_PLAYERS[p] = nil end end
end

local SS_INDEX = nil
local function ss_tokenize(src)
	local toks = {}
	local i, n = 1, #src
	while i <= n do
		local c = src:sub(i, i)
		if c:match("%s") then i = i + 1
		elseif c == "/" and src:sub(i + 1, i + 1) == "/" then local e = src:find("\n", i, true) i = e and e + 1 or n + 1
		elseif c == "{" or c == "}" then toks[#toks + 1] = c i = i + 1
		elseif c == '"' then local e = src:find('"', i + 1, true) if not e then break end toks[#toks + 1] = src:sub(i + 1, e - 1) i = e + 1
		else local e = i while e <= n and not src:sub(e, e):match('[%s{}"]') do e = e + 1 end toks[#toks + 1] = src:sub(i, e - 1) i = e end
	end
	return toks
end
local function ss_top_names(src)
	local toks = ss_tokenize(src)
	local out = {}
	local depth, i = 0, 1
	while i <= #toks do
		local t = toks[i]
		if t == "{" then depth = depth + 1
		elseif t == "}" then depth = depth - 1
		elseif depth == 0 and toks[i + 1] == "{" then out[#out + 1] = t end
		i = i + 1
	end
	return out, toks
end
local function ss_build()
	SS_INDEX = {}
	local count = 0
	local function add_file(path)
		local src = file.Read(path, "GAME")
		if not src then return end
		local names = ss_top_names(src)
		for _, n in ipairs(names) do
			local k = lower(n)
			if SS_INDEX[k] == nil then SS_INDEX[k] = count end
			count = count + 1
		end
	end
	local mapfile = "scripts/soundscapes_" .. game.GetMap() .. ".txt"
	local man = file.Read("scripts/soundscapes_manifest.txt", "GAME")
	local loaded_map = false
	if man then
		local toks = ss_tokenize(man)
		local depth = 0
		for i = 1, #toks do
			local t = toks[i]
			if t == "{" then depth = depth + 1 elseif t == "}" then depth = depth - 1
			elseif depth == 1 and lower(t) == "file" and toks[i + 1] then
				add_file(toks[i + 1])
				if lower(toks[i + 1]) == lower(mapfile) then loaded_map = true end
			end
		end
	end
	if not loaded_map and file.Exists(mapfile, "GAME") then add_file(mapfile) end
end
local function ss_index(name)
	if not SS_INDEX then ss_build() end
	return SS_INDEX[lower(tostring(name or ""))]
end
local SOUNDSCAPES = setmetatable({}, { __mode = "k" })
local PLAYER_SS = setmetatable({}, { __mode = "k" })
local TRIGGER_SS = setmetatable({}, { __mode = "k" })
local function ss_write(p, e, s)
	local idx = s.ssindex
	if idx == nil then return end
	local pi = IDX[p]
	E.setint(pi, "prop:m_audio.soundscapeIndex", idx)
	E.setint(pi, "handle:m_audio.ent", IDX[e])
	local bits = 0
	for n = 0, 7 do
		local pn = s.lkv["position" .. n]
		local pe = pn and pn ~= "" and find_by_name(pn)[1]
		if isvalid(pe) then
			local v = pe:GetPos()
			E.setvec(pi, "prop:m_audio.localSound[" .. n .. "]", v.x, v.y, v.z)
			bits = bor(bits, 2 ^ n)
		end
	end
	E.setint(pi, "prop:m_audio.localBits", bits)
	if PLAYER_SS[p] ~= e then PLAYER_SS[p] = e fire(e, "OnPlay", p) end
end
local SS = { input = {}, brushphys = false }
SS.init = function(e, s, kv)
	s.radius = kn(kv, "radius", 128)
	s.enabled = not kb(kv, "startdisabled", false)
	local name = kv.soundscape
	if CLASSES[e] == "env_soundscape_proxy" then
		local main = find_by_name(kv.mainsoundscapename or "")[1]
		local ms = main and STATE[main]
		name = ms and ms.lkv and ms.lkv.soundscape or name
		s.proxy_main = main
	end
	s.ssindex = ss_index(name)
	if CLASSES[e] ~= "env_soundscape_triggerable" then SOUNDSCAPES[e] = true end
end
SS.activate = function(e, s, kv)
	if CLASSES[e] == "env_soundscape_proxy" and not s.ssindex then
		local main = find_by_name(kv.mainsoundscapename or "")[1]
		local ms = main and STATE[main]
		if ms then s.ssindex = ms.ssindex if ms.lkv then for n = 0, 7 do s.lkv["position" .. n] = s.lkv["position" .. n] or ms.lkv["position" .. n] end end end
	end
end
SS.input.enable = function(e, s) s.enabled = true end
SS.input.disable = function(e, s) s.enabled = false end
SS.input.toggleenabled = function(e, s) s.enabled = not s.enabled end
MC.env_soundscape = SS
MC.env_soundscape_proxy = SS
MC.env_soundscape_triggerable = SS
function __lemni_soundscape_trigger(p, name, on)
	local e = find_by_name(name or "")[1]
	if not isvalid(e) then return end
	if on then TRIGGER_SS[p] = e local s = STATE[e] if s then ss_write(p, e, s) end
	elseif TRIGGER_SS[p] == e then TRIGGER_SS[p] = nil end
end
local function ss_update(t)
	for _, p in ipairs(player.GetAll()) do
		local trig = TRIGGER_SS[p]
		if isvalid(trig) then goto nextp end
		do
		local ear = p:EyePos()
		local cur = PLAYER_SS[p]
		local cur_ok, cur_dist = false, 0
		if isvalid(cur) and SOUNDSCAPES[cur] then
			local cs = STATE[cur]
			if cs and cs.enabled then
				cur_dist = ear:Distance(cur:GetPos())
				if cs.radius == -1 or cs.radius > cur_dist then
					local tr = util.TraceLine({ start = cur:GetPos(), endpos = ear, mask = 16395 + 48, filter = p })
					cur_ok = tr.Fraction >= 1 and not tr.StartSolid
				end
			end
		end
		local best, bestd = nil, nil
		for e in pairs(SOUNDSCAPES) do
			local s = STATE[e]
			if e ~= cur and isvalid(e) and s and s.enabled and s.ssindex then
				local d = ear:Distance(e:GetPos())
				if (s.radius == -1 or s.radius > d) and (not cur_ok or d < cur_dist) and (not bestd or d < bestd) then
					local tr = util.TraceLine({ start = e:GetPos(), endpos = ear, mask = 16395 + 48, filter = p })
					if tr.Fraction >= 1 and not tr.StartSolid then best, bestd = e, d end
				end
			end
		end
		if best then ss_write(p, best, STATE[best]) end
		end
		::nextp::
	end
end

local MESSAGE = { input = {}, brushphys = false }
MESSAGE.input.showmessage = function(e, s, p, act)
	local msg = s.lkv.message or ""
	local target = nil
	if not hasf(s, 2) and isvalid(act) and act:IsPlayer() then target = act:EntIndex() end
	send_um(UM_HUDTEXT, target, function(w) w.string(msg) end)
	local snd = s.lkv.messagesound
	if snd and snd ~= "" then
		local pos = e:GetPos()
		E.sound({ name = snd, entity = e:EntIndex(), origin = { pos.x, pos.y, pos.z }, level = floor(kn(s.lkv, "messageattenuation", 0)) == 0 and 75 or 0, pitch = 100, volume = math.Clamp(kn(s.lkv, "messagevolume", 10) / 10, 0, 1), channel = 0, flags = 0, dsp = 0 })
	end
	fire(e, "OnShowMessage", act)
	if hasf(s, 1) then timer.Simple(0, function() if isvalid(e) then e:Remove() end end) end
end
MC.env_message = MESSAGE

local GTEXT = { input = {}, brushphys = false }
local function gtext_params(s)
	local kv = s.lkv
	local function c4(str)
		local t = {}
		for x in tostring(str or ""):gmatch("%S+") do t[#t + 1] = floor(tonumber(x) or 0) end
		return t[1] or 0, t[2] or 0, t[3] or 0, t[4] or 0
	end
	local r1, g1, b1, a1 = c4(kv.color or "100 100 100")
	local r2, g2, b2, a2 = c4(kv.color2 or "240 110 0")
	return { channel = floor(kn(kv, "channel", 1)), x = kn(kv, "x", -1), y = kn(kv, "y", -1), r1 = r1, g1 = g1, b1 = b1, a1 = a1, r2 = r2, g2 = g2, b2 = b2, a2 = a2, effect = floor(kn(kv, "effect", 0)), fadein = kn(kv, "fadein", 1.5), fadeout = kn(kv, "fadeout", 0.5), hold = kn(kv, "holdtime", 1.2), fxtime = kn(kv, "fxtime", 0.25) }
end
GTEXT.input.display = function(e, s, p, act)
	local msg = (s.text or s.lkv.message or ""):gsub("\\n", "\n")
	local params = gtext_params(s)
	if hasf(s, 1) then hud_message(nil, params, msg)
	elseif isvalid(act) and act:IsPlayer() then hud_message(act:EntIndex(), params, msg) end
end
GTEXT.input.settext = function(e, s, p) s.text = p end
GTEXT.input.settextcolor = function(e, s, p) s.lkv.color = p end
GTEXT.input.settextcolor2 = function(e, s, p) s.lkv.color2 = p end
MC.game_text = GTEXT

local FADE = { input = {}, brushphys = false }
FADE.input.fade = function(e, s, p, act)
	local flags = hasf(s, 1) and 1 or 2
	if hasf(s, 2) then flags = bor(flags, 4) end
	if hasf(s, 8) then flags = bor(flags, 8) end
	local r, g, b = cparse(s.lkv.rendercolor or "0 0 0")
	local a = kn(s.lkv, "renderamt", 255)
	local dur, hold = kn(s.lkv, "duration", 2), kn(s.lkv, "holdtime", 0)
	if hasf(s, 4) then
		if isvalid(act) and act:IsPlayer() then screen_fade(act:EntIndex(), r, g, b, a, dur, hold, flags) end
	else
		screen_fade(nil, r, g, b, a, dur, hold, flags)
	end
	fire(e, "OnBeginFade", act)
end
FADE.input.alpha = function(e, s, p) s.lkv.renderamt = p end
FADE.input.color = function(e, s, p) s.lkv.rendercolor = p end
MC.env_fade = FADE

local SHAKE = { input = {}, brushphys = false }
local function shake(e, s, cmd)
	local kv = s.lkv
	local radius = hasf(s, 1) and 0 or kn(kv, "radius", 500)
	screen_shake(e:GetPos(), s.amp or kn(kv, "amplitude", 4), s.freq or kn(kv, "frequency", 2.5), kn(kv, "duration", 1), radius, cmd, hasf(s, 4))
	if cmd == 0 and hasf(s, 8) then
		for _, o in ipairs(ents.FindInSphere(e:GetPos(), radius > 0 and radius or 1024)) do
			local ph = o:GetPhysicsObject()
			if IsValid(ph) and o:GetMoveType() == MOVETYPE_VPHYSICS then ph:ApplyForceCenter(VectorRand() * ph:GetMass() * (s.amp or kn(kv, "amplitude", 4)) * 10) end
		end
	end
	if cmd == 0 and hasf(s, 16) then local d = EffectData() d:SetOrigin(e:GetPos()) d:SetRadius(radius) d:SetMagnitude(s.amp or kn(kv, "amplitude", 4)) util.Effect("ShakeRopes", d) end
end
SHAKE.input.startshake = function(e, s) shake(e, s, 0) end
SHAKE.input.stopshake = function(e, s) shake(e, s, 1) end
SHAKE.input.amplitude = function(e, s, p) s.amp = tonumber(p) or 0 shake(e, s, 2) end
SHAKE.input.frequency = function(e, s, p) s.freq = tonumber(p) or 0 shake(e, s, 3) end
MC.env_shake = SHAKE

local SPARK = { input = {}, brushphys = false }
local function spark_once(e, s)
	local d = EffectData()
	d:SetOrigin(e:GetPos())
	d:SetNormal(e:GetAngles():Forward())
	d:SetMagnitude(kn(s.lkv, "magnitude", 1))
	d:SetRadius(kn(s.lkv, "traillength", 1))
	util.Effect("Sparks", d)
	if not hasf(s, 256) then esound(e, "DoSpark") end
	fire(e, "OnSpark", nil)
end
SPARK.init = function(e, s) s.on = hasf(s, 64) if s.on then set_think(e, s, now() + 0.1) end end
SPARK.think = function(e, s) if not s.on then return end spark_once(e, s) set_think(e, s, now() + math.Rand(0.1, max(kn(s.lkv, "maxdelay", 0), 0.1))) end
SPARK.input.startspark = function(e, s) s.on = true set_think(e, s, now()) end
SPARK.input.stopspark = function(e, s) s.on = false end
SPARK.input.togglespark = function(e, s) if s.on then s.on = false else SPARK.input.startspark(e, s) end end
SPARK.input.sparkonce = function(e, s) spark_once(e, s) end
MC.env_spark = SPARK

local EXPL = { input = {}, brushphys = false }
EXPL.input.explode = function(e, s, p, act)
	local mag = kn(s.lkv, "imagnitude", 100)
	local radius = kn(s.lkv, "iradiusoverride", 0)
	if radius <= 0 then radius = mag * 2.5 end
	local pos = e:GetPos()
	if not hasf(s, 4) then
		local d = EffectData()
		d:SetOrigin(pos)
		d:SetMagnitude(mag)
		d:SetScale(mag / 100)
		d:SetRadius(radius)
		util.Effect("Explosion", d)
	end
	if not hasf(s, 1) and mag > 0 then
		local owner = s.lkv.ignoredentity and find_by_name(s.lkv.ignoredentity)[1]
		util.BlastDamage(e, isvalid(act) and act or e, pos, radius, mag)
	end
	if not hasf(s, 16) then util.Decal("Scorch", pos + Vector(0, 0, 8), pos - Vector(0, 0, 32)) end
	if not hasf(s, 2) then timer.Simple(0.3, function() if isvalid(e) then e:Remove() end end) end
end
MC.env_explosion = EXPL

MC.env_physexplosion = { brushphys = false, input = { explode = function(e, s, p, act)
	local mag = kn(s.lkv, "magnitude", 100)
	local radius = kn(s.lkv, "radius", 0)
	if radius <= 0 then radius = mag * 2.5 end
	local pos = e:GetPos()
	for _, o in ipairs(ents.FindInSphere(pos, radius)) do
		local d = o:WorldSpaceCenter() - pos
		local dist = d:Length()
		local scale = 1 - dist / radius
		if scale > 0 then
			if o:IsPlayer() and hasf(s, 2) then o:SetVelocity(o:GetVelocity() + d:GetNormalized() * mag * scale)
			elseif o:GetMoveType() == MOVETYPE_VPHYSICS then local ph = o:GetPhysicsObject() if IsValid(ph) then ph:ApplyForceCenter(d:GetNormalized() * mag * scale * 100) ph:Wake() end end
		end
	end
	fire(e, "OnPushedPlayer", act)
end } }

local function particle_index(name)
	if not name or name == "" then return 0 end
	if E.setstr(0, "precache_particle", name) then return E.get(0, "lastprecache") or 0 end
	return 0
end

local FIRE = { input = {}, brushphys = false }
local function fire_effect_name(s)
	local size = kn(s.lkv, "firesize", 64)
	local n = "env_fire_large"
	if size <= 32 then n = "env_fire_tiny" elseif size <= 64 then n = "env_fire_small" elseif size <= 128 then n = "env_fire_medium" end
	if not hasf(s, 2) then n = n .. "_smoke" end
	return n
end
local function fire_start(e, s)
	if s.burning then return end
	s.burning = true
	s.until_t = hasf(s, 1) and nil or (now() + kn(s.lkv, "health", 30))
	local ps = ents.Create("info_particle_system")
	if isvalid(ps) then
		ps:SetPos(e:GetPos())
		ps:SetKeyValue("effect_name", fire_effect_name(s))
		ps:SetKeyValue("start_active", "1")
		ps:Spawn()
		ps:Activate()
		s.ps = ps
	end
	esound(e, "Fire.Plasma")
	set_think(e, s, now() + 0.2)
end
local function fire_stop(e, s)
	if not s.burning then return end
	s.burning = false
	if isvalid(s.ps) then s.ps:Remove() end
	s.ps = nil
	estop(e, "Fire.Plasma")
	fire(e, "OnExtinguished", nil)
	if hasf(s, 128) then timer.Simple(0, function() if isvalid(e) then e:Remove() end end) end
end
FIRE.init = function(e, s)
	local mn, mx = e:OBBMins(), e:OBBMaxs()
	if mn == mx then e:SetCollisionBounds(Vector(-8, -8, 0), Vector(8, 8, 8)) end
	if hasf(s, 4) then set_think(e, s, now() + 0.1) s.autostart = true end
end
FIRE.think = function(e, s, t)
	if s.autostart then s.autostart = nil fire_start(e, s) return end
	if not s.burning then return end
	if s.until_t and t >= s.until_t then fire_stop(e, s) return end
	local size = kn(s.lkv, "firesize", 64)
	local dmg = kn(s.lkv, "damagescale", 1) * 4 * 0.2
	for _, o in ipairs(ents.FindInSphere(e:GetPos() + Vector(0, 0, size * 0.5), size * 0.5)) do
		if (o:IsPlayer() and o:Alive()) or o:IsNPC() then hurt(o, dmg, DMG_BURN, e, e) end
	end
	set_think(e, s, t + 0.2)
end
FIRE.input.startfire = function(e, s) fire_start(e, s) end
FIRE.input.extinguish = function(e, s) fire_stop(e, s) end
FIRE.input.extinguishtemporary = function(e, s) fire_stop(e, s) end
FIRE.remove = function(e, s) if isvalid(s.ps) then s.ps:Remove() end end
MC.env_fire = FIRE

local WIND_KV = { minwind = { "m_iMinWind", true }, maxwind = { "m_iMaxWind", true }, mingust = { "m_iMinGust", true }, maxgust = { "m_iMaxGust", true }, mingustdelay = { "m_flMinGustDelay" }, maxgustdelay = { "m_flMaxGustDelay" }, gustduration = { "m_flGustDuration" }, gustdirchange = { "m_iGustDirChange", true } }
local function wind_kv(e, k, v)
	local m = WIND_KV[k]
	if not m then return end
	local n = tonumber(v) or 0
	if m[2] then setprop(e, m[1], floor(n)) else setfloat(e, m[1], n) end
end
local WIND = { input = {}, brushphys = false }
WIND.init = function(e, s, kv)
	for k, m in pairs(WIND_KV) do wind_kv(e, k, kv[k] or (k == "mingustdelay" and "10") or (k == "maxgustdelay" and "20") or (k == "gustduration" and "5") or "0") end
	local yaw = e:GetAngles().y % 360
	setprop(e, "m_iInitialWindDir", floor(yaw))
	setfloat(e, "m_flInitialWindSpeed", 0)
	setprop(e, "m_iWindSeed", 0)
	addfx(e, EF_NODRAW)
	setfloat(e, "m_flStartTime", engine.TickInterval and engine.TickInterval() or 0.015)
	setprop(e, "m_nSolidType", 0)
end
WIND.keyvalue = function(e, s, k, v) wind_kv(e, k, v) end
MC.env_wind = WIND

local PSYS = { input = {}, brushphys = false }
PSYS.init = function(e, s, kv)
	local idx = particle_index(kv.effect_name)
	setprop(e, "m_iEffectIndex", idx)
	s.active = kb(kv, "start_active", false)
	setprop(e, "m_bActive", s.active and 1 or 0)
	setfloat(e, "m_flStartTime", now())
	setprop(e, "m_bWeatherEffect", kb(kv, "flag_as_weather", false) and 1 or 0)
	setprop(e, "m_nSolidType", 0)
end
PSYS.activate = function(e, s, kv)
	local i = IDX[e]
	for n = 1, 63 do
		local cp = kv["cpoint" .. n]
		if cp and cp ~= "" then
			local t = find_by_name(cp)[1]
			if isvalid(t) then E.setint(i, format("handle:m_hControlPointEnts.%03d", n - 1), IDX[t]) end
		end
	end
end
PSYS.input.start = function(e, s) s.active = true setprop(e, "m_bActive", 1) setfloat(e, "m_flStartTime", now()) end
PSYS.input.stop = function(e, s) s.active = false setprop(e, "m_bActive", 0) end
PSYS.input.stopplayendcap = PSYS.input.stop
PSYS.input.destroyimmediately = function(e, s) e:Remove() end
MC.info_particle_system = PSYS

local LIGHT = { input = {}, brushphys = false }
local function light_apply(s)
	if s.style >= 32 then E.setstr(0, "lightstyle", s.style .. " " .. (s.off and "a" or s.pattern)) end
end
LIGHT.init = function(e, s, kv)
	s.style = floor(kn(kv, "style", -1))
	s.pattern = ks(kv, "pattern", "m")
	s.off = hasf(s, 1)
	if e:GetName() ~= "" then light_apply(s) end
end
LIGHT.input.turnon = function(e, s) s.off = false light_apply(s) end
LIGHT.input.turnoff = function(e, s) s.off = true light_apply(s) end
LIGHT.input.toggle = function(e, s) s.off = not s.off light_apply(s) end
LIGHT.input.setpattern = function(e, s, p) s.pattern = p ~= "" and p or "m" s.off = false light_apply(s) end
LIGHT.input.fadetopattern = LIGHT.input.setpattern
MC.light = LIGHT
MC.light_spot = LIGHT
MC.light_dynamic_style = LIGHT

M.ambient_new_players = ambient_new_players
M.ss_update = ss_update
M.send_um = send_um
