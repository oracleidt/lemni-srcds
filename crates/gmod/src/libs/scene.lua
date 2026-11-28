local I = __lemni_int
local IDX, E, state, wrap, CLASSES, STATE, TABLES, SCRIPTED = I.IDX, I.E, I.state, I.wrap, I.CLASSES, I.STATE, I.TABLES, I.SCRIPTED
local metas = __lemni_metas
local EntityMeta, NPCMeta = metas.Entity, metas.NPC
local SCN = __lemni_scene
local LAY = __lemni_layers
local minfo = __lemni_model_info
local floor, abs, min, max = math.floor, math.abs, math.min, math.max
local lower = string.lower

local CHAN_VOICE = 2
local SNDLVL_TALKING = 80
local SND_IGNORE_PHONEMES = 256
local SND_STOP = 4
local REQUEST_DEFERRED = -2
local SCENE_ACTION_UNKNOWN, SCENE_ACTION_CANCEL, SCENE_ACTION_RESUME = 0, 1, 2
local TRANSMIT_ALWAYS, TRANSMIT_NEVER = 0, 1

local SCENES = {}
local ORDER = {}
local ACTORS = {}

local function valid(e) return e ~= nil and e ~= NULL and IsValid(e) end
local function ftime() return engine.TickInterval and engine.TickInterval() or 0.015 end
local function cv(name, def) local c = GetConVar and GetConVar(name) return c and c:GetFloat() or def end

local CVARS_MADE = false
local function make_cvars()
	if CVARS_MADE or not CreateConVar or not GetConVar then return end
	CVARS_MADE = true
	if not GetConVar("scene_clientflex") then CreateConVar("scene_clientflex", "1", 0, "Do client side flex animation.") end
	if not GetConVar("scene_print") then CreateConVar("scene_print", "0", 0, "When playing back a scene, print timing and event info to console.") end
end

local function sprint(s, fmt, ...)
	if cv("scene_print", 0) ~= 0 then print(string.format("%s : %8.2f:  " .. fmt, s.file, s.time, ...)) end
end

local function is_flex(e)
	if not valid(e) then return false end
	if e:IsNPC() or e:IsPlayer() or (e.IsNextBot and e:IsNextBot()) then return true end
	local i = IDX[e]
	return i and E.get(i, "prop:m_blinktoggle") ~= nil
end

local function gender_of(e)
	local m = lower(e and e.GetModel and e:GetModel() or "")
	local base = m:match("([^/\\]+)%.mdl$") or m
	if __lemni_global_actor_gender then
		local g = __lemni_global_actor_gender(base)
		if g then return g end
	end
	if base:find("^female") then return "female" end
	if base:find("^male") then return "male" end
	return nil
end
__lemni_gender_of = gender_of

local function gender_expand(e, s)
	if not s:find("$gender", 1, true) then return s end
	local g = gender_of(e)
	if not g then return s end
	return (s:gsub("%$gender", g))
end
__lemni_gender_expand = gender_expand

local function actor_state(e)
	local a = ACTORS[e]
	if not a then
		a = { events = {}, scenes = {}, flex = {}, update_prio = false, permit_until = 0 }
		ACTORS[e] = a
	end
	return a
end

local function npc_st(e)
	local api = __lemni_npc_api
	return api and api.st(e) or nil
end

local function is_moving(e)
	local st = npc_st(e)
	if st then return st.moving == true end
	local v = e:GetVelocity()
	return v and v:Length2D() > 1 or false
end

local function scene_priority(a, sc)
	local p = 0
	for _, s in ipairs(a.scenes) do
		if s == sc then break end
		p = p + (s.info.numchannels or 0)
	end
	return p
end

