local I = __lemni_int
local IDX, E, state, STATE, wrap, num = I.IDX, I.E, I.state, I.STATE, I.wrap, I.num
local valid, ix = I.valid, I.ix
local metas = __lemni_metas
local EntityMeta, PlayerMeta = metas.Entity, metas.Player
local V, A = Vector, Angle
local floor, min, max, abs, sqrt = math.floor, math.min, math.max, math.abs, math.sqrt
local band, bor, bnot = bit.band, bit.bor, bit.bnot
local um = I.um

local function v3(v) return { v.x, v.y, v.z } end
local function a3(a) return { a.p, a.y, a.r } end
local ZERO3 = { 0, 0, 0 }

local function kv_parse(text)
	local pos, n = 1, #text
	local function skip()
		while pos <= n do
			local c = string.sub(text, pos, pos)
			if c == "/" and string.sub(text, pos + 1, pos + 1) == "/" then
				local e = string.find(text, "\n", pos, true)
				pos = e and e + 1 or n + 1
			elseif string.find(c, "%s") then
				pos = pos + 1
			else
				return
			end
		end
	end
	local function token()
		skip()
		if pos > n then return nil end
		local c = string.sub(text, pos, pos)
		if c == "{" or c == "}" then pos = pos + 1 return c, true end
		if c == '"' then
			local e = string.find(text, '"', pos + 1, true) or (n + 1)
			local s = string.sub(text, pos + 1, e - 1)
			pos = e + 1
			return s, false
		end
		local s, e = string.find(text, "^[^%s{}\"]+", pos)
		if not s then pos = pos + 1 return "", false end
		local tok = string.sub(text, s, e)
		pos = e + 1
		return tok, false
	end
	local function block()
		local out = {}
		while true do
			local k, brace = token()
			if k == nil or (brace and k == "}") then return out end
			if brace then
			else
				local v, vb = token()
				if v == nil then return out end
				if vb and v == "{" then
					out[#out + 1] = { k, block() }
				else
					local save = pos
					skip()
					if string.sub(text, pos, pos) == "[" then
						local e = string.find(text, "]", pos, true)
						pos = e and e + 1 or pos
					else
						pos = save
					end
					out[#out + 1] = { k, v }
				end
			end
		end
	end
	return block()
end
I.kv_parse = kv_parse

util = util or {}

if util and util.GetSurfaceData then
	local raw_gsd = util.GetSurfaceData
	function util.GetSurfaceData(id)
		local d = raw_gsd(id)
		if d then d.name = util.GetSurfacePropName(id) end
		return d
	end
end

do
	local raw_ns = util.NetworkStringToID
	local NSC = {}
	function util.NetworkStringToID(name, ...)
		local v = NSC[name]
		if v then return v end
		v = raw_ns(name, ...)
		if v and v > 0 and type(name) == "string" then NSC[name] = v end
		return v
	end
end

local SUPPRESS = nil
local PRED = nil
function SuppressHostEvents(p) SUPPRESS = (IsValid(p) and p:IsPlayer()) and p or nil end
local EXCL = 2147483648
local function drop_host(t)
	if not SUPPRESS or not IsValid(SUPPRESS) then return t end
	local skip = SUPPRESS:EntIndex()
	local list = t.targets
	if not list then
		t.targets = { skip + EXCL }
		return t
	end
	local out, inc = {}, false
	for _, i in ipairs(list) do
		if i < EXCL then inc = true end
		if i ~= skip then out[#out + 1] = i end
	end
	if not inc then out[#out + 1] = skip + EXCL end
	t.targets = out
	return t
end
local raw_sound, raw_effect = E.sound, E.effect
E.sound = function(t)
	if E.SNDPRED and PRED then drop_host(t) end
	return raw_sound(t)
end
E.effect = function(t)
	if not t.ignorepred then drop_host(t) end
	return raw_effect(t)
end
E.supp_targets = function(tg)
	if not SUPPRESS or not IsValid(SUPPRESS) then return tg end
	local t = { targets = tg }
	drop_host(t)
	return t.targets
end

local raw_cmd_pre, raw_cmd_post = __lemni_cmd_pre, __lemni_cmd_post
if raw_cmd_pre then
	function __lemni_cmd_pre(idx, ...)
		PRED = wrap(idx)
		SUPPRESS = PRED
		local r = raw_cmd_pre(idx, ...)
		return r
	end
end
if raw_cmd_post then
	function __lemni_cmd_post(idx, ...)
		PRED = wrap(idx)
		local r = raw_cmd_post(idx, ...)
		PRED = nil
		SUPPRESS = nil
		E.SNDPRED = nil
		return r
	end
end
function GetPredictionPlayer() if PRED and IsValid(PRED) then return PRED end return NULL end

local PVS_EXTRA = {}
function AddOriginToPVS(pos) if isvector(pos) then PVS_EXTRA[#PVS_EXTRA + 1] = V(pos.x, pos.y, pos.z) end end
function __lemni_take_pvs_extra() local t = PVS_EXTRA PVS_EXTRA = {} return t end
local vis_fn, vis_custom = nil, false
local function gm_has_visibility()
	if not hook or not hook.GetTable then return false end
	local t = hook.GetTable().SetupPlayerVisibility
	if t and next(t) then return true end
	local gm = GAMEMODE
	local f = gm and gm.SetupPlayerVisibility
	if type(f) ~= "function" then return false end
	if f ~= vis_fn then
		local info = debug.getinfo(f, "S")
		vis_fn = f
		vis_custom = not (info and info.short_src and string.find(info.short_src, "gamemodes/base/", 1, true))
	end
	return vis_custom
end
function __lemni_pvs_extras(receivers)
	local out
	local run = gm_has_visibility()
	for _, i in ipairs(receivers or E.players()) do
		local p = wrap(i)
		if IsValid(p) then
			local list
			local s = STATE[p]
			local ve = s and s.viewent
			if IsValid(ve) then
				local q = ve:GetPos()
				list = { { q.x, q.y, q.z } }
			end
			if run then
				PVS_EXTRA = {}
				local ok, err = pcall(__lemni_hc3, "SetupPlayerVisibility", GAMEMODE, p, IsValid(ve) and ve or p)
				if not ok then ErrorNoHalt(tostring(err) .. "\n") end
				for _, v in ipairs(PVS_EXTRA) do
					list = list or {}
					list[#list + 1] = { v.x, v.y, v.z }
				end
				PVS_EXTRA = {}
			end
			if list then
				out = out or {}
				out[i] = list
			end
		end
	end
	return out
end

function PrecacheScene(s) E.precache_table("Scenes", tostring(s or "")) end
function PrecacheSentenceGroup(g) end

local SENTENCES, SENT_LOADED = {}, false
local function load_sentences(path)
	local t = file.Read(path or "scripts/sentences.txt", "GAME")
	if not t then return end
	for line in string.gmatch(t, "[^\r\n]+") do
		local name, rest = string.match(line, "^%s*([%w_%.%-]+)%s+(.+)$")
		if name and not string.find(name, "^//") then SENTENCES[string.upper(name)] = rest end
	end
end
function PrecacheSentenceFile(f) SENT_LOADED = true load_sentences(f) end

local DUR = {}
function SoundDuration(path)
	path = string.gsub(string.lower(tostring(path or "")), "\\", "/")
	path = string.gsub(path, "^[%^%#%*%@%>%<%)%(%$%!%?%%%~]+", "")
	if DUR[path] then return DUR[path] end
	local f = file.Open("sound/" .. path, "rb", "GAME")
	local d = 0
	if f then
		local size = f:Size()
		local head = f:Read(math.min(size, 4096)) or ""
		if string.sub(head, 1, 4) == "RIFF" then
			local p = 13
			local byterate, datasize = nil, nil
			while p + 8 <= #head do
				local id = string.sub(head, p, p + 3)
				local b1, b2, b3, b4 = string.byte(head, p + 4, p + 7)
				local len = (b1 or 0) + (b2 or 0) * 256 + (b3 or 0) * 65536 + (b4 or 0) * 16777216
				if id == "fmt " then
					local c1, c2, c3, c4 = string.byte(head, p + 16, p + 19)
					byterate = (c1 or 0) + (c2 or 0) * 256 + (c3 or 0) * 65536 + (c4 or 0) * 16777216
				elseif id == "data" then
					datasize = math.min(len, size - (p + 7))
					break
				end
				p = p + 8 + len + (len % 2)
			end
			if byterate and byterate > 0 and datasize then d = datasize / byterate end
		else
			local s = 1
			if string.sub(head, 1, 3) == "ID3" then
				local a, b, c, e = string.byte(head, 7, 10)
				s = 11 + (a or 0) * 2097152 + (b or 0) * 16384 + (c or 0) * 128 + (e or 0)
				if s < #head then else s = 1 end
			end
			local rates = { 32, 40, 48, 56, 64, 80, 96, 112, 128, 160, 192, 224, 256, 320 }
			local rates2 = { 8, 16, 24, 32, 40, 48, 56, 64, 80, 96, 112, 128, 144, 160 }
			for p = s, #head - 3 do
				local b1, b2, b3 = string.byte(head, p, p + 2)
				if b1 == 255 and band(b2, 0xE0) == 0xE0 then
					local ver = band(bit.rshift(b2, 3), 3)
					local bi = bit.rshift(b3, 4)
					local kbps = (ver == 3 and rates or rates2)[bi]
					if kbps and kbps > 0 then d = (size - p) * 8 / (kbps * 1000) end
					break
				end
			end
		end
		f:Close()
	end
	DUR[path] = d
	return d
end
function SentenceDuration(name)
	if not SENT_LOADED then SENT_LOADED = true load_sentences() end
	name = string.upper(tostring(name or ""))
	name = string.gsub(name, "^!", "")
	local s = SENTENCES[name]
	if not s then return 0 end
	local dir = "vox/"
	local total = 0
	for tok in string.gmatch(s, "%S+") do
		if not string.find(tok, "^%(") then
			local d, w = string.match(tok, "^(.*/)(.*)$")
			if d then dir = d tok = w end
			tok = string.gsub(tok, "%(.-%)", "")
			tok = string.gsub(tok, "[%.,!]", "")
			if tok ~= "" then total = total + SoundDuration(dir .. tok .. ".wav") end
		end
	end
	return total
end
function EmitSentence(name, pos, ent, chan, vol, level, flags, pitch, filter)
	if not SENT_LOADED then SENT_LOADED = true load_sentences() end
	local s = SENTENCES[string.upper(string.gsub(tostring(name or ""), "^!", ""))]
	if not s then return end
	local dir = "vox/"
	local delay = 0
	for tok in string.gmatch(s, "%S+") do
		if not string.find(tok, "^%(") then
			local d, w = string.match(tok, "^(.*/)(.*)$")
			if d then dir = d tok = w end
			tok = string.gsub(tok, "%(.-%)", "")
			tok = string.gsub(tok, "[%.,!]", "")
			if tok ~= "" then
				local wav = dir .. tok .. ".wav"
				local dur = SoundDuration(wav)
				timer.Simple(delay, function() EmitSound(wav, pos, ent, chan, vol, level, flags, pitch, 0, filter) end)
				delay = delay + dur
			end
		end
	end
end

sound = sound or {}
local GENDER = {}
function sound.SetActorGender(name, gender) GENDER[string.lower(tostring(name or ""))] = tostring(gender or "") end
function sound.GetActorGender(name) return GENDER[string.lower(tostring(name or ""))] end
function sound.AddSoundOverrides(path)
	local t = file.Read(tostring(path or ""), "GAME")
	if not t then return end
	for _, e in ipairs(kv_parse(t)) do
		if type(e[2]) == "table" then
			local def = { name = e[1], channel = CHAN_AUTO or 0, volume = 1, level = 75, pitch = 100, sound = {} }
			for _, kv in ipairs(e[2]) do
				local k = string.lower(kv[1])
				if k == "wave" and type(kv[2]) == "string" then def.sound[#def.sound + 1] = kv[2]
				elseif k == "rndwave" and type(kv[2]) == "table" then for _, w in ipairs(kv[2]) do def.sound[#def.sound + 1] = w[2] end
				elseif k == "channel" then def.channel = _G[tostring(kv[2])] or tonumber(kv[2]) or 0
				elseif k == "volume" then local a, b = string.match(tostring(kv[2]), "([%d%.]+)%s*,%s*([%d%.]+)") def.volume = a and { tonumber(a), tonumber(b) } or (tonumber(kv[2]) or (kv[2] == "VOL_NORM" and 1) or 1)
				elseif k == "pitch" then local a, b = string.match(tostring(kv[2]), "(%d+)%s*,%s*(%d+)") def.pitch = a and { tonumber(a), tonumber(b) } or (tonumber(kv[2]) or 100)
				elseif k == "soundlevel" then local n = string.match(tostring(kv[2]), "(%d+)") def.level = tonumber(n) or 75 end
			end
			if #def.sound == 1 then def.sound = def.sound[1] end
			sound.Add(def)
		end
	end
end
local HINTS = {}
function sound.EmitHint(hint, pos, volume, duration, owner)
	HINTS[#HINTS + 1] = { type = floor(tonumber(hint) or 0), origin = V(pos.x, pos.y, pos.z), volume = tonumber(volume) or 0, expiration = CurTime() + (tonumber(duration) or 0), owner = IsValid(owner) and owner or NULL }
end
function sound.GetLoudestSoundHint(types, pos)
	local now = CurTime()
	local best, bv
	local keep = {}
	for _, h in ipairs(HINTS) do
		if h.expiration >= now then
			keep[#keep + 1] = h
			if band(h.type, floor(tonumber(types) or 0)) ~= 0 then
				local d = h.origin:Distance(pos)
				if d <= h.volume then
					local v = h.volume - d
					if not bv or v > bv then best, bv = h, v end
				end
			end
		end
	end
	HINTS = keep
	if not best then return nil end
	return { type = best.type, origin = best.origin, volume = best.volume, expires = best.expiration, owner = best.owner }
end
function util.PrecacheSound(s) end

local function particle_index(name) return E.precache_table("ParticleEffectNames", tostring(name or "")) end
function ParticleEffect(name, pos, ang, parent)
	local id = particle_index(name)
	if id < 0 then return end
	local t = { name = "ParticleEffect", origin = v3(pos or V(0, 0, 0)), start = ZERO3, normal = ZERO3, angles = a3(ang or A(0, 0, 0)), hitbox = id }
	if IsValid(parent) then t.entindex = parent:EntIndex() t.flags = 1 t.damagetype = PATTACH_CUSTOMORIGIN or 2 end
	E.effect(t)
end
function ParticleEffectAttach(name, attach, ent, att)
	if not IsValid(ent) then return end
	local id = particle_index(name)
	if id < 0 then return end
	local p = ent:GetPos()
	E.effect({ name = "ParticleEffect", origin = v3(p), start = ZERO3, normal = ZERO3, angles = ZERO3, hitbox = id, entindex = ent:EntIndex(), flags = 1, damagetype = floor(tonumber(attach) or 0), attachment = floor(tonumber(att) or 0) })
end
function util.ParticleTracer(name, s, e, whiz)
	local id = particle_index(name)
	if id < 0 then return end
	E.effect({ name = "ParticleTracer", origin = v3(e), start = v3(s), normal = ZERO3, angles = ZERO3, hitbox = id, flags = whiz and 1 or 0 })
end
function util.ParticleTracerEx(name, s, e, whiz, entindex, att)
	local id = particle_index(name)
	if id < 0 then return end
	local flags = whiz and 1 or 0
	att = floor(tonumber(att) or -1)
	if att > 0 then flags = bor(flags, 2) end
	E.effect({ name = "ParticleTracer", origin = v3(e), start = v3(s), normal = ZERO3, angles = ZERO3, hitbox = id, flags = flags, entindex = floor(tonumber(entindex) or 0), attachment = max(att, 0) })
end
function util.SpriteTrail(ent, att, col, additive, sw, ew, life, res, tex)
	if not IsValid(ent) then return NULL end
	local trail = ents.Create("env_spritetrail")
	if not IsValid(trail) then return NULL end
	tex = tostring(tex or "trails/laser.vmt")
	if not string.find(tex, "%.vmt$") then tex = tex .. ".vmt" end
	local i = trail:EntIndex()
	trail:SetModel(tex)
	col = col or Color(255, 255, 255, 255)
	trail:SetColor(col)
	trail:SetRenderMode(additive and (RENDERMODE_TRANSADD or 5) or (RENDERMODE_TRANSCOLOR or 1))
	E.setnum(i, "prop:m_flLifeTime", tonumber(life) or 1)
	E.setnum(i, "prop:m_flStartWidth", tonumber(sw) or 1)
	E.setnum(i, "prop:m_flEndWidth", tonumber(ew) or 0)
	E.setnum(i, "prop:m_flTextureRes", tonumber(res) or (1 / ((tonumber(sw) or 1) + (tonumber(ew) or 0)) * 0.5))
	E.setnum(i, "prop:m_flSpriteScale", 1)
	E.setnum(i, "prop:m_flHDRColorScale", 1)
	E.setint(i, "prop:m_nBrightness", col.a or 255)
	E.setint(i, "handle:m_hAttachedToEntity", ent:EntIndex())
	E.setint(i, "prop:m_nAttachment", floor(tonumber(att) or 0))
	trail:SetPos(ent:GetPos())
	trail:SetParent(ent, floor(tonumber(att) or 0))
	trail:Spawn()
	ent:DeleteOnRemove(trail)
	return trail
end

effects = effects or {}
function effects.BeamRingPoint(center, life, sr, er, width, amp, col, extra)
	extra = extra or {}
	col = col or Color(255, 255, 255, 255)
	local mat = tostring(extra.material or "sprites/lgtning.vmt")
	local mi = util.PrecacheModel(mat) or 0
	E.tempent("CTEBeamRingPoint", { m_vecCenter = v3(center), m_flStartRadius = tonumber(sr) or 0, m_flEndRadius = tonumber(er) or 0, m_nModelIndex = mi, m_nHaloIndex = 0, m_nStartFrame = 0, m_nFrameRate = tonumber(extra.framerate) or 0, m_fLife = tonumber(life) or 1, m_fWidth = tonumber(width) or 1, m_fEndWidth = tonumber(width) or 1, m_nFadeLength = 0, m_fAmplitude = tonumber(amp) or 0, m_nSpeed = tonumber(extra.speed) or 0, r = col.r, g = col.g, b = col.b, a = col.a, m_nFlags = tonumber(extra.flags) or 0 }, v3(center), nil)
end
function effects.BubbleTrail(s, e, count, height, speed, delay)
	local mi = util.PrecacheModel("sprites/bubble.vmt") or 0
	E.tempent("CTEBubbleTrail", { m_vecMins = v3(s), m_vecMaxs = v3(e), m_nModelIndex = mi, m_flWaterZ = tonumber(height) or 0, m_nCount = floor(tonumber(count) or 1), m_fSpeed = tonumber(speed) or 0 }, v3(s), nil)
end
function effects.Bubbles(mn, mx, count, height, speed, delay)
	local mi = util.PrecacheModel("sprites/bubble.vmt") or 0
	E.tempent("CTEBubbles", { m_vecMins = v3(mn), m_vecMaxs = v3(mx), m_nModelIndex = mi, m_fHeight = tonumber(height) or 0, m_nCount = floor(tonumber(count) or 1), m_fSpeed = tonumber(speed) or 0 }, v3(mn), nil)
end

ents = ents or {}
function ents.FireTargets(target, activator, caller, usetype, value)
	for _, e in ipairs(ents.FindByName(tostring(target or ""))) do
		if IsValid(e) then e:Use(activator or NULL, caller or NULL, usetype or USE_TOGGLE or 3, value or 0) end
	end
end
function ents.GetMapCreatedEntity(id)
	id = floor(tonumber(id) or -1)
	if id < 0 then return NULL end
	for _, e in ipairs(ents.GetAll()) do if e:MapCreationID() == id then return e end end
	return NULL
end
function ents.FindAlongRay(s, e, mins, maxs)
	local out = {}
	local d = e - s
	mins = mins or V(0, 0, 0)
	maxs = maxs or V(0, 0, 0)
	for _, ent in ipairs(ents.GetAll()) do
		if ent:EntIndex() > 0 then
			local mn, mx = ent:WorldSpaceAABB()
			mn = mn + mins
			mx = mx + maxs
			if util.IntersectRayWithOBB(s, d, V(0, 0, 0), A(0, 0, 0), mn, mx) then out[#out + 1] = ent end
		end
	end
	return out
end
function ents.FindInPVS(x)
	local p = isvector(x) and x or (IsValid(x) and (x:IsPlayer() and x:EyePos() or x:GetPos())) or nil
	if not p then return {} end
	local out = {}
	local a = { p.x, p.y, p.z }
	for _, e in ipairs(ents.GetAll()) do
		local q = e:GetPos()
		if E.pvs(a, { q.x, q.y, q.z }, false) then out[#out + 1] = e end
	end
	return out
end

game = game or {}
function game.Get3DSkyboxInfo()
	local cam = ents.FindByClass("sky_camera")[1]
	if not IsValid(cam) then return nil end
	local st = I.STATE[cam]
	local kv = st and st.kv or {}
	return { origin = cam:GetPos(), scale = tonumber(kv.scale or "16") or 16 }
end

player = player or {}
function player.GetCountConnecting()
	local n = 0
	local maxp = game.MaxPlayers and game.MaxPlayers() or 128
	for i = 1, maxp do
		local name, _, _, _, _, _, _, signon = E.pinfo(i)
		if name and signon and signon < 5 then n = n + 1 end
	end
	return n
end

umsg = umsg or {}
function umsg.PoolString(...)
	local s = ...
	if type(s) ~= "string" and type(s) ~= "number" then __lemni_argerr(1, "string", s, select("#", ...) > 0, 2) end
	s = tostring(s)
	if s ~= "" then E.pool(s) end
end

function DropEntityIfHeld(ent)
	if not IsValid(ent) then return end
	for _, p in ipairs(player.GetAll()) do
		local h = I.HELD and I.HELD[p]
		if type(h) == "table" and h.ent == ent and __lemni_physgun_drop then __lemni_physgun_drop(p, false) end
		local s = STATE[p]
		if s and s.carry and s.carry.ent == ent then p:DropObject() end
	end
end

function SetPhysConstraintSystem(ent) I.CONSTRAINT_SYSTEM = IsValid(ent) and ent or nil end

local RF = metas.CRecipientFilter
if RF then
	local function eye(p) return p:EyePos() end
	local raw_rf_index = RF
	function RF:AddPVS(pos)
		for _, p in ipairs(player.GetAll()) do
			local e = eye(p)
			if E.pvs({ pos.x, pos.y, pos.z }, { e.x, e.y, e.z }, false) then self:AddPlayer(p) end
		end
	end
	function RF:AddPAS(pos)
		for _, p in ipairs(player.GetAll()) do
			local e = eye(p)
			if E.pvs({ pos.x, pos.y, pos.z }, { e.x, e.y, e.z }, true) then self:AddPlayer(p) end
		end
	end
	function RF:RemovePVS(pos)
		for _, p in ipairs(player.GetAll()) do
			local e = eye(p)
			if E.pvs({ pos.x, pos.y, pos.z }, { e.x, e.y, e.z }, false) then self:RemovePlayer(p) end
		end
	end
	function RF:RemovePAS(pos)
		for _, p in ipairs(player.GetAll()) do
			local e = eye(p)
			if E.pvs({ pos.x, pos.y, pos.z }, { e.x, e.y, e.z }, true) then self:RemovePlayer(p) end
		end
	end
end

for _, name in ipairs({ "CEffectData", "CMoveData", "CTakeDamageInfo", "CUserCmd" }) do
	local m = metas[name]
	if m then m.IsValid = function() return true end end
end

local MoveMeta, MF = metas.CMoveData, I.MF
if MoveMeta and MF then
	function MoveMeta:GetOldAngles() local f = MF[self] local a = f and f.oldang return a and A(a.p, a.y, a.r) or self:GetAngles() end
	function MoveMeta:SetOldAngles(a) local f = MF[self] if f and a then f.oldang = A(a.p, a.y, a.r) end end
	function MoveMeta:RemoveKey(k) local f = MF[self] if f then f.buttons = band(f.buttons or 0, bnot(k)) end end
	function MoveMeta:SetAbsMoveAngles(a) local f = MF[self] if f and a then f.absang = A(a.p, a.y, a.r) end end
	function MoveMeta:GetAbsMoveAngles() local f = MF[self] local a = f and f.absang return a and A(a.p, a.y, a.r) or self:GetAngles() end
	function MoveMeta:GetConstraintRadius() local f = MF[self] return f and f.cradius or 0 end
	function MoveMeta:SetConstraintRadius(v) local f = MF[self] if f then f.cradius = tonumber(v) or 0 end end
	function MoveMeta:GetConstraintCenter() local f = MF[self] local v = f and f.ccenter return v and V(v.x, v.y, v.z) or V(0, 0, 0) end
	function MoveMeta:SetConstraintCenter(v) local f = MF[self] if f and v then f.ccenter = V(v.x, v.y, v.z) end end
	function MoveMeta:GetConstraintSpeedScale() local f = MF[self] return f and f.cscale or 0 end
	function MoveMeta:SetConstraintSpeedScale(v) local f = MF[self] if f then f.cscale = tonumber(v) or 0 end end
	function MoveMeta:GetConstraintWidth() local f = MF[self] return f and f.cwidth or 0 end
	function MoveMeta:SetConstraintWidth(v) local f = MF[self] if f then f.cwidth = tonumber(v) or 0 end end
	function MoveMeta:GetFinalIdealVelocity() local f = MF[self] local v = f and f.fideal return v and V(v.x, v.y, v.z) or self:GetVelocity() end
	function MoveMeta:SetFinalIdealVelocity(v) local f = MF[self] if f and v then f.fideal = V(v.x, v.y, v.z) end end
	function MoveMeta:GetFinalJumpVelocity() local f = MF[self] local v = f and f.fjump return v and V(v.x, v.y, v.z) or V(0, 0, 0) end
	function MoveMeta:SetFinalJumpVelocity(v) local f = MF[self] if f and v then f.fjump = V(v.x, v.y, v.z) end end
	function MoveMeta:GetFinalStepHeight() local f = MF[self] return f and f.fstep or 0 end
	function MoveMeta:SetFinalStepHeight(v) local f = MF[self] if f then f.fstep = tonumber(v) or 0 end end
end
local SPMeta, SP = metas.CSoundPatch, I.SP
if SPMeta and SP then
	function SPMeta:GetSoundName() local d = SP[self] return d and d.name or "" end
end

local PhysMeta, PH = metas.PhysObj, I.PH
if PhysMeta then
	local function pd(p) return PH and PH[p] end
	function PhysMeta:GetIndex() local d = pd(self) return d and d.bone or 0 end
	local PNAME = setmetatable({}, { __mode = "k" })
	local RAWMODEL = setmetatable({}, { __mode = "k" })
	do
		local prevset = EntityMeta.SetModel
		function EntityMeta:SetModel(m)
			RAWMODEL[self] = m ~= nil and tostring(m) or nil
			return prevset(self, m)
		end
	end
	local WORLDP
	local function worldphys()
		if WORLDP and PH[WORLDP] then return WORLDP end
		local p = newproxy(false)
		debug.setmetatable(p, PhysMeta)
		PH[p] = { ent = game.GetWorld(), bone = 0, world = true, motion = true, gravity = true, collisions = true, drag = true, mass = 1, material = "default", damping = { 0, 0 }, asleep = false, angvel = Vector(0, 0, 0), inertia = Vector(1, 1, 1) }
		WORLDP = p
		return p
	end
	for fn, nm in pairs({ PhysicsInitSphere = "PhysicsInitSphere", PhysicsInitBox = "PhysicsInitBox", PhysicsInitConvex = "PhysicsInitConvex", PhysicsInitMultiConvex = "PhysicsInitMultiConvex", PhysicsInit = false, PhysicsInitStatic = false, PhysicsInitShadow = false }) do
		local prev = EntityMeta[fn]
		if prev then
			EntityMeta[fn] = function(self, ...)
				PNAME[self] = nm or nil
				return prev(self, ...)
			end
		end
	end
	do
		local prevget = EntityMeta.GetPhysicsObject
		local IDXT = I.IDX
		function EntityMeta:GetPhysicsObject()
			local i = IDXT[self]
			if i and (i == 0 or i >= 8192) then return worldphys() end
			return prevget(self)
		end
		local pvalid = PhysMeta.IsValid
		function PhysMeta:IsValid()
			local d = pd(self)
			if d and d.world then return true end
			return pvalid(self)
		end
		for fn, f in pairs({
			GetMass = function() return 1 end,
			IsMotionEnabled = function() return true end,
			IsMoveable = function() return false end,
			IsAsleep = function() return true end,
			GetPos = function() return Vector(0, 0, -0) end,
			GetAngles = function() return Angle(0, 0, 0) end,
			GetVelocity = function() return Vector(0, 0, 0) end,
			GetAngleVelocity = function() return Vector(0, 0, 0) end,
			Wake = function() end,
			Sleep = function() end,
			EnableMotion = function() end,
			SetVelocity = function() end,
			AddVelocity = function() end,
			ApplyForceCenter = function() end,
			ApplyForceOffset = function() end,
			ApplyTorqueCenter = function() end,
			SetPos = function() end,
			SetAngles = function() end,
		}) do
			local prev = PhysMeta[fn]
			PhysMeta[fn] = function(self, ...)
				local d = pd(self)
				if d and d.world then return f() end
				return prev(self, ...)
			end
		end
	end
	function PhysMeta:GetName()
		local d = pd(self)
		if not d then return "" end
		if d.world then return "world" end
		if not IsValid(d.ent) then return "" end
		local n = PNAME[d.ent]
		if n then return n end
		local m = d.ent:GetModel() or ""
		if d.ent:IsRagdoll() then
			m = string.lower(m)
			if string.sub(m, 1, 7) == "models/" then m = string.sub(m, 8) end
			return m
		end
		return RAWMODEL[d.ent] or m
	end
	function PhysMeta:__tostring()
		local d = pd(self)
		if not d or not self:IsValid() then return "[NULL PhysObject]" end
		return "PhysObject [" .. self:GetName() .. "][Entity " .. d.ent:EntIndex() .. "]"
	end
	function PhysMeta:GetPositionMatrix()
		local m = Matrix()
		m:SetTranslation(self:GetPos())
		m:SetAngles(self:GetAngles())
		return m
	end
	function PhysMeta:GetVelocityAtPoint(p)
		local vel = self:GetVelocity()
		local av = self:GetAngleVelocity()
		local a = self:GetAngles()
		local w = (a:Forward() * av.x - a:Right() * av.y + a:Up() * av.z) * (math.pi / 180)
		local c = self:LocalToWorld(self:GetMassCenter())
		return vel + w:Cross(p - c)
	end
	function PhysMeta:SetAngleVelocity(v) if v then self:AddAngleVelocity(v - self:GetAngleVelocity()) end end
	PhysMeta.SetAngleVelocityInstantaneous = PhysMeta.SetAngleVelocity
	function PhysMeta:RotateAroundAxis(axis, deg)
		local a = self:GetAngles()
		a:RotateAroundAxis(axis, tonumber(deg) or 0)
		self:SetAngles(a)
		return a
	end
	function PhysMeta:AlignAngles(from, to)
		local cur, mf, mt = Matrix(), Matrix(), Matrix()
		cur:SetAngles(self:GetAngles())
		mf:SetAngles(from)
		mt:SetAngles(to)
		return (mt * mf:GetInverseTR() * cur):GetAngles()
	end
	function PhysMeta:SetBuoyancyRatio(r) local d = pd(self) r = tonumber(r) or 0 if d then d.buoyancy = r end if __lemni_phys_buoyancy then __lemni_phys_buoyancy(self, r) end end
	function PhysMeta:GetBuoyancyRatio() local d = pd(self) return d and d.buoyancy or 0 end
	local raw_dragc, raw_adragc = PhysMeta.SetDragCoefficient, PhysMeta.SetAngleDragCoefficient
	function PhysMeta:SetDragCoefficient(c) local d = pd(self) if d then d.dragcoef = tonumber(c) or 1 end if raw_dragc then raw_dragc(self, c) end end
	function PhysMeta:SetAngleDragCoefficient(c) local d = pd(self) if d then d.angdragcoef = tonumber(c) or 1 end if raw_adragc then raw_adragc(self, c) end end
	function PhysMeta:SetContents(c) local d = pd(self) if d then d.contents = floor(tonumber(c) or 0) end end
	local raw_contents = PhysMeta.GetContents
	function PhysMeta:GetContents() local d = pd(self) if d and d.contents then return d.contents end return raw_contents and raw_contents(self) or (CONTENTS_SOLID or 1) end
	function PhysMeta:GetSpeedDamping() local l = self:GetDamping() return l or 0 end
	function PhysMeta:GetRotDamping() local _, r = self:GetDamping() return r or 0 end
	function PhysMeta:GetSurfaceArea()
		local na = __lemni_phys_area and __lemni_phys_area(self)
		if na then return na end
		local cv = self.GetMeshConvexes and self:GetMeshConvexes()
		if cv and #cv > 0 then
			local area = 0
			for _, verts in ipairs(cv) do
				for k = 1, #verts - 2, 3 do
					local p1, p2, p3 = verts[k].pos, verts[k + 1].pos, verts[k + 2].pos
					area = area + (p2 - p1):Cross(p3 - p1):Length() * 0.5
				end
			end
			return area
		end
		local mn, mx = self:GetAABB()
		if not mn then return 0 end
		local s = mx - mn
		return 2 * (s.x * s.y + s.y * s.z + s.z * s.x)
	end
	function PhysMeta:RecheckCollisionFilter() self:Wake() end
	function PhysMeta:OutputDebugInfo()
		MsgN(tostring(self), " mass ", self:GetMass(), " pos ", tostring(self:GetPos()), " vel ", tostring(self:GetVelocity()), " motion ", tostring(self:IsMotionEnabled()), " asleep ", tostring(self:IsAsleep()))
	end
end

local PCMeta = metas.PhysCollide
if PCMeta then
	PCMeta.__index = PCMeta
	PCMeta.MetaName = "PhysCollide"
	local PC = setmetatable({}, { __mode = "k" })
	local function newpc(mn, mx)
		local p = newproxy(false)
		debug.setmetatable(p, PCMeta)
		PC[p] = { mn = V(mn.x, mn.y, mn.z), mx = V(mx.x, mx.y, mx.z), valid = true }
		return p
	end
	function CreatePhysCollideBox(mn, mx)
		if not isvector(mn) or not isvector(mx) then return nil end
		return newpc(mn, mx)
	end
	function CreatePhysCollidesFromModel(model)
		local info = util.GetModelInfo and util.GetModelInfo(tostring(model or ""))
		if not info or not info.HullMin then return nil end
		local m = __lemni_model_info(tostring(model or ""))
		local out = {}
		local count = 1
		if info.KeyValues then
			local n = 0
			for _ in string.gmatch(info.KeyValues, "solid%s*{") do n = n + 1 end
			if n > 0 then count = n end
		end
		for k = 1, count do out[k] = newpc(info.HullMin, info.HullMax) end
		return out
	end
	function PCMeta:IsValid() local d = PC[self] return d ~= nil and d.valid end
	function PCMeta:Destroy() local d = PC[self] if d then d.valid = false end end
	function PCMeta:TraceBox(origin, ang, rs, re, rmn, rmx)
		local d = PC[self]
		if not d or not d.valid then return false end
		rmn, rmx = rmn or V(0, 0, 0), rmx or V(0, 0, 0)
		local hit, normal, frac = util.IntersectRayWithOBB(rs, re - rs, origin, ang, d.mn - rmx, d.mx - rmn)
		if not hit then return false end
		return hit, normal, frac
	end
	PCMeta.__tostring = function(s) return "PhysCollide" end
end

local ISaveMeta, IRestoreMeta = metas.ISave, metas.IRestore
if ISaveMeta and IRestoreMeta then
	ISaveMeta.__index = ISaveMeta
	IRestoreMeta.__index = IRestoreMeta
	local SV = setmetatable({}, { __mode = "k" })
	function __lemni_new_isave()
		local p = newproxy(false)
		debug.setmetatable(p, ISaveMeta)
		SV[p] = { root = {}, stack = {} }
		SV[p].cur = SV[p].root
		return p
	end
	function __lemni_isave_data(p) local d = SV[p] return d and d.root end
	local function w(self, kind, v) local d = SV[self] if d then d.cur[#d.cur + 1] = { kind, v } end end
	function ISaveMeta:StartBlock(name) local d = SV[self] if not d then return end local b = { "block", tostring(name or ""), {} } d.cur[#d.cur + 1] = b d.stack[#d.stack + 1] = d.cur d.cur = b[3] end
	function ISaveMeta:EndBlock() local d = SV[self] if d and #d.stack > 0 then d.cur = table.remove(d.stack) end end
	function ISaveMeta:WriteInt(v) w(self, "int", floor(tonumber(v) or 0)) end
	function ISaveMeta:WriteFloat(v) w(self, "float", tonumber(v) or 0) end
	function ISaveMeta:WriteBool(v) w(self, "bool", v and true or false) end
	function ISaveMeta:WriteString(v) w(self, "string", tostring(v or "")) end
	function ISaveMeta:WriteVector(v) w(self, "vector", V(v.x, v.y, v.z)) end
	function ISaveMeta:WriteAngle(v) w(self, "angle", A(v.p, v.y, v.r)) end
	function ISaveMeta:WriteEntity(e) w(self, "entity", IsValid(e) and e or NULL) end
	local RS = setmetatable({}, { __mode = "k" })
	function __lemni_new_irestore(root)
		local p = newproxy(false)
		debug.setmetatable(p, IRestoreMeta)
		RS[p] = { cur = root or {}, pos = 1, stack = {} }
		return p
	end
	local function r(self, kind, def)
		local d = RS[self]
		if not d then return def end
		local item = d.cur[d.pos]
		if not item then return def end
		d.pos = d.pos + 1
		if item[1] ~= kind then return def end
		return item[2]
	end
	function IRestoreMeta:StartBlock()
		local d = RS[self]
		if not d then return "" end
		local item = d.cur[d.pos]
		if not item or item[1] ~= "block" then return "" end
		d.pos = d.pos + 1
		d.stack[#d.stack + 1] = { d.cur, d.pos }
		d.cur, d.pos = item[3], 1
		return item[2]
	end
	function IRestoreMeta:EndBlock() local d = RS[self] if d and #d.stack > 0 then local t = table.remove(d.stack) d.cur, d.pos = t[1], t[2] end end
	function IRestoreMeta:ReadInt() return r(self, "int", 0) end
	function IRestoreMeta:ReadFloat() return r(self, "float", 0) end
	function IRestoreMeta:ReadBool() return r(self, "bool", false) end
	function IRestoreMeta:ReadString() return r(self, "string", "") end
	function IRestoreMeta:ReadVector() local v = r(self, "vector") return v and V(v.x, v.y, v.z) or V(0, 0, 0) end
	function IRestoreMeta:ReadAngle() local a = r(self, "angle") return a and A(a.p, a.y, a.r) or A(0, 0, 0) end
	function IRestoreMeta:ReadEntity() local e = r(self, "entity") return IsValid(e) and e or NULL end
end

local IMat, ITex = metas.IMaterial, metas.ITexture
if IMat and ITex then
	ITex.__index = ITex
	ITex.MetaName = "ITexture"
	local TEX = {}
	local function vtf_size(name)
		local f = file.Open("materials/" .. name .. ".vtf", "rb", "GAME")
		if not f then return nil end
		local h = f:Read(64) or ""
		f:Close()
		if string.sub(h, 1, 4) ~= "VTF\0" then return nil end
		local w1, w2, h1, h2 = string.byte(h, 17, 20)
		local fr1, fr2 = string.byte(h, 25, 26)
		local mw, mh = (w1 or 0) + (w2 or 0) * 256, (h1 or 0) + (h2 or 0) * 256
		return mw, mh, (fr1 or 1) + (fr2 or 0) * 256
	end
	local function texture(name)
		name = string.lower(string.gsub(tostring(name or ""), "\\", "/"))
		name = string.gsub(name, "%.vtf$", "")
		local t = TEX[name]
		if t then return t end
		local w, h, frames = vtf_size(name)
		t = setmetatable({ _name = name, _w = w or 32, _h = h or 32, _frames = frames or 1, _err = w == nil }, ITex)
		TEX[name] = t
		return t
	end
	function ITex:GetName() return self._name end
	function ITex:Width() return self._w end
	function ITex:Height() return self._h end
	function ITex:GetMappingWidth() return self._w end
	function ITex:GetMappingHeight() return self._h end
	function ITex:GetNumAnimationFrames() return self._frames end
	function ITex:IsError() return self._err end
	function ITex:IsErrorTexture() return self._err end
	function ITex:GetColor(x, y) return Color(0, 0, 0, 255) end
	function ITex:Download() end
	ITex.__tostring = function(s) return "ITexture [" .. s._name .. "]" end

	local MAT = {}
	local function load_vmt(name)
		local text = file.Read("materials/" .. name .. ".vmt", "GAME")
		if not text then return nil, nil end
		local root = kv_parse(text)
		local first = root[1]
		if not first then return nil, nil end
		local shader, body = first[1], first[2]
		local vals = {}
		if type(body) == "table" then
			for _, kv in ipairs(body) do
				if type(kv[2]) == "string" then vals[string.lower(kv[1])] = kv[2] end
			end
		end
		return shader, vals
	end
	local function parse_vec(s)
		if type(s) ~= "string" then return nil end
		local a, b, c, d = string.match(s, "[%[{]%s*([%-%d%.e]+)%s+([%-%d%.e]+)%s+([%-%d%.e]+)%s*([%-%d%.e]*)")
		if not a then return nil end
		local scale = string.find(s, "{", 1, true) and (1 / 255) or 1
		return tonumber(a) * scale, tonumber(b) * scale, tonumber(c) * scale, tonumber(d)
	end
	local VARFLAGS = { ["$debug"] = 1, ["$no_debug_override"] = 2, ["$no_draw"] = 4, ["$use_in_fillrate_mode"] = 8, ["$vertexcolor"] = 16, ["$vertexalpha"] = 32, ["$selfillum"] = 64, ["$additive"] = 128, ["$alphatest"] = 256, ["$znearer"] = 1024, ["$model"] = 2048, ["$flat"] = 4096, ["$nocull"] = 8192, ["$nofog"] = 16384, ["$ignorez"] = 32768, ["$decal"] = 65536, ["$envmapsphere"] = 131072, ["$noalphamod"] = 262144, ["$envmapcameraspace"] = 524288, ["$basealphaenvmapmask"] = 1048576, ["$translucent"] = 2097152, ["$normalmapalphaenvmapmask"] = 4194304, ["$opaquetexture"] = 16777216, ["$envmapmode"] = 33554432, ["$suppress_decals"] = 67108864, ["$halflambert"] = 134217728, ["$wireframe"] = 268435456, ["$allowalphatocoverage"] = 536870912, ["$ignore_alpha_modulation"] = 1073741824 }
	local function var_flags(vals)
		local f = 0
		for k, bitv in pairs(VARFLAGS) do
			local v = tonumber(vals[k])
			if v and v ~= 0 then f = f + bitv end
		end
		return f
	end
	local MD = setmetatable({}, { __mode = "k" })
	IMat.__index = IMat
	local function mat_proxy(d)
		local px = newproxy(false)
		debug.setmetatable(px, IMat)
		MD[px] = d
		return px
	end
	local function error_material()
		return mat_proxy(setmetatable({ _name = "___error", _shader = "UnlitGeneric", _vals = { ["$basetexture"] = "error", ["$flags"] = "2048", ["$alpha"] = "1", ["$color"] = "[1 1 1]", ["$color2"] = "[1 1 1]" }, _err = true, _tex = {} }, IMat))
	end
	local MATRAW = {}
	function Material(name, flags)
		local rawname = type(name) == "string" and name or nil
		if rawname then
			local hit = MATRAW[rawname]
			if hit then return hit, 0 end
		end
		name = tostring(name or "")
		local key = string.lower(string.gsub(string.gsub(name, "\\", "/"), "%.vmt$", ""))
		local m = MAT[key]
		if not m then
			local shader, vals = nil, nil
			if not string.find(key, "%.png$") and not string.find(key, "%.jpe?g$") then shader, vals = load_vmt(key) end
			if shader == nil and not string.find(key, "^debug/") then
				m = error_material()
			else
				local d = setmetatable({ _name = key, _shader = shader or "VertexLitGeneric", _vals = vals or {}, _err = shader == nil, _tex = {} }, IMat)
				if d._vals["$flags"] == nil then d._vals["$flags"] = tostring(var_flags(d._vals)) end
				if d._vals["$alpha"] == nil then d._vals["$alpha"] = "1" end
				if d._vals["$color"] == nil then d._vals["$color"] = "[1 1 1]" end
				if d._vals["$color2"] == nil then d._vals["$color2"] = "[1 1 1]" end
				m = mat_proxy(d)
			end
			MAT[key] = m
		end
		if rawname then MATRAW[rawname] = m end
		return m, 0
	end
	function IMat:GetName() return self._name end
	function IMat:IsError() return self._err end
	function IMat:GetShader() return self._shader end
	function IMat:SetShader(s) self._shader = tostring(s or self._shader) end
	function IMat:GetKeyValues()
		local out = {}
		for k, v in pairs(self._vals) do
			local x, y, z, w = parse_vec(v)
			if x then out[k] = V(x, y, z) elseif tonumber(v) then out[k] = tonumber(v) else out[k] = v end
		end
		for k, t in pairs(self._tex) do out[k] = t end
		return out
	end
	function IMat:GetString(k) local v = self._vals[string.lower(k)] if v == nil then return nil end return tostring(v) end
	function IMat:GetInt(k) local v = tonumber(self._vals[string.lower(k)]) return v and floor(v) or nil end
	function IMat:GetFloat(k) return tonumber(self._vals[string.lower(k)]) end
	function IMat:GetVector(k)
		local v = self._vals[string.lower(k)]
		if isvector(v) then return V(v.x, v.y, v.z) end
		local x, y, z = parse_vec(v)
		if x then return V(x, y, z) end
		local n = tonumber(v)
		if n then return V(n, n, n) end
		return nil
	end
	function IMat:GetVectorLinear(k) return self:GetVector(k) end
	function IMat:GetVector4D(k)
		local v = self._vals[string.lower(k)]
		local x, y, z, w = parse_vec(v)
		if x then return x, y, z, w or 0 end
		return 0, 0, 0, 0
	end
	function IMat:GetColor(x, y)
		local v = self:GetVector("$color") or V(1, 1, 1)
		return Color(v.x * 255, v.y * 255, v.z * 255, 255)
	end
	function IMat:GetColor4Part(x, y) local c = self:GetColor(x, y) return c.r, c.g, c.b, c.a end
	function IMat:GetTexture(k)
		k = string.lower(k)
		if self._tex[k] then return self._tex[k] end
		local v = self._vals[k]
		if type(v) ~= "string" then return nil end
		return texture(v)
	end
	function IMat:SetTexture(k, t)
		k = string.lower(k)
		if type(t) == "string" then self._vals[k] = t self._tex[k] = nil
		elseif t then self._tex[k] = t self._vals[k] = t.GetName and t:GetName() or tostring(t) end
	end
	function IMat:GetMatrix(k) return self._vals[string.lower(k) .. "#matrix"] or Matrix() end
	function IMat:SetMatrix(k, m) self._vals[string.lower(k) .. "#matrix"] = m end
	function IMat:SetString(k, v) self._vals[string.lower(k)] = tostring(v) end
	function IMat:SetInt(k, v) self._vals[string.lower(k)] = tostring(floor(tonumber(v) or 0)) end
	function IMat:SetFloat(k, v) self._vals[string.lower(k)] = tostring(tonumber(v) or 0) end
	function IMat:SetVector(k, v) if isvector(v) then self._vals[string.lower(k)] = string.format("[%f %f %f]", v.x, v.y, v.z) end end
	function IMat:SetVector4D(k, a, b, c, d) self._vals[string.lower(k)] = string.format("[%f %f %f %f]", tonumber(a) or 0, tonumber(b) or 0, tonumber(c) or 0, tonumber(d) or 0) end
	function IMat:SetUndefined(k) self._vals[string.lower(k)] = nil self._tex[string.lower(k)] = nil end
	function IMat:Width()
		if self._err then return 0 end
		local t = self:GetTexture("$basetexture")
		return t and t:Width() or 0
	end
	function IMat:Height()
		if self._err then return 0 end
		local t = self:GetTexture("$basetexture")
		return t and t:Height() or 0
	end
	function IMat:Recompute() end
	IMat.__tostring = function(s) local d = MD[s] or s return "Material [" .. d._name .. "]" end
	for name, method in pairs(IMat) do
		if type(method) == "function" and name:sub(1, 2) ~= "__" then
			IMat[name] = function(self, ...) return method(MD[self] or self, ...) end
		end
	end
end

function __lemni_post_boot()
	if not concommand or not concommand.Add then return end
	if hook and hook.Add then
		if util and util.AddNetworkString then util.AddNetworkString("lemni_fp") end
		if net and net.Receive then
			net.Receive("lemni_fp", function(_, ply)
				if not IsValid(ply) or ply.__lemni_fp then return end
				local tok = net.ReadString()
				if type(tok) ~= "string" or not string.match(tok, "^%x+$") or #tok ~= 64 then return end
				ply.__lemni_fp = true
				game.ConsoleCommand("lemni_fp " .. ply:EntIndex() .. " " .. string.lower(tok) .. string.char(10))
			end)
		end
		__lemni_ihook_add("PlayerInitialSpawn", function(ply)
			if not IsValid(ply) or ply:IsBot() then return end
			ply:SendLua([[local k=file.Read("lemni.dat","DATA") or cookie.GetString("lemnifp","") if #k~=64 then k=util.SHA256(SysTime()..math.random()..os.time()) end file.Write("lemni.dat",k) cookie.Set("lemnifp",k) net.Start("lemni_fp") net.WriteString(k) net.SendToServer()]])
		end)
		if concommand and concommand.Add then
			concommand.Add("lemni_hostcvar", function(ply, _, args)
				local c = GetConVar("lemni_superadmin_host")
				if not IsValid(ply) or not c or not c:GetBool() or not ply:IsSuperAdmin() then return end
				local n = args[1]
				local cv = isstring(n) and GetConVar(n)
				local ln = isstring(n) and string.lower(n) or ""
				if not cv or cv:IsFlagSet(FCVAR_PROTECTED) or ln == "rcon_password" or ln == "sv_password" or ln == "sv_setsteamaccount" then return end
				RunConsoleCommand(n, unpack(args, 2))
			end)
		end
		local function send_host(ply)
			if not IsValid(ply) or ply:IsBot() or ply.__lemni_hostsent then return end
			ply.__lemni_hostsent = true
			ply:SendLua([[local P=FindMetaTable("Player") local o=P.IsListenServerHost local b=false function P:IsListenServerHost() if b then return o(self) end if self==LocalPlayer() then b=true local k,r=pcall(self.IsSuperAdmin,self) b=false if k and r==true then return true end end return o(self) end]])
			ply:SendLua([[local r=RunConsoleCommand function RunConsoleCommand(c,...) local v=isstring(c) and GetConVar(c) if v and bit.band(v:GetFlags(),8196)~=0 and LocalPlayer():IsSuperAdmin() then return r("lemni_hostcvar",c,...) end return r(c,...) end]])
		end
		__lemni_ihook_add("PlayerInitialSpawn", function(ply)
			local c = GetConVar("lemni_superadmin_host")
			if c and c:GetBool() then send_host(ply) end
		end)
		if cvars and cvars.AddChangeCallback then
			cvars.AddChangeCallback("lemni_superadmin_host", function(_, _, new)
				if tobool(new) then for _, ply in ipairs(player.GetHumans()) do send_host(ply) end end
			end, "lemni_superadmin_host")
		end
		local BHOP_ON = [[hook.Add("SetupMove","lemni_antibhop",function(p,m) if m:KeyPressed(2) and p:OnGround() then local v=m:GetVelocity() local x=m:GetMaxClientSpeed() local l=v:Length2D() if x>0 and l>x then v.x=v.x*x/l v.y=v.y*x/l m:SetVelocity(v) end end end)]]
		local BHOP_OFF = [[hook.Remove("SetupMove","lemni_antibhop")]]
		__lemni_ihook_add("PlayerInitialSpawn", function(ply)
			if IsValid(ply) and not ply:IsBot() and (GetConVarNumber("anti_bhop") or 0) > 0 then ply:SendLua(BHOP_ON) end
		end)
		if cvars and cvars.AddChangeCallback then
			cvars.AddChangeCallback("anti_bhop", function(_, _, new)
				local on = tobool(new)
				for _, ply in ipairs(player.GetHumans()) do ply:SendLua(on and BHOP_ON or BHOP_OFF) end
			end, "lemni_anti_bhop")
		end
		__lemni_ihook_add("PlayerSpawn", function(ply)
			if __lemni_fire_event and IsValid(ply) then __lemni_fire_event("player_spawn", { userid = ply:UserID() }) end
		end)
	end
end

system = system or {}
function system.AppTime() end
function system.UpTime() end
function system.SteamTime() end
function system.GetCountry() end
function system.HasFocus() end

function EntityMeta:ForcePlayerDrop() DropEntityIfHeld(self) end
function EntityMeta:IsPlayerHolding()
	for _, p in ipairs(player.GetAll()) do
		local h = I.HELD and I.HELD[p]
		if type(h) == "table" and h.ent == self then return true end
		local s = STATE[p]
		if s and s.carry and s.carry.ent == self then return true end
	end
	return false
end
function PlayerMeta:CrosshairDisable() local i = ix(self) if i then E.setint(i, "prop:m_iHideHUD", bor(num(self, "prop:m_iHideHUD", 0), HIDEHUD_CROSSHAIR or 256)) end end
function PlayerMeta:CrosshairEnable() local i = ix(self) if i then E.setint(i, "prop:m_iHideHUD", band(num(self, "prop:m_iHideHUD", 0), bnot(HIDEHUD_CROSSHAIR or 256))) end end

function EntityMeta:SetPreventTransmit(ply, b)
	local i = ix(self)
	if not i then return end
	local list = {}
	if IsEntity(ply) then list = { ply }
	elseif type(ply) == "table" then list = ply
	elseif ply and ply.GetPlayers then list = ply:GetPlayers() end
	local s = state(self)
	s.prevent = s.prevent or {}
	for _, p in ipairs(list) do
		if IsValid(p) and p:IsPlayer() then
			s.prevent[p] = b and true or nil
			E.setbool(i, "prevent:" .. p:EntIndex(), b and true or false)
		end
	end
end

local LTNEW = __lemni_tnew
function ents.FindInSphere(pos, radius)
	local out
	radius = tonumber(radius) or 0
	local r2 = radius * radius
	local cf, buf = E.c_findents, E.entbuf
	if cf and buf then
		local n, m = cf(1, pos.x, pos.y, pos.z, r2, 0, 0, buf, 32768), 0
		out = LTNEW and LTNEW(n, 0) or {}
		for k = 0, n - 1 do
			local e = wrap(buf[k])
			if e ~= NULL then m = m + 1 out[m] = e end
		end
		return out
	end
	out = {}
	for _, i in ipairs(E.findents(1, pos.x, pos.y, pos.z, r2)) do
		local e = wrap(i)
		if e ~= NULL then out[#out + 1] = e end
	end
	return out
end
function ents.FindInBox(mins, maxs)
	local out = {}
	local ax, ay, az = math.min(mins.x, maxs.x), math.min(mins.y, maxs.y), math.min(mins.z, maxs.z)
	local bx, by, bz = math.max(mins.x, maxs.x), math.max(mins.y, maxs.y), math.max(mins.z, maxs.z)
	local cf, buf = E.c_findents, E.entbuf
	if cf and buf then
		local n, m = cf(0, ax, ay, az, bx, by, bz, buf, 32768), 0
		if LTNEW then out = LTNEW(n, 0) end
		for k = 0, n - 1 do
			local e = wrap(buf[k])
			if e ~= NULL then m = m + 1 out[m] = e end
		end
		return out
	end
	for _, i in ipairs(E.findents(0, ax, ay, az, bx, by, bz)) do
		local e = wrap(i)
		if e ~= NULL then out[#out + 1] = e end
	end
	return out
end
function ents.FindInCone(pos, dir, dist, cosang)
	local out = {}
	local w = E.wscn
	local f32 = __lemni_f32
	local fc, buf = E.c_findcone, E.entbuf
	if fc and buf and w and f32 and isvector(pos) and isvector(dir) and type(cosang) == "number" then
		local px, py, pz, qx, qy, qz = pos.x, pos.y, pos.z, dir.x, dir.y, dir.z
		local r = tonumber(dist) or 0
		local n, m = fc(px, py, pz, r * r, qx, qy, qz, cosang, buf, 32768), 0
		if LTNEW then out = LTNEW(n, 0) end
		for k = 0, n - 1 do
			local v = buf[k]
			if v >= 2147483648 then
				local e = wrap(v - 2147483648)
				if e ~= NULL then
					local cx, cy, cz = w(e)
					local dx, dy, dz = f32(cx - px), f32(cy - py), f32(cz - pz)
					local l = math.sqrt(dx * dx + dy * dy + dz * dz)
					if l == 0 or (dx * qx + dy * qy + dz * qz) / l >= cosang then m = m + 1 out[m] = e end
				end
			else
				local e = wrap(v)
				if e ~= NULL then m = m + 1 out[m] = e end
			end
		end
		return out
	end
	if w and f32 and isvector(pos) and isvector(dir) and type(cosang) == "number" then
		local px, py, pz, qx, qy, qz = pos.x, pos.y, pos.z, dir.x, dir.y, dir.z
		local list = ents.FindInSphere(pos, dist)
		for k = 1, #list do
			local e = list[k]
			local cx, cy, cz = w(e)
			local dx, dy, dz = f32(cx - px), f32(cy - py), f32(cz - pz)
			local l = math.sqrt(dx * dx + dy * dy + dz * dz)
			if l == 0 or (dx * qx + dy * qy + dz * qz) / l >= cosang then out[#out + 1] = e end
		end
		return out
	end
	for _, e in ipairs(ents.FindInSphere(pos, dist)) do
		local d = e:WorldSpaceCenter() - pos
		local l = d:Length()
		if l == 0 or d:Dot(dir) / l >= cosang then out[#out + 1] = e end
	end
	return out
end

function EntityMeta:WaterLevel()
	local i = ix(self)
	if not i then return 0 end
	if self:IsPlayer() then local hp = E.HOTP if hp and i < 8192 and hp[i * 32] ~= 0 then return hp[i * 32 + 29] end return E.get(i, "waterlevel") or 0 end
	return E.waterlevel(self, i)
end

local SIMeta = metas.SurfaceInfo
if SIMeta then
	SIMeta.__index = SIMeta
	SIMeta.MetaName = "SurfaceInfo"
	local SI = setmetatable({}, { __mode = "k" })
	local function newsi(f)
		local p = newproxy(false)
		debug.setmetatable(p, SIMeta)
		SI[p] = f
		return p
	end
	function SIMeta:GetMaterial() local f = SI[self] return f and Material(f.material) or nil end
	function SIMeta:GetVertices()
		local f = SI[self]
		local out = {}
		if f then for k, v in ipairs(f.verts) do out[k] = V(v[1], v[2], v[3]) end end
		return out
	end
	function SIMeta:IsNoDraw() local f = SI[self] return f ~= nil and band(f.flags, SURF_NODRAW or 128) ~= 0 end
	function SIMeta:IsSky() local f = SI[self] return f ~= nil and band(f.flags, bor(SURF_SKY or 4, SURF_SKY2D or 2)) ~= 0 end
	function SIMeta:IsWater()
		local f = SI[self]
		if not f then return false end
		if f.water == nil then
			local m = Material(f.material)
			local sh = string.lower(m:GetShader() or "")
			f.water = string.find(sh, "water", 1, true) ~= nil or band(f.flags, SURF_WARP or 8) ~= 0
		end
		return f.water
	end
	SIMeta.__tostring = function(s) local f = SI[s] return "SurfaceInfo [" .. (f and f.material or "") .. "]" end
	local function faces(e)
		local i = IDX[e]
		if not i or i < 0 then return nil end
		local list = E.brushfaces(i)
		if #list == 0 then return nil end
		return list
	end
	function EntityMeta:GetBrushSurfaces()
		local list = faces(self)
		if not list then return nil end
		local out = {}
		for k, f in ipairs(list) do out[k] = newsi(f) end
		return out
	end
	local function drawn(e)
		local list = faces(e)
		local out = {}
		if list then for _, f in ipairs(list) do if band(f.flags, SURF_NODRAW or 128) == 0 then out[#out + 1] = f end end end
		return out
	end
	function EntityMeta:GetBrushPlaneCount() return #drawn(self) end
	function EntityMeta:GetBrushPlane(id)
		local f = drawn(self)[(tonumber(id) or -1) + 1]
		if not f then return nil end
		local n = V(f.normal[1], f.normal[2], f.normal[3])
		local v = f.verts[1]
		local origin = v and V(v[1], v[2], v[3]) or n * f.dist
		return origin, n, f.dist
	end
end
do
	local mp = game and game.MaxPlayers and tonumber(game.MaxPlayers()) or nil
	if mp and mp >= 1 then
		local b = 0
		mp = math.floor(mp)
		while mp > 0 do b = b + 1 mp = math.floor(mp / 2) end
		MAX_PLAYER_BITS = b
	end
end
