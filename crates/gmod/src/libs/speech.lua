local I = __lemni_int
local IDX, E, CLASSES, STATE = I.IDX, I.E, I.CLASSES, I.STATE
local metas = __lemni_metas
local EntityMeta, NPCMeta = metas.Entity, metas.NPC
local RR = __lemni_rr
local SCN = __lemni_scene
local random, floor, max, min = math.random, math.floor, math.max, math.min
local lower = string.lower

local CHAN_VOICE = 2
local SNDLVL_TALKING = 80
local CONCEPT_WEIGHT = 5
local PRIO_INVALID, PRIO_NORMAL, PRIO_MEDIUM, PRIO_HIGH = -1, 0, 1, 2
local CRIT_ALWAYS, CRIT_NORMAL, CRIT_IN_SQUAD, CRIT_SQUAD_LEADER = 0, 1, 2, 3
local SF_NPC_GAG = 2

local EXP = setmetatable({}, { __mode = "k" })
local SEM = { friend = { owner = nil, release = 0 }, foe = { owner = nil, release = 0 } }
local GENDERS = {}
local SQUAD_SOUND = {}
local COMBINE_QUESTION = 0

local function valid(e) return e ~= nil and e ~= NULL and IsValid(e) end

do
	local vfsread = file and file.Read
	local txt = vfsread and vfsread("scripts/global_actors.txt", "GAME")
	if txt then
		for k, v in txt:gmatch('"([^"]+)"%s+"([^"]+)"') do
			if lower(k) ~= "globalactors" then GENDERS[lower(k)] = lower(v) end
		end
	end
end
function __lemni_global_actor_gender(base) return GENDERS[lower(base or "")] end
sound = sound or {}
function sound.SetActorGender(model, gender)
	local base = lower(tostring(model or "")):match("([^/\\]+)%.mdl$") or lower(tostring(model or ""))
	local g = lower(tostring(gender or ""))
	if g == "male" or g == "female" then GENDERS[base] = g else GENDERS[base] = nil end
end

function SoundDuration(name)
	return E.get(0, "snd_duration:" .. tostring(name or "")) or 0
end

local function npc_st(e) local api = __lemni_npc_api return api and api.st(e) or nil end

local function expresser(e)
	local x = EXP[e]
	if not x then
		x = { stop = 0, stopnd = 0, blocked = 0, accepted = -1, hist = {}, pitch = 100, sound_wait = 0, sound_prio = 0, queued = -1, qtimeout = 0, qprio = 0, memory = {}, next_pain = 0, next_alert = 0, next_lost = 0 }
		EXP[e] = x
	end
	return x
end

local function is_ally(e)
	local c = e.Classify and e:Classify() or 0
	return c == CLASS_PLAYER_ALLY or c == CLASS_PLAYER_ALLY_VITAL or c == CLASS_CITIZEN_REBEL or c == CLASS_CITIZEN_PASSIVE or c == CLASS_VORTIGAUNT or c == 1 or c == 2 or c == 3 or c == 8 or c == 18
end

local function semaphore(e)
	if not e:IsNPC() then return nil end
	return is_ally(e) and SEM.friend or SEM.foe
end

local function sem_available(e)
	local s = semaphore(e)
	if not s then return true end
	return s.owner == e or not valid(s.owner) or s.release <= CurTime()
end

local function note_speaking(e, duration, delay)
	local x = expresser(e)
	delay = delay or 0
	duration = (duration or 0) + delay
	local now = CurTime()
	if duration <= 0 then
		x.stop = now + 3
		duration = 0
	else
		x.stop = now + duration
	end
	x.stopnd = x.stop - delay
	local s = semaphore(e)
	if s then s.owner = e s.release = now + duration end
end
__lemni_speech_note = note_speaking

local function force_not_speaking(e)
	local x = EXP[e]
	if not x then return end
	local now = CurTime()
	if x.stop > now then
		x.stop = now
		x.stopnd = now
		local s = semaphore(e)
		if s and s.owner == e then s.owner = nil s.release = 0 end
	end
end
__lemni_speech_force_not_speaking = force_not_speaking