local function start_choreo(e, sc)
	local a = actor_state(e)
	for _, s in ipairs(a.scenes) do if s == sc then return end end
	a.scenes[#a.scenes + 1] = sc
	a.update_prio = true
end

local function remove_choreo(e, sc, canceled)
	local a = ACTORS[e]
	if not a then return end
	for k = #a.scenes, 1, -1 do if a.scenes[k] == sc then table.remove(a.scenes, k) end end
	a.update_prio = true
	if canceled then
		local st = npc_st(e)
		if st then st.scene_until = nil end
	end
end

local function clear_event(e, info, fast, canceled)
	local ev = info.ev
	local t = ev.type
	if t == "gesture" or t == "sequence" then
		if info.layer and info.layer >= 0 then
			if fast then LAY.fast_remove(e, info.layer)
			elseif t == "gesture" then LAY.remove(e, info.layer, canceled and 0.5 or 0.1, 0)
			else LAY.remove(e, info.layer, 0.3, 0) end
		end
	elseif t == "moveto" then
		local st = npc_st(e)
		if st and st.moving and (canceled or (ev.distance or 0) > 0) then
			local api = __lemni_npc_api
			if api and api.stop_move then api.stop_move(st) end
		end
	elseif t == "speak" then
		if canceled then
			e:StopSound(ev.param)
			if __lemni_speech_force_not_speaking then __lemni_speech_force_not_speaking(e) end
		end
	end
	return true
end

local function clear_scene_events(e, sc, canceled)
	local a = ACTORS[e]
	if not a then return end
	for k = #a.events, 1, -1 do
		local info = a.events[k]
		if not sc or info.sc == sc then
			clear_event(e, info, false, canceled)
			table.remove(a.events, k)
		end
	end
end

local function enter_scene_sequence(e, sc, ev, restart)
	local st = npc_st(e)
	if not st then return e:IsPlayer() end
	if st.dead then return false end
	local dur = min(2.0, min((ev.hasend and ev["end"] or ev.start) - sc.time + 2.0, sc.info.duration - sc.time + 0.2))
	if st.scene_until and st.scene_until > CurTime() then
		st.scene_until = max(st.scene_until, CurTime() + dur)
		return true
	end
	if st.npcstate == 4 and st.scripted_nointerrupt then return false end
	local api = __lemni_npc_api
	if api and api.stop_move and st.moving then api.stop_move(st) end
	st.scene_until = CurTime() + dur
	return true
end

local function lookup_seq(e, name)
	local seq = e:LookupSequence(name)
	if seq == nil then return -1 end
	return seq
end

local function seq_flags_looping(e, seq)
	local m = minfo(e:GetModel() or "")
	local s = m and m.sequences[seq + 1]
	return s ~= nil and s.looping == true, s
end

local function handle_start_sequence(e, a, info)
	local sc, ev = info.sc, info.ev
	info.seq = lookup_seq(e, ev.param)
	info.layer = -1
	if info.seq < 0 then return false end
	if not enter_scene_sequence(e, sc, ev) and not ev.playoverscript then return false end
	info.priority = ev.channel
	info.layer = LAY.add(e, info.seq, info.priority + scene_priority(a, sc))
	local l = LAY.get(e, info.layer)
	if l then
		l.weight = 0
		local looping, si = seq_flags_looping(e, info.seq)
		if not looping then
			local dur = LAY.seq_duration(e, info.seq)
			local c = (sc.time - ev.start) / dur
			c = c - math.modf(c)
			l.cycle = c
			l.prevcycle = c
			l.lastcheck = 0
			l.rate = 0
		else
			l.rate = 1
		end
		LAY.sync(e)
	end
	info.weight = is_moving(e) and 0 or 1
	return true
end

local function seq_keyvalues(e, seq)
	local m = minfo(e:GetModel() or "")
	local s = m and m.sequences[seq + 1]
	if not s or not s.keyvalues or s.keyvalues == "" then return nil end
	if s.__kv == nil then s.__kv = util.KeyValuesToTable("\"x\" { " .. s.keyvalues .. " }") or false end
	return s.__kv or nil
end

local function handle_start_gesture(e, a, info)
	local sc, ev = info.sc, info.ev
	info.seq = lookup_seq(e, ev.param)
	info.layer = -1
	if info.seq < 0 then return false end
	info.isgesture = false
	local kv = seq_keyvalues(e, info.seq)
	local fp = kv and kv.faceposer
	if fp then
		info.isgesture = lower(tostring(fp.type or "")) == "gesture"
	end
	info.weight = (not info.isgesture and is_moving(e)) and 0 or 1
	info.priority = ev.channel
	info.layer = LAY.add(e, info.seq, info.priority + scene_priority(a, sc))
	local l = LAY.get(e, info.layer)
	if l then
		local dur = ev.duration
		if dur > 0 then l.rate = LAY.seq_duration(e, info.seq) / dur end
		l.weight = 0
		l.looping = false
		local evc = dur > 0 and (sc.time - ev.start) / dur or 0
		l.cycle = math.Clamp(SCN.gesture_cycle(sc.info.id, info.idx, evc), 0, 1)
		l.prevcycle = 0
		l.lastcheck = 0
		l.rate = 0
		LAY.sync(e)
	end
	return true
end

local function add_scene_event(e, sc, idx, target)
	local ev = sc.info.events[idx]
	if not ev or ev.actor == 0 then return end
	local a = actor_state(e)
	local info = { sc = sc, idx = idx, ev = ev, target = target, started = false, layer = -1 }
	local t = ev.type
	local ok = false
	if t == "sequence" or t == "gesture" then
		info.seq = lookup_seq(e, ev.param)
		ok = info.seq >= 0
		info.layer = REQUEST_DEFERRED
	elseif t == "face" then
		if valid(target) then
			local st = npc_st(e)
			ok = not (st and st.invehicle)
			info.moving = false
		end
	elseif t == "moveto" then
		local st = npc_st(e)
		if valid(target) and st then
			info.moving = false
			info.arrived = false
			enter_scene_sequence(e, sc, ev, true)
			local api = __lemni_npc_api
			if st.moving and api and api.stop_move then api.stop_move(st) end
			ok = true
		end
	elseif t == "lookat" then
		ok = true
	elseif t == "flexanimation" then
		info.blendweight = 0
		ok = true
	elseif t == "speak" or t == "expression" then
		ok = true
	end
	if ok then a.events[#a.events + 1] = info end
end

local function remove_scene_event(e, sc, idx, fast)
	local a = ACTORS[e]
	if not a then return end
	for k = #a.events, 1, -1 do
		local info = a.events[k]
		if info.sc == sc and info.idx == idx then
			clear_event(e, info, fast, false)
			table.remove(a.events, k)
		end
	end
end

local function check_event_completion(e, sc, idx, now)
	local a = ACTORS[e]
	if not a then return true end
	for _, info in ipairs(a.events) do
		if info.sc == sc and info.idx == idx then
			if info.ev.type == "moveto" then
				local st = npc_st(e)
				if st then
					if st.moving then
						local preload = info.ev["end"] - sc.time
						if preload < 0 then return false end
						local t = st.goal and st.goal:Distance(e:GetPos()) / max(1, (st.run and 200 or 75)) or 0
						return t > 0 and t <= preload
					elseif info.arrived then return true
					elseif info.started and not (st.scene_until and st.scene_until > now) then return true end
					return false
				end
			end
			return true
		end
	end
	return true
end

local SERVER_FLEX = { body_rightleft = true, chest_rightleft = true, head_forwardback = true, head_rightleft = true, head_updown = true, head_tilt = true, gesture_updown = true, gesture_rightleft = true }

local function flex_index(e, name)
	local m = minfo(e:GetModel() or "")
	if not m or not m.flex then return nil end
	if not m.__flexidx then
		m.__flexidx = {}
		for i, f in ipairs(m.flex) do m.__flexidx[lower(f.name)] = i - 1 end
	end
	return m.__flexidx[lower(name)]
end

local function set_flex(e, a, idx, v)
	a.flex[idx] = v
	if cv("scene_clientflex", 1) == 0 then
		local i = IDX[e]
		local m = minfo(e:GetModel() or "")
		local f = m and m.flex and m.flex[idx + 1]
		local n = v
		if f and f["end"] ~= f.start then n = math.Clamp((v - f.start) / (f["end"] - f.start), 0, 1) end
		if i and idx < 96 then E.setnum(i, string.format("prop:m_flexWeight.%03d", idx), n) end
	end
end

local function process_flex(e, a, info)
	local sc, ev = info.sc, info.ev
	if not ev.tracks then return true end
	local weight = SCN.intensity(sc.info.id, info.idx, sc.time)
	local client = cv("scene_clientflex", 1) ~= 0
	for k, tr in ipairs(ev.tracks) do
		if tr.active and (not client or SERVER_FLEX[lower(tr.name)]) then
			if tr.combo then
				for side = 0, 1 do
					local fi = flex_index(e, (side == 0 and "right_" or "left_") .. tr.name)
					if fi then
						local v = SCN.track(sc.info.id, info.idx, k, sc.time, side)
						local orig = a.flex[fi] or 0
						set_flex(e, a, fi, orig * (1 - weight) + v * weight)
					end
				end
			else
				local fi = flex_index(e, tr.name)
				if fi then
					local v = SCN.track(sc.info.id, info.idx, k, sc.time, 0)
					local orig = a.flex[fi] or 0
					set_flex(e, a, fi, orig * (1 - weight) + v * weight)
				end
			end
		end
	end
	info.started = true
	return true
end

local function process_gesture(e, a, info)
	local sc, ev = info.sc, info.ev
	if info.layer == REQUEST_DEFERRED then handle_start_gesture(e, a, info) end
	if info.layer >= 0 then
		local l = LAY.get(e, info.layer)
		if not l then return true end
		local dur = ev.duration
		local evc = dur > 0 and (sc.time - ev.start) / dur or 0
		local c = SCN.gesture_cycle(sc.info.id, info.idx, evc)
		if not l.looping then c = math.Clamp(c, 0, 1) end
		l.cycle = c
		l.lastaccess = CurTime()
		local w = SCN.intensity(sc.info.id, info.idx, sc.time)
		if not info.isgesture then
			if is_moving(e) then info.weight = max(info.weight - 0.2, 0) else info.weight = min(info.weight + 0.2, 1) end
		end
		local spline = 3 * info.weight * info.weight - 2 * info.weight * info.weight * info.weight
		l.weight = math.Clamp(w * spline, 0, 1)
		if a.update_prio then LAY.set_priority(e, info.layer, info.priority + scene_priority(a, sc)) end
		LAY.sync(e)
	end
	return true
end

local function process_sequence(e, a, info)
	local sc, ev = info.sc, info.ev
	local newly = false
	if info.layer == REQUEST_DEFERRED then
		if not handle_start_sequence(e, a, info) then return false end
		newly = true
	end
	if info.layer >= 0 then
		local l = LAY.get(e, info.layer)
		if not l then return true end
		local w = SCN.intensity(sc.info.id, info.idx, sc.time)
		if newly then w = 0 end
		local st = npc_st(e)
		local fade = is_moving(e)
		if st and not (st.scene_until and st.scene_until > CurTime()) then fade = true end
		if fade then info.weight = max(info.weight - 0.2, 0) else info.weight = min(info.weight + 0.2, 1) end
		local spline = 3 * info.weight * info.weight - 2 * info.weight * info.weight * info.weight
		l.weight = math.Clamp(w * spline, 0, 1)
		local looping = seq_flags_looping(e, info.seq)
		if not looping then
			local dur = LAY.seq_duration(e, info.seq)
			l.cycle = math.Clamp((sc.time - ev.start) / dur, 0, 1)
		end
		l.lastaccess = CurTime()
		if st then st.scene_until = max(st.scene_until or 0, CurTime() + 0.2) end
		if a.update_prio then LAY.set_priority(e, info.layer, info.priority + scene_priority(a, sc)) end
		LAY.sync(e)
	end
	return true
end

local function process_face(e, a, info)
	local sc, ev = info.sc, info.ev
	if not valid(info.target) then return false end
	if not enter_scene_sequence(e, sc, ev, true) then return false end
	if not info.started then info.initialyaw = e:GetAngles().y end
	if info.target == e then return true end
	local st = npc_st(e)
	if not st then return false end
	local mv = st.moving == true
	if info.moving ~= mv then info.initialyaw = e:GetAngles().y end
	info.moving = mv
	local intensity = SCN.intensity(sc.info.id, info.idx, sc.time)
	local tp = info.target.EyePos and info.target:EyePos() or info.target:GetPos()
	local pos = e:GetPos()
	local goal = math.deg(math.atan2(tp.y - pos.y, tp.x - pos.x))
	if mv then
		st.facing_target = info.target
		st.facing_until = CurTime() + 0.2
	else
		local diff = math.NormalizeAngle(goal - info.initialyaw)
		st.ideal_yaw = math.NormalizeAngle(info.initialyaw + diff * intensity)
	end
	return true
end

local function process_lookat(e, a, info)
	local sc, ev = info.sc, info.ev
	local st = npc_st(e)
	if st and valid(info.target) then
		local intensity = SCN.intensity(sc.info.id, info.idx, sc.time)
		local d = sc.time - ev.start
		local mx = d < 0.3 and (3 * (d / 0.3) ^ 2 - 2 * (d / 0.3) ^ 3) or 1
		intensity = math.Clamp(intensity, 0, mx)
		st.scene_look = info.target
		st.scene_look_until = CurTime() + 0.1
		st.scene_look_weight = intensity
		if intensity > 0 then st.lookat = info.target end
	end
	return true
end

local function move_activity(e, ev)
	local p2 = ev.param2 or ""
	if p2 == "" then return "walk" end
	local act = p2:match("^(%S+)") or p2
	local la = lower(act)
	if la == "walk" then return "walk" elseif la == "run" then return "run" elseif la == "crouchwalk" then return "crouchwalk" end
	return act
end

local function process_moveto(e, a, info)
	local sc, ev = info.sc, info.ev
	if not valid(info.target) then return false end
	local st = npc_st(e)
	if not st then return false end
	if not enter_scene_sequence(e, sc, ev, true) then return false end
	local api = __lemni_npc_api
	local tpos = info.target:GetPos()
	local dist = ev.distance or 0
	local d = tpos:Distance(e:GetPos())
	if not info.started then
		info.started = true
		if d <= max(dist, 24) and (dist > 0 or not ev.forceshort) then
			info.arrived = true
		elseif api and api.move_to then
			local act = move_activity(e, ev)
			api.move_to(st, tpos, act == "run", max(dist, 24))
			info.moving = true
		end
	elseif info.moving then
		if not st.moving then
			info.moving = false
			info.arrived = true
		elseif dist > 0 and d <= dist then
			if api and api.stop_move then api.stop_move(st) end
			info.moving = false
			info.arrived = true
		end
	end
	return true
end

local function process_actor(e, a)
	for k = 1, #a.events do
		local info = a.events[k]
		if info then
			local t = info.ev.type
			local ok = true
			if t == "flexanimation" then ok = process_flex(e, a, info)
			elseif t == "gesture" then ok = process_gesture(e, a, info)
			elseif t == "sequence" then ok = process_sequence(e, a, info)
			elseif t == "face" then ok = process_face(e, a, info)
			elseif t == "lookat" then ok = process_lookat(e, a, info)
			elseif t == "moveto" then ok = process_moveto(e, a, info) end
			if ok then info.started = true end
		end
	end
	a.update_prio = false
	for fi, v in pairs(a.flex) do
		local nv = v * 0.95
		if abs(nv) < 1e-4 then nv = 0 end
		if nv ~= v then set_flex(e, a, fi, nv) end
	end
end

local function nearest_player(pos)
	local best, bd
	for _, p in ipairs(player.GetAll()) do
		if p:Alive() then
			local d = p:GetPos():DistToSqr(pos)
			if not bd or d < bd then best, bd = p, d end
		end
	end
	return best
end

local function find_by_name(name)
	local api = __lemni_mapapi
	if api and api.find_by_name then
		local r = api.find_by_name(name)
		if type(r) == "table" then return r[1] end
		return r
	end
	for _, x in ipairs(ents.GetAll()) do if x:GetName() == name then return x end end
	return nil
end

local function find_named_entity(sc, name, actor)
	local ln = lower(name or "")
	if ln == "" then return nil end
	if ln == "!activator" then return valid(sc.activator) and sc.activator or nil end
	local owner = sc.owner
	if ln == "!self" or ln == "!target0" then
		if valid(actor) then return actor end
		if valid(owner) then return owner end
		return nil
	end
	local n = ln:match("^!target(%d)$")
	if n then
		local t = sc.targets and sc.targets[tonumber(n)]
		if valid(t) then return t end
		local tn = sc.kv and sc.kv["target" .. n]
		if tn and tn ~= "" then return find_by_name(tn) end
		return nil
	end
	local src = valid(actor) and actor or owner
	if ln == "!player" or ln == "!pick" or ln == "!picker" then
		return nearest_player(valid(src) and src:GetPos() or Vector(0, 0, 0))
	end
	if ln == "!enemy" and valid(src) and src.GetEnemy then local en = src:GetEnemy() return valid(en) and en or nil end
	if (ln == "!friend" or ln == "!nearestfriend") and valid(src) then
		local best, bd
		for _, x in ipairs(ents.GetAll()) do
			if x ~= src and x:IsNPC() and src.Disposition and src:Disposition(x) == 3 then
				local d = x:GetPos():DistToSqr(src:GetPos())
				if not bd or d < bd then best, bd = x, d end
			end
		end
		return best
	end
	if ln == "!speechtarget" and valid(src) then
		local st = npc_st(src)
		return st and valid(st.speechtarget) and st.speechtarget or nil
	end
	return find_by_name(name)
end

local function find_named_actor(sc, ai)
	local list = sc.actors
	local e = list[ai]
	if valid(e) and (not e.Alive or e:Alive() or not e:IsPlayer()) and (not e:IsNPC() or e:Health() > 0) then return e end
	local actor = sc.info.actors[ai]
	if not actor then return nil end
	local found
	if sc.instanced and (#sc.info.actors == 1 or lower(actor.name) == "!self") and valid(sc.owner) then
		found = sc.owner
	else
		found = find_named_entity(sc, actor.name, nil)
	end
	if found and not is_flex(found) then found = nil end
	if found then
		list[ai] = found
		sc.actors_dirty = true
	end
	return found
end

local function sync_net(sc)
	local i = IDX[sc.e]
	if not i then return end
	E.setint(i, "prop:m_bIsPlayingBack", sc.playing and 1 or 0)
	E.setint(i, "prop:m_bPaused", sc.paused and 1 or 0)
	E.setint(i, "prop:m_bMultiplayer", sc.multiplayer and 1 or 0)
	if sc.actors_dirty then
		sc.actors_dirty = false
		local n = #sc.info.actors
		E.setint(i, "prop:lengthprop16", min(n, 16))
		for k = 1, min(n, 16) do
			local a = sc.actors[k]
			E.setint(i, string.format("handle:m_hActorList.%03d", k - 1), valid(a) and IDX[a] or -1)
		end
	end
end

local function set_time(sc, t, force)
	sc.time = t
	if force then
		local i = IDX[sc.e]
		if i then E.setnum(i, "prop:m_flForceClientTime", t) end
	end
end

local function should_network(sc)
	local h = sc.info.has
	if sc.multiplayer then return h.flexanimation or h.expression or h.gesture or h.sequence end
	return h.flexanimation or h.expression
end

local function fire_out(sc, name, act)
	local f = __lemni_fire_output
	if f and valid(sc.e) then f(sc.e, name, act or sc.e, nil, sc.e) end
end

local function clear_scene(sc, canceled)
	for k = 1, #sc.info.actors do
		local e = find_named_actor(sc, k)
		if e then clear_scene_events(e, sc, canceled) end
	end
end

local function on_finished(sc, canceled, fireoutput)
	sprint(sc, "finished")
	if sc.rid then SCN.reset(sc.rid) end
	sc.playing = false
	sc.paused = false
	set_time(sc, 0, false)
	sc.interrupt_count = 0
	if fireoutput and not sc.completed_early then fire_out(sc, "OnCompletion") end
	clear_scene(sc, canceled)
	for k = 1, #sc.info.actors do
		local e = find_named_actor(sc, k)
		if e then remove_choreo(e, sc, canceled) end
	end
	if not sc.instanced then
		for k = 1, #sc.info.actors do
			local e = sc.actors[k]
			if valid(e) and not e:IsNPC() and not e:IsPlayer() then
				local seq = e:SelectWeightedSequence(ACT_IDLE or 1)
				if seq and seq >= 0 then e:ResetSequence(seq) e:SetCycle(0) end
			end
		end
	end
	sync_net(sc)
end

local function check_actors(sc)
	for k = 1, #sc.info.actors do
		local e = find_named_actor(sc, k)
		if not e then
			sc.waiting_actor = true
			return false
		end
	end
	return true
end

local function load_scene(sc)
	if sc.info then return true end
	if sc.missing then return false end
	local info = SCN.load(sc.file)
	if not info then
		sc.missing = true
		return false
	end
	sc.info = info
	sc.rid = SCN.runner(info.id)
	local i = IDX[sc.e]
	if i then
		if should_network(sc) then
			local si = E.get(0, "scene_string:" .. sc.file)
			if si and si >= 0 then E.setint(i, "prop:m_nSceneStringIndex", si) end
			E.setint(i, "transmit", TRANSMIT_ALWAYS)
		else
			E.setint(i, "transmit", TRANSMIT_NEVER)
		end
	end
	sc.actors = {}
	sc.actors_dirty = true
	return true
end

local function start_playback(sc)
	if not load_scene(sc) then return end
	if sc.playing then return end
	if sc.predelay and sc.predelay > 0 then return end
	if not check_actors(sc) then return end
	sc.completed_early = false
	sc.waiting_actor = false
	sc.playing = true
	sc.paused = false
	set_time(sc, 0, true)
	SCN.reset(sc.rid)
	sc.interrupt_count = 0
	clear_scene(sc, false)
	fire_out(sc, "OnStart", sc.activator)
	for k = 1, #sc.info.actors do
		local e = find_named_actor(sc, k)
		if e then start_choreo(e, sc) end
	end
	sync_net(sc)
end

local function pause_playback(sc)
	if not sc.playing or sc.paused then return end
	sc.paused = true
	sync_net(sc)
end

local function resume_playback(sc)
	if not sc.playing or not sc.paused then return end
	local deps = SCN.resume(sc.rid)
	for _, ev in ipairs(deps or {}) do sc.dispatch_start(ev) end
	sc.paused = false
	sc.paused_input = false
	sync_net(sc)
end

local function cancel_playback(sc)
	if not sc.playing then return end
	sc.playing = false
	sc.paused = false
	fire_out(sc, "OnCanceled")
	sprint(sc, "canceled")
	on_finished(sc, true, false)
end

local function dispatch_speak(sc, e, idx, ev)
	local lvl = SNDLVL_TALKING
	if ev.param2 and ev.param2 ~= "" then
		local n = tonumber(ev.param2:match("^%s*(%-?%d+)")) or 0
		if n ~= 0 then lvl = n end
	end
	local past = sc.time - ev.start
	local dur = ev.duration - past
	if __lemni_speech_note then __lemni_speech_note(e, dur, sc.postspeak or 0) end
	local flags = 0
	if sc.info.ignore_phonemes then flags = bit.bor(flags, SND_IGNORE_PHONEMES) end
	local pitch = 100
	if sc.pitch ~= 1 then pitch = floor(100 * sc.pitch) flags = bit.bor(flags, 2) end
	e:EmitSound(ev.param, lvl, pitch, 1, CHAN_VOICE, flags)
	add_scene_event(e, sc, idx, nil)
	if __lemni_scene_spoke then __lemni_scene_spoke(e, sc.file, ev.param, dur) end
end

local function dispatch_pause(sc, params)
	pause_playback(sc)
	sc.paused_input = false
	sc.automated = false
	sc.auto_action = SCENE_ACTION_UNKNOWN
	sc.auto_delay = 0
	sc.auto_time = 0
	local toks = {}
	for w in tostring(params or ""):gmatch("%S+") do toks[#toks + 1] = w end
	if toks[1] and lower(toks[1]) == "automate" then
		local act = lower(toks[2] or "")
		if act == "cancel" then sc.auto_action = SCENE_ACTION_CANCEL elseif act == "resume" then sc.auto_action = SCENE_ACTION_RESUME end
		if sc.auto_action ~= SCENE_ACTION_UNKNOWN then
			sc.auto_delay = tonumber(toks[3]) or 0
			if sc.auto_delay > 0 then sc.automated = true sc.auto_time = 0 end
		end
	end
end

local function start_event(sc, idx)
	local ev = sc.info.events[idx]
	if not ev or lower(ev.name) == "null" then return end
	local actor
	if ev.actor > 0 then
		actor = find_named_actor(sc, ev.actor)
		if not actor then return end
	end
	sprint(sc, "start %s", ev.name)
	local t = ev.type
	local mp = sc.multiplayer
	if t == "expression" or t == "flexanimation" or t == "subscene" then
		if actor and not mp then add_scene_event(actor, sc, idx, nil) end
	elseif t == "lookat" then
		if actor and not mp then
			local tgt = find_named_entity(sc, ev.param, actor)
			if tgt then add_scene_event(actor, sc, idx, tgt) end
		end
	elseif t == "speak" then
		if actor then dispatch_speak(sc, actor, idx, ev) end
	elseif t == "moveto" then
		if actor and not mp then
			local tgt = find_named_entity(sc, ev.param, actor)
			if tgt then add_scene_event(actor, sc, idx, tgt) end
		end
	elseif t == "face" then
		if actor and not mp then
			local tgt = find_named_entity(sc, ev.param, actor)
			if tgt then add_scene_event(actor, sc, idx, tgt) end
		end
	elseif t == "gesture" or t == "sequence" then
		if actor then add_scene_event(actor, sc, idx, nil) end
	elseif t == "generic" then
		local p = ev.param or ""
		if p:sub(1, 9) == "debugtext" then
			for _, ply in ipairs(player.GetAll()) do ply:PrintMessage(HUD_PRINTCENTER or 4, p:sub(11)) end
		elseif actor and SCRIPTED[IDX[actor] or -1] and TABLES[actor] and rawget(TABLES[actor], "OnSceneGeneric") then
			I.call_ent(actor, "OnSceneGeneric", p, ev.param2, ev.param3)
		end
	elseif t == "firetrigger" then
		if not mp then
			local n = floor(tonumber(ev.param) or 0)
			if n >= 1 and n <= 16 then fire_out(sc, "OnTrigger" .. n, actor or sc.e) end
		end
	elseif t == "section" then
		if not mp then dispatch_pause(sc, ev.param) end
	elseif t == "interrupt" then
		if not mp then
			if sc.cancel_at_interrupt then sc.cancel_at_interrupt = false cancel_playback(sc) return end
			sc.interrupt_count = (sc.interrupt_count or 0) + 1
		end
	elseif t == "stoppoint" then
		if not mp and not sc.completed_early then
			sc.completed_early = true
			fire_out(sc, "OnCompletion")
		end
	elseif t == "permitresponses" then
		if not mp and actor then actor_state(actor).permit_until = CurTime() + ev.duration end
	end
end

local function end_event(sc, idx)
	local ev = sc.info.events[idx]
	if not ev or lower(ev.name) == "null" then return end
	local actor
	if ev.actor > 0 then actor = find_named_actor(sc, ev.actor) end
	sprint(sc, "finish %s", ev.name)
	local t = ev.type
	local mp = sc.multiplayer
	if t == "speak" or t == "gesture" or t == "sequence" then
		if actor then remove_scene_event(actor, sc, idx, false) end
	elseif t == "expression" or t == "flexanimation" or t == "lookat" or t == "face" or t == "moveto" then
		if actor and not mp then remove_scene_event(actor, sc, idx, false) end
	elseif t == "interrupt" then
		if not mp then sc.interrupt_count = max(0, (sc.interrupt_count or 0) - 1) end
	elseif t == "permitresponses" then
		if not mp and actor then actor_state(actor).permit_until = 0 end
	end
end

local function pause_think(sc, dt)
	if sc.paused_input then return end
	if not sc.automated then
		local all = true
		for _, idx in ipairs(SCN.resume_conditions(sc.rid) or {}) do
			local ev = sc.info.events[idx]
			if ev and ev.actor > 0 then
				local a = find_named_actor(sc, ev.actor)
				if a and not check_event_completion(a, sc, idx, CurTime()) then all = false end
			end
		end
		if all then
			if sc.auto_action == SCENE_ACTION_CANCEL then cancel_playback(sc) else resume_playback(sc) end
			sc.automated = false
			sc.auto_action = SCENE_ACTION_UNKNOWN
			sc.auto_time = 0
			sc.auto_delay = 0
			sc.paused_input = false
		end
		return
	end
	sc.auto_time = sc.auto_time + dt
	if sc.auto_delay > 0 and sc.auto_time < sc.auto_delay then return end
	if sc.auto_action == SCENE_ACTION_CANCEL then cancel_playback(sc) else resume_playback(sc) end
	sc.automated = false
	sc.auto_action = SCENE_ACTION_UNKNOWN
	sc.auto_time = 0
	sc.auto_delay = 0
	sc.paused_input = false
end

local function run_think(sc, dt)
	local r = SCN.think(sc.rid, sc.time, 0)
	if not r then return false end
	for _, a in ipairs(r.actions) do
		local d, idx = a[1], a[2]
		if d == "start" then start_event(sc, idx)
		elseif d == "end" then end_event(sc, idx) end
		if not sc.playing then return false end
	end
	if r.looped then set_time(sc, r.looped, true) end
	return r.finished
end

local function do_think(sc, dt)
	if sc.instanced then
		if sc.predelay and sc.predelay > 0 then
			sc.predelay = max(0, sc.predelay - dt)
			start_playback(sc)
			if not sc.playing then return end
		end
		if not sc.info or not sc.playing or (sc.had_owner and not valid(sc.owner)) then
			sc.e:Remove()
			return
		end
	else
		if sc.waiting_actor then start_playback(sc) end
		if not sc.info or not sc.playing then return end
	end
	sc.pitch = math.Clamp(sc.pitch or 1, 0.25, 4)
	if sc.paused then pause_think(sc, dt) return end
	local fin = run_think(sc, dt)
	if not sc.playing then
		if sc.instanced and valid(sc.e) then sc.e:Remove() end
		return
	end
	if sc.paused and not sc.instanced then
		set_time(sc, SCN.time(sc.rid), true)
		return
	end
	set_time(sc, sc.time + dt * sc.pitch, false)
	if fin then
		on_finished(sc, false, not sc.instanced)
		if sc.instanced and valid(sc.e) then sc.e:Remove() end
	end
end

local function new_scene(e, file, opts)
	opts = opts or {}
	local sc = {
		e = e, file = file, owner = opts.owner, had_owner = opts.owner ~= nil, instanced = opts.instanced == true, multiplayer = opts.multiplayer == true,
		time = 0, playing = false, paused = false, pitch = 1, predelay = opts.predelay or 0, postspeak = opts.postspeak or 0, interrupt_count = 0,
		auto_action = SCENE_ACTION_UNKNOWN, auto_time = 0, auto_delay = 0, actors = {}, targets = {}, kv = opts.kv or {}, activator = opts.activator,
	}
	sc.dispatch_start = function(idx) start_event(sc, idx) end
	SCENES[e] = sc
	ORDER[#ORDER + 1] = sc
	return sc
end

local function scene_of(e) local sc = SCENES[e] if sc and sc.e == e then return sc end return nil end

local function remove_scene(sc)
	SCENES[sc.e] = nil
	for k = #ORDER, 1, -1 do if ORDER[k] == sc then table.remove(ORDER, k) end end
	if sc.info and sc.playing then on_finished(sc, true, false) end
	if sc.info then
		for k = 1, #sc.info.actors do
			local e = sc.actors[k]
			if valid(e) then clear_scene_events(e, sc, false) remove_choreo(e, sc, false) end
		end
	end
	if sc.rid then SCN.free(sc.rid) sc.rid = nil end
end

local function scenes_frame()
	make_cvars()
	local dt = ftime()
	local list = {}
	for k = 1, #ORDER do list[k] = ORDER[k] end
	for _, sc in ipairs(list) do
		if not valid(sc.e) then remove_scene(sc)
		else
			local ok, err = pcall(do_think, sc, dt)
			if not ok then ErrorNoHalt("[scene] " .. tostring(err) .. "\n") end
			if valid(sc.e) then sync_net(sc) end
		end
	end
	for e, a in pairs(ACTORS) do
		if not valid(e) then ACTORS[e] = nil
		elseif #a.events > 0 or next(a.flex) then
			local ok, err = pcall(process_actor, e, a)
			if not ok then ErrorNoHalt("[scene] " .. tostring(err) .. "\n") end
		end
	end
end

local function instanced_scene(actor, file, delay, postdelay, opts)
	opts = opts or {}
	local ename = valid(actor) and gender_expand(actor, file) or file
	local idx, serial = E.create("instanced_scripted_scene", "CSceneEntity", nil)
	if not idx then return 0, NULL end
	local e = I.wrap(idx, serial, "instanced_scripted_scene")
	if not valid(e) then return 0, NULL end
	hook.Run("OnEntityCreated", e)
	local sc = new_scene(e, ename, { owner = valid(actor) and actor or nil, instanced = true, multiplayer = opts.multiplayer, predelay = opts.predelay or 0, postspeak = postdelay or 0 })
	e:Spawn()
	if (delay or 0) > 0 then sc.predelay = (sc.predelay or 0) + delay end
	sc.background = opts.background
	start_playback(sc)
	if not sc.info then
		sc.missing = true
		local d = SCN.duration(ename)
		return d, e
	end
	return sc.info.duration, e
end
__lemni_instanced_scene = instanced_scene

function __lemni_scene_api_running(actor, ignore_instanced)
	for _, sc in ipairs(ORDER) do
		if sc.playing and sc.info and (not ignore_instanced or not sc.instanced) then
			for k = 1, #sc.info.actors do if sc.actors[k] == actor then return true, sc end end
		end
	end
	return false
end

function __lemni_scene_remove_actor(actor, instanced_only, nonidle_only)
	for _, sc in ipairs({ unpack(ORDER) }) do
		if sc.playing and sc.info and (not instanced_only or sc.instanced) then
			for k = 1, #sc.info.actors do
				if sc.actors[k] == actor then
					cancel_playback(sc)
					if sc.instanced and valid(sc.e) then sc.e:Remove() end
					break
				end
			end
		end
	end
end

function __lemni_scene_has_speech(actor)
	for _, sc in ipairs(ORDER) do
		if sc.playing and sc.info and sc.info.has.speak then
			for k = 1, #sc.info.actors do if sc.actors[k] == actor then return true end end
		end
	end
	return false
end

function __lemni_permit_response(actor, len)
	local a = ACTORS[actor]
	if not a or (a.permit_until or 0) <= 0 then return false end
	return CurTime() + (len or 0) <= a.permit_until
end

function EntityMeta:PlayScene(scene, delay)
	local d, e = instanced_scene(self, tostring(scene or ""), tonumber(delay) or 0, 0)
	return d, e
end
function EntityMeta:GetFlexWeight(i)
	local a = ACTORS[self]
	local v = a and a.flex[floor(tonumber(i) or 0)]
	if v ~= nil then return v end
	local s = STATE[self]
	return s and s.flexw and s.flexw[tonumber(i) or 0] or 0
end
local base_setflex = EntityMeta.SetFlexWeight
function EntityMeta:SetFlexWeight(i, w)
	base_setflex(self, i, w)
	local idx = floor(tonumber(i) or 0)
	local m = minfo(self:GetModel() or "")
	local f = m and m.flex and m.flex[idx + 1]
	if not f then return end
	local a = actor_state(self)
	a.flex[idx] = tonumber(w) or 0
	local ent = IDX[self]
	local n = tonumber(w) or 0
	if f["end"] ~= f.start then n = math.Clamp((n - f.start) / (f["end"] - f.start), 0, 1) end
	if ent and idx < 96 and cv("scene_clientflex", 1) == 0 then E.setnum(ent, string.format("prop:m_flexWeight.%03d", idx), n) end
end

local function scene_ent_input(e, input, param, activator)
	local sc = scene_of(e)
	if not sc then return false end
	input = lower(input)
	if input == "start" then
		if sc.playing or sc.waiting_actor then return true end
		sc.activator = activator
		start_playback(sc)
	elseif input == "pause" then pause_playback(sc) sc.paused_input = true
	elseif input == "resume" then resume_playback(sc)
	elseif input == "cancel" then cancel_playback(sc)
	elseif input == "cancelatnextinterrupt" then
		if sc.interrupt_count and sc.interrupt_count > 0 then cancel_playback(sc) else sc.cancel_at_interrupt = true end
	elseif input == "pitchshift" then sc.pitch = math.Clamp(tonumber(param) or 1, 0.25, 4)
	elseif input:match("^settarget%d$") then
		local n = tonumber(input:sub(-1))
		sc.targets[n] = find_by_name(tostring(param or ""))
	elseif input == "triggerevent" then
		local name = tostring(param or "")
		if sc.info then for idx, ev in ipairs(sc.info.events) do if ev.name == name then start_event(sc, idx) end end end
	elseif input == "scriptplayerdeath" then
		if (tonumber(sc.kv.onplayerdeath) or 0) == 1 then cancel_playback(sc) end
	elseif input == "stopwaitingforactor" then sc.waiting_actor = false
	else return false end
	return true
end
__lemni_scene_input = scene_ent_input

local api = __lemni_mapapi
if api and api.MC then
	local DEF = { input = {} }
	DEF.init = function(e, s, kv)
		local sc = scene_of(e) or new_scene(e, tostring(kv.scenefile or ""), { kv = kv })
		sc.kv = kv
		sc.busyactor = tonumber(kv.busyactor) or 1
		load_scene(sc)
	end
	for _, n in ipairs({ "start", "pause", "resume", "cancel", "cancelatnextinterrupt", "pitchshift", "settarget1", "settarget2", "settarget3", "settarget4", "settarget5", "settarget6", "settarget7", "settarget8", "triggerevent", "scriptplayerdeath", "stopwaitingforactor" }) do
		DEF.input[n] = function(e, s, p, act) scene_ent_input(e, n, p, act) return true end
	end
	DEF.remove = function(e, s) local sc = scene_of(e) if sc then remove_scene(sc) end end
	api.MC.logic_choreographed_scene = DEF
	api.MC.scripted_scene = DEF
end

do
	local base_remove = EntityMeta.Remove
	function EntityMeta:Remove()
		local sc = SCENES[self]
		if sc then pcall(remove_scene, sc) end
		if ACTORS[self] then
			for _, s in ipairs({ unpack(ORDER) }) do
				if s.info then for k = 1, #s.info.actors do if s.actors[k] == self then s.actors[k] = nil end end end
			end
			ACTORS[self] = nil
		end
		return base_remove(self)
	end
	local base_think = __lemni_ent_think
	function __lemni_ent_think(now)
		base_think(now)
		local ok, err = pcall(scenes_frame)
		if not ok then ErrorNoHalt("[scene] " .. tostring(err) .. "\n") end
	end
end

__lemni_scene_debug = function()
	local out = {}
	for _, sc in ipairs(ORDER) do out[#out + 1] = { file = sc.file, time = sc.time, playing = sc.playing, paused = sc.paused, ent = sc.e } end
	return out
end