local function is_speaking(e)
	local x = EXP[e]
	if not x then return false end
	return x.stop > CurTime()
end

local function can_speak(e)
	local x = expresser(e)
	if x.accepted == CurTime() then return false end
	return max(x.stop, x.blocked) <= CurTime()
end

local function can_speak_concept(e, concept)
	local x = expresser(e)
	local h = x.hist[concept]
	if not h or not h.resp then return true end
	if h.resp.speakonce then return false end
	local rd = h.respeak or 0
	if rd ~= 0 and h.time ~= -1 and CurTime() < h.time + rd then return false end
	return true
end

local function interval(iv)
	if not iv then return 0 end
	return iv.start + random() * iv.range
end

local function gender_expand(e, s) return __lemni_gender_expand and __lemni_gender_expand(e, s) or s end

local STATE_NAMES = { [0] = "None", "Idle", "Alert", "Combat", "Scripted", "PlayDead", "Dead" }

local function nearest_player(pos)
	local best, bd
	for _, p in ipairs(player.GetAll()) do
		local d = p:GetPos():DistToSqr(pos)
		if not bd or d < bd then best, bd = p, d end
	end
	return best
end

local function act_name(e)
	local a = e.GetActivity and e:GetActivity() or -1
	if __lemni_act_name then return __lemni_act_name(a) end
	for k, v in pairs(_G) do if type(k) == "string" and k:sub(1, 4) == "ACT_" and v == a then return k end end
	return nil
end

local function criteria(e, concept, modifiers)
	local set = { { "concept", concept, CONCEPT_WEIGHT } }
	if modifiers and modifiers ~= "" then
		for kv in tostring(modifiers):gmatch("[^,]+") do
			local k, v = kv:match("^%s*([^:]+):(.-)%s*$")
			if k and v and k ~= "" and v ~= "" then set[#set + 1] = { k, v, CONCEPT_WEIGHT } end
		end
	end
	local add = function(k, v) set[#set + 1] = { k, tostring(v) } end
	add("randomnum", tostring(random(0, 100)))
	add("map", game.GetMap())
	add("classname", e:GetClass())
	add("name", e:GetName() or "")
	add("health", tostring(floor(e:Health())))
	local mh = e:GetMaxHealth()
	add("healthfrac", string.format("%.3f", mh > 0 and e:Health() / mh or 0))
	if __lemni_global_states then
		for gname, gstate in pairs(__lemni_global_states()) do add(gname, tostring(floor(gstate))) end
	end
	local s = STATE[e]
	if s and s.contexts then for k, v in pairs(s.contexts) do if not v.expire or v.expire > CurTime() then add(k, v.value) end end end
	local wc = STATE[game.GetWorld()]
	if wc and wc.contexts then for k, v in pairs(wc.contexts) do if not v.expire or v.expire > CurTime() then add("world" .. k, v.value) end end end
	if e:IsNPC() then
		local st = npc_st(e)
		local an = act_name(e)
		if an then add("activity", an) end
		local ns = e.GetNPCState and e:GetNPCState() or 0
		if STATE_NAMES[ns] then add("npcstate", "[NPCState::" .. STATE_NAMES[ns] .. "]") end
		local en = e.GetEnemy and e:GetEnemy()
		if valid(en) then
			add("enemy", en:GetClass())
			add("timesincecombat", "-1")
		else
			local last = st and st.last_enemy_time or 0
			if last == 0 then add("timesincecombat", "999999.0") else add("timesincecombat", string.format("%f", CurTime() - last)) end
		end
		add("speed", string.format("%.3f", e:GetVelocity():Length()))
		local w = e.GetActiveWeapon and e:GetActiveWeapon()
		add("weapon", valid(w) and w:GetClass() or "none")
		local p = nearest_player(e:GetPos())
		if valid(p) then add("distancetoplayer", string.format("%f", p:GetPos():Distance(e:GetPos()))) else add("distancetoplayer", "16384") end
		local seeplayer = valid(p) and e:Visible(p) and true or false
		add("seeplayer", seeplayer and "1" or "0")
		local seen = false
		if valid(p) then
			local dir = (e:GetPos() - p:EyePos()):GetNormalized()
			seen = p:GetAimVector():Dot(dir) > 0.5 and p:Visible(e)
		end
		add("seenbyplayer", seen and "1" or "0")
		if st and valid(st.speechtarget) then
			add("speechtarget", st.speechtarget:GetClass())
			add("speechtargetname", st.speechtarget:GetName() or "")
		end
		if st and st.qarandom then set[#set + 1] = { "randomnum", tostring(st.qarandom) } end
		local c = CLASSES[e] or ""
		if c == "npc_citizen" or c == "npc_alyx" or c == "npc_barney" or c == "npc_monk" or c == "npc_eli" or c == "npc_kleiner" or c == "npc_mossman" or c == "npc_vortigaunt" then
			add("readiness", "relaxed")
		end
		if valid(p) then
			add("playerhealth", tostring(floor(p:Health())))
			local pm = p:GetMaxHealth()
			add("playerhealthfrac", string.format("%.3f", pm > 0 and p:Health() / pm or 0))
			local pw = p:GetActiveWeapon()
			add("playerweapon", valid(pw) and pw:GetClass() or "none")
			local pa = act_name(p)
			if pa then add("playeractivity", pa) end
			add("playerspeed", string.format("%.3f", p:GetVelocity():Length()))
		end
	end
	return set
end

local function find_response(e, concept, modifiers)
	local set = criteria(e, concept, modifiers)
	local r = RR.find(set, function(kind, value)
		if kind == "scene" then
			return SCN.duration(gender_expand(e, value)) > 0
		end
		return true
	end)
	if not r or not r.response or r.response == "" then return nil end
	if (r.odds or 100) < 100 and random(1, 100) <= r.odds then return nil end
	return r
end

local function add_context(e, ctx)
	if not ctx or ctx == "" then return end
	local s = I.state(e)
	s.contexts = s.contexts or {}
	for part in ctx:gmatch("[^,]+") do
		local k, v, d = part:match("^%s*([^:]+):([^:]*):?(.-)%s*$")
		if k then s.contexts[k] = { value = v, expire = (tonumber(d) and tonumber(d) > 0) and CurTime() + tonumber(d) or nil } end
	end
end

local function sentence_params(e)
	local c = CLASSES[e] or ""
	local name = (c == "npc_metropolice") and "NPC_Metropolice.SentenceParameters" or (c:find("^npc_combine") and "NPC_Combine.SentenceParameters") or nil
	local vol, lvl, pitch = 1, SNDLVL_TALKING, 100
	if name and sound.GetProperties then
		local p = sound.GetProperties(name)
		if p then
			vol = tonumber(p.volume) or vol
			lvl = tonumber(p.level) or lvl
			pitch = tonumber(p.pitch) or pitch
		end
	end
	return vol, lvl, pitch
end

local function play_sentence_index(e, idx, vol, lvl, pitch)
	if not idx or idx < 0 then return -1 end
	local name = E.get(0, "sentence_name:" .. idx)
	if not name then return -1 end
	e:EmitSound("!" .. name, lvl or SNDLVL_TALKING, pitch or 100, vol or 1, CHAN_VOICE)
	return idx
end

local function play_rnd_sz(e, group, vol, lvl, pitch)
	local g = tostring(group or "")
	if g:sub(1, 1) == "!" then
		local idx = E.get(0, "sentence_index:" .. g:sub(2)) or -1
		return play_sentence_index(e, idx, vol, lvl, pitch)
	end
	local idx = E.get(0, "sentence_pick:" .. g) or -1
	if idx < 0 then
		idx = E.get(0, "sentence_index:" .. g) or -1
	end
	return play_sentence_index(e, idx, vol, lvl, pitch)
end

local function speak_raw_sentence(e, s, delay, vol, lvl)
	local x = expresser(e)
	local idx = play_rnd_sz(e, s, vol or 1, lvl or SNDLVL_TALKING, x.pitch + random(0, 3))
	note_speaking(e, idx >= 0 and (E.get(0, "sentence_len:" .. idx) or 0) or 0, delay)
	return idx
end

local function speak_raw_scene(e, scene, delay, resp)
	local inst = __lemni_instanced_scene
	if not inst then return false end
	local len = inst(e, scene, 0, delay, { predelay = resp and resp.haspredelay and interval(resp.predelay) or 0 })
	if len and len > 0 then
		local name = gender_expand(e, scene)
		if #(SCN.sounds(name) or {}) > 0 then note_speaking(e, len, delay) end
		return true
	end
	return false
end

local function actor_duration(e, snd) return E.get(0, "snd_duration:" .. tostring(snd) .. "|" .. tostring(IDX[e] or 0)) or 0 end

local function speak_auto_scene(e, snd, delay)
	local d = actor_duration(e, snd)
	e:EmitSound(snd, SNDLVL_TALKING, 100, 1, CHAN_VOICE)
	if d > 0 then note_speaking(e, d, delay) return true end
	note_speaking(e, 0, delay)
	return true
end

local function dispatch(e, concept, r)
	local x = expresser(e)
	local delay = r.hasdelay and interval(r.delay) or 0
	if is_speaking(e) and concept ~= "" then
		if __lemni_scene_remove_actor then __lemni_scene_remove_actor(e, true) end
		e:StopSound("")
		if __lemni_scene_api_running and __lemni_scene_api_running(e) then return false end
	end
	local spoke = false
	local kind = r.type
	if kind == "speak" then
		if not r.noscene then spoke = speak_auto_scene(e, r.response, delay)
		else
			e:EmitSound(r.response, r.soundlevel or SNDLVL_TALKING, 100, 1, CHAN_VOICE)
			note_speaking(e, actor_duration(e, r.response), delay)
			spoke = true
		end
	elseif kind == "sentence" then
		spoke = speak_raw_sentence(e, r.response, delay, 1, r.soundlevel) ~= -1
	elseif kind == "scene" then
		spoke = speak_raw_scene(e, r.response, delay, r)
	elseif kind == "print" then
		spoke = GetConVar and GetConVar("developer") and GetConVar("developer"):GetInt() > 0 or false
	end
	if spoke then
		x.accepted = CurTime()
		if r.contexttoworld then add_context(game.GetWorld(), r.context) else add_context(e, r.context) end
		x.hist[concept] = { time = CurTime(), resp = r, respeak = interval(r.respeakdelay) }
		hook.Run("NPCSpeak", e, concept, r.response)
	end
	return spoke
end

local function speak(e, concept, modifiers)
	local r = find_response(e, concept, modifiers)
	if not r then return false end
	return dispatch(e, concept, r)
end

local function ok_to_speak(e, priority, responding)
	if not valid(e) then return false end
	local st = npc_st(e)
	if st and st.dead then return false end
	if e:Health() <= 0 then return false end
	if __lemni_scene_api_running and __lemni_scene_api_running(e, true) and not (__lemni_permit_response and __lemni_permit_response(e, 0)) then return false end
	if priority then
		if not can_speak(e) and not responding then return false end
		return true
	end
	if not can_speak(e) then return false end
	if not sem_available(e) then return false end
	local ns = e.GetNPCState and e:GetNPCState() or 1
	if ns == 4 or ns == 7 or ns == 6 then return false end
	return true
end

local function speak_if_allowed(e, concept, modifiers, priority, responding)
	if not ok_to_speak(e, priority, responding) then return false end
	if not can_speak_concept(e, concept) then return false end
	return speak(e, concept, modifiers)
end

local function squad_of(e)
	local st = npc_st(e)
	return st and st.squad or nil
end

local function ok_to_make_sound(e, prio)
	local x = expresser(e)
	local sq = squad_of(e)
	local now = CurTime()
	if sq and sq ~= "" then
		local s = SQUAD_SOUND[sq]
		if s and now <= s.wait and prio <= s.prio then return false end
	elseif now <= x.sound_wait and prio <= x.sound_prio then
		return false
	end
	local st = npc_st(e)
	if bit.band(e:GetSpawnFlags() or 0, SF_NPC_GAG) ~= 0 and (e.GetNPCState and e:GetNPCState() or 0) ~= 3 then return false end
	return true
end

local function just_made_sound(e, prio, len)
	local x = expresser(e)
	len = len or 0
	x.sound_wait = CurTime() + len + 1.5 + random() * 0.5
	x.sound_prio = prio
	local sq = squad_of(e)
	if sq and sq ~= "" then SQUAD_SOUND[sq] = { wait = CurTime() + len + 1.5 + random() * 0.5, prio = prio } end
end

local function squad_members(e)
	local sq = squad_of(e)
	if not sq or sq == "" then return 1, true end
	local n, leader = 0, nil
	for _, o in ipairs(ents.GetAll()) do
		if o:IsNPC() then
			local st = npc_st(o)
			if st and st.squad == sq and not st.dead then
				n = n + 1
				if not leader or IDX[o] < IDX[leader] then leader = o end
			end
		end
	end
	return n, leader == e
end

local function sentence_matches(e, crit)
	local combat = (e.GetNPCState and e:GetNPCState() or 0) == 3
	local gag = bit.band(e:GetSpawnFlags() or 0, SF_NPC_GAG) ~= 0
	if crit == CRIT_ALWAYS then return true end
	if crit == CRIT_NORMAL then return combat or not gag end
	if not combat and gag then return false end
	local n, leader = squad_members(e)
	if crit == CRIT_IN_SQUAD then return n > 1 end
	if crit == CRIT_SQUAD_LEADER then return n > 1 and leader end
	return true
end

local function sentence_speak(e, group, prio, crit)
	prio = prio or PRIO_NORMAL
	crit = crit or CRIT_IN_SQUAD
	if not sentence_matches(e, crit) then return -1 end
	local x = expresser(e)
	x.queued = -1
	local vol, lvl, pitch = sentence_params(e)
	if prio == PRIO_INVALID then return play_rnd_sz(e, group, vol, lvl, pitch + random(0, 3)) end
	local idx = -1
	if ok_to_make_sound(e, prio) then
		idx = play_rnd_sz(e, group, vol, lvl, pitch + random(0, 3))
		just_made_sound(e, prio, 2.0)
	end
	return idx
end
__lemni_sentence_speak = sentence_speak

local COMPANIONS = { npc_citizen = true, npc_alyx = true, npc_barney = true, npc_monk = true, npc_eli = true, npc_kleiner = true, npc_mossman = true, npc_vortigaunt = true, npc_fisherman = true, npc_odessa = true, npc_breen = false }

local CLASS_ANNOUNCE = {}
local function enemy_class_group(prefix, en, kill)
	local c = en.Classify and en:Classify() or 0
	if en:IsPlayer() then c = CLASS_PLAYER or 1 end
	local P = CLASS_PLAYER or 1
	local ally = { [CLASS_PLAYER_ALLY or 2] = true, [CLASS_CITIZEN_REBEL or 8] = true, [CLASS_CITIZEN_PASSIVE or 7] = true, [CLASS_VORTIGAUNT or 18] = true }
	if kill then
		if c == P then return prefix == "COMBINE" and "COMBINE_PLAYER_DEAD" or "METROPOLICE_KILL_PLAYER" end
		if prefix == "COMBINE" then return "COMBINE_KILL_MONST" end
		if ally[c] then return "METROPOLICE_KILL_CITIZENS" end
		if c == (CLASS_PLAYER_ALLY_VITAL or 3) then return "METROPOLICE_KILL_CHARACTER" end
		if c == (CLASS_ANTLION or 9) then return "METROPOLICE_KILL_BUGS" end
		if c == (CLASS_ZOMBIE or 19) then return "METROPOLICE_KILL_ZOMBIES" end
		if c == (CLASS_HEADCRAB or 12) or c == (CLASS_BARNACLE or 5) then return "METROPOLICE_KILL_PARASITES" end
		return "METROPOLICE_KILL_MONST"
	end
	if c == P then
		if prefix == "COMBINE" then return "COMBINE_ALERT" end
		return en:IsPlayer() and en:InVehicle() and "METROPOLICE_MONST_PLAYER_VEHICLE" or "METROPOLICE_MONST_PLAYER"
	end
	if ally[c] then return prefix .. "_MONST_CITIZENS" end
	if c == (CLASS_PLAYER_ALLY_VITAL or 3) then return prefix .. "_MONST_CHARACTER" end
	if c == (CLASS_ANTLION or 9) then return prefix .. "_MONST_BUGS" end
	if c == (CLASS_ZOMBIE or 19) then return prefix .. "_MONST_ZOMBIES" end
	if c == (CLASS_HEADCRAB or 12) or c == (CLASS_BARNACLE or 5) then return prefix .. "_MONST_PARASITES" end
	return prefix .. "_MONST"
end

local function hr(e) local m = e:GetMaxHealth() return m > 0 and e:Health() / m or 0 end

local function soldier_voice(e, st, kind, prefix)
	local x = expresser(e)
	local now = CurTime()
	if kind == "pain" then
		if prefix == "COMBINE" then
			if now > x.next_pain then
				local n = "COMBINE_PAIN"
				local r = hr(e)
				if not x.memory.pain_light and r > 0.9 then x.memory.pain_light = true n = "COMBINE_TAUNT"
				elseif not x.memory.pain_heavy and r < 0.25 then x.memory.pain_heavy = true n = "COMBINE_COVER" end
				sentence_speak(e, n, PRIO_INVALID, CRIT_ALWAYS)
				x.next_pain = now + 1
			end
		else
			if now < x.next_pain then return true end
			local r = hr(e)
			if r > 0 then
				local n = "METROPOLICE_PAIN"
				if not x.memory.pain_heavy and r < 0.25 then x.memory.pain_heavy = true x.memory.pain_light = true n = "METROPOLICE_PAIN_HEAVY"
				elseif not x.memory.pain_light and r > 0.8 then x.memory.pain_light = true n = "METROPOLICE_PAIN_LIGHT" end
				sentence_speak(e, n, PRIO_INVALID, CRIT_ALWAYS)
				x.next_pain = now + 1
			end
		end
		return true
	elseif kind == "die" then
		if not (e.IsOnFire and e:IsOnFire()) or prefix == "COMBINE" then sentence_speak(e, prefix .. "_DIE", PRIO_INVALID, CRIT_ALWAYS) end
		return true
	elseif kind == "alert" then
		local en = e.GetEnemy and e:GetEnemy()
		if valid(en) then
			if prefix == "METROPOLICE" then
				local n, leader = squad_members(e)
				if n <= 1 or leader then sentence_speak(e, enemy_class_group(prefix, en), PRIO_HIGH)
				elseif ok_to_make_sound(e, PRIO_MEDIUM) then just_made_sound(e, PRIO_MEDIUM) end
			else
				sentence_speak(e, enemy_class_group(prefix, en), PRIO_HIGH)
			end
		elseif prefix == "COMBINE" then
			if now > x.next_alert then
				sentence_speak(e, "COMBINE_GO_ALERT", PRIO_HIGH)
				x.next_alert = now + 10
			end
		else
			sentence_speak(e, "METROPOLICE_GO_ALERT")
		end
		return true
	elseif kind == "idle" then
		if prefix == "COMBINE" then
			if COMBINE_QUESTION ~= 0 or random(0, 1) == 1 then
				if COMBINE_QUESTION == 0 then
					local k = random(0, 2)
					if k == 0 then if sentence_speak(e, "COMBINE_CHECK") >= 0 then COMBINE_QUESTION = 1 end
					elseif k == 1 then if sentence_speak(e, "COMBINE_QUEST") >= 0 then COMBINE_QUESTION = 2 end
					else sentence_speak(e, "COMBINE_IDLE") end
				elseif COMBINE_QUESTION == 1 then
					if sentence_speak(e, "COMBINE_CLEAR") >= 0 then COMBINE_QUESTION = 0 end
				else
					if sentence_speak(e, "COMBINE_ANSWER") >= 0 then COMBINE_QUESTION = 0 end
				end
			end
		else
			local p = nearest_player(e:GetPos())
			if valid(p) and p:GetPos():Distance(e:GetPos()) < 192 and not x.memory.harassed then
				if sentence_speak(e, "METROPOLICE_IDLE_HARASS_PLAYER", PRIO_NORMAL, CRIT_NORMAL) >= 0 then x.memory.harassed = true end
				return true
			end
			if random(0, 1) == 1 then sentence_speak(e, "METROPOLICE_IDLE") end
		end
		return true
	elseif kind == "lost" then
		if now <= x.next_lost then return true end
		local en = e.GetEnemy and e:GetEnemy()
		local last = valid(en) and e.GetEnemyLastTimeSeen and e:GetEnemyLastTimeSeen(en) or 0
		local n = (not valid(en) or now - last > 10) and (prefix .. "_LOST_LONG") or (prefix .. "_LOST_SHORT")
		if sentence_speak(e, n) >= 0 then x.next_lost = now + 5 + random() * 10 end
		return true
	elseif kind == "found" then
		sentence_speak(e, prefix .. "_REFIND_ENEMY", PRIO_HIGH)
		return true
	elseif kind == "kill" then
		local en = st and st.last_killed
		if valid(en) then sentence_speak(e, enemy_class_group(prefix, en, true), PRIO_HIGH) end
		return true
	elseif kind == "mandown" then
		local n = squad_members(e)
		if n < 2 then sentence_speak(e, prefix .. "_LAST_OF_SQUAD", PRIO_INVALID, CRIT_NORMAL) just_made_sound(e, PRIO_NORMAL)
		else sentence_speak(e, prefix .. "_MAN_DOWN") end
		return true
	end
	return false
end

local function companion_voice(e, st, kind)
	if kind == "pain" then speak_if_allowed(e, "TLK_WOUND", nil, true) return true
	elseif kind == "die" then speak(e, "TLK_DEATH") return true
	elseif kind == "alert" then speak_if_allowed(e, "TLK_STARTCOMBAT", nil, true) return true
	elseif kind == "idle" then
		local p = nearest_player(e:GetPos())
		local x = expresser(e)
		if valid(p) and not x.said_hello and e:Visible(p) and p:GetPos():Distance(e:GetPos()) < 500 then
			if speak_if_allowed(e, "TLK_HELLO") then x.said_hello = true return true end
		end
		speak_if_allowed(e, "TLK_IDLE")
		return true
	elseif kind == "kill" then speak_if_allowed(e, "TLK_ENEMY_DEAD") return true
	elseif kind == "lost" then speak_if_allowed(e, "TLK_LOSTENEMY") return true
	elseif kind == "found" then speak_if_allowed(e, "TLK_REFINDENEMY") return true
	elseif kind == "mandown" then speak_if_allowed(e, "TLK_ALLY_KILLED") return true
	elseif kind == "use" then speak_if_allowed(e, "TLK_USE", nil, true, true) return true
	elseif kind == "startfollow" then speak_if_allowed(e, "TLK_STARTFOLLOW", nil, true, true) return true
	elseif kind == "stopfollow" then speak_if_allowed(e, "TLK_STOPFOLLOW", nil, true, true) return true
	elseif kind == "shot" then speak_if_allowed(e, "TLK_SHOT", nil, true) return true
	elseif kind == "heal" then speak_if_allowed(e, "TLK_HEAL", nil, true) return true
	end
	return false
end

function __lemni_npc_voice(st, kind)
	local e = st.e
	if not valid(e) then return false end
	local c = CLASSES[e] or ""
	if c == "npc_combine_s" or c == "npc_combine" then return soldier_voice(e, st, kind, "COMBINE") end
	if c == "npc_metropolice" then return soldier_voice(e, st, kind, "METROPOLICE") end
	if COMPANIONS[c] then return companion_voice(e, st, kind) end
	return false
end

local function queue_think()
	for e, x in pairs(EXP) do
		if not valid(e) then EXP[e] = nil
		elseif x.queued >= 0 then
			if x.qtimeout < CurTime() then x.queued = -1
			elseif ok_to_make_sound(e, x.qprio) then
				local vol, lvl, pitch = sentence_params(e)
				play_sentence_index(e, x.queued, vol, lvl, pitch + random(0, 3))
				just_made_sound(e, x.qprio)
				x.queued = -1
			end
		end
	end
end

function NPCMeta:PlaySentence(sentence, delay, volume)
	local idx = speak_raw_sentence(self, tostring(sentence or ""), tonumber(delay) or 0, tonumber(volume) or 1, SNDLVL_TALKING)
	return idx
end
function NPCMeta:SentenceStop()
	self:StopSound("")
	force_not_speaking(self)
end
function NPCMeta:IdleSound() local st = npc_st(self) if st and __lemni_npc_voice(st, "idle") then return end end
function NPCMeta:AlertSound() local st = npc_st(self) if st then __lemni_npc_voice(st, "alert") end end
function NPCMeta:FearSound() local st = npc_st(self) if st then __lemni_npc_voice(st, "pain") end end
function NPCMeta:LostEnemySound() local st = npc_st(self) if st then __lemni_npc_voice(st, "lost") end end
function NPCMeta:FoundEnemySound() local st = npc_st(self) if st then __lemni_npc_voice(st, "found") end end
function NPCMeta:SetExpression(scene)
	local x = expresser(self)
	if valid(x.expr_ent) then x.expr_ent:Remove() end
	x.expr = tostring(scene or "")
	local inst = __lemni_instanced_scene
	if not inst or x.expr == "" then return 0 end
	local d, ent = inst(self, x.expr, 0, 0, { background = true })
	x.expr_ent = ent
	return d or 0
end
function NPCMeta:GetExpression() local x = EXP[self] return x and x.expr or "" end
function NPCMeta:ClearExpression() local x = EXP[self] if x then if valid(x.expr_ent) then x.expr_ent:Remove() end x.expr = "" x.expr_ent = nil end end

function EmitSentence(name, pos, ent, channel, volume, level, flags, pitch, dsp, filter)
	EmitSound("!" .. tostring(name or ""):gsub("^!", ""), pos, ent, channel or CHAN_VOICE, volume or 1, level or 75, flags or 0, pitch or 100, dsp or 0, filter)
end

__lemni_speech = {
	speak = speak, speak_if_allowed = speak_if_allowed, find = find_response, criteria = criteria, note = note_speaking, is_speaking = is_speaking,
	can_speak = can_speak, sentence = sentence_speak, play_sentence = play_rnd_sz, expresser = expresser, sem = SEM,
}

do
	local base_think = __lemni_ent_think
	function __lemni_ent_think(now)
		base_think(now)
		local ok, err = pcall(queue_think)
		if not ok then ErrorNoHalt("[speech] " .. tostring(err) .. "\n") end
	end
end

do
	local api = __lemni_mapapi
	if api and api.MC and not api.MC.env_global then
		local G = { input = {} }
		local function gname(s) return s.lkv and s.lkv.globalstate or "" end
		G.init = function(e, s, kv)
			local n = gname(s)
			if n == "" then return end
			if bit.band(tonumber(kv.spawnflags) or 0, 1) ~= 0 then
				game.SetGlobalState(n, tonumber(kv.initialstate) or 0)
				if kv.counter then game.SetGlobalCounter(n, tonumber(kv.counter) or 0) end
			end
		end
		G.input.turnon = function(e, s) game.SetGlobalState(gname(s), 1) return true end
		G.input.turnoff = function(e, s) game.SetGlobalState(gname(s), 0) return true end
		G.input.remove = function(e, s) game.SetGlobalState(gname(s), 2) return true end
		G.input.toggle = function(e, s) local n = gname(s) game.SetGlobalState(n, game.GetGlobalState(n) == 1 and 0 or 1) return true end
		G.input.setcounter = function(e, s, p) game.SetGlobalCounter(gname(s), floor(tonumber(p) or 0)) return true end
		G.input.addtocounter = function(e, s, p) local n = gname(s) game.SetGlobalCounter(n, game.GetGlobalCounter(n) + floor(tonumber(p) or 0)) return true end
		G.input.getcounter = function(e, s, p, act) if api.fire_output then api.fire_output(e, "OutCounter", act, game.GetGlobalCounter(gname(s))) end return true end
		api.MC.env_global = G
	end
end
