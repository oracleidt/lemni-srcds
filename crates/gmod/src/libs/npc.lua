local I = __lemni_int
local IDX, E, state, wrap, num, call_ent = I.IDX, I.E, I.state, I.wrap, I.num, I.call_ent
local SCRIPTED, CLASSES, TABLES, STATE, eidx = I.SCRIPTED, I.CLASSES, I.TABLES, I.STATE, I.eidx
local metas = __lemni_metas
local EntityMeta, NPCMeta = metas.Entity, metas.NPC
local V, A = __lemni_vec, __lemni_ang
local minfo = function(m) local r = __lemni_model_info(m) if not r and type(m) == "string" and string.lower(string.sub(m, -4)) == ".mdl" then r = __lemni_model_info("models/error.mdl") end return r end
local floor, abs, sqrt, min, max, random = math.floor, math.abs, math.sqrt, math.min, math.max, math.random
local sin, cos, atan2, rad, deg = math.sin, math.cos, math.atan2, math.rad, math.deg

local D_ER, D_HT, D_FR, D_LI, D_NU = 0, 1, 2, 3, 4
local MASK_NPCSOLID, MASK_BLOCKLOS, MASK_SHOT = 33701899, 16449, 1174421507
local DMG_BULLET, DMG_SLASH, DMG_CLUB, DMG_SHOCK, DMG_BURN, DMG_POISON, DMG_BUCKSHOT = 2, 4, 128, 256, 8, 131072, 536870912
local CHAN_WEAPON, CHAN_VOICE = 1, 2
local EF_BONEMERGE, EF_NODRAW, EF_BONEMERGE_FASTCULL = 1, 32, 128

local NPCS = {}
local ANIM = {}
local SQUADS = {}
local PROJ = {}

local function valid(e)
	local i = IDX[e]
	if not i or i < 0 then return false end
	local s = E.serial(i)
	return s ~= nil
end

local function cvnum(name, def)
	local cv = GetConVar and GetConVar(name)
	if not cv and CreateConVar then cv = CreateConVar(name, tostring(def), 0) end
	if not cv then return def end
	return cv:GetFloat()
end
local function skill(name, def) local cv = GetConVar and GetConVar(name) if not cv then return def end return cv:GetFloat() end

local function normyaw(a)
	a = a % 360
	if a > 180 then a = a - 360 end
	return a
end
local function yawto(a, b) return deg(atan2(b.y - a.y, b.x - a.x)) end
local function dist2d(a, b) local dx, dy = a.x - b.x, a.y - b.y return sqrt(dx * dx + dy * dy) end
local function fwd_of(yaw) local r = rad(yaw) return V(cos(r), sin(r), 0) end

local HULLS = {
	[0] = { -13, -13, 0, 13, 13, 72 }, [1] = { -20, -20, -20, 20, 20, 20 }, [2] = { -15, -15, 0, 15, 15, 72 }, [3] = { -12, -12, 0, 12, 12, 24 },
	[4] = { -35, -35, 0, 35, 35, 32 }, [5] = { -16, -16, 0, 16, 16, 64 }, [6] = { -8, -8, -4, 8, 8, 4 }, [7] = { -40, -40, 0, 40, 40, 100 },
	[8] = { -38, -38, -38, 38, 38, 38 }, [9] = { -18, -18, 0, 18, 18, 100 },
}

local default_disp
do
	local REL_ROWS = { [0] = "44444444444444444444444444", "44331113311411111131144431", "43331144414421111132244431", "43331144414411111131244432", "41113441114111111111144411", "41111341114112114111444114", "44444444444444444444444444", "44441244444422444432424442", "44441244414411111131424441", "41111244133114444411444413", "41111444133144444411424413", "44441244414411111141444441", "41111441114144144414444424", "41111441144114444411444414", "41111444144114444411444414", "41111444144114444411444414", "41111444133143333314344413", "41111444144144444414444414", "43331243314411111141444431", "41111441114142124414444411", "41111441144114444411444414", "41111444144114444411444414", "44444444444444444444444444", "11111441111111111114111441", "43341444414414114131444144", "41111441133114444411444413" }
	local REL_OVERRIDE = { npc_citizen = { npc_turret_floor = D_NU }, npc_vortigaunt = { npc_turret_floor = D_NU }, npc_alyx = { npc_turret_floor = D_FR, npc_antlion = D_FR, npc_antlionguard = D_FR }, npc_barney = { npc_turret_floor = D_FR }, npc_fisherman = { npc_turret_floor = D_FR } }
	default_disp = function(me, them, mycls, theircls)
		if mycls == "npc_gman" then return D_NU end
		local ov = mycls and REL_OVERRIDE[mycls]
		if ov and theircls and ov[theircls] then return ov[theircls] end
		local r = REL_ROWS[me]
		if not r or them < 0 or them > 25 then return D_NU end
		return tonumber(r:sub(them + 1, them + 1))
	end
end

local NW = {
	weapon_pistol = { t = "pistol", dmg = 3, rate = 0.5, burst = { 1, 3 }, rest = { 0.3, 0.6 }, spread = 0.04, sound = "Weapon_Pistol.NPC_Single", tracer = "Tracer", clip = 18, range = 1200, ammo = "Pistol", model = "models/weapons/w_pistol.mdl" },
	weapon_357 = { t = "pistol", dmg = 30, rate = 0.8, burst = { 1, 1 }, rest = { 0.8, 1.4 }, spread = 0.02, sound = "Weapon_357.Single", tracer = "Tracer", clip = 6, range = 1500, ammo = "357", model = "models/weapons/w_357.mdl" },
	weapon_alyxgun = { t = "pistol", dmg = 3, rate = 0.1, burst = { 4, 7 }, rest = { 0.3, 0.6 }, spread = 0.04, sound = "Weapon_Alyx_Gun.NPC_Single", tracer = "Tracer", clip = 30, range = 1200, ammo = "AlyxGun", model = "models/weapons/w_alyx_gun.mdl" },
	weapon_smg1 = { t = "smg", dmg = 3, rate = 0.075, burst = { 2, 5 }, rest = { 0.3, 0.6 }, spread = 0.05, sound = "Weapon_SMG1.NPC_Single", tracer = "Tracer", clip = 45, range = 1400, ammo = "SMG1", model = "models/weapons/w_smg1.mdl" },
	weapon_ar2 = { t = "ar2", dmg = 8, rate = 0.1, burst = { 2, 5 }, rest = { 0.3, 0.6 }, spread = 0.03, sound = "Weapon_AR2.NPC_Single", tracer = "AR2Tracer", clip = 30, range = 2048, ammo = "AR2", model = "models/weapons/w_irifle.mdl" },
	weapon_shotgun = { t = "shotgun", dmg = 3, pellets = 8, rate = 0.7, burst = { 1, 3 }, rest = { 0.3, 0.6 }, spread = 0.087, sound = "Weapon_Shotgun.NPC_Single", tracer = "Tracer", clip = 6, range = 700, ammo = "Buckshot", dmgtype = DMG_BULLET + DMG_BUCKSHOT, model = "models/weapons/w_shotgun.mdl" },
	weapon_annabelle = { t = "shotgun", dmg = 30, rate = 1.5, burst = { 1, 3 }, rest = { 1, 1.5 }, spread = 0.02, sound = "Weapon_Shotgun.NPC_Single", tracer = "Tracer", clip = 2, range = 1800, ammo = "357", model = "models/weapons/w_annabelle.mdl" },
	weapon_crossbow = { t = "ar2", dmg = 50, rate = 2.0, burst = { 1, 1 }, rest = { 1.5, 2.5 }, spread = 0.0, sound = "Weapon_Crossbow.Single", clip = 1, range = 2500, ammo = "XBowBolt", model = "models/weapons/w_crossbow.mdl" },
	weapon_rpg = { t = "rpg", rocket = true, dmg = 100, rate = 3, burst = { 1, 1 }, rest = { 2.5, 4 }, sound = "Weapon_RPG.NPC_Single", clip = 1, range = 3000, minrange = 256, ammo = "RPG_Round", model = "models/weapons/w_rocket_launcher.mdl" },
	weapon_stunstick = { t = "melee", melee = { range = 48, dmg = 20, dmgtype = DMG_CLUB + DMG_SHOCK, act = "melee", sound = "Weapon_StunStick.Swing", hit = "Weapon_StunStick.Melee_Hit", hitfrac = 0.35, cooldown = 0.5 }, model = "models/weapons/w_stunbaton.mdl" },
	weapon_crowbar = { t = "melee", melee = { range = 48, dmg = 25, dmgtype = DMG_CLUB, act = "melee", sound = "Weapon_Crowbar.Single", hit = "Weapon_Crowbar.Melee_Hit", hitfrac = 0.35, cooldown = 0.5 }, model = "models/weapons/w_crowbar.mdl" },
}
local HOLD_TO_T = { pistol = "pistol", revolver = "pistol", duel = "pistol", smg = "smg", ar2 = "ar2", crossbow = "ar2", shotgun = "shotgun", rpg = "rpg", melee = "melee", melee2 = "melee", knife = "melee", fist = "melee" }

local BASEACT = {
	idle = { "ACT_IDLE" }, angry = { "ACT_IDLE_ANGRY", "ACT_IDLE" }, walk = { "ACT_WALK", "ACT_RUN", "ACT_WALK_RIFLE", "ACT_RUN_RIFLE" }, run = { "ACT_RUN", "ACT_WALK", "ACT_RUN_RIFLE", "ACT_WALK_RIFLE" },
	attack = { "ACT_RANGE_ATTACK_SMG1", "ACT_RANGE_ATTACK1", "ACT_IDLE_ANGRY" }, melee = { "ACT_MELEE_ATTACK1", "ACT_MELEE_ATTACK_SWING" }, reload = { "ACT_RELOAD" },
	leap = { "ACT_RANGE_ATTACK1", "ACT_JUMP" }, fly = { "ACT_FLY", "ACT_IDLE" }, cower = { "ACT_COWER", "ACT_IDLE" }, land = { "ACT_LAND", "ACT_IDLE" },
	zap = { "ACT_RANGE_ATTACK1" }, flee = { "ACT_RUN_PROTECTED", "ACT_RUN_PANICKED", "ACT_RUN", "ACT_WALK" },
}
local WACT = {
	pistol = { idle = { "ACT_IDLE_PISTOL" }, angry = { "ACT_IDLE_ANGRY_PISTOL", "ACT_RANGE_ATTACK_PISTOL" }, walk = { "ACT_WALK_PISTOL" }, run = { "ACT_RUN_PISTOL" }, attack = { "ACT_RANGE_ATTACK_PISTOL" }, reload = { "ACT_RELOAD_PISTOL" } },
	smg = { idle = { "ACT_IDLE_SMG1", "ACT_IDLE_SMG1_RELAXED" }, angry = { "ACT_IDLE_ANGRY_SMG1" }, walk = { "ACT_WALK_RIFLE" }, run = { "ACT_RUN_RIFLE" }, attack = { "ACT_RANGE_ATTACK_SMG1" }, reload = { "ACT_RELOAD_SMG1" } },
	ar2 = { idle = { "ACT_IDLE_AR2", "ACT_IDLE_SMG1" }, angry = { "ACT_IDLE_ANGRY_AR2", "ACT_IDLE_ANGRY_SMG1" }, walk = { "ACT_WALK_AR2", "ACT_WALK_RIFLE" }, run = { "ACT_RUN_AR2", "ACT_RUN_RIFLE" }, attack = { "ACT_RANGE_ATTACK_AR2", "ACT_RANGE_ATTACK_SMG1" }, reload = { "ACT_RELOAD_AR2", "ACT_RELOAD_SMG1" } },
	shotgun = { idle = { "ACT_IDLE_SHOTGUN_RELAXED", "ACT_IDLE_SMG1" }, angry = { "ACT_IDLE_ANGRY_SHOTGUN", "ACT_IDLE_SHOTGUN_AGITATED", "ACT_IDLE_ANGRY_SMG1" }, walk = { "ACT_WALK_RIFLE" }, run = { "ACT_RUN_RIFLE" }, attack = { "ACT_RANGE_ATTACK_SHOTGUN", "ACT_RANGE_ATTACK_SMG1" }, reload = { "ACT_RELOAD_SHOTGUN", "ACT_RELOAD_SMG1" } },
	rpg = { idle = { "ACT_IDLE_RPG" }, angry = { "ACT_IDLE_ANGRY_RPG" }, walk = { "ACT_WALK_RPG" }, run = { "ACT_RUN_RPG" }, attack = { "ACT_RANGE_ATTACK_RPG" } },
	melee = { angry = { "ACT_IDLE_ANGRY_MELEE" }, melee = { "ACT_MELEE_ATTACK_SWING", "ACT_MELEE_ATTACK1" } },
}

local citizen_model
do
local CIT_HEADS = { "male_01", "male_02", "male_03", "male_04", "male_05", "male_06", "male_07", "male_08", "male_09", "female_01", "female_02", "female_03", "female_04", "female_06", "female_07" }
citizen_model = function(e, kv, cur)
	local ct = tonumber(kv.citizentype or "") or 0
	if ct == 4 and cur and cur ~= "" then return cur end
	if ct == 0 then
		local map = string.lower(game.GetMap() or "")
		ct = 1
		for _, mt in ipairs({ { "trainstation", 1 }, { "canals", 2 }, { "town", 2 }, { "coast", 2 }, { "prison", 1 }, { "c17", 3 }, { "citadel", 1 } }) do
			if string.find(map, mt[1], 1, true) then ct = mt[2] end
		end
	end
	local sf = e:GetSpawnFlags()
	local dir = "group01"
	if ct == 2 then dir = "group02" elseif ct == 3 then dir = bit.band(sf, 131072) ~= 0 and "group03m" or "group03" end
	local heads = CIT_HEADS
	if bit.band(sf, 4194304) ~= 0 then heads = { "male_01", "male_02", "male_03", "male_04", "male_05", "male_06", "male_07", "male_08", "male_09" }
	elseif bit.band(sf, 8388608) ~= 0 then heads = { "female_01", "female_02", "female_03", "female_04", "female_06", "female_07" } end
	local base = cur and cur ~= "" and cur:lower():gsub("\\", "/"):match("([^/]+)$")
	if base and bit.band(sf, 4194304 + 8388608 + 262144) == 0 then
		return "models/humans/" .. dir .. "/" .. base
	end
	return "models/humans/" .. dir .. "/" .. heads[random(#heads)] .. ".mdl"
end
end

local DEFS
do
local SND_ZOMBIE = { idle = "Zombie.Idle", alert = "Zombie.Alert", pain = "Zombie.Pain", die = "Zombie.Die" }
local ZMELEE = function(dmgcv, dmgdef, range, snd) return { range = range or 55, dmg = { dmgcv, dmgdef }, dmgtype = DMG_SLASH, act = "melee", sound = snd and snd.attack or "Zombie.Attack", hit = snd and snd.hit or "Zombie.AttackHit", miss = snd and snd.miss or "Zombie.AttackMiss", hitfrac = 0.45, cooldown = 0.6 } end

DEFS = {
	npc_citizen = { model = citizen_model, hull = 0, hp = { "sk_citizen_health", 40 }, cls = 2, blood = 0, brain = "human", weapons = true, prof = 1, eye = 64, die = "npc_citizen.die", unarmed = "flee", ally = true },
	npc_alyx = { model = "models/alyx.mdl", hull = 0, hp = { "sk_alyx_health", 80 }, cls = 3, brain = "human", weapons = true, prof = 3, eye = 64, unarmed = "flee", ally = true },
	npc_barney = { model = "models/barney.mdl", hull = 0, hp = 80, cls = 3, brain = "human", weapons = true, prof = 2, eye = 64, unarmed = "flee", ally = true },
	npc_monk = { model = "models/monk.mdl", hull = 0, hp = 100, cls = 3, brain = "human", weapons = true, prof = 3, eye = 64, unarmed = "flee", ally = true },
	npc_kleiner = { model = "models/kleiner.mdl", hull = 0, hp = 8, cls = 3, brain = "human", weapons = true, eye = 64, unarmed = "flee", ally = true },
	npc_eli = { model = "models/eli.mdl", hull = 0, hp = 8, cls = 3, brain = "human", weapons = true, eye = 64, unarmed = "flee", ally = true },
	npc_mossman = { model = "models/mossman.mdl", hull = 0, hp = 8, cls = 3, brain = "human", weapons = true, eye = 64, unarmed = "flee", ally = true },
	npc_magnusson = { model = "models/magnusson.mdl", hull = 0, hp = 8, cls = 3, brain = "human", weapons = true, eye = 64, unarmed = "flee", ally = true },
	npc_breen = { model = "models/breen.mdl", hull = 0, hp = 8, cls = 0, brain = "human", weapons = true, eye = 64, unarmed = "flee" },
	npc_gman = { model = "models/gman.mdl", hull = 0, hp = 8, cls = 3, brain = "static", eye = 64 },
	npc_fisherman = { model = "models/lostcoast/fisherman/fisherman.mdl", hull = 0, hp = 8, cls = 3, brain = "human", weapons = true, eye = 64, unarmed = "flee", ally = true },
	npc_dog = { model = "models/dog.mdl", hull = 2, hp = 999, cls = 3, brain = "static", eye = 70, blood = 3 },
	npc_vortigaunt = { model = "models/vortigaunt.mdl", hull = 2, bounds = { -13, -13, 0, 13, 13, 72 }, hp = { "sk_vortigaunt_health", 100 }, cls = 18, blood = 2, brain = "human", eye = 64, ally = true,
		melee = { range = 60, dmg = { "sk_vortigaunt_dmg_claw", 10 }, dmgtype = DMG_SLASH, act = "melee", sound = "NPC_Vortigaunt.Swing", hit = "NPC_Vortigaunt.Claw", hitfrac = 0.4, cooldown = 0.8 },
		zap = { range = 800, dmg = { "sk_vortigaunt_dmg_zap", 25 }, dmgtype = DMG_SHOCK, act = "zap", sound = "NPC_Vortigaunt.ZapPowerup", hit = "NPC_Vortigaunt.Shoot", hitfrac = 0.65, cooldown = 3 } },
	npc_combine_s = { model = "models/combine_soldier.mdl", hull = 0, hp = { "sk_combine_s_health", 50 }, cls = 9, brain = "human", weapons = true, prof = 2, eye = 64, unarmed = "melee",
		melee = { range = 50, dmg = { "sk_combine_s_kick", 10 }, dmgtype = DMG_CLUB, act = "melee", sound = "NPC_Combine.WeaponBash", hitfrac = 0.4, cooldown = 1.2, knock = 250 } },
	npc_metropolice = { model = "models/police.mdl", hull = 0, hp = { "sk_metropolice_health", 40 }, cls = 14, brain = "human", weapons = true, prof = 1, eye = 64, unarmed = "melee", die = "NPC_MetroPolice.Die", pain = "NPC_MetroPolice.Pain", alert = "NPC_MetroPolice.Alert",
		melee = { range = 50, dmg = { "sk_metropolice_kick", 10 }, dmgtype = DMG_CLUB, act = "melee", sound = "NPC_MetroPolice.Shove", hitfrac = 0.4, cooldown = 1.2, knock = 250 } },
	npc_zombie = { model = "models/zombie/classic.mdl", hull = 0, hp = { "sk_zombie_health", 50 }, cls = 19, blood = 5, brain = "human", eye = 64, snd = SND_ZOMBIE, norun = true, headcrab = { 1 }, melee = ZMELEE("sk_zombie_dmg_one_slash", 10) },
	npc_zombie_torso = { model = "models/zombie/classic_torso.mdl", hull = 3, hp = { "sk_zombie_health", 50 }, cls = 19, blood = 5, brain = "human", eye = 16, snd = SND_ZOMBIE, norun = true, headcrab = { 1 }, melee = ZMELEE("sk_zombie_dmg_one_slash", 10, 40) },
	npc_fastzombie = { model = "models/zombie/fast.mdl", hull = 0, hp = { "sk_fastzombie_health", 50 }, cls = 19, blood = 5, brain = "human", eye = 64, headcrab = { 1 },
		snd = { idle = "NPC_FastZombie.Idle", alert = "NPC_FastZombie.AlertNear", pain = "NPC_FastZombie.Pain", die = "NPC_FastZombie.Die" },
		melee = { range = 50, dmg = { "sk_fastzombie_dmg_slash", 3 }, dmgtype = DMG_SLASH, act = "melee", sound = "NPC_FastZombie.Attack", hit = "NPC_FastZombie.AttackHit", miss = "NPC_FastZombie.AttackMiss", hitfrac = 0.3, cooldown = 0.15 },
		leap = { min = 200, max = 300, dmg = { "sk_fastzombie_dmg_slash", 3 }, dmgtype = DMG_SLASH, act = "leap", sound = "NPC_FastZombie.LeapAttack", hit = "NPC_FastZombie.AttackHit", windup = 0.25, cooldown = 3, t = 0.6 } },
	npc_fastzombie_torso = { model = "models/zombie/fast_torso.mdl", hull = 3, hp = { "sk_fastzombie_health", 50 }, cls = 19, blood = 5, brain = "human", eye = 16, headcrab = { 1 },
		snd = { idle = "NPC_FastZombie.Idle", alert = "NPC_FastZombie.AlertNear", pain = "NPC_FastZombie.Pain", die = "NPC_FastZombie.Die" },
		melee = { range = 40, dmg = { "sk_fastzombie_dmg_slash", 3 }, dmgtype = DMG_SLASH, act = "melee", sound = "NPC_FastZombie.Attack", hit = "NPC_FastZombie.AttackHit", miss = "NPC_FastZombie.AttackMiss", hitfrac = 0.3, cooldown = 0.2 } },
	npc_poisonzombie = { model = "models/zombie/poison.mdl", hull = 0, hp = { "sk_zombie_poison_health", 175 }, cls = 19, blood = 5, brain = "human", eye = 64, norun = true, headcrab = { 1, 2, 3, 4, 5 },
		snd = { idle = "NPC_PoisonZombie.Idle", alert = "NPC_PoisonZombie.Alert", pain = "NPC_PoisonZombie.Pain", die = "NPC_PoisonZombie.Die" },
		melee = { range = 60, dmg = { "sk_zombie_poison_dmg_spit", 20 }, dmgtype = DMG_SLASH, act = "melee", sound = "NPC_PoisonZombie.Attack", hit = "Zombie.AttackHit", miss = "Zombie.AttackMiss", hitfrac = 0.5, cooldown = 1 } },
	npc_zombine = { model = "models/zombie/zombie_soldier.mdl", fallback = "models/zombie/classic.mdl", hull = 0, hp = { "sk_zombie_soldier_health", 100 }, cls = 19, blood = 5, brain = "human", eye = 64, snd = SND_ZOMBIE, headcrab = { 1 }, melee = ZMELEE("sk_zombie_dmg_one_slash", 15) },
	npc_headcrab = { model = "models/headcrabclassic.mdl", drowns = true, hull = 3, collision = 28, hp = { "sk_headcrab_health", 10 }, cls = 12, blood = 1, brain = "human", eye = 10,
		snd = { idle = "NPC_HeadCrab.Idle", alert = "NPC_HeadCrab.Alert", pain = "NPC_HeadCrab.Pain", die = "NPC_HeadCrab.Die" },
		leap = { min = 0, max = 200, dmg = { "sk_headcrab_melee_dmg", 5 }, dmgtype = DMG_SLASH, act = "leap", sound = "NPC_Headcrab.Attack", hit = "NPC_HeadCrab.Bite", windup = 0.5, cooldown = 1.2, t = 0.5 } },
	npc_headcrab_fast = { model = "models/headcrab.mdl", drowns = true, hull = 3, collision = 28, hp = { "sk_headcrab_fast_health", 10 }, cls = 12, blood = 1, brain = "human", eye = 10,
		snd = { idle = "NPC_FastHeadcrab.Idle", alert = "NPC_FastHeadcrab.Alert", pain = "NPC_FastHeadcrab.Pain", die = "NPC_FastHeadcrab.Die" },
		leap = { min = 0, max = 250, dmg = { "sk_headcrab_melee_dmg", 5 }, dmgtype = DMG_SLASH, act = "leap", sound = "NPC_FastHeadcrab.Attack", hit = "NPC_FastHeadcrab.Bite", windup = 0.25, cooldown = 0.8, t = 0.4 } },
	npc_headcrab_black = { model = "models/headcrabblack.mdl", drowns = true, hull = 3, collision = 28, hp = { "sk_headcrab_poison_health", 35 }, cls = 12, blood = 1, brain = "human", eye = 10,
		snd = { idle = "NPC_BlackHeadcrab.Idle", alert = "NPC_BlackHeadcrab.Alert", pain = "NPC_BlackHeadcrab.Pain", die = "NPC_BlackHeadcrab.Die" },
		leap = { min = 0, max = 200, poison = true, dmg = { "sk_headcrab_poison_npc_damage", 20 }, dmgtype = DMG_POISON, act = "leap", sound = "NPC_BlackHeadcrab.Attack", hit = "NPC_BlackHeadcrab.Bite", windup = 0.6, cooldown = 1.5, t = 0.55 } },
	npc_antlion = { model = "models/antlion.mdl", hull = 5, collision = 31, hp = { "sk_antlion_health", 30 }, cls = 4, blood = 4, brain = "human", eye = 30, skins = 4,
		snd = { idle = "NPC_Antlion.Idle", pain = "NPC_Antlion.Pain", die = "NPC_Antlion.Pain" },
		melee = { range = 50, dmg = { "sk_antlion_swipe_damage", 5 }, dmgtype = DMG_SLASH, act = "melee", sound = "NPC_Antlion.MeleeAttackSingle", hitfrac = 0.45, cooldown = 0.3 } },
	npc_antlion_worker = { model = "models/antlion_worker.mdl", hull = 5, hp = { "sk_antlion_worker_health", 60 }, cls = 4, blood = 6, brain = "human", eye = 30,
		snd = { idle = "NPC_Antlion.Idle", pain = "NPC_Antlion.Pain", die = "NPC_Antlion.PoisonBurstExplode" },
		melee = { range = 50, dmg = { "sk_antlion_swipe_damage", 5 }, dmgtype = DMG_SLASH, act = "melee", sound = "NPC_Antlion.MeleeAttackSingle", hitfrac = 0.45, cooldown = 0.3 } },
	npc_antlionguard = { model = "models/antlion_guard.mdl", hull = 7, hp = { "sk_antlionguard_health", 500 }, cls = 4, blood = 4, brain = "human", eye = 80,
		snd = { idle = "NPC_AntlionGuard.GrowlIdle", alert = "NPC_AntlionGuard.Roar", pain = "NPC_AntlionGuard.Pain_Roar", die = "NPC_AntlionGuard.Die" },
		melee = { range = 90, dmg = { "sk_antlionguard_dmg_shove", 10 }, dmgtype = DMG_CLUB, act = "melee", sound = "NPC_AntlionGuard.Shove", hit = "NPC_AntlionGuard.HitHard", hitfrac = 0.4, cooldown = 1, knock = 600, knockup = 300 } },
	npc_hunter = { model = "models/hunter.mdl", hull = 9, hp = { "sk_hunter_health", 210 }, cls = 25, blood = 1, brain = "human", eye = 80,
		snd = { idle = "NPC_Hunter.Idle", alert = "NPC_Hunter.Alert", pain = "NPC_Hunter.Pain", die = "NPC_Hunter.Death" },
		melee = { range = 80, dmg = { "sk_hunter_dmg_one_slash", 20 }, dmgtype = DMG_SLASH, act = "melee", sound = "NPC_Hunter.MeleeAnnounce", hit = "NPC_Hunter.MeleeHit", hitfrac = 0.4, cooldown = 1, knock = 400 } },
	npc_stalker = { model = "models/stalker.mdl", hull = 0, hp = { "sk_stalker_health", 50 }, cls = 17, blood = 0, brain = "human", eye = 60,
		snd = { alert = "NPC_Stalker.Alert", pain = "NPC_Stalker.Pain", die = "NPC_Stalker.Die" },
		gun = { t = "beam", dmg = 3, rate = 0.15, burst = { 6, 12 }, rest = { 0.8, 1.5 }, spread = 0, sound = "NPC_Stalker.BurnFlesh", range = 600, dmgtype = DMG_BURN, clip = 1000, act = "ACT_RANGE_ATTACK1" } },
	npc_crow = { model = "models/crow.mdl", hull = 3, collision = 27, hp = { "sk_crow_health", 1 }, cls = 23, blood = 0, brain = "bird", acts = { fly = { "ACT_FLY" }, land = { "ACT_CROW_LAND", "ACT_LAND", "ACT_IDLE" } }, eye = 8, snd = { idle = "NPC_Crow.Idle", alert = "NPC_Crow.Alert", pain = "NPC_Crow.Pain", die = "NPC_Crow.Die" } },
	npc_pigeon = { model = "models/pigeon.mdl", hull = 3, collision = 27, hp = { "sk_crow_health", 1 }, cls = 23, blood = 0, brain = "bird", acts = { fly = { "ACT_FLY" }, land = { "ACT_CROW_LAND", "ACT_LAND", "ACT_IDLE" } }, eye = 8, snd = { idle = "NPC_Pigeon.Idle" } },
	npc_seagull = { model = "models/seagull.mdl", hull = 3, collision = 27, hp = { "sk_crow_health", 1 }, cls = 23, blood = 0, brain = "bird", acts = { fly = { "ACT_FLY" }, land = { "ACT_CROW_LAND", "ACT_LAND", "ACT_IDLE" } }, eye = 10, snd = { idle = "NPC_Seagull.Idle", pain = "NPC_Seagull.Pain" } },
	npc_manhack = { model = "models/manhack.mdl", hull = 6, collision = 0, movetype = 6, hp = { "sk_manhack_health", 25 }, cls = 13, blood = 3, brain = "manhack", eye = 0, fly = true, loop = "NPC_Manhack.EngineSound1", snd = { die = "NPC_Manhack.Die" },
		melee = { range = 24, dmg = { "sk_manhack_melee_dmg", 20 }, dmgtype = DMG_SLASH, hit = "NPC_Manhack.Slice", cooldown = 0.6 } },
	npc_cscanner = { model = "models/combine_scanner.mdl", hull = 6, movetype = 6, hp = { "sk_scanner_health", 30 }, cls = 16, blood = 3, brain = "scanner", eye = 0, fly = true, loop = "NPC_CScanner.FlyLoop", snd = { idle = "NPC_CScanner.Idle", alert = "NPC_CScanner.Alert", pain = "NPC_CScanner.Pain", die = "NPC_CScanner.Die" } },
	npc_clawscanner = { model = "models/shield_scanner.mdl", hull = 6, movetype = 6, hp = { "sk_scanner_health", 30 }, cls = 16, blood = 3, brain = "scanner", eye = 0, fly = true, loop = "NPC_CScanner.FlyLoop", snd = { idle = "NPC_CScanner.Idle", alert = "NPC_CScanner.Alert", pain = "NPC_CScanner.Pain", die = "NPC_CScanner.Die" } },
	npc_rollermine = { model = "models/roller.mdl", bounds = { -20, -20, -20, 20, 20, 20 }, vphys = true, vbounds = true, sflags = 80, hp = 0, nohealth = true, hull = 1, cls = 9, blood = 3, brain = "roller", eye = 12,
		melee = { range = 30, dmg = { "sk_rollermine_shock", 10 }, dmgtype = DMG_SHOCK, hit = "NPC_RollerMine.Shock", cooldown = 1, knock = 300, knockup = 150 } },
	npc_turret_floor = { model = "models/combine_turrets/floor_turret.mdl", bounds = { -12, -12, 0, 12, 12, 64 }, vphys = true, idlestart = true, hp = 100, cls = 9, blood = 3, brain = "turret", eye = 50,
		gun = { t = "turret", dmg = 3, rate = 0.1, burst = { 6, 12 }, rest = { 0.1, 0.3 }, spread = 0.05, sound = "NPC_FloorTurret.Shoot", tracer = "AR2Tracer", range = 1200, clip = 1000 },
		acts = { open = { "ACT_FLOOR_TURRET_OPEN" }, openidle = { "ACT_FLOOR_TURRET_OPEN_IDLE" }, fire = { "ACT_FLOOR_TURRET_FIRE" }, close = { "ACT_FLOOR_TURRET_CLOSE" }, closed = { "ACT_FLOOR_TURRET_CLOSED_IDLE", "ACT_IDLE" } } },
	npc_turret_ceiling = { model = "models/combine_turrets/ceiling_turret.mdl", movetype = 0, bounds = { -32, -32, -50, 32, 32, 0 }, hp = 1000, cls = 9, blood = 3, brain = "static", eye = -30 },
	npc_combine_camera = { model = "models/combine_camera/combine_camera.mdl", movetype = 0, bounds = { -12, -12, -30, 12, 12, 0 }, hp = 50, cls = 15, blood = 3, brain = "static", eye = -20 },
	npc_barnacle = { model = "models/barnacle.mdl", movetype = 7, nogravity = true, nodrop = true, nostate = true, bounds = { -16, -16, -40, 16, 16, 0 }, hp = { "sk_barnacle_health", 35 }, cls = 5, blood = 1, brain = "static", eye = -10 },
	npc_antlion_grub = { model = "models/antlion_grub.mdl", bounds = { -16, -16, 0, 16, 16, 16 }, hp = 1, cls = 23, blood = 4, brain = "static", eye = 8 },
	npc_strider = { model = "models/combine_strider.mdl", bounds = { -64, -64, -500, 64, 64, 0 }, hp = { "sk_strider_health", 350 }, cls = 9, blood = 3, brain = "static", eye = -50, nogravity = true },
	npc_helicopter = { model = "models/combine_helicopter.mdl", movetype = 3, bounds = { -100, -100, -60, 100, 100, 60 }, hp = 600, cls = 10, blood = 3, brain = "static", eye = 0, fly = true },
	npc_combinegunship = { model = "models/gunship.mdl", movetype = 3, bounds = { -100, -100, -60, 100, 100, 60 }, hp = 600, cls = 10, blood = 3, brain = "static", eye = 0, fly = true },
	npc_combinedropship = { model = "models/combine_dropship.mdl", movetype = 3, bounds = { -200, -200, -100, 200, 200, 100 }, hp = 1000, cls = 9, blood = 3, brain = "static", eye = 0, fly = true },
	npc_bullseye = { hidden = true, bounds = { -16, -16, -16, 16, 16, 16 }, hp = 35, cls = 6, brain = "none", eye = 0, nogravity = true, movetype = 0, sflags = 16, takedamage = 2 },
}
end
local SKIP = { npc_maker = true, npc_template_maker = true, npc_grenade_frag = true, npc_satchel = true, npc_tripmine = true, npc_launcher = true, npc_enemyfinder = true, npc_enemyfinder_combinecannon = true,
	npc_heli_avoidsphere = true, npc_heli_avoidbox = true, npc_heli_nobomb = true, npc_missiledefense = true, npc_spotlight = true, npc_puppet = true, npc_grenade_bugbait = true, npc_contactgrenade = true, npc_concussiongrenade = true }

local function kvget(kv, key)
	local v = kv[key]
	if v ~= nil then return v end
	key = key:lower()
	for k, x in pairs(kv) do if type(k) == "string" and k:lower() == key then return x end end
end

local function setprop(i, k, v) E.setnum(i, "prop:" .. k, v) end
local function setpropi(i, k, v) E.setint(i, "prop:" .. k, floor(v)) end

local function model_acts(m) if not m.__npcacts then m.__npcacts = {} end return m.__npcacts end
local function cands(st, key)
	if key:sub(1, 4) == "ACT_" then return { key } end
	local out = {}
	local d = st.def and st.def.acts and st.def.acts[key]
	if d then for _, n in ipairs(d) do out[#out + 1] = n end end
	local w = st.wtype and WACT[st.wtype]
	if w and w[key] then for _, n in ipairs(w[key]) do out[#out + 1] = n end end
	if key == "run" and st.def and st.def.norun then out[#out + 1] = "ACT_WALK" end
	for _, n in ipairs(BASEACT[key] or {}) do out[#out + 1] = n end
	return out
end
local function act_entry(st, key)
	local m = st.m
	if not m then return nil end
	local cache = model_acts(m)
	local ck = (st.wtype or "") .. "|" .. ((st.def and st.def.norun and key == "run") and "nr" or "") .. key
	local e = cache[ck]
	if e == nil then
		e = false
		for _, n in ipairs(cands(st, key)) do
			local l = m.seqbyact[n:lower()]
			if l and #l > 0 then e = { list = l, name = n } break end
		end
		cache[ck] = e
	end
	return e or nil
end
local function pick(m, list)
	if #list == 1 then return list[1] end
	local total = 0
	for _, s in ipairs(list) do total = total + max(1, m.sequences[s + 1].weight or 1) end
	local r = random() * total
	for _, s in ipairs(list) do
		r = r - max(1, m.sequences[s + 1].weight or 1)
		if r <= 0 then return s end
	end
	return list[#list]
end

local function anim_of(e)
	local i = IDX[e]
	if not i or i < 0 then return nil end
	local st = ANIM[i]
	if st and st.e == e then return st end
	return nil
end
local function new_anim(e)
	local i = IDX[e]
	local st = { e = e, idx = i, seq = -1, cycle = 0, rate = 1, par = 0, posev = {}, m = minfo(e:GetModel() or "") }
	ANIM[i] = st
	return st
end
local function anim_get(e) return anim_of(e) or new_anim(e) end

local function set_seq(st, seq, reset)
	local i = st.idx
	if not st.m then return end
	if seq == nil or seq < 0 then return end
	if seq ~= st.seq or reset then
		st.seq = seq
		st.si = st.m.sequences[seq + 1]
		st.loops = st.si and st.si.looping and true or false
		st.cycle = 0
		st.evc = -1
		st.seqdone = false
		st.par = (st.par + 1) % 8
		setpropi(i, "m_nSequence", seq)
		setpropi(i, "m_nNewSequenceParity", st.par)
		setpropi(i, "m_nResetEventsParity", st.par)
		setprop(i, "m_flCycle", 0)
		E.setint(i, "animtime", 0)
	end
end
local function set_rate(st, r)
	r = r or 1
	if st.rate ~= r then
		st.rate = r
		setprop(st.idx, "m_flPlaybackRate", r)
	end
end
local function play(st, key, force, rate)
	if st.actkey == key and not force and st.seq >= 0 and not (st.seqdone and st.si and not st.si.looping) then
		if rate then set_rate(st, rate) end
		return true
	end
	local en = act_entry(st, key)
	if not en then return false end
	st.actkey = key
	st.actname = en.name
	set_seq(st, pick(st.m, en.list), true)
	set_rate(st, rate or 1)
	return true
end
local function has_act(st, key) return act_entry(st, key) ~= nil end
local function seq_dur(st)
	local si = st.si
	if not si or not si.duration or si.duration <= 0 then return 0.5 end
	return si.duration / max(0.05, st.rate or 1)
end
local function seq_events(st, si, a, b, wrapped)
	local evs = si.events
	if not evs then return end
	local e = st.e
	local t = SCRIPTED[st.idx] and TABLES[e]
	local h = t and t.HandleAnimEvent
	for k = 1, #evs do
		local ev = evs[k]
		local c = ev.cycle
		local hit
		if wrapped then hit = c > a or c <= b else hit = c > a and c <= b end
		if hit then
			local r
			if h then r = call_ent(e, "HandleAnimEvent", ev.event, CurTime(), c, ev.type, ev.options) end
			if r ~= true and ev.options ~= "" then
				if ev.event == 1100 then
					local inp, prm = string.match(ev.options, "^(%S+)%s*(.*)$")
					if inp then __lemni_accept_input(st.idx, inp, prm or "", e, e, true) end
				elseif ev.name == "AE_SV_PLAYSOUND" or ev.event == 1004 or ev.event == 1008 then
					e:EmitSound(ev.options)
				end
			end
		end
	end
end
local function anim_tick(st, dt)
	local si = st.si
	if not si then return end
	do
		local c = st.cycle + dt * (st.rate or 1) / ((si.duration and si.duration > 0) and si.duration or 0.1)
		if si.events and (st.rate or 1) > 0 then
			local a = st.evc or st.cycle
			if c >= 1 and si.looping then seq_events(st, si, a, c - floor(c), true)
			else seq_events(st, si, a, min(c, 1), false) end
		end
		if c >= 1 then
			if si.looping then c = c - floor(c) else c = 1 st.seqdone = true end
		elseif c < 0 then
			if si.looping then c = c - floor(c) else c = 0 end
		end
		st.evc = c
		if c ~= st.cycle then
			st.cycle = c
			setprop(st.idx, "m_flCycle", c)
			E.setint(st.idx, "animtime", 0)
		end
	end
end

local POSEPROP = {}
for k = 0, 23 do POSEPROP[k] = string.format("m_flPoseParameter.%03d", k) end
local function pose_index(m, name)
	local pi = m.__poseidx
	if not pi then
		pi = {}
		for i, p in ipairs(m.pose) do local k = p.name:lower() if pi[k] == nil then pi[k] = i - 1 end end
		m.__poseidx = pi
	end
	local v = pi[name]
	if v == nil then
		v = pi[name:lower()] or false
		pi[name] = v
	end
	return v or nil
end
local posef32 = __lemni_f32
local function posecalc(p, v)
	local s, e = p.start, p["end"]
	v = posef32(v)
	local lp = p.loop
	if lp then
		local wrap = (s + e) / 2 + lp / 2
		v = posef32(v - lp * floor((v + (lp - wrap)) / lp))
	end
	local span = posef32(e - s)
	local n = 0
	if span ~= 0 then n = posef32(posef32(v - s) / span) end
	if n < 0 then n = 0 elseif n > 1 then n = 1 end
	return n, posef32(posef32(n * span) + s)
end
E.posecalc = posecalc
local function set_pose(st, name, val)
	local m = st.m
	if not m then return end
	local pi = type(name) == "number" and name or pose_index(m, name)
	if not pi then return end
	local p = m.pose[pi + 1]
	if not p then return end
	local n, g = posecalc(p, val)
	local raw = st.poseraw
	if not raw then raw = {} st.poseraw = raw end
	raw[pi] = g
	local old = st.posev[pi]
	if not old or abs(old - n) > 0.002 then
		st.posev[pi] = n
		setprop(st.idx, POSEPROP[pi] or string.format("m_flPoseParameter.%03d", pi), n)
	end
end

local function trace_hull(st, a, b, mn, mx)
	return util.TraceHull({ start = a, endpos = b, mins = mn or st.mins, maxs = mx or st.maxs, filter = st.e, mask = MASK_NPCSOLID })
end

local function set_pos(st, p)
	E.setvec(st.idx, "origin", p.x, p.y, p.z)
end

local function step_move(st, pos, dir, dist)
	local sh = st.step or 18
	local up = V(0, 0, sh)
	local start = pos + up
	local tr = trace_hull(st, start, start + dir * dist)
	if tr.StartSolid then
		start = pos + V(0, 0, 1)
		tr = trace_hull(st, start, start + dir * dist)
		if tr.StartSolid then
			local blk = tr.Entity
			if IsValid(blk) and blk ~= game.GetWorld() then
				local c = blk:WorldSpaceCenter() - (pos + V(0, 0, (st.maxs and st.maxs.z or 72) * 0.5))
				c.z = 0
				if c:LengthSqr() > 0.01 and dir:Dot(c:GetNormalized()) >= 0 then return nil end
				local ig = util.TraceHull({ start = start, endpos = start + dir * dist, mins = st.mins, maxs = st.maxs, filter = { st.e, blk }, mask = MASK_NPCSOLID })
				if not ig.StartSolid then
					local dn = util.TraceHull({ start = ig.HitPos, endpos = ig.HitPos - V(0, 0, sh * 2 + 2), mins = st.mins, maxs = st.maxs, filter = { st.e, blk }, mask = MASK_NPCSOLID })
					return dn.Fraction < 1 and dn.HitPos or ig.HitPos, dn.Fraction < 1, dist2d(ig.HitPos, start)
				end
			end
			return pos + dir * dist, true
		end
	end
	local endp = tr.HitPos
	if tr.Fraction < 1 then
		local n = tr.HitNormal
		local d2 = dir - n * dir:Dot(n)
		d2.z = 0
		local l = d2:Length()
		if l > 0.1 then
			d2 = d2 / l
			local tr2 = trace_hull(st, endp, endp + d2 * (dist * (1 - tr.Fraction)))
			if not tr2.StartSolid then endp = tr2.HitPos end
		end
	end
	local moved = dist2d(endp, start)
	if moved < dist * 0.15 then return nil end
	local dn = trace_hull(st, endp, endp - V(0, 0, sh * 2 + 2))
	if dn.StartSolid then return nil end
	if dn.Fraction < 1 and dn.HitNormal.z >= 0.7 then return dn.HitPos, true, moved end
	if not st.allowfall then
		local deep = trace_hull(st, endp, endp - V(0, 0, st.maxdrop or 160))
		if deep.Fraction >= 1 then return nil end
	end
	st.onground = false
	return endp - up, false, moved
end

local function fly_step(st, pos, dir, dist)
	local tr = trace_hull(st, pos, pos + dir * dist)
	if tr.StartSolid then return pos + dir * dist end
	local endp = tr.HitPos
	if tr.Fraction < 1 then
		local n = tr.HitNormal
		local d2 = dir - n * dir:Dot(n)
		local l = d2:Length()
		if l > 0.1 then
			local tr2 = trace_hull(st, endp, endp + (d2 / l) * (dist * (1 - tr.Fraction)))
			if not tr2.StartSolid then endp = tr2.HitPos end
		end
	end
	return endp
end

local function alive(c)
	if not IsValid(c) then return false end
	if c:IsPlayer() then return c:Alive() end
	local st = NPCS[IDX[c]]
	if st then return not st.dead end
	return c:Health() > 0 or c:GetMaxHealth() <= 0
end

local function class_of(c)
	if c:IsPlayer() then return 1 end
	local st = NPCS[IDX[c]]
	if st then return st.cls end
	if c:IsNPC() then
		local t = TABLES[c]
		local mc = t and rawget(t, "m_iClass")
		if mc == nil and t then mc = t.m_iClass end
		if mc then return mc end
	end
	return 0
end

local function disp(st, c)
	local r = st.entrel[c]
	if r then return r[1], r[2] end
	local cls = c:GetClass()
	r = st.classrel[cls]
	if r then return r[1], r[2] end
	if st.scripted then
		local d = call_ent(st.e, "GetRelationship", c)
		if type(d) == "number" then return d, 0 end
	end
	if st.hostile and c:IsPlayer() then return D_HT, 0 end
	return default_disp(st.cls, class_of(c), st.class, cls), 0
end

local function emit(st, snd, lvl, ch)
	if snd and snd ~= "" then st.e:EmitSound(snd, lvl or 75, 100, 1, ch or CHAN_VOICE) end
end
local function snd_of(st, k)
	local d = st.def
	if d[k] then return d[k] end
	return d.snd and d.snd[k]
end
local function voice(st, kind, lvl)
	if __lemni_npc_voice and __lemni_npc_voice(st, kind) then return end
	emit(st, snd_of(st, kind), lvl)
end

local function eye_of(st) local p = st.e:GetPos() return V(p.x, p.y, p.z + (st.eye or 0)) end
local function center_of(c)
	local st = NPCS[IDX[c]]
	if st and st.e == c and st.mins then
		local p = c:GetPos()
		return V(p.x + (st.mins.x + st.maxs.x) * 0.5, p.y + (st.mins.y + st.maxs.y) * 0.5, p.z + (st.mins.z + st.maxs.z) * 0.5)
	end
	return c:WorldSpaceCenter()
end
local function target_pos(c)
	if c:IsPlayer() then local p = c:GetPos() return V(p.x, p.y, p.z + (c:Crouching() and 24 or 40)) end
	return center_of(c)
end
local function visible_from(st, eye, c)
	local tp = c:IsPlayer() and c:EyePos() or center_of(c)
	local tr = util.TraceLine({ start = eye, endpos = tp, filter = { st.e, c }, mask = MASK_BLOCKLOS })
	if not tr.Hit then return true end
	tp = target_pos(c)
	tr = util.TraceLine({ start = eye, endpos = tp, filter = { st.e, c }, mask = MASK_BLOCKLOS })
	return not tr.Hit
end

local CANDS, CANDS_T = {}, -1
local function candidates(now)
	if CANDS_T == now then return CANDS end
	CANDS_T = now
	CANDS = {}
	local ignore_players = cvnum("ai_ignoreplayers", 0) ~= 0
	if not ignore_players then
		for _, p in ipairs(player.GetAll()) do
			if p:Alive() and not p:IsFlagSet(65536) then CANDS[#CANDS + 1] = p end
		end
	end
	for _, st in pairs(NPCS) do
		if not st.dead and not st.def.hidden and valid(st.e) then CANDS[#CANDS + 1] = st.e end
	end
	for i, e in pairs(SCRIPTED) do
		if e:IsNextBot() and not NPCS[i] and e:Health() > 0 then CANDS[#CANDS + 1] = e end
	end
	return CANDS
end

local function squad_members(name)
	local s = SQUADS[name]
	local out = {}
	if not s then return out end
	for e in pairs(s) do
		if valid(e) and alive(e) then out[#out + 1] = e else s[e] = nil end
	end
	table.sort(out, function(a, b) return IDX[a] < IDX[b] end)
	return out
end

local remember
local function set_enemy(st, c, now, nosquad)
	if st.enemy == c then return end
	local had = IsValid(st.enemy)
	st.enemy = c
	if IsValid(c) then
		st.npcstate = 3
		if not had and st.class ~= "npc_combine_s" then st.react_until = now + 0.05 end
		remember(st, c, now).valid = now
		if not had and (now - (st.last_alert or -100)) > 6 then
			st.last_alert = now
			voice(st, "alert")
		end
		if st.scripted then call_ent(st.e, "OnCondition", 7) end
		if not nosquad and st.squad then
			for _, m in ipairs(squad_members(st.squad)) do
				local ms = NPCS[IDX[m]]
				if ms and ms ~= st and not IsValid(ms.enemy) then
					local d = disp(ms, c)
					if d == D_HT or d == D_FR then set_enemy(ms, c, now, true) end
				end
			end
		end
	end
end
remember = function(st, c, now)
	local m = st.mem[c]
	if not m then m = { first = now, last = now, pos = c:GetPos() } st.mem[c] = m end
	if now - m.last > 0.5 then m.reacquired = now end
	m.last = now
	m.pos = c:GetPos()
	return m
end

local function sense(st, now)
	if (st.thinkn or 99) < (st.sense_n or 0) then return end
	if now < (st.next_sense or 0) then return end
	st.next_sense = now + 0.2 + random() * 0.15
	local e = st.e
	local pos = e:GetPos()
	local eye = eye_of(st)
	local fwd = fwd_of(st.yaw)
	local best, bestscore
	local list = {}
	for _, c in ipairs(candidates(now)) do
		if c ~= e and not st.ignore[c] then
			local d, pri = disp(st, c)
			if d == D_HT or d == D_FR then
				local cp = c:GetPos()
				local dist = cp:Distance(pos)
				if dist <= st.lookdist then
					local m = st.mem[c]
					local fovok = dist < 160 or (m and now - m.last < 4)
					if not fovok then
						local to = cp - pos
						to.z = 0
						local l = to:Length()
						fovok = l < 1 or (to / l):Dot(fwd) >= st.fovdot
					end
					if fovok then
						local score = dist - (pri or 0) * 100
						if c == st.enemy then score = score * 0.7 end
						list[#list + 1] = { c, score }
					end
				end
			end
		end
	end
	if #list > 1 then table.sort(list, function(a, b) return a[2] < b[2] end) end
	local traced = 0
	for _, x in ipairs(list) do
		local c = x[1]
		if best and c ~= st.enemy then
		elseif traced < 4 or c == st.enemy then
			traced = traced + 1
			if visible_from(st, eye, c) then
				remember(st, c, now)
				if not best then best, bestscore = c, x[2] end
			end
		end
	end
	if best and best ~= st.enemy then set_enemy(st, best, now) end
	local en = st.enemy
	if IsValid(en) then
		local d = disp(st, en)
		local m = st.mem[en]
		if not alive(en) or (d ~= D_HT and d ~= D_FR) or not m or now - m.last > 15 then
			st.enemy = NULL
			st.mem[en] = nil
			st.npcstate = 2
			st.alert_until = now + 5
		end
	elseif st.enemy ~= NULL then
		st.enemy = NULL
	end
	for c, m in pairs(st.mem) do
		if not IsValid(c) or now - m.last > 30 then st.mem[c] = nil end
	end
end

local NAV = { CAPS = {
	npc_citizen = 1, npc_alyx = 1, npc_barney = 1, npc_monk = 1, npc_kleiner = 1, npc_eli = 1, npc_mossman = 1, npc_magnusson = 1, npc_breen = 1, npc_gman = 1, npc_fisherman = 1, npc_dog = 1,
	npc_vortigaunt = 1, npc_combine_s = 1, npc_metropolice = 1, npc_zombie = 1, npc_zombie_torso = 1, npc_fastzombie = 11, npc_fastzombie_torso = 1, npc_poisonzombie = 1, npc_zombine = 1,
	npc_headcrab = 1, npc_headcrab_fast = 1, npc_headcrab_black = 1, npc_antlion = 3 + 128, npc_antlion_worker = 3 + 128, npc_antlionguard = 1 + 128, npc_hunter = 3, npc_stalker = 1,
	npc_crow = 1 + 4, npc_pigeon = 1 + 4, npc_seagull = 1 + 4, npc_manhack = 4, npc_cscanner = 4, npc_clawscanner = 4, npc_rollermine = 1,
} }
local NAV_GROUND, NAV_JUMP, NAV_FLY, NAV_CLIMB = 0, 1, 2, 3
local WP_TO_DETOUR, WP_TO_NODE, WP_TO_GOAL = 1, 4, 8

function NAV.caps(st)
	if st.scripted then return st.caps or 0 end
	local c = NAV.CAPS[st.class]
	if c == nil then c = st.fly and 4 or 1 end
	if st.fly then c = bit.bor(c, 4) end
	return c
end

function NAV.hull(st)
	if st.scripted then return st.hull or 0 end
	local h = st.def and st.def.hull
	if h then return h end
	if st.def and st.def.brain == "bird" then return 3 end
	return 0
end

function NAV.p(st, target)
	local p = st.navp
	if not p then p = {} st.navp = p end
	local e = st.e
	local o = e:GetPos()
	p.idx = st.idx
	p.hull = NAV.hull(st)
	p.caps = NAV.caps(st)
	p.ox, p.oy, p.oz = o.x, o.y, o.z
	local mn, mx = st.mins or V(-13, -13, 0), st.maxs or V(13, 13, 72)
	p.minx, p.miny, p.minz, p.maxx, p.maxy, p.maxz = mn.x, mn.y, mn.z, mx.x, mx.y, mx.z
	p.vx, p.vy, p.vz = 0, 0, st.eye or 64
	p.step = st.step or 18
	p.gravity = cvnum("sv_gravity", 600)
	p.nav = st.fly and NAV_FLY or (st.climbing and NAV_CLIMB or NAV_GROUND)
	p.now = CurTime()
	p.class = st.class or ""
	p.name = e:GetName() or ""
	p.hintgroup = st.hintgroup or ""
	p.target = (target and IsValid(target)) and IDX[target] or -1
	p.tol = st.goal_tol or 24
	p.closeok = nil
	p.ignorestale = nil
	p.sx, p.sy, p.sz = nil, nil, nil
	return p
end

function __lemni_ai_giveway(me, ent)
	local ms = NPCS[me]
	local bs = NPCS[ent]
	if not ms or not bs then return false end
	local d = disp(bs, ms.e)
	return d == D_LI or d == D_NU
end

function NAV.wp_pos(w) return V(w.x, w.y, w.z) end

function NAV.build(st, pos, tol, target)
	local p = NAV.p(st, target)
	p.tol = tol
	p.closeok = true
	local r = __lemni_ainet.route(p, pos.x, pos.y, pos.z)
	if not r or #r == 0 then return nil end
	return r
end

function NAV.path_dist(st)
	local r = st.route
	if not r then return 0 end
	local pos = st.e:GetPos()
	local d = 0
	local px, py, pz = pos.x, pos.y, pos.z
	for _, w in ipairs(r) do
		local dx, dy, dz = w.x - px, w.y - py, w.z - pz
		if w.nav == NAV_GROUND then d = d + sqrt(dx * dx + dy * dy) else d = d + sqrt(dx * dx + dy * dy + dz * dz) end
		px, py, pz = w.x, w.y, w.z
	end
	return d
end

function NAV.simplify(st, first)
	local r = st.route
	if not r or #r < 2 then return end
	local now = CurTime()
	local full = (st.next_simplify or 0) <= now
	if first and not full then full = true end
	if full then st.next_simplify = now + 0.5 end
	local p = NAV.p(st, st.nav_target)
	local nr = __lemni_ainet.simplify(p, r, full, first and true or false, 0)
	if nr then st.route = nr end
end

local function move_to(st, pos, run, tol, target)
	local now = CurTime()
	if st.scripted and bit.band(st.caps or 0, 1 + 2 + 4 + 8) == 0 then return false end
	run = run and true or false
	if st.goal and st.moving and st.route and #st.route > 0 then
		if st.goal:DistToSqr(pos) < 16 and st.run == run then st.goal_tol = tol or st.goal_tol return true end
		if st.goal:DistToSqr(pos) < 128 * 128 and now < (st.next_repath or 0) then
			st.goal = V(pos.x, pos.y, pos.z)
			local last = st.route[#st.route]
			if bit.band(last.flags, WP_TO_GOAL) ~= 0 then last.x, last.y, last.z = pos.x, pos.y, pos.z end
			st.run = run
			st.goal_tol = tol or st.goal_tol
			return true
		end
	end
	if st.failed and st.fail_goal and st.fail_goal:DistToSqr(pos) < 4096 and now < (st.next_route_try or 0) then return false end
	st.goal_tol = tol or ((st.maxs and st.mins) and (st.maxs.x - st.mins.x) * 2) or 52
	local r = NAV.build(st, pos, st.goal_tol, target)
	st.next_repath = now + 0.5
	st.run = run
	st.nav_target = target
	if not r then
		st.route = nil
		st.moving = false
		st.goal = nil
		st.failed = true
		st.fail_goal = V(pos.x, pos.y, pos.z)
		st.next_route_try = now + 1
		st.arrived = false
		E.setint(st.idx, "prop:m_bIsMoving", 0)
		return false
	end
	st.route = r
	st.route_built = now
	st.goal = V(pos.x, pos.y, pos.z)
	st.moving = true
	st.arrived = false
	st.failed = false
	st.fail_goal = nil
	st.blocked = 0
	st.npc_wait = nil
	st.refinds = 0
	st.prog_d = 1e9
	st.prog_t = now
	NAV.simplify(st, true)
	return true
end
local function stop_move(st)
	st.moving = false
	st.goal = nil
	st.route = nil
	st.detour = nil
	st.climbing = nil
	if st.vel then st.vel.x, st.vel.y = 0, 0 end
	E.setint(st.idx, "prop:m_bIsMoving", 0)
end
local function face(st, p) st.ideal_yaw = yawto(st.e:GetPos(), p) end
local function facing(st, p, tol) return abs(normyaw(yawto(st.e:GetPos(), p) - st.yaw)) <= (tol or 15) end

local function move_speed(st)
	local si = st.si
	local sp = si and si.speed or 0
	if sp < 5 then
		if st.fly then sp = st.def.flyspeed or 250 else sp = st.run and (st.def.runspeed or 190) or (st.def.walkspeed or 80) end
	end
	return sp * (st.rate or 1)
end

local function face_tick(st, dt)
	local d = normyaw((st.ideal_yaw or st.yaw) - st.yaw)
	if abs(d) < 0.01 then return end
	local ys = st.yawspeed or 180
	if st.scripted then ys = ys * 10 end
	local mx = ys * min(dt, 0.2)
	local y
	if abs(d) <= mx then y = st.ideal_yaw else y = st.yaw + (d > 0 and mx or -mx) end
	st.yaw = normyaw(y)
	E.setvec(st.idx, "angles", st.pitch or 0, st.yaw, st.roll or 0)
end

local function arrive(st)
	stop_move(st)
	st.arrived = true
end

function NAV.fail(st)
	stop_move(st)
	st.failed = true
end

function NAV.refind(st)
	local now = CurTime()
	st.refinds = (st.refinds or 0) + 1
	if st.refinds > 3 or not st.goal then NAV.fail(st) return false end
	local w = st.route and st.route[1]
	local prev = st.last_node
	if w and w.node and w.node >= 0 and prev and prev >= 0 and prev ~= w.node then __lemni_ainet.mark_stale(prev, w.node, now) end
	local goal, tol, target, run = st.goal, st.goal_tol, st.nav_target, st.run
	local r = NAV.build(st, goal, tol, target)
	if not r then NAV.fail(st) return false end
	st.route = r
	st.blocked = 0
	NAV.simplify(st, true)
	return true
end

function NAV.avoid(st, w, pos)
	local p = NAV.p(st, st.nav_target)
	local wpos = NAV.wp_pos(w)
	local mt = __lemni_ainet.move_limit(p, NAV_GROUND, pos.x, pos.y, pos.z, wpos.x, wpos.y, wpos.z, MASK_NPCSOLID, p.target)
	if mt.ok then return true end
	st.blocker = mt.blocker > 0 and Entity(mt.blocker) or nil
	local last = #st.route == 1
	local tol = last and (st.goal_tol or 24) or ((st.maxs.x - st.mins.x) * 0.5)
	if mt.total < 48 and mt.obstructed < tol then
		if last then arrive(st) else table.remove(st.route, 1) end
		return true
	end
	if mt.vehicle and mt.blocker > 0 then
		local r = __lemni_ainet.obb_route(p, pos.x, pos.y, pos.z, st.goal.x, st.goal.y, st.goal.z, mt.blocker, NAV_GROUND)
		local pre
		if not r then
			local back = pos - wpos
			back.z = 0
			back:Normalize()
			local width = st.maxs.x - st.mins.x
			local bp = pos + back * width
			local bt = __lemni_ainet.move_limit(p, NAV_GROUND, pos.x, pos.y, pos.z, bp.x, bp.y, bp.z, MASK_NPCSOLID, p.target, 100, 1)
			if bt.ok then
				pre = { x = bt.x, y = bt.y, z = bt.z, nav = NAV_GROUND, flags = WP_TO_DETOUR, node = -1, yaw = 0 }
				p.ox, p.oy, p.oz = bt.x, bt.y, bt.z
				r = __lemni_ainet.obb_route(p, bt.x, bt.y, bt.z, st.goal.x, st.goal.y, st.goal.z, mt.blocker, NAV_GROUND)
				p.ox, p.oy, p.oz = pos.x, pos.y, pos.z
			end
		end
		if r then
			for k = #r, 1, -1 do table.insert(st.route, 1, r[k]) end
			if pre then table.insert(st.route, 1, pre) end
			return true
		end
	end
	if mt.npc and mt.moving then
		st.npc_wait = st.npc_wait or (CurTime() + 1)
		if CurTime() < st.npc_wait then return true end
	end
	st.npc_wait = nil
	if CurTime() - (st.last_tri or 0) > 0.5 then
		st.last_tri = CurTime()
		local dist = mt.total - mt.obstructed
		local start = pos
		local width = st.maxs.x - st.mins.x
		local pre
		if dist < width * 0.5 then
			local back = (pos - wpos)
			back.z = 0
			back:Normalize()
			local bp = pos + back * width
			local bt = __lemni_ainet.move_limit(p, NAV_GROUND, pos.x, pos.y, pos.z, bp.x, bp.y, bp.z, MASK_NPCSOLID, p.target, 100, 1)
			if bt.ok then start = V(bt.x, bt.y, bt.z) pre = { x = bt.x, y = bt.y, z = bt.z, nav = NAV_GROUND, flags = WP_TO_DETOUR, node = -1, yaw = 0 } end
		end
		local r = __lemni_ainet.triangulate(p, start.x, start.y, start.z, wpos.x, wpos.y, wpos.z, dist, NAV_GROUND)
		if r then
			table.insert(st.route, 1, r[1])
			if pre then table.insert(st.route, 1, pre) end
			return true
		end
	end
	return false
end

function NAV.start_jump(st, w, pos)
	local p = NAV.p(st, st.nav_target)
	local mt = __lemni_ainet.move_limit(p, NAV_JUMP, pos.x, pos.y, pos.z, w.x, w.y, w.z, MASK_NPCSOLID, -1)
	if not mt.ok then return false end
	st.navjump = { vel = V(mt.jx, mt.jy, mt.jz), t0 = CurTime(), dest = NAV.wp_pos(w) }
	st.onground = false
	play(st, has_act(st, "ACT_JUMP") and "ACT_JUMP" or "ACT_GLIDE", true)
	return true
end

function NAV.jump_tick(st, now, dt)
	local J = st.navjump
	local pos = st.e:GetPos()
	J.vel.z = J.vel.z - cvnum("sv_gravity", 600) * dt
	local np = pos + J.vel * dt
	local tr = trace_hull(st, pos, np)
	set_pos(st, tr.HitPos)
	if st.seqdone and has_act(st, "ACT_GLIDE") then play(st, "ACT_GLIDE") end
	local landed = (tr.Fraction < 1 and tr.HitNormal.z >= 0.7) or tr.StartSolid
	if landed or now - J.t0 > 3 then
		st.navjump = nil
		st.onground = true
		st.vz = 0
		if has_act(st, "ACT_LAND") then play(st, "ACT_LAND", true) st.land_until = now + seq_dur(st) end
		if st.route and st.route[1] and st.route[1].nav == NAV_JUMP then
			st.last_node = st.route[1].node
			table.remove(st.route, 1)
		end
		if st.route and #st.route == 0 then arrive(st) end
	elseif tr.Fraction < 1 then
		J.vel.x, J.vel.y = 0, 0
	end
end

function NAV.climb_tick(st, w, pos, dt)
	local wpos = NAV.wp_pos(w)
	local to = wpos - pos
	local dist = to:Length()
	local sp = (st.def and st.def.climbspeed) or 100
	local up = to.z >= 0
	play(st, up and "ACT_CLIMB_UP" or "ACT_CLIMB_DOWN")
	st.climbing = true
	if dist <= sp * dt + 0.1 then
		set_pos(st, wpos)
		st.last_node = w.node
		table.remove(st.route, 1)
		local nx = st.route[1]
		if not nx or nx.nav ~= NAV_CLIMB then
			st.climbing = nil
			if has_act(st, "ACT_CLIMB_DISMOUNT") then play(st, "ACT_CLIMB_DISMOUNT", true) end
		end
		if #st.route == 0 then arrive(st) end
		return
	end
	set_pos(st, pos + to / dist * sp * dt)
	if math.abs(to.x) + math.abs(to.y) > 0.5 then st.ideal_yaw = deg(atan2(to.y, to.x)) end
	if w.yaw and w.yaw ~= 0 then st.ideal_yaw = w.yaw end
end

local function ground_tick(st, now, dt)
	local e = st.e
	local pos = e:GetPos()
	if st.navjump then NAV.jump_tick(st, now, dt) return end
	local nt = st.nav_target
	if st.moving and st.goal and nt ~= nil then
		if not IsValid(nt) then
			stop_move(st)
		elseif now >= (st.next_track or 0) then
			st.next_track = now + 0.2
			local tp = nt:GetPos()
			if dist2d(tp, pos) <= (st.goal_tol or 24) and abs(tp.z - pos.z) < 72 then
				arrive(st)
				return
			end
			if st.goal:DistToSqr(tp) > 24 * 24 then move_to(st, tp, st.run, st.goal_tol, nt) end
		end
	end
	if st.moving and st.route then
		if now >= (st.next_simplify or 0) then NAV.simplify(st, false) end
		local w = st.route[1]
		if not w then arrive(st) return end
		if w.nav == NAV_CLIMB or (st.climbing and w.nav ~= NAV_GROUND) then NAV.climb_tick(st, w, pos, dt) return end
		if w.nav == NAV_JUMP then
			if st.onground and not NAV.start_jump(st, w, pos) then NAV.refind(st) end
			return
		end
		local wpos = NAV.wp_pos(w)
		local to = wpos - pos
		to.z = 0
		local dist = to:Length()
		local last = #st.route == 1
		local gtol = last and (st.goal_tol or 24) or 0.1
		local gd = st.goal and dist2d(st.goal, pos) or dist
		if last and gd <= (st.goal_tol or 24) and st.nav_target == nil then arrive(st) return end
		if dist <= gtol then
			st.last_node = w.node
			table.remove(st.route, 1)
			if #st.route == 0 then arrive(st) end
			return
		end
		if gd < (st.prog_d or 1e9) - 24 then st.prog_d = gd st.prog_t = now end
		local dir = to / dist
		if not st.attack and not st.firing and st.brain ~= "lua" and not (st.land_until and now < st.land_until) then play(st, st.flee and "flee" or (st.run and "run" or "walk"), false, st.moverate) end
		local step = move_speed(st) * dt
		local adv = min(step, dist)
		local np, ground, moved = step_move(st, pos, dir, adv)
		if np and (moved == nil or moved >= adv * 0.5) then
			set_pos(st, np)
			pos = np
			if ground then st.onground = true end
			st.blocked = 0
			st.npc_wait = nil
			if not st.face_target then st.ideal_yaw = deg(atan2(dir.y, dir.x)) end
			st.vel = dir * (adv / dt)
			E.setint(st.idx, "prop:m_bIsMoving", 1)
			if adv >= dist - 0.01 then
				st.last_node = w.node
				if last then
					if st.nav_target == nil or gd <= (st.goal_tol or 24) then arrive(st) end
				else
					table.remove(st.route, 1)
				end
			end
		else
			st.blocked = (st.blocked or 0) + dt
			E.setint(st.idx, "prop:m_bIsMoving", 0)
			if not NAV.avoid(st, w, pos) then
				NAV.refind(st)
			elseif st.blocked > 4 then
				NAV.refind(st)
			end
		end
	end
	if st.onground and not st.moving and not st.def.nogravity and not st.climbing and not st.navjump then
		local tr = trace_hull(st, pos, pos - V(0, 0, 2))
		if not tr.StartSolid and tr.Fraction >= 1 then st.onground = false st.vz = 0 end
	end
	if not st.onground and not st.def.nogravity and not st.climbing then
		st.vz = (st.vz or 0) - cvnum("sv_gravity", 600) * dt
		local dz = st.vz * dt
		local tr = trace_hull(st, pos, pos + V(0, 0, dz))
		if tr.StartSolid then
			st.onground = true
			st.vz = 0
		elseif tr.Fraction < 1 then
			set_pos(st, tr.HitPos)
			if tr.HitNormal.z >= 0.7 then st.onground = true st.vz = 0 else st.vz = min(st.vz, 0) end
		else
			set_pos(st, tr.HitPos)
		end
	end
end

local step_phys
do
local function step_clip(v, n)
	local b = v.x * n.x + v.y * n.y + v.z * n.z
	local x, y, z = v.x - n.x * b, v.y - n.y * b, v.z - n.z * b
	if x > -0.1 and x < 0.1 then x = 0 end
	if y > -0.1 and y < 0.1 then y = 0 end
	if z > -0.1 and z < 0.1 then z = 0 end
	return V(x, y, z)
end

local function step_trymove(st, v, t)
	local e = st.e
	local primal = v
	local orig = v
	local planes, np, all, left = {}, 0, 0, t
	for _ = 1, 4 do
		if v.x == 0 and v.y == 0 and v.z == 0 then break end
		local pos = e:GetPos()
		local tr = trace_hull(st, pos, pos + v * left)
		all = all + tr.Fraction
		if tr.AllSolid then return V(0, 0, 0) end
		if tr.Fraction > 0 then
			set_pos(st, tr.HitPos)
			orig = v
			np = 0
		end
		if tr.Fraction >= 1 then break end
		local n = tr.HitNormal
		if n.z > 0.7 then st.onground = true end
		left = left - left * tr.Fraction
		if np >= 5 then return V(0, 0, 0) end
		np = np + 1
		planes[np] = n
		local i, nv = 1, nil
		while i <= np do
			nv = step_clip(orig, planes[i])
			local ok = true
			for j = 1, np do
				if j ~= i and nv:Dot(planes[j]) < 0 then ok = false break end
			end
			if ok then break end
			i = i + 1
		end
		if i <= np then
			v = nv
		else
			if np ~= 2 then v = V(0, 0, 0) break end
			local dir = planes[1]:Cross(planes[2])
			v = dir * dir:Dot(v)
		end
		if v:Dot(primal) <= 0 then v = V(0, 0, 0) break end
	end
	if all == 0 then v = V(0, 0, 0) end
	return v
end

local function step_recheck(st)
	local p = st.e:GetPos()
	local mn, mx = st.mins, st.maxs
	local z = p.z + mn.z - 1
	for x = 0, 1 do
		for y = 0, 1 do
			local q = V(p.x + (x == 1 and mx.x or mn.x), p.y + (y == 1 and mx.y or mn.y), z)
			local tr = util.TraceLine({ start = q, endpos = q, filter = st.e, mask = MASK_NPCSOLID })
			if tr.StartSolid then st.onground = true return end
		end
	end
end

step_phys = function(st, dt)
	local v = st.vel or V(0, 0, 0)
	local was = st.onground
	local g = cvnum("sv_gravity", 600)
	local p0 = st.e:GetPos()
	local wet = bit.band(util.PointContents(V(p0.x, p0.y, p0.z + st.mins.z + 1)), 48) ~= 0
	if not was and not wet then v = V(v.x, v.y, v.z - 0.5 * g * dt) end
	if v.x ~= 0 or v.y ~= 0 or v.z ~= 0 then
		st.onground = false
		if was then
			local sp = v:Length()
			if sp > 0 then
				local ctl = max(sp, cvnum("sv_stopspeed", 10))
				local ns = max(sp - dt * ctl * cvnum("sv_friction", 8) * (st.e:GetFriction() or 1), 0) / sp
				v = V(v.x * ns, v.y * ns, v.z)
			end
		end
		v = step_trymove(st, v, dt)
		if not st.onground then step_recheck(st) end
		if not was and not wet and not st.onground then v = V(v.x, v.y, v.z - 0.5 * g * dt) end
	end
	st.vel = v
end
end

local function fly_tick(st, now, dt)
	local pos = st.e:GetPos()
	if st.moving and st.route then
		if now >= (st.next_simplify or 0) then NAV.simplify(st, false) end
		local w = st.route[1]
		if not w then arrive(st) return end
		local wpos = NAV.wp_pos(w)
		local to = wpos - pos
		local dist = to:Length()
		local last = #st.route == 1
		if last and st.goal and st.goal:Distance(pos) <= (st.goal_tol or 24) then arrive(st) return end
		if dist <= (last and (st.goal_tol or 24) or 4) then
			st.last_node = w.node
			table.remove(st.route, 1)
			if #st.route == 0 then arrive(st) end
			return
		end
		local dir = to / dist
		local np = fly_step(st, pos, dir, min(move_speed(st) * dt, dist))
		if np:DistToSqr(pos) < 0.01 then
			st.blocked = (st.blocked or 0) + dt
			if st.blocked > 0.5 then
				local p = NAV.p(st, st.nav_target)
				local r = __lemni_ainet.triangulate(p, pos.x, pos.y, pos.z, wpos.x, wpos.y, wpos.z, 0, NAV_FLY)
				if r then table.insert(st.route, 1, r[1]) st.blocked = 0 elseif st.blocked > 1.5 then NAV.refind(st) end
			end
		else
			st.blocked = 0
		end
		set_pos(st, np)
		if not st.face_target then
			local flat = V(dir.x, dir.y, 0)
			if flat:LengthSqr() > 0.01 then st.ideal_yaw = deg(atan2(dir.y, dir.x)) end
		end
		st.vel = dir * move_speed(st)
	elseif st.pvel and not st.moving then
		local pv = st.pvel
		if st.fvel and now > (st.fvel_t or 0) then
			local d = st.fvel - pv
			local dl = d:Length()
			local mx = 917 * dt
			pv = dl > mx and pv + d * (mx / dl) or V(st.fvel.x, st.fvel.y, st.fvel.z)
			st.pvel = pv
		end
		local l = pv:Length()
		if l > 0.001 then
			set_pos(st, fly_step(st, pos, pv / l, l * dt))
		end
		st.vel = V(pv.x, pv.y, pv.z)
	end
end

local function leap_tick(st, now, dt)
	local L = st.leap
	local pos = st.e:GetPos()
	local np = pos + L.vel * dt
	L.vel.z = L.vel.z - cvnum("sv_gravity", 600) * dt
	local tr = trace_hull(st, pos, np)
	local ent = tr.Entity
	if not L.hit and IsValid(ent) and ent ~= game.GetWorld() then
		local d = disp(st, ent)
		if d == D_HT then
			L.hit = true
			local a = st.attack and st.attack.md
			if a then
				local dmg = __lemni_newdmg()
				local amt = type(a.dmg) == "table" and skill(a.dmg[1], a.dmg[2]) or a.dmg or 5
				if a.poison and ent:IsPlayer() then amt = max(0, ent:Health() - 1) end
				dmg:SetDamage(amt)
				dmg:SetAttacker(st.e)
				dmg:SetInflictor(st.e)
				dmg:SetDamageType(a.dmgtype or DMG_SLASH)
				dmg:SetDamagePosition(tr.HitPos)
				dmg:SetDamageForce(L.vel * 10)
				ent:TakeDamageInfo(dmg)
				emit(st, a.hit)
			end
			L.vel.x, L.vel.y = L.vel.x * 0.1, L.vel.y * 0.1
		end
	end
	if tr.StartSolid then
		st.leap = nil
		st.onground = true
		return
	end
	set_pos(st, tr.HitPos)
	if tr.Fraction < 1 then
		if tr.HitNormal.z >= 0.7 then
			st.leap = nil
			st.onground = true
			st.vz = 0
		else
			L.vel.x, L.vel.y = 0, 0
		end
	end
	if now - L.t0 > 3 then st.leap = nil st.onground = false end
end

local function make_dmg(st, amount, dtype, pos, force, inflictor)
	local d = __lemni_newdmg()
	d:SetDamage(amount)
	d:SetAttacker(st.e)
	d:SetInflictor(IsValid(inflictor) and inflictor or st.e)
	d:SetDamageType(dtype or DMG_SLASH)
	d:SetDamagePosition(pos)
	d:SetDamageForce(force or V(0, 0, 0))
	return d
end

local function melee_amount(md) return type(md.dmg) == "table" and skill(md.dmg[1], md.dmg[2]) or md.dmg or 10 end

local function do_melee_hit(st, a)
	local md = a.md
	local e = st.e
	local pos = e:GetPos()
	local fwd = fwd_of(st.yaw)
	local reach = (md.range or 50) + (st.radius or 16) + 24
	local victim
	local t = a.target
	if IsValid(t) and alive(t) then
		local tp = t:GetPos()
		local to = tp - pos
		to.z = 0
		local l = to:Length()
		if l <= reach and abs(tp.z - pos.z) < 100 and (l < 1 or (to / l):Dot(fwd) > 0.2) then victim = t end
	end
	if not victim then
		local eye = eye_of(st)
		local src = V(pos.x, pos.y, (pos.z + eye.z) * 0.5)
		local tr = util.TraceHull({ start = src, endpos = src + fwd * reach, mins = V(-12, -12, -12), maxs = V(12, 12, 12), filter = e, mask = MASK_SHOT })
		if IsValid(tr.Entity) then victim = tr.Entity end
	end
	if victim then
		local amt = melee_amount(md)
		local force = fwd * amt * 300
		local d = make_dmg(st, amt, md.dmgtype, target_pos(victim), force, st.weapon)
		victim:TakeDamageInfo(d)
		if md.knock and victim:IsPlayer() then victim:SetVelocity(victim:GetVelocity() + fwd * md.knock + V(0, 0, md.knockup or 100)) end
		local ph = victim:GetPhysicsObject()
		if IsValid(ph) and not victim:IsPlayer() and not victim:IsNPC() then ph:ApplyForceCenter(force) end
		if victim:IsPlayer() and victim.ViewPunch then pcall(victim.ViewPunch, victim, A(-10 + random() * 4, random(-6, 6), 0)) end
		emit(st, md.hit, 75, CHAN_WEAPON)
		return true
	end
	emit(st, md.miss, 75, CHAN_WEAPON)
	return false
end

local function start_melee(st, target, now, md)
	md = md or st.melee
	if not md then return end
	if md.act then play(st, md.act, true) end
	local dur = md.act and seq_dur(st) or 0.3
	st.attack = { kind = "melee", target = target, md = md, t0 = now, hit = now + dur * (md.hitfrac or 0.4), done = now + dur }
	emit(st, md.sound, 75, CHAN_WEAPON)
end

local function start_leap(st, target, now, md)
	play(st, md.act or "leap", true)
	st.attack = { kind = "leap", target = target, md = md, t0 = now, launch = now + (md.windup or 0.3), done = now + 4 }
	emit(st, md.sound)
end

local function launch_leap(st, a)
	local t = a.target
	local pos = st.e:GetPos()
	local tp = IsValid(t) and target_pos(t) or pos + fwd_of(st.yaw) * 150
	local T = a.md.t or 0.5
	local g = cvnum("sv_gravity", 600)
	local dx, dy, dz = tp.x - pos.x, tp.y - pos.y, tp.z - pos.z - 8
	local vel = V(dx / T, dy / T, dz / T + 0.5 * g * T)
	local hs = sqrt(vel.x * vel.x + vel.y * vel.y)
	if hs > 900 then vel.x, vel.y = vel.x * 900 / hs, vel.y * 900 / hs end
	st.leap = { vel = vel, t0 = CurTime(), hit = false }
	st.onground = false
	set_pos(st, pos + V(0, 0, 2))
end

local function zap_hit(st, a)
	local t = a.target
	if not IsValid(t) or not alive(t) then return end
	local eye = eye_of(st)
	if not visible_from(st, eye, t) then return end
	local amt = melee_amount(a.md)
	local tp = target_pos(t)
	t:TakeDamageInfo(make_dmg(st, amt, a.md.dmgtype, tp, (tp - eye):GetNormalized() * amt * 200))
	emit(st, a.md.hit, 90, CHAN_WEAPON)
	local ed = EffectData()
	ed:SetOrigin(tp)
	ed:SetStart(eye)
	ed:SetMagnitude(1)
	ed:SetScale(1)
	ed:SetRadius(4)
	util.Effect("TeslaHitBoxes", ed, true, true)
end

local function muzzle_pos(st)
	local e = st.e
	local pos = e:GetPos()
	local f = fwd_of(st.yaw)
	local r = V(f.y, -f.x, 0)
	if st.def.brain == "turret" then return V(pos.x, pos.y, pos.z + (st.eye or 50)) + f * 16 end
	return V(pos.x, pos.y, pos.z + (st.eye or 64) - 14) + f * 22 + r * 5
end

local PROF = {
	default = { { 2.50, 1.0 }, { 2.00, 1.0 }, { 1.50, 1.0 }, { 1.25, 1.0 }, { 1.00, 1.0 } },
	weapon_smg1 = { { 7.0, 0.75 }, { 5.00, 0.75 }, { 10.0 / 3.0, 0.75 }, { 5.0 / 3.0, 0.75 }, { 1.00, 1.0 } },
	weapon_ar2 = { { 7.0, 0.75 }, { 5.00, 0.75 }, { 3.0, 0.85 }, { 5.0 / 3.0, 0.75 }, { 1.00, 1.0 } },
	CONE = { weapon_pistol = 0.04362, weapon_smg1 = 0.04362, weapon_ar2 = 0.02618, weapon_shotgun = 0.08716, weapon_alyxgun = 0.01745, weapon_annabelle = 0, weapon_357 = 0.13053, weapon_crossbow = 0.13053 },
	SHOTGUN_VITAL = 0.02618,
}
function PROF.calc(st, wclass)
	local c = st.class
	local companion = c == "npc_citizen" or c == "npc_alyx" or c == "npc_barney" or c == "npc_monk" or c == "npc_fisherman" or c == "npc_vortigaunt" or c == "npc_kleiner" or c == "npc_eli" or c == "npc_mossman" or c == "npc_magnusson" or c == "npc_dog"
	if companion then return wclass == "weapon_ar2" and 3 or 4 end
	if c == "npc_combine_s" then
		if wclass == "weapon_ar2" then return cvnum("hl2_episodic", 1) ~= 0 and 3 or 2 end
		if wclass == "weapon_shotgun" then if st.e:GetSkin() ~= 1 then st.e:SetSkin(1) end return 4 end
		if wclass == "weapon_smg1" then return 2 end
		return 1
	end
	if c == "npc_metropolice" then
		if wclass == "weapon_pistol" then return 0 end
		if wclass == "weapon_smg1" then return 3 end
		return 1
	end
	return 1
end
function PROF.focus(st, target, now)
	local m = st.mem[target]
	if not m then return 1, 1 end
	local valid_t = now - (m.valid or m.first or now)
	if valid_t < 0 then valid_t = 0 end
	local cone_mul, bias_mul = 1, 1
	local ct = cvnum("ai_spread_cone_focus_time", 0.6)
	if ct > 0 and valid_t < ct then
		local cm = cvnum("ai_spread_defocused_cone_multiplier", 3.0)
		if cm > 1 then cone_mul = (cm - 1) * (1 - valid_t / ct) + 1 end
	end
	local pt = cvnum("ai_spread_pattern_focus_time", 0.8)
	if pt > 0 then
		local reacq = now - (m.reacquired or m.first or now)
		if valid_t < pt then bias_mul = valid_t / pt elseif reacq < pt then bias_mul = reacq / pt end
	end
	return cone_mul, bias_mul
end
function PROF.apply_spread(dir, spread, bias)
	if bias > 1 then bias = 1 elseif bias < 0 then bias = 0 end
	local bmin, bmax = cvnum("ai_shot_bias_min", -1.0), cvnum("ai_shot_bias_max", 1.0)
	local sb = (bmax - bmin) * bias + bmin
	local flat = abs(sb) * 0.5
	local x, y, z
	repeat
		x = math.Rand(-1, 1) * flat + math.Rand(-1, 1) * (1 - flat)
		y = math.Rand(-1, 1) * flat + math.Rand(-1, 1) * (1 - flat)
		if sb < 0 then
			x = x >= 0 and 1 - x or -1 - x
			y = y >= 0 and 1 - y or -1 - y
		end
		z = x * x + y * y
	until z <= 1
	local right, up
	if abs(dir.x) < 1e-6 and abs(dir.y) < 1e-6 then
		right, up = V(0, -1, 0), V(-dir.z, 0, 0)
	else
		right = dir:Cross(V(0, 0, 1)):GetNormalized()
		up = right:Cross(dir):GetNormalized()
	end
	return dir + right * (x * spread) + up * (y * spread)
end

local function explode(pos, attacker, inflictor, dmg, radius)
	local ed = EffectData()
	ed:SetOrigin(pos)
	ed:SetMagnitude(1)
	ed:SetScale(1)
	util.Effect("Explosion", ed, true, true)
	sound.Play("BaseExplosionEffect.Sound", pos, 140, 100, 1)
	util.BlastDamage(IsValid(inflictor) and inflictor or game.GetWorld(), IsValid(attacker) and attacker or game.GetWorld(), pos, radius, dmg)
end

local function fire_rocket(st, target)
	local src = muzzle_pos(st)
	local tp = target_pos(target)
	local dir = (tp - src):GetNormalized()
	local r = ents.Create("rpg_missile")
	if IsValid(r) then
		r:SetModel("models/weapons/w_missile_launch.mdl")
		r:SetPos(src)
		r:SetAngles(dir:Angle())
		r:SetOwner(st.e)
		r:Spawn()
		r:SetSolid(0)
		r:SetMoveType(0)
	end
	PROJ[#PROJ + 1] = { ent = r, pos = src, dir = dir, speed = 1200, attacker = st.e, dmg = st.wdef.dmg or 100, t0 = CurTime(), filter = st.e }
end

local function proj_tick(now, dt)
	for k = #PROJ, 1, -1 do
		local p = PROJ[k]
		local np = p.pos + p.dir * p.speed * dt
		local tr = util.TraceLine({ start = p.pos, endpos = np, filter = { p.filter, p.ent }, mask = MASK_SHOT })
		if tr.Hit or now - p.t0 > 8 then
			explode(tr.HitPos, p.attacker, IsValid(p.ent) and p.ent or p.attacker, p.dmg, 200)
			if IsValid(p.ent) then p.ent:Remove() end
			table.remove(PROJ, k)
		else
			p.pos = np
			if IsValid(p.ent) then p.ent:SetPos(np) end
		end
	end
end

local function weapon_effects(st, src, hits, wd)
	local w = st.weapon
	for n, tr in ipairs(hits) do
		if wd.tracer and (n == 1 or random() < 0.3) then
			local ed = EffectData()
			ed:SetStart(src)
			ed:SetOrigin(tr.HitPos)
			ed:SetScale(5000)
			if IsValid(w) then
				ed:SetEntity(w)
				ed:SetAttachment(1)
				ed:SetFlags(3)
			else
				ed:SetEntity(st.e)
				ed:SetFlags(1)
			end
			util.Effect(wd.tracer, ed)
		end
		if tr.Hit and not tr.HitSky then
			local ed = EffectData()
			ed:SetOrigin(tr.HitPos)
			ed:SetStart(src)
			ed:SetSurfaceProp(tr.SurfaceProps or 0)
			ed:SetDamageType(DMG_BULLET)
			ed:SetHitBox(tr.HitBox or 0)
			ed:SetEntity(IsValid(tr.Entity) and tr.Entity or game.GetWorld())
			util.Effect("Impact", ed)
		end
	end
end

local function shoot_once(st, target, now)
	local wd = st.wdef
	if not wd then return end
	local w = st.weapon
	if IsValid(w) and SCRIPTED[IDX[w]] then
		local src = muzzle_pos(st)
		local dir = (target_pos(target) - src):GetNormalized()
		st.aimdir = dir
		local t = TABLES[w]
		local f = t and (t.NPCShoot_Primary or t.PrimaryAttack)
		if f then
			local ok, err
			if t.NPCShoot_Primary then ok, err = pcall(f, w, src, dir) else ok, err = pcall(f, w) end
			if not ok then ErrorNoHalt(tostring(err) .. "\n") end
		end
		return
	end
	if wd.rocket then
		fire_rocket(st, target)
		emit(st, wd.sound, 100, CHAN_WEAPON)
		return
	end
	local src = muzzle_pos(st)
	local m = st.mem[target]
	local lkp = m and m.pos or target:GetPos()
	local tp = lkp + (target_pos(target) - target:GetPos()) + target:GetVelocity() * cvnum("ai_lead_time", 0.0)
	local dir = (tp - src):GetNormalized()
	local wclass = IsValid(w) and w:GetClass() or ""
	local tab = PROF[wclass] or PROF.default
	local pi = (st.prof or 1) + 1
	local cone = PROF.CONE[wclass] or 0.13053
	if wclass == "weapon_shotgun" and st.cls == 3 then cone = PROF.SHOTGUN_VITAL end
	local spread = cone * tab[pi][1]
	local bias = tab[pi][2]
	if st.scripted then
		local s = call_ent(st.e, "GetAttackSpread", w, target)
		if type(s) == "number" then spread = math.sin(math.rad(s * 0.5)) end
		local b = call_ent(st.e, "GetSpreadBias", w, target)
		if type(b) == "number" then bias = b end
	end
	local cm, bm = PROF.focus(st, target, now)
	if cvnum("ai_shot_bias", 1.0) ~= 1.0 then bias = cvnum("ai_shot_bias", 1.0) end
	local perfect = target:GetClass() == "npc_bullseye" and bit.band(target:GetSpawnFlags(), 262144) ~= 0
	if not perfect then dir = PROF.apply_spread(dir, spread * cm, bias * bm) end
	dir:Normalize()
	st.aimdir = dir
	local pellet = (wclass == "weapon_shotgun") and cone or 0
	local hits = {}
	st.e:FireBullets({
		Attacker = st.e, Inflictor = IsValid(w) and w or st.e, Num = wd.pellets or 1, Src = src, Dir = dir, Spread = V(pellet, pellet, 0),
		Damage = wd.dmg or 3, Force = (wd.dmg or 3) * 2, DamageType = wd.dmgtype or DMG_BULLET, AmmoType = wd.ammo, TracerName = wd.tracer, Tracer = 1,
		Callback = function(att, tr, dmg) hits[#hits + 1] = tr end,
	})
	weapon_effects(st, src, hits, wd)
	emit(st, wd.sound, 100, CHAN_WEAPON)
	if IsValid(w) then w:MuzzleFlash() else st.e:MuzzleFlash() end
end

local function fire_tick(st, now)
	local t = st.firetarget
	if not IsValid(t) or not alive(t) or st.dead then st.firing = false return end
	if now < (st.next_shot or 0) then return end
	if st.brain ~= "turret" and not facing(st, t:GetPos(), 25) then return end
	local wd = st.wdef
	shoot_once(st, t, now)
	st.clip = (st.clip or wd.clip or 30) - 1
	if IsValid(st.weapon) then st.weapon:SetClip1(st.clip) end
	st.burst_left = (st.burst_left or 1) - 1
	local cshot = st.cls == 9 and IsValid(st.weapon) and st.weapon:GetClass() == "weapon_shotgun" and cvnum("hl2_episodic", 1) ~= 0
	st.next_shot = now + (cshot and 0.8 or (wd.rate or 0.1))
	if st.burst_left <= 0 or st.clip <= 0 then
		st.firing = false
		local rest = wd.rest or { 0.3, 0.6 }
		if cshot then rest = { 1.2, 1.5 } end
		st.next_fire = now + rest[1] + random() * (rest[2] - rest[1])
		if st.clip <= 0 then st.need_reload = true end
	end
end

local function start_burst(st, target, now)
	local wd = st.wdef
	local b = wd.burst or { 1, 3 }
	st.burst_left = random(b[1], b[2])
	st.firing = true
	st.firetarget = target
	st.next_shot = max(st.next_shot or 0, now)
	play(st, (wd.act or "attack"))
end

local function pick_flee_point(st, from)
	local pos = st.e:GetPos()
	local away = pos - from
	away.z = 0
	local base = away:LengthSqr() > 1 and deg(atan2(away.y, away.x)) or random(0, 359)
	for _, off in ipairs({ 0, 35, -35, 70, -70, 110, -110 }) do
		local d = fwd_of(base + off + random(-15, 15))
		local p = pos + d * (250 + random() * 200)
		local tr = trace_hull(st, pos + V(0, 0, 18), p + V(0, 0, 18))
		if tr.Fraction > 0.4 then return tr.HitPos - V(0, 0, 18) end
	end
	return pos + fwd_of(base) * 200
end

local function random_point(st, rmin, rmax)
	local pos = st.e:GetPos()
	for _ = 1, 6 do
		local d = fwd_of(random(0, 359))
		local p = pos + d * (rmin + random() * (rmax - rmin))
		local tr = trace_hull(st, pos + V(0, 0, 18), p + V(0, 0, 18))
		if tr.Fraction > 0.5 then return tr.HitPos - V(0, 0, 18) end
	end
	return nil
end

local function look_poses(st, target)
	local m = st.m
	if not m then return end
	if m.__haslook == nil then m.__haslook = (pose_index(m, "aim_yaw") or pose_index(m, "head_yaw")) ~= nil end
	if not m.__haslook then return end
	local pos = st.e:GetPos()
	local eye = eye_of(st)
	if IsValid(target) then
		local tp = target:IsPlayer() and target:EyePos() or center_of(target)
		local dy = normyaw(yawto(pos, tp) - st.yaw)
		local dz = tp.z - eye.z
		local d = dist2d(tp, pos)
		local pitch = -deg(atan2(dz, max(d, 1)))
		set_pose(st, "aim_yaw", dy)
		set_pose(st, "aim_pitch", pitch)
		set_pose(st, "head_yaw", dy)
		set_pose(st, "head_pitch", pitch)
	else
		set_pose(st, "aim_yaw", 0)
		set_pose(st, "aim_pitch", 0)
		set_pose(st, "head_yaw", 0)
		set_pose(st, "head_pitch", 0)
	end
	set_pose(st, "move_yaw", 0)
end

local function nearest_player(pos, maxd)
	local best, bd
	for _, p in ipairs(player.GetAll()) do
		if p:Alive() then
			local d = p:GetPos():Distance(pos)
			if d <= maxd and (not bd or d < bd) then best, bd = p, d end
		end
	end
	return best, bd
end

local function idle_behavior(st, now)
	if st.alert_until and now < st.alert_until then play(st, "angry") else play(st, "idle") end
	if now > (st.next_look or 0) then
		st.next_look = now + 1
		st.lookat = nearest_player(st.e:GetPos(), 300)
	end
end

local BRAINS = {}
BRAINS.none = function(st, now) end
BRAINS.static = function(st, now)
	if not st.moving then idle_behavior(st, now) end
end

BRAINS.human = function(st, now)
	local e = st.e
	local a = st.attack
	if a then
		if IsValid(a.target) then face(st, a.target:GetPos()) end
		if a.kind == "melee" and not a.didhit and now >= a.hit then a.didhit = true do_melee_hit(st, a) end
		if a.kind == "zap" and not a.didhit and now >= a.hit then a.didhit = true zap_hit(st, a) end
		if a.kind == "leap" then
			if not a.launched and now >= a.launch then a.launched = true launch_leap(st, a) end
			if a.launched and not st.leap then st.attack = nil st.next_attack = now + (a.md.cooldown or 1) end
			if now > a.done then st.attack = nil st.leap = nil end
			return
		end
		if now >= a.done then st.attack = nil st.next_attack = now + (a.md.cooldown or 0.5) else return end
	end
	if st.reload_until then
		if now < st.reload_until then return end
		st.reload_until = nil
		st.clip = st.wdef and st.wdef.clip or 30
		if IsValid(st.weapon) then st.weapon:SetClip1(st.clip) end
	end
	if st.need_reload and not st.firing then
		st.need_reload = false
		if has_act(st, "reload") then
			stop_move(st)
			play(st, "reload", true)
			st.reload_until = now + seq_dur(st)
			if IsValid(st.weapon) then st.weapon:EmitSound("Weapon_SMG1.NPC_Reload", 70, 100, 1, CHAN_WEAPON) end
			return
		end
		st.clip = st.wdef and st.wdef.clip or 30
		if IsValid(st.weapon) then st.weapon:SetClip1(st.clip) end
	end
	local en = st.enemy
	if st.busy_until and now < st.busy_until and not IsValid(en) then return end
	if IsValid(en) then
		st.npcstate = 3
		local pos = e:GetPos()
		local ep = en:GetPos()
		local dist = dist2d(ep, pos)
		local m = st.mem[en]
		local vis = m and now - m.last < 0.6
		local d = disp(st, en)
		st.lookat = en
		local wd = st.wdef
		local md = st.melee
		if d == D_FR or (not wd and not md and not st.def.leap and not st.def.zap) then
			if now > (st.next_flee or 0) or not st.moving then
				st.next_flee = now + 2.5
				st.flee = true
				move_to(st, pick_flee_point(st, ep), true, 48)
			end
			st.face_target = false
			if not st.moving then play(st, "cower") end
			return
		end
		st.flee = false
		local lp = st.def.leap
		if lp and vis and st.onground and now >= (st.next_attack or 0) and dist >= (lp.min or 0) and dist <= (lp.max or 200) then
			stop_move(st)
			face(st, ep)
			if facing(st, ep, 30) then start_leap(st, en, now, lp) end
			return
		end
		local reach = md and ((md.range or 50) + (st.radius or 16) + 16) or 0
		local zp = st.def.zap
		if zp and vis and dist <= zp.range and now >= (st.next_attack or 0) and dist > reach then
			stop_move(st)
			face(st, ep)
			if facing(st, ep, 20) then
				play(st, zp.act or "zap", true)
				local dur = seq_dur(st)
				st.attack = { kind = "zap", target = en, md = zp, t0 = now, hit = now + dur * (zp.hitfrac or 0.6), done = now + dur }
				emit(st, zp.sound, 80, CHAN_WEAPON)
			end
			return
		end
		if md and (not wd or wd.t == "melee") then
			if vis and dist <= reach and abs(ep.z - pos.z) < 80 then
				stop_move(st)
				face(st, ep)
				if facing(st, ep, 35) and now >= (st.next_attack or 0) then start_melee(st, en, now, md) else play(st, "angry") end
			else
				move_to(st, vis and ep or (m and m.pos or ep), not st.def.norun, max(reach * 0.6, 20), vis and en or nil)
			end
			return
		end
		if md and vis and dist <= reach and now >= (st.next_attack or 0) then
			stop_move(st)
			face(st, ep)
			if facing(st, ep, 35) then start_melee(st, en, now, md) end
			return
		end
		if wd then
			local inrange = dist <= (wd.range or 1500) and dist >= (wd.minrange or 0)
			if vis and inrange then
				stop_move(st)
				face(st, ep)
				st.face_target = true
				if not st.firing then
					if now >= (st.next_fire or 0) and facing(st, ep, 20) then start_burst(st, en, now) else play(st, "angry") end
				end
			else
				st.firing = false
				st.face_target = false
				local goal = vis and ep or (m and m.pos or ep)
				if wd.minrange and dist < wd.minrange then goal = pick_flee_point(st, ep) end
				move_to(st, goal, true, 64, vis and en or nil)
			end
			return
		end
		move_to(st, ep, true, 64, en)
		return
	end
	st.firing = false
	st.face_target = false
	st.flee = false
	st.npcstate = (st.alert_until and now < st.alert_until) and 2 or 1
	local f = st.follow
	if IsValid(f) and alive(f) then
		local d = f:GetPos():Distance(e:GetPos())
		if d > 140 then
			move_to(st, f:GetPos(), d > 350, 90, f)
			return
		elseif st.moving and d < 100 then
			stop_move(st)
		end
		st.lookat = f
	else
		st.follow = nil
	end
	if st.medic and now > (st.next_heal or 0) then
		local p, d = nearest_player(e:GetPos(), 1000)
		if p and p:Health() < p:GetMaxHealth() * 0.75 and disp(st, p) == D_LI then
			if d > 90 then move_to(st, p:GetPos(), d > 300, 70, p) return end
			stop_move(st)
			face(st, p:GetPos())
			play(st, "ACT_CIT_HEAL", true)
			p:SetHealth(math.min(p:GetMaxHealth(), p:Health() + 25))
			p:EmitSound("HealthKit.Touch", 70)
			st.next_heal = now + 15
			st.busy_until = now + seq_dur(st)
			return
		end
	end
	if st.moving then return end
	if st.wander and now > (st.next_wander or 0) then
		st.next_wander = now + 4 + random() * 6
		local p = random_point(st, 80, 240)
		if p then move_to(st, p, false, 20) return end
	end
	idle_behavior(st, now)
end

BRAINS.bird = function(st, now)
	local e = st.e
	local pos = e:GetPos()
	local threat
	if not st.flying then
		for _, c in ipairs(candidates(now)) do
			if c ~= e and not NPCS[IDX[c]] or (NPCS[IDX[c]] and NPCS[IDX[c]].cls ~= 23) then
				if c ~= e and c:GetPos():DistToSqr(pos) < 220 * 220 then threat = c break end
			end
		end
	end
	if threat or (st.scared_until and now < st.scared_until and not st.flying) then
		st.flying = true
		st.fly = true
		st.allowfall = true
		st.fly_until = now + 2.5 + random() * 2
		local away = threat and (pos - threat:GetPos()) or fwd_of(random(0, 359))
		away.z = 0
		local dir = away:LengthSqr() > 1 and away:GetNormalized() or fwd_of(random(0, 359))
		local goal = pos + dir * (400 + random() * 300) + V(0, 0, 220 + random() * 120)
		local tr = util.TraceHull({ start = pos, endpos = goal, mins = st.mins, maxs = st.maxs, filter = e, mask = MASK_NPCSOLID })
		move_to(st, tr.HitPos, true, 30)
		emit(st, snd_of(st, "alert") or snd_of(st, "idle"))
		play(st, "fly", true)
		return
	end
	if st.flying then
		play(st, "fly")
		if now > (st.fly_until or 0) or not st.moving then
			local tr = util.TraceHull({ start = pos, endpos = pos - V(0, 0, 2000), mins = st.mins, maxs = st.maxs, filter = e, mask = MASK_NPCSOLID })
			if tr.Fraction < 1 and pos.z - tr.HitPos.z < 8 then
				st.flying = false
				st.fly = false
				st.onground = true
				st.allowfall = false
				stop_move(st)
				play(st, "land", true)
			else
				move_to(st, tr.HitPos, false, 4)
			end
		end
		return
	end
	if st.moving then return end
	if not st.next_wander then st.next_wander = now + 3 + random() * 5 end
	if now > st.next_wander then
		st.next_wander = now + 3 + random() * 5
		if random() < 0.5 then
			local p = random_point(st, 30, 90)
			if p then move_to(st, p, false, 8) return end
		end
		if random() < 0.3 then emit(st, snd_of(st, "idle"), 65) end
	end
	play(st, "idle")
end

BRAINS.manhack = function(st, now)
	local e = st.e
	local pos = e:GetPos()
	play(st, "fly")
	set_pose(st, "Panel1", 90)
	set_pose(st, "Panel2", 90)
	set_pose(st, "Panel3", 90)
	set_pose(st, "Panel4", 90)
	local en = st.enemy
	if IsValid(en) then
		local tp = target_pos(en)
		move_to(st, tp, true, 4, en)
		st.face_target = true
		face(st, tp)
		if tp:Distance(pos) < 40 and now >= (st.next_attack or 0) then
			st.next_attack = now + st.melee.cooldown
			local amt = melee_amount(st.melee)
			local dir = (tp - pos):GetNormalized()
			en:TakeDamageInfo(make_dmg(st, amt, DMG_SLASH, tp, dir * amt * 100))
			emit(st, st.melee.hit, 80, CHAN_WEAPON)
			local np = fly_step(st, pos, -dir, 60)
			set_pos(st, np)
		end
		return
	end
	st.face_target = false
	if not st.next_wander then st.next_wander = now + 2 + random() * 3 end
	if not st.moving and now > st.next_wander then
		st.next_wander = now + 2 + random() * 3
		local p = pos + V(random(-120, 120), random(-120, 120), random(-30, 30))
		local tr = util.TraceLine({ start = pos, endpos = p - V(0, 0, 300), filter = e, mask = MASK_NPCSOLID })
		if tr.Hit and p.z - tr.HitPos.z < 40 then p.z = tr.HitPos.z + 50 end
		move_to(st, p, false, 10)
	end
end

BRAINS.scanner = function(st, now)
	local e = st.e
	local pos = e:GetPos()
	play(st, "idle")
	local target = st.enemy
	if not IsValid(target) and (st.thinkn or 99) >= (st.sense_n or 0) then target = nearest_player(pos, 1200) end
	if IsValid(target) then
		st.pvel = nil
		st.fvel = nil
		local tp = target:EyePos()
		local to = pos - tp
		to.z = 0
		local dir = to:LengthSqr() > 1 and to:GetNormalized() or fwd_of(st.yaw)
		local goal = tp + dir * 150 + V(0, 0, 50)
		if goal:Distance(pos) > 40 then move_to(st, goal, false, 30) end
		st.face_target = true
		face(st, tp)
		st.lookat = target
		if now > (st.next_photo or now + 3) and IsValid(st.enemy) and pos:Distance(tp) < 300 then
			emit(st, "NPC_CScanner.TakePhoto", 80)
		end
		if not st.next_photo or now > st.next_photo then st.next_photo = now + 6 + random() * 4 end
	else
		st.face_target = false
		if not st.moving then
			local fv = st.fvel
			local pv = st.pvel or V(0, 0, 0)
			if fv then fv = V(fv.x * 0.798, fv.y * 0.798, fv.z * 0.798 + 44.76) else fv = V(0, 0, 54.03) end
			local hb = trace_hull(st, pos, pos + pv * 0.1)
			if hb.Fraction < 1 then fv = fv + hb.HitNormal * (0.5 * fv:Length()) end
			local fl = fv:Length()
			if fl > 250 then fv = fv * (250 / fl) end
			st.fvel = fv
			st.fvel_t = now
			st.pvel = pv
		end
		if not st.next_wander then st.next_wander = now + 4 + random() * 2 end
		if not st.moving and now > st.next_wander then
			st.next_wander = now + 4
			st.pvel = nil
			st.fvel = nil
			move_to(st, pos + V(random(-200, 200), random(-200, 200), random(-20, 20)), false, 20)
		end
	end
end

BRAINS.roller = function(st, now)
	local e = st.e
	local pos = e:GetPos()
	local en = st.enemy
	if IsValid(en) then
		local tp = en:GetPos()
		if st.vphys then
			local ph = e:GetPhysicsObject()
			if IsValid(ph) then
				local d = V(tp.x - pos.x, tp.y - pos.y, 0)
				if d:LengthSqr() > 1 then
					d:Normalize()
					local v = ph:GetVelocity()
					local want = 400 - (v.x * d.x + v.y * d.y)
					if want > 0 then
						ph:Wake()
						ph:AddAngleVelocity(ph:WorldToLocalVector(V(-d.y, d.x, 0)) * min(want, 200))
					end
				end
			end
		else
			move_to(st, tp, true, 10, en)
		end
		if dist2d(tp, pos) < 40 and abs(tp.z - pos.z) < 60 and now >= (st.next_attack or 0) then
			st.next_attack = now + st.melee.cooldown
			local amt = melee_amount(st.melee)
			local dir = (tp - pos):GetNormalized()
			en:TakeDamageInfo(make_dmg(st, amt, DMG_SHOCK, target_pos(en), dir * amt * 100))
			if en:IsPlayer() then en:SetVelocity(en:GetVelocity() + dir * (st.melee.knock or 300) + V(0, 0, st.melee.knockup or 150)) end
			emit(st, st.melee.hit, 80)
		end
	else
		if st.moving and not IsValid(st.enemy) and st.goal and st.goal:Distance(pos) < 30 then stop_move(st) end
	end
	play(st, "idle")
end

BRAINS.turret = function(st, now)
	local e = st.e
	local en = st.enemy
	local pos = e:GetPos()
	local can
	if IsValid(en) then
		local ep = en:GetPos()
		local dy = abs(normyaw(yawto(pos, ep) - st.yaw))
		local m = st.mem[en]
		can = dy <= 60 and m and now - m.last < 0.6
	end
	if can then
		st.lookat = en
		if st.turret_state ~= "open" and st.turret_state ~= "opening" then
			st.turret_state = "opening"
			play(st, "open", true)
			st.open_at = now + seq_dur(st)
			emit(st, "NPC_FloorTurret.Deploy", 75)
			emit(st, "NPC_FloorTurret.Alert", 75)
		elseif st.turret_state == "opening" and now >= st.open_at then
			st.turret_state = "open"
		elseif st.turret_state == "open" then
			st.last_target = now
			if not st.firing and now >= (st.next_fire or 0) then
				start_burst(st, en, now)
				play(st, "fire")
			elseif not st.firing then
				play(st, "openidle")
			end
		end
	else
		st.firing = false
		if st.turret_state == "open" and now - (st.last_target or 0) > 3 then
			st.turret_state = "closing"
			play(st, "close", true)
			st.close_at = now + seq_dur(st)
			emit(st, "NPC_FloorTurret.Retire", 75)
		elseif st.turret_state == "closing" and now >= st.close_at then
			st.turret_state = "closed"
		elseif st.turret_state == "closed" or not st.turret_state then
			play(st, "closed")
		end
		if st.turret_state ~= "open" then st.lookat = nil end
	end
end

local function drop_weapon(st, w, vel)
	w = w or st.weapon
	if not IsValid(w) then return end
	local wi = IDX[w]
	local e = st.e
	local pos = e:GetPos()
	E.setint(wi, "parent", -1)
	E.setint(wi, "effects", 0)
	E.setint(wi, "handle:m_hOwner", -1)
	w:SetOwner(NULL)
	setpropi(wi, "m_iState", 0)
	w:SetPos(V(pos.x, pos.y, pos.z + (st.eye or 40) - 20) + fwd_of(st.yaw) * 10)
	w:SetAngles(A(0, st.yaw, 0))
	w:SetCollisionGroup(11)
	w:SetSolid(6)
	w:RemoveSolidFlags(4)
	w:SetMoveType(6)
	E.setint(wi, "physinit_model", 1)
	if __lemni_phys_reset then __lemni_phys_reset(w) end
	local ph = w:GetPhysicsObject()
	if IsValid(ph) and vel then ph:SetVelocity(vel) end
	E.setint(st.idx, "handle:m_hActiveWeapon", -1)
	E.setint(st.idx, "handle:m_hMyWeapons.000", -1)
	if w == st.weapon then
		st.weapon = nil
		st.wdef = st.def.gun
		st.wtype = nil
		st.melee = st.def.melee
		st.actkey = nil
	end
	if __lemni_mark_dropped_weapon then __lemni_mark_dropped_weapon(w, 0) end
	call_ent(w, "OnDrop")
end

local function weapon_def_for(w, class)
	local nw = NW[class]
	if nw then return nw end
	local t = TABLES[w]
	local hold = t and (t.HoldType or (t.GetHoldType and "")) or "smg"
	local ty = HOLD_TO_T[tostring(hold):lower()] or "smg"
	local d = { t = ty, dmg = (t and t.Primary and t.Primary.Damage) or 5, rate = (t and t.Primary and t.Primary.Delay) or 0.15, burst = { 1, 4 }, rest = { 0.4, 1.0 }, spread = 0.04, clip = (t and t.Primary and t.Primary.ClipSize and t.Primary.ClipSize > 0 and t.Primary.ClipSize) or 30, range = 1500, model = t and t.WorldModel }
	if t and t.GetNPCRestTimes then local ok, a, b = pcall(t.GetNPCRestTimes, w) if ok and a then d.rest = { a, b or a } end end
	if t and t.GetNPCBurstSettings then local ok, a, b, r = pcall(t.GetNPCBurstSettings, w) if ok and a then d.burst = { a, b or a } if r then d.rate = r end end end
	if ty == "melee" then d.melee = { range = 48, dmg = d.dmg > 5 and d.dmg or 20, dmgtype = DMG_CLUB, act = "melee", hitfrac = 0.35, cooldown = 0.6 } end
	return d
end

local function npc_give(st, class)
	local e = st.e
	local w = ents.Create(class)
	if not IsValid(w) then return NULL end
	if not w:IsWeapon() then w:Remove() return NULL end
	if IsValid(st.weapon) then st.weapon:Remove() end
	local wi = IDX[w]
	local ei = st.idx
	w:SetOwner(e)
	w:SetPos(e:GetPos())
	w:Spawn()
	local wd = weapon_def_for(w, class)
	local wm = wd.model or (TABLES[w] and TABLES[w].WorldModel)
	if wm and wm ~= "" then
		w:SetModel(wm)
		setpropi(wi, "m_iWorldModelIndex", util.PrecacheModel(wm) or 0)
	end
	E.setint(wi, "physdestroy", 1)
	E.setint(wi, "handle:m_hOwner", ei)
	setpropi(wi, "m_iState", 2)
	E.setint(wi, "effects", EF_BONEMERGE + EF_BONEMERGE_FASTCULL)
	w:SetMoveType(0)
	w:SetSolid(0)
	w:AddSolidFlags(4)
	w:SetCollisionGroup(11)
	E.setint(wi, "parent", ei)
	setpropi(wi, "m_iParentAttachment", 0)
	E.setint(ei, "handle:m_hActiveWeapon", wi)
	E.setint(ei, "handle:m_hMyWeapons.000", wi)
	st.weapon = w
	st.wdef = wd
	st.wtype = wd.t
	if not st.prof_forced then st.prof = PROF.calc(st, class) end
	st.clip = wd.clip
	if IsValid(st.weapon) then st.weapon:SetClip1(st.clip) end
	st.melee = wd.melee or st.def.melee
	st.actkey = nil
	st.next_fire = CurTime() + 0.5
	call_ent(w, "Equip", e)
	call_ent(w, "OnNPCEquip")
	hook.Run("WeaponEquip", w, e)
	if st.scripted then call_ent(e, "OnActiveWeaponChanged", NULL, w) end
	return w
end

local function become_ragdoll(st, e, dmg)
	if st and st.ragdolled then return NULL end
	if st then st.ragdolled = true end
	if not e:GetModel() or e:GetModel() == "" or st and st.def.hidden then e:Remove() return NULL end
	if st and st.serverrag then state(e).serverrag = true end
	return __lemni_npc_death_ragdoll(e, dmg, { velocity = st and st.vel or nil })
end

local function npc_cleanup(st)
	if st.loopsnd then pcall(function() st.loopsnd:Stop() end) st.loopsnd = nil end
	if st.squad and SQUADS[st.squad] then SQUADS[st.squad][st.e] = nil end
end

local function npc_die(st, dmg)
	if st.dead then return end
	st.dead = true
	st.firing = false
	st.attack = nil
	local e = st.e
	local i = st.idx
	if e:Health() > 0 then E.setint(i, "health", 0) end
	setpropi(i, "m_lifeState", 1)
	stop_move(st)
	npc_cleanup(st)
	local attacker = dmg and dmg:GetAttacker() or NULL
	local inflictor = dmg and dmg:GetInflictor() or NULL
	voice(st, "die")
	__lemni_hrun("OnNPCKilled", e, attacker, inflictor)
	for _, o in pairs(SCRIPTED) do
		if o ~= e and o:IsNextBot() and valid(o) then call_ent(o, "OnOtherKilled", e, dmg) end
	end
	if IsValid(st.weapon) then
		if e:HasSpawnFlags(8192) then st.weapon:Remove() else drop_weapon(st, st.weapon, st.vel) end
	end
	if e:HasSpawnFlags(8) then
		local hk = ents.Create(st.def.ally and "item_healthvial" or "item_healthvial")
		if IsValid(hk) then hk:SetPos(e:GetPos() + V(0, 0, 20)) hk:Spawn() end
	end
	setpropi(i, "m_lifeState", 2)
	become_ragdoll(st, e, dmg)
end

local BLOOD_FX = { [0] = 0, [1] = 1, [2] = 1, [4] = 1, [5] = 0, [6] = 1 }
local function bleed(st, dmg)
	local bc = st.blood or 0
	if bc < 0 or bc == 3 then
		if bc == 3 then
			local ed = EffectData()
			ed:SetOrigin(dmg:GetDamagePosition())
			ed:SetNormal(-dmg:GetDamageForce():GetNormalized())
			ed:SetMagnitude(1)
			ed:SetScale(1)
			util.Effect("MetalSpark", ed)
		end
		return
	end
	local ed = EffectData()
	local p = dmg:GetDamagePosition()
	if p:LengthSqr() < 1 then p = st.e:WorldSpaceCenter() end
	local f = dmg:GetDamageForce()
	local n = f:LengthSqr() > 0 and -f:GetNormalized() or V(0, 0, 1)
	ed:SetOrigin(p)
	ed:SetNormal(n)
	ed:SetScale(4)
	ed:SetMagnitude(1)
	ed:SetColor(bc)
	ed:SetFlags(3)
	util.Effect("BloodImpact", ed, true, true)
	if f:LengthSqr() > 0 then
		local dir = f:GetNormalized()
		util.Decal(BLOOD_FX[bc] == 1 and "YellowBlood" or "Blood", p, p + dir * 96, st.e)
	end
end

local function npc_damage(st, dmg)
	if st.dead or st.godmode then return false end
	local e = st.e
	local amt = dmg:GetDamage()
	if amt <= 0 then return false end
	if st.def.nohealth then
		if bit.band(dmg:GetDamageType(), 64) ~= 0 then npc_die(st, dmg) return true end
		return false
	end
	local attacker = dmg:GetAttacker()
	bleed(st, dmg)
	local acc = (st.dmgacc or 0) + amt
	local whole = floor(acc)
	st.dmgacc = acc - whole
	if whole <= 0 then return false end
	local hp = e:Health() - whole
	E.setint(st.idx, "health", hp)
	st.last_dmg = CurTime()
	if IsValid(attacker) and attacker ~= e then
		st.last_attacker = attacker
		local d = disp(st, attacker)
		if d == D_HT or d == D_FR then
			remember(st, attacker, CurTime())
			if not IsValid(st.enemy) then set_enemy(st, attacker, CurTime()) end
		end
		if st.brain == "bird" then st.scared_until = CurTime() + 1 end
	end
	if hp > 0 and CurTime() > (st.next_pain or 0) then
		st.next_pain = CurTime() + 1 + random()
		voice(st, "pain")
	end
	if st.scripted then call_ent(e, "OnTakeDamagePost", dmg) end
	if hp <= 0 then npc_die(st, dmg) end
	return true
end

local function base_npc_state(e, def, class)
	local i = IDX[e]
	local st = ANIM[i]
	if not st or st.e ~= e then st = new_anim(e) end
	st.npc = true
	st.class = class
	st.def = def
	st.brain = def.brain or "static"
	st.cls = def.cls or 0
	st.blood = def.blood or 0
	st.enemy = NULL
	st.mem = setmetatable({}, { __mode = "k" })
	st.entrel = setmetatable({}, { __mode = "k" })
	st.classrel = {}
	st.ignore = setmetatable({}, { __mode = "k" })
	st.yaw = e:GetAngles().y
	st.ideal_yaw = st.yaw
	st.yawspeed = def.yawspeed or (def.fly and 360 or 240)
	st.npcstate = 0
	st.lookdist = def.lookdist or 2048
	st.fovdot = 0.5
	st.onground = def.fly and true or false
	st.fly = def.fly
	st.step = def.step or 18
	st.eye = def.eye or 64
	st.prof = def.prof or 1
	st.caps = 0
	st.conds = {}
	st.next_think = CurTime() + 0.001
	st.thinkn = 0
	st.sense_n = ({ npc_metropolice = 5, npc_antlion = 5, npc_antlion_worker = 5, npc_combine_s = 7, npc_hunter = 7, npc_cscanner = 7, npc_clawscanner = 7 })[class] or 2
	st.sched = nil
	st.vel = V(0, 0, 0)
	st.vz = 0
	NPCS[i] = st
	return st
end

local function init_poses(st)
	local m = st.m
	if not m then return end
	for k, p in ipairs(m.pose) do
		local lo, hi = min(p.start, p["end"]), max(p.start, p["end"])
		local v = 0
		if v < lo then v = lo elseif v > hi then v = hi end
		set_pose(st, k - 1, v)
	end
end

local function apply_hull(st, e)
	local def = st.def
	local b = def.bounds or HULLS[def.hull or 0] or HULLS[0]
	local mn, mx = V(b[1], b[2], b[3]), V(b[4], b[5], b[6])
	if def.vphys and e:PhysicsInit(6) then
		st.vphys = true
		e:SetMoveType(6)
		e:SetCollisionGroup(def.collision or 9)
		if def.sflags then e:AddSolidFlags(def.sflags) end
		if def.vbounds then e:SetCollisionBounds(mn, mx) end
		st.mins, st.maxs = e:OBBMins(), e:OBBMaxs()
		st.radius = max(abs(st.mins.x), abs(st.maxs.x))
		E.setint(st.idx, "prop:m_nSurroundType", 0)
		return
	end
	st.mins, st.maxs = mn, mx
	st.radius = max(abs(b[1]), abs(b[4]))
	e:SetCollisionBounds(mn, mx)
	e:SetSolid(2)
	e:SetMoveType(def.movetype or (def.fly and 4 or 3))
	e:SetCollisionGroup(def.collision or 9)
	if def.sflags then e:AddSolidFlags(def.sflags) end
	if def.takedamage then E.setint(st.idx, "prop:m_takedamage", def.takedamage) end
	E.setint(st.idx, "prop:m_nSurroundType", 0)
end

local NPC_CAPS = { npc_alyx = 2141199425, npc_antlion = 1572995, npc_antlionguard = 67633281, npc_barney = 2141199425, npc_breen = 597694529, npc_citizen = 2141199425, npc_clawscanner = 67637380, npc_combine_s = 1822956609, npc_crow = 1, npc_cscanner = 67637380, npc_dog = 41949185, npc_eli = 597694529, npc_fastzombie = 67764235, npc_fastzombie_torso = 67764235, npc_gman = 41949185, npc_headcrab = 67239937, npc_headcrab_black = 67239937, npc_headcrab_fast = 67239937, npc_headcrab_poison = 67239937, npc_hunter = 76415105, npc_kleiner = 597694529, npc_manhack = 67633156, npc_metropolice = 1839209537, npc_monk = 580918337, npc_mossman = 597694529, npc_pigeon = 1, npc_poisonzombie = 68026369, npc_rollermine = 67239937, npc_seagull = 1, npc_stalker = 67239937, npc_vortigaunt = 2122980417, npc_zombie = 67633153, npc_zombie_torso = 67633153, npc_zombine = 67633153 }
local function npc_init(e, class)
	if __lemni_precache_chain then __lemni_precache_chain(class) end
	local def = DEFS[class]
	if not def then
		if SKIP[class] then return end
		local mdl = e:GetModel()
		def = { hull = 0, hp = 100, cls = 0, brain = "static", eye = 64, model = (mdl and mdl ~= "") and mdl or nil }
	end
	local st = base_npc_state(e, def, class)
	local i = st.idx
	st.caps = NPC_CAPS[class] or 0
	local kv = state(e).kv
	local sf = tonumber(kvget(kv, "spawnflags") or "") or e:GetSpawnFlags()
	if sf ~= 0 then E.setint(i, "prop:m_spawnflags", sf) end
	if class == "npc_breen" and bit.band(sf, 131072) ~= 0 then st.cls = 9 end
	if class == "npc_ichthyosaur" then st.cls = 4 end
	if def.idlestart then st.npcstate = 1 end
	if class == "npc_citizen" then
		local hostile = kvget(kv, "Hostile")
		if hostile and hostile ~= "0" then st.hostile = true st.cls = 9 end
	end
	if class == "npc_manhack" and bit.band(sf, 2097152) ~= 0 then st.cls = 2 end
	if class == "npc_rollermine" and bit.band(sf, 262144) ~= 0 then st.cls = 24 end
	if class == "npc_turret_floor" and bit.band(sf, 512) ~= 0 then st.cls = 2 end
	local cur = e:GetModel()
	local mdl = def.model
	if type(mdl) == "function" then mdl = mdl(e, kv, cur) elseif cur and cur ~= "" and class ~= "npc_citizen" then mdl = cur end
	if mdl and def.fallback and not __lemni_model_info(mdl) then mdl = def.fallback end
	if mdl and mdl ~= "" and mdl ~= cur then e:SetModel(mdl) end
	st.m = minfo(e:GetModel() or "")
	st.medic = class == "npc_citizen" and bit.band(sf, 131072) ~= 0
	if class == "npc_combine_s" then
		local lm = (e:GetModel() or ""):lower()
		if lm:find("super_soldier") then
			st.elite = true
			st.prof = 3
		end
	end
	apply_hull(st, e)
	local fl = ({ npc_turret_floor = 0, npc_barnacle = 131072, npc_turret_ceiling = 131072, npc_combine_camera = 131072, npc_bullseye = 16384, npc_combinegunship = 18432, npc_combinedropship = 18432, npc_helicopter = 149504, npc_strider = 149504, npc_ichthyosaur = 4343808 })[class] or (def.fly and 149504 or 147456)
	if fl ~= 0 then e:AddFlags(fl) end
	st.groundflag = fl ~= 0 and bit.band(fl, 2048) == 0 and (def.movetype or (def.fly and 4 or 3)) == 3
	local sfl = ({ npc_turret_floor = 0, npc_rollermine = 80, npc_helicopter = 3, npc_combinegunship = 3, npc_combinedropship = 3, npc_strider = 19 })[class] or 16
	if sfl ~= 0 then e:AddSolidFlags(sfl) end
	if def.hidden then e:AddEffects(EF_NODRAW) end
	local hp = def.hp
	if type(hp) == "table" then hp = skill(hp[1], hp[2]) end
	if st.elite then hp = skill("sk_combine_guard_health", 70) end
	hp = floor(hp or 100)
	local kvhp = tonumber(kvget(kv, "health") or "")
	if kvhp and kvhp > 0 then hp = kvhp end
	e:SetHealth(hp)
	e:SetMaxHealth(hp)
	setpropi(i, "m_bloodColor", st.blood)
	local me = st.m and st.m.eye
	if me and not def.fly then
		local ex, ey, ez = me.x or me[1] or 0, me.y or me[2] or 0, me.z or me[3] or 0
		if ex ~= 0 or ey ~= 0 or ez ~= 0 then st.eye = ez end
	end
	setprop(i, "m_vecViewOffset[2]", st.eye)
	st.dropfloor = not def.fly and not def.nodrop and bit.band(sf, 4) == 0
	setpropi(i, "m_lifeState", 0)
	setpropi(i, "m_bFadeCorpse", bit.band(sf, 512) ~= 0 and 1 or 0)
	st.fadecorpse = bit.band(sf, 512) ~= 0
	if def.skins and e:GetSkin() == 0 then e:SetSkin(random(0, def.skins - 1)) end
	if class == "npc_antlionguard" then
		local cb = kvget(kv, "cavernbreed")
		if cb and cb ~= "0" then e:SetSkin(1) setpropi(i, "m_bCavernBreed", 1) end
	end
	if class == "npc_turret_floor" and st.cls == 2 then e:SetSkin(1) end
	if class == "npc_barnacle" then
		local p0 = e:GetPos()
		local alt = 128
		local tr = util.TraceLine({ start = p0, endpos = p0 - V(0, 0, 2048), filter = e, mask = MASK_NPCSOLID })
		if tr.Hit then alt = min(2048, (p0.z - tr.HitPos.z) * 0.5) end
		setprop(i, "m_flAltitude", alt)
		E.setvec(i, "prop:m_vecRoot", p0.x, p0.y, p0.z)
		E.setvec(i, "prop:m_vecTip", p0.x, p0.y, p0.z - alt)
	end
	if def.headcrab then
		for _, g in ipairs(def.headcrab) do e:SetBodygroup(g, 1) end
	end
	if class == "npc_manhack" then
		local bg = e:FindBodygroupByName("blades")
		if bg and bg >= 0 then e:SetBodygroup(bg, 1) end
	end
	local sq = kvget(kv, "squadname")
	if sq and sq ~= "" then e:SetSquad(sq) end
	st.wdef = def.gun
	st.wtype = def.gun and nil
	st.melee = def.melee
	if def.loop and CreateSound then
		local ok, s = pcall(CreateSound, e, def.loop)
		if ok and s then st.loopsnd = s pcall(function() s:PlayEx(0.6, 100) end) end
	end
	local pos = e:GetPos()
	if not def.fly and not def.nogravity then
		local tr = trace_hull(st, pos + V(0, 0, 1), pos - V(0, 0, 2))
		st.onground = tr.Fraction < 1 and not tr.StartSolid
		if tr.StartSolid then
			st.onground = true
			Msg(string.format("NPC %s stuck in wall--level design error at (%.2f %.2f %.2f)\n", class or e:GetClass(), pos.x, pos.y, pos.z))
		end
	end
	if def.brain == "turret" then st.turret_state = "closed" end
	local eq = kvget(kv, "additionalequipment")
	if eq and eq ~= "" and eq ~= "none" and eq ~= "0" then npc_give(st, eq) end
	init_poses(st)
	play(st, def.brain == "turret" and "closed" or (def.fly and "fly" or "idle"), true)
	return st
end


local function scripted_init(e)
	local pre = STATE[e]
	local st = base_npc_state(e, { brain = "lua", hull = 0, cls = 8, eye = 64 }, CLASSES[e])
	st.scripted = true
	st.caps = pre and pre.caps or 0
	st.hull = pre and pre.hull or 0
	st.brain = "lua"
	local t = TABLES[e]
	st.cls = (t and t.m_iClass) or 8
	st.yawspeed = (t and t.m_fMaxYawSpeed) or 200
	if e:OBBMaxs():LengthSqr() < 1 then e:SetCollisionBounds(V(-13, -13, 0), V(13, 13, 72)) end
	local hb = pre and pre.hull and HULLS[pre.hull]
	if hb then
		st.mins, st.maxs = V(hb[1], hb[2], hb[3]), V(hb[4], hb[5], hb[6])
	else
		st.mins, st.maxs = e:OBBMins(), e:OBBMaxs()
	end
	st.radius = max(abs(st.mins.x), abs(st.maxs.x))
	if e:Health() <= 0 then e:SetHealth(100) end
	if e:GetMaxHealth() <= 0 or e:GetMaxHealth() < e:Health() then e:SetMaxHealth(e:Health()) end
	setprop(st.idx, "m_vecViewOffset[2]", st.eye)
	setpropi(st.idx, "m_bloodColor", 0)
	local pos = e:GetPos()
	local tr = trace_hull(st, pos + V(0, 0, 1), pos - V(0, 0, 2))
	st.onground = tr.Fraction < 1 or tr.StartSolid
	st.m = minfo(e:GetModel() or "")
	local kv = state(e).kv
	local eq = kvget(kv, "additionalequipment")
	if eq and eq ~= "" and eq ~= "none" then npc_give(st, eq) end
	init_poses(st)
	play(st, "idle", true)
	return st
end

local TASKNAMES = { "TASK_INVALID", "TASK_RESET_ACTIVITY", "TASK_WAIT", "TASK_ANNOUNCE_ATTACK", "TASK_WAIT_FACE_ENEMY", "TASK_WAIT_FACE_ENEMY_RANDOM", "TASK_WAIT_PVS", "TASK_SUGGEST_STATE", "TASK_TARGET_PLAYER", "TASK_SCRIPT_WALK_TO_TARGET", "TASK_SCRIPT_RUN_TO_TARGET", "TASK_SCRIPT_CUSTOM_MOVE_TO_TARGET", "TASK_MOVE_TO_TARGET_RANGE", "TASK_MOVE_TO_GOAL_RANGE", "TASK_MOVE_AWAY_PATH", "TASK_GET_PATH_AWAY_FROM_BEST_SOUND", "TASK_SET_GOAL", "TASK_GET_PATH_TO_GOAL", "TASK_GET_PATH_TO_ENEMY", "TASK_GET_PATH_TO_ENEMY_LKP", "TASK_GET_CHASE_PATH_TO_ENEMY", "TASK_GET_PATH_TO_ENEMY_LKP_LOS", "TASK_GET_PATH_TO_ENEMY_CORPSE", "TASK_GET_PATH_TO_PLAYER", "TASK_GET_PATH_TO_ENEMY_LOS", "TASK_GET_FLANK_RADIUS_PATH_TO_ENEMY_LOS", "TASK_GET_FLANK_ARC_PATH_TO_ENEMY_LOS", "TASK_GET_PATH_TO_RANGE_ENEMY_LKP_LOS", "TASK_GET_PATH_TO_TARGET", "TASK_GET_PATH_TO_TARGET_WEAPON", "TASK_CREATE_PENDING_WEAPON", "TASK_GET_PATH_TO_HINTNODE", "TASK_STORE_LASTPOSITION", "TASK_CLEAR_LASTPOSITION", "TASK_STORE_POSITION_IN_SAVEPOSITION", "TASK_STORE_BESTSOUND_IN_SAVEPOSITION", "TASK_STORE_BESTSOUND_REACTORIGIN_IN_SAVEPOSITION", "TASK_REACT_TO_COMBAT_SOUND", "TASK_STORE_ENEMY_POSITION_IN_SAVEPOSITION", "TASK_GET_PATH_TO_COMMAND_GOAL", "TASK_MARK_COMMAND_GOAL_POS", "TASK_CLEAR_COMMAND_GOAL", "TASK_GET_PATH_TO_LASTPOSITION", "TASK_GET_PATH_TO_SAVEPOSITION", "TASK_GET_PATH_TO_SAVEPOSITION_LOS", "TASK_GET_PATH_TO_RANDOM_NODE", "TASK_GET_PATH_TO_BESTSOUND", "TASK_GET_PATH_TO_BESTSCENT", "TASK_RUN_PATH", "TASK_WALK_PATH", "TASK_WALK_PATH_TIMED", "TASK_WALK_PATH_WITHIN_DIST", "TASK_WALK_PATH_FOR_UNITS", "TASK_RUN_PATH_FLEE", "TASK_RUN_PATH_TIMED", "TASK_RUN_PATH_FOR_UNITS", "TASK_RUN_PATH_WITHIN_DIST", "TASK_STRAFE_PATH", "TASK_CLEAR_MOVE_WAIT", "TASK_SMALL_FLINCH", "TASK_BIG_FLINCH", "TASK_DEFER_DODGE", "TASK_FACE_IDEAL", "TASK_FACE_REASONABLE", "TASK_FACE_PATH", "TASK_FACE_PLAYER", "TASK_FACE_ENEMY", "TASK_FACE_HINTNODE", "TASK_PLAY_HINT_ACTIVITY", "TASK_FACE_TARGET", "TASK_FACE_LASTPOSITION", "TASK_FACE_SAVEPOSITION", "TASK_FACE_AWAY_FROM_SAVEPOSITION", "TASK_SET_IDEAL_YAW_TO_CURRENT", "TASK_RANGE_ATTACK1", "TASK_RANGE_ATTACK2", "TASK_MELEE_ATTACK1", "TASK_MELEE_ATTACK2", "TASK_RELOAD", "TASK_SPECIAL_ATTACK1", "TASK_SPECIAL_ATTACK2", "TASK_FIND_HINTNODE", "TASK_FIND_LOCK_HINTNODE", "TASK_CLEAR_HINTNODE", "TASK_LOCK_HINTNODE", "TASK_SOUND_ANGRY", "TASK_SOUND_DEATH", "TASK_SOUND_IDLE", "TASK_SOUND_WAKE", "TASK_SOUND_PAIN", "TASK_SOUND_DIE", "TASK_SPEAK_SENTENCE", "TASK_WAIT_FOR_SPEAK_FINISH", "TASK_SET_ACTIVITY", "TASK_RANDOMIZE_FRAMERATE", "TASK_SET_SCHEDULE", "TASK_SET_FAIL_SCHEDULE", "TASK_SET_TOLERANCE_DISTANCE", "TASK_SET_ROUTE_SEARCH_TIME", "TASK_CLEAR_FAIL_SCHEDULE", "TASK_PLAY_SEQUENCE", "TASK_PLAY_PRIVATE_SEQUENCE", "TASK_PLAY_PRIVATE_SEQUENCE_FACE_ENEMY", "TASK_PLAY_SEQUENCE_FACE_ENEMY", "TASK_PLAY_SEQUENCE_FACE_TARGET", "TASK_FIND_COVER_FROM_BEST_SOUND", "TASK_FIND_COVER_FROM_ENEMY", "TASK_FIND_LATERAL_COVER_FROM_ENEMY", "TASK_FIND_BACKAWAY_FROM_SAVEPOSITION", "TASK_FIND_NODE_COVER_FROM_ENEMY", "TASK_FIND_NEAR_NODE_COVER_FROM_ENEMY", "TASK_FIND_FAR_NODE_COVER_FROM_ENEMY", "TASK_FIND_COVER_FROM_ORIGIN", "TASK_DIE", "TASK_WAIT_FOR_SCRIPT", "TASK_PUSH_SCRIPT_ARRIVAL_ACTIVITY", "TASK_PLAY_SCRIPT", "TASK_PLAY_SCRIPT_POST_IDLE", "TASK_ENABLE_SCRIPT", "TASK_PLANT_ON_SCRIPT", "TASK_FACE_SCRIPT", "TASK_PLAY_SCENE", "TASK_WAIT_RANDOM", "TASK_WAIT_INDEFINITE", "TASK_STOP_MOVING", "TASK_TURN_LEFT", "TASK_TURN_RIGHT", "TASK_REMEMBER", "TASK_FORGET", "TASK_WAIT_FOR_MOVEMENT", "TASK_WAIT_FOR_MOVEMENT_STEP", "TASK_WAIT_UNTIL_NO_DANGER_SOUND", "TASK_WEAPON_FIND", "TASK_WEAPON_PICKUP", "TASK_WEAPON_RUN_PATH", "TASK_WEAPON_CREATE", "TASK_ITEM_PICKUP", "TASK_ITEM_RUN_PATH", "TASK_USE_SMALL_HULL", "TASK_FALL_TO_GROUND", "TASK_WANDER", "TASK_FREEZE", "TASK_GATHER_CONDITIONS", "TASK_IGNORE_OLD_ENEMIES", "TASK_DEBUG_BREAK", "TASK_ADD_HEALTH", "TASK_ADD_GESTURE_WAIT", "TASK_ADD_GESTURE", "TASK_GET_PATH_TO_INTERACTION_PARTNER", "TASK_PRE_SCRIPT", "TASK_FACE_INTERACTION_ANGLES" }
local TASKID = {}
for k, n in ipairs(TASKNAMES) do TASKID[n] = k - 1 end

local ACT_NAMES
local function act_name(act)
	if type(act) == "string" then return act end
	if not ACT_NAMES then
		ACT_NAMES = {}
		for k, v in pairs(_G) do
			if type(k) == "string" and k:sub(1, 4) == "ACT_" and type(v) == "number" and ACT_NAMES[v] == nil then ACT_NAMES[v] = k end
		end
	end
	return ACT_NAMES[act]
end
local function act_num(name) if not name then return -1 end return _G[name] or -1 end

local function task_complete(st)
	if not st.task then return end
	st.task = nil
	call_ent(st.e, "OnTaskComplete")
end
local function task_fail(st, why)
	st.task = nil
	if TABLES[st.e] and TABLES[st.e].OnTaskFailed then call_ent(st.e, "OnTaskFailed", 0, why or "") return end
	local t = TABLES[st.e]
	if t and t.ScheduleFinished then
		local ok, err = pcall(t.ScheduleFinished, st.e)
		if not ok then ErrorNoHalt(tostring(err) .. "\n") end
	end
end

local function scripted_play_act(st, act)
	local name = act_name(act)
	if not name then return false end
	local tr = call_ent(st.e, "TranslateActivity", act)
	if type(tr) == "number" and tr > 0 then name = act_name(tr) or name act = tr end
	if st.act_num ~= act then
		st.act_num = act
		call_ent(st.e, "OnChangeActivity", act)
	end
	return play(st, name)
end

local function goal_pos(st, kind)
	local e = st.e
	if kind == "enemy" then return IsValid(st.enemy) and st.enemy:GetPos() or nil end
	if kind == "enemylkp" then local m = IsValid(st.enemy) and st.mem[st.enemy] return m and m.pos or (IsValid(st.enemy) and st.enemy:GetPos()) or nil end
	if kind == "target" then return IsValid(st.target) and st.target:GetPos() or nil end
	if kind == "player" then local p = nearest_player(e:GetPos(), 1e9) return p and p:GetPos() or nil end
	if kind == "last" then return st.lastpos end
	if kind == "save" then return st.savepos or st.lastpos end
	if kind == "goal" then return st.navgoal end
	return nil
end

local function sched_set_move(st, pos, run, tol)
	if pos then return move_to(st, pos, run, tol or 32) ~= false end
	return false
end
local function sched_start(st, id, now)
	local s = { id = id, t0 = now }
	st.sched = s
	st.had_sched = true
	call_ent(st.e, "StartEngineSchedule", id)
	if id == 1 or id == 9 or id == 5 or id == 8 or id == 15 or id == 12 or id == 14 or id == 20 then
		s.until_t = now + 1 + random() * 2
		if id == 12 or id == 14 or id == 5 then s.face = "enemy" elseif id == 20 then s.face = "target" end
	elseif id == 3 or id == 2 or id == 10 or id == 16 or id == 74 or id == 75 or id == 76 or id == 77 then
		local p = random_point(st, 100, 300)
		if not p then s.done = true elseif sched_set_move(st, p, id == 77 or id == 76, 24) then s.move = true s.until_t = now + 8 else s.id = 81 s.until_t = now + 1 end
	elseif id == 17 or id == 21 then
		s.chase = id == 17 and "enemy" or "target"
		s.until_t = now + 6
		local p = goal_pos(st, s.chase)
		if not p then s.done = true s.fail = true else sched_set_move(st, p, true, 64) s.move = true end
	elseif id == 71 or id == 72 then
		if not sched_set_move(st, st.lastpos, id == 72, 24) then s.done = true else s.move = true s.until_t = now + 20 end
	elseif id == 43 or id == 44 or id == 39 then
		local en = st.enemy
		if not IsValid(en) then s.done = true else
			face(st, en:GetPos())
			scripted_play_act(st, act_num("ACT_RANGE_ATTACK1"))
			if st.actkey ~= "ACT_RANGE_ATTACK1" then play(st, "attack", true) end
			s.attack = true
			s.until_t = now + max(0.3, seq_dur(st))
			if st.wdef and st.wdef.t ~= "melee" then start_burst(st, en, now) end
		end
	elseif id == 41 or id == 42 then
		local en = st.enemy
		if not IsValid(en) then s.done = true else
			start_melee(st, en, now, st.melee or { range = 50, dmg = 10, dmgtype = DMG_CLUB, act = "melee", hitfrac = 0.4, cooldown = 0.5 })
			s.melee = true
		end
	elseif id == 27 or id == 32 or id == 33 or id == 24 or id == 25 or id == 30 or id == 68 or id == 29 or id == 28 or id == 83 then
		local from = IsValid(st.enemy) and st.enemy:GetPos() or st.e:GetPos() + fwd_of(st.yaw) * 100
		sched_set_move(st, pick_flee_point(st, from), id ~= 24, 32)
		s.move = true
		s.until_t = now + 6
	elseif id == 51 or id == 50 then
		play(st, "reload", true)
		s.until_t = now + seq_dur(st)
		st.clip = st.wdef and st.wdef.clip or 30
		if IsValid(st.weapon) then st.weapon:SetClip1(st.clip) end
	else
		s.until_t = now + 0.5
	end
end
local function sched_finish(st)
	if not st.sched then return end
	st.sched = nil
	call_ent(st.e, "EngineScheduleFinish")
end
local function sched_tick(st, now)
	local s = st.sched
	if not s then return end
	if s.done then sched_finish(st) return end
	if s.face then local p = goal_pos(st, s.face) if p then face(st, p) end end
	if s.chase then
		local p = goal_pos(st, s.chase)
		if not p then stop_move(st) sched_finish(st) return end
		if p:Distance(st.e:GetPos()) <= 72 then stop_move(st) sched_finish(st) return end
		move_to(st, p, true, 64)
	end
	if s.melee then
		local a = st.attack
		if a and not a.didhit and now >= a.hit then a.didhit = true do_melee_hit(st, a) end
		if not a or now >= a.done then st.attack = nil sched_finish(st) end
		return
	end
	if s.move and (st.arrived or st.failed or not st.moving) then stop_move(st) sched_finish(st) return end
	if s.until_t and now >= s.until_t then
		if s.move then stop_move(st) end
		sched_finish(st)
	end
end

local function task_start(st, id, data, now)
	local name = TASKNAMES[id + 1] or ""
	local t = { id = id, name = name, data = data, t0 = now }
	st.task = t
	local n = tonumber(data) or 0
	if name == "TASK_WAIT" or name == "TASK_WAIT_PVS" or name == "TASK_WAIT_FACE_ENEMY" then t.until_t = now + n if name == "TASK_WAIT_FACE_ENEMY" then t.face = "enemy" end
	elseif name == "TASK_WAIT_RANDOM" or name == "TASK_WAIT_FACE_ENEMY_RANDOM" then t.until_t = now + random() * n
	elseif name == "TASK_WAIT_INDEFINITE" then t.forever = true
	elseif name:find("^TASK_FACE_") then
		local k = name == "TASK_FACE_ENEMY" and "enemy" or name == "TASK_FACE_TARGET" and "target" or name == "TASK_FACE_PLAYER" and "player" or (name == "TASK_FACE_LASTPOSITION" and "last") or (name == "TASK_FACE_SAVEPOSITION" and "save") or nil
		local p = k and goal_pos(st, k)
		if p then face(st, p) t.facepos = p else task_complete(st) end
	elseif name:find("^TASK_GET_PATH_TO_") or name == "TASK_GET_CHASE_PATH_TO_ENEMY" or name == "TASK_SET_GOAL" then
		local k = "goal"
		if name:find("ENEMY_LKP") then k = "enemylkp" elseif name:find("ENEMY") then k = "enemy" elseif name:find("TARGET") then k = "target" elseif name:find("PLAYER") then k = "player" elseif name:find("LASTPOSITION") then k = "last" elseif name:find("SAVEPOSITION") then k = "save" end
		local p
		if name == "TASK_GET_PATH_TO_RANDOM_NODE" then p = random_point(st, 64, max(128, n)) else p = goal_pos(st, k) end
		local ge
		if k == "enemy" then ge = st.enemy elseif k == "target" then ge = st.target elseif k == "player" then ge = nearest_player(st.e:GetPos(), 1e9) end
		st.navgoal_ent = IsValid(ge) and ge or nil
		if p then st.navgoal = p task_complete(st) else task_fail(st, "no path") end
	elseif name == "TASK_FIND_COVER_FROM_ENEMY" or name == "TASK_FIND_LATERAL_COVER_FROM_ENEMY" or name == "TASK_FIND_NODE_COVER_FROM_ENEMY" or name == "TASK_FIND_FAR_NODE_COVER_FROM_ENEMY" or name == "TASK_FIND_NEAR_NODE_COVER_FROM_ENEMY" or name == "TASK_FIND_BACKAWAY_FROM_SAVEPOSITION" or name == "TASK_FIND_COVER_FROM_ORIGIN" or name == "TASK_MOVE_AWAY_PATH" then
		local from = IsValid(st.enemy) and st.enemy:GetPos() or st.e:GetPos() + fwd_of(st.yaw) * 100
		st.navgoal = pick_flee_point(st, from)
		task_complete(st)
	elseif name == "TASK_WANDER" then
		st.navgoal = random_point(st, 64, max(128, n > 0 and n or 300))
		if st.navgoal then task_complete(st) else task_fail(st, "no wander") end
	elseif name:find("^TASK_RUN_PATH") or name:find("^TASK_WALK_PATH") or name == "TASK_STRAFE_PATH" then
		if st.navgoal then
			local ge = st.navgoal_ent
			if IsValid(ge) then
				local r = (st.maxs and st.maxs.x or 13) + ge:OBBMaxs().x + 12
				move_to(st, ge:GetPos(), name:find("RUN") ~= nil, r, ge)
			else
				move_to(st, st.navgoal, name:find("RUN") ~= nil, 24)
			end
		end
		task_complete(st)
	elseif name == "TASK_WAIT_FOR_MOVEMENT" or name == "TASK_WAIT_FOR_MOVEMENT_STEP" then
		if not st.moving then task_complete(st) end
	elseif name == "TASK_STOP_MOVING" then stop_move(st) task_complete(st)
	elseif name == "TASK_SET_ACTIVITY" or name == "TASK_RESET_ACTIVITY" then
		if name == "TASK_SET_ACTIVITY" then scripted_play_act(st, n) end
		task_complete(st)
	elseif name == "TASK_PLAY_SEQUENCE" or name == "TASK_PLAY_SEQUENCE_FACE_ENEMY" or name == "TASK_PLAY_SEQUENCE_FACE_TARGET" or name == "TASK_PLAY_PRIVATE_SEQUENCE" then
		local an = act_name(n)
		if an then play(st, an, true) end
		t.anim = true
		if name:find("ENEMY") then t.face = "enemy" elseif name:find("TARGET") then t.face = "target" end
	elseif name == "TASK_RANGE_ATTACK1" or name == "TASK_RANGE_ATTACK2" or name == "TASK_SPECIAL_ATTACK1" then
		local en = st.enemy
		if IsValid(en) then face(st, en:GetPos()) end
		scripted_play_act(st, act_num(name == "TASK_RANGE_ATTACK2" and "ACT_RANGE_ATTACK2" or "ACT_RANGE_ATTACK1"))
		if st.actname ~= "ACT_RANGE_ATTACK1" then play(st, "attack", true) end
		if IsValid(en) and st.wdef and st.wdef.t ~= "melee" then start_burst(st, en, now) end
		t.anim = true
		t.face = "enemy"
		t.until_t = now + max(0.3, seq_dur(st))
	elseif name == "TASK_MELEE_ATTACK1" or name == "TASK_MELEE_ATTACK2" then
		local en = st.enemy
		start_melee(st, en, now, st.melee or { range = 50, dmg = 10, dmgtype = DMG_CLUB, act = "melee", hitfrac = 0.4, cooldown = 0.5 })
		t.melee = true
	elseif name == "TASK_RELOAD" then
		play(st, "reload", true)
		t.until_t = now + seq_dur(st)
		st.clip = st.wdef and st.wdef.clip or 30
		if IsValid(st.weapon) then st.weapon:SetClip1(st.clip) end
	elseif name == "TASK_TARGET_PLAYER" then
		st.target = nearest_player(st.e:GetPos(), 1e9) or st.target
		task_complete(st)
	elseif name == "TASK_SET_SCHEDULE" then
		task_complete(st)
		sched_start(st, n, now)
	elseif name == "TASK_STORE_LASTPOSITION" then st.lastpos = st.e:GetPos() task_complete(st)
	elseif name == "TASK_CLEAR_LASTPOSITION" then st.lastpos = nil task_complete(st)
	elseif name == "TASK_STORE_ENEMY_POSITION_IN_SAVEPOSITION" then st.savepos = IsValid(st.enemy) and st.enemy:GetPos() or st.savepos task_complete(st)
	elseif name == "TASK_STORE_POSITION_IN_SAVEPOSITION" then st.savepos = st.e:GetPos() task_complete(st)
	elseif name == "TASK_SET_IDEAL_YAW_TO_CURRENT" then st.ideal_yaw = st.yaw task_complete(st)
	elseif name == "TASK_SOUND_IDLE" then voice(st, "idle") task_complete(st)
	elseif name == "TASK_SOUND_ANGRY" or name == "TASK_SOUND_WAKE" then voice(st, "alert") task_complete(st)
	elseif name == "TASK_SOUND_PAIN" then voice(st, "pain") task_complete(st)
	elseif name == "TASK_SOUND_DIE" or name == "TASK_SOUND_DEATH" then voice(st, "die") task_complete(st)
	elseif name == "TASK_DIE" then local d = __lemni_newdmg() d:SetDamage(st.e:Health()) d:SetAttacker(st.e) npc_die(st, d)
	else
		task_complete(st)
	end
end
local function task_tick(st, now)
	local t = st.task
	if not t then return end
	if t.face then local p = goal_pos(st, t.face) if p then face(st, p) end end
	if t.facepos then
		if abs(normyaw(st.ideal_yaw - st.yaw)) < 5 then task_complete(st) end
		return
	end
	if t.melee then
		local a = st.attack
		if a and not a.didhit and now >= a.hit then a.didhit = true do_melee_hit(st, a) end
		if not a or now >= a.done then st.attack = nil task_complete(st) end
		return
	end
	if t.name == "TASK_WAIT_FOR_MOVEMENT" or t.name == "TASK_WAIT_FOR_MOVEMENT_STEP" then
		if st.failed then st.failed = false task_fail(st, "movement failed") call_ent(st.e, "OnMovementFailed") return end
		if not st.moving then task_complete(st) call_ent(st.e, "OnMovementComplete") end
		return
	end
	if t.forever then return end
	if t.anim and not t.until_t then
		if st.seqdone or (st.si and st.si.looping and now - t.t0 >= seq_dur(st)) then task_complete(st) end
		return
	end
	if t.until_t and now >= t.until_t then task_complete(st) end
end

local function lua_npc_think(st, now)
	local e = st.e
	local t = TABLES[e]
	if t and t.m_iClass then st.cls = t.m_iClass end
	if t and t.m_fMaxYawSpeed then st.yawspeed = t.m_fMaxYawSpeed end
	sense(st, now)
	sched_tick(st, now)
	local f = t and t.RunAI
	if type(f) == "function" then
		local ok, err = pcall(f, e)
		if not ok then ErrorNoHalt(tostring(err) .. "\n") end
	elseif not st.sched then
		local sel = t and t.SelectSchedule
		if type(sel) == "function" then pcall(sel, e) end
	end
	if st.task then task_tick(st, now) end
	if st.moving and not st.attack and not st.firing then
		local act = act_num(st.run and "ACT_RUN" or "ACT_WALK")
		st.ideal_act = act
		scripted_play_act(st, act)
	elseif not st.moving and (st.actkey == "walk" or st.actkey == "run" or st.actkey == "ACT_WALK" or st.actkey == "ACT_RUN") and not st.sched_lock then
		play(st, "idle")
	end
end

local function think(st, now)
	st.thinkn = (st.thinkn or 0) + 1
	if st.npcstate == 0 and not st.def.nostate then st.npcstate = 1 end
	if st.scene_until and now < st.scene_until then
		sense(st, now)
		return
	end
	if st.brain == "lua" then return lua_npc_think(st, now) end
	if st.def.drowns then
		local p = st.e:GetPos()
		if bit.band(util.PointContents(V(p.x, p.y, p.z + 4)), 32) ~= 0 then
			local q = st.m and st.m.seqbyname and st.m.seqbyname["drown"]
			if q and st.seq ~= q then
				stop_move(st)
				st.actkey = "drown"
				set_seq(st, q, true)
			end
			return
		end
	end
	sense(st, now)
	if st.react_until and now < st.react_until then return end
	local b = BRAINS[st.brain] or BRAINS.static
	b(st, now)
	if not IsValid(st.enemy) and now > (st.next_idle_snd or 0) then
		st.next_idle_snd = now + 8 + random() * 12
		if random() < 0.5 then voice(st, "idle", 70) end
	end
end

local function npc_tick(st, now, dt)
	if st.npcstate == 0 and not st.ticked then st.ticked = true if not st.def.nostate then st.npcstate = 1 end end
	if st.vphys then
		local a = st.e:GetAngles()
		st.yaw, st.ideal_yaw = a.y, a.y
		st.onground = true
		if st.def.brain == "turret" then
			local ph = st.e:GetPhysicsObject()
			local up = st.e:GetUp()
			if IsValid(ph) and up.z >= 0.5 and up.z < 0.99999 and ph:GetVelocity():LengthSqr() < 90000 and ph:GetAngleVelocity():LengthSqr() < 8100 then
				local axis = up:Cross(V(0, 0, 1))
				axis:Normalize()
				local ang = math.deg(math.acos(math.Clamp(up.z, -1, 1)))
				local la = ph:WorldToLocalVector(axis)
				local cur = ph:GetAngleVelocity():Dot(la)
				local want = min(ang / dt, 25)
				if abs(want - cur) > 0.01 then ph:AddAngleVelocity(la * (want - cur)) end
			end
		end
		if st.firing then fire_tick(st, now) end
		st.lookn = ((st.lookn or st.idx) + 1) % 3
		if st.lookn == 0 then look_poses(st, st.lookat) end
		return
	end
	if st.dropfloor then
		st.dropfloor = nil
		local e = st.e
		if IsValid(e) and not IsValid(e:GetParent()) then
			local p = e:GetPos()
			local tr = util.TraceHull({ start = V(p.x, p.y, p.z + 0.1), endpos = V(p.x, p.y, p.z - 2048), mins = st.mins, maxs = st.maxs, filter = e, mask = MASK_NPCSOLID })
			if not tr.StartSolid and tr.Hit then
				set_pos(st, tr.HitPos)
				st.onground = false
				st.vz = 0
				st.vel = V(0, 0, -cvnum("sv_gravity", 600) * engine.TickInterval())
				st.step_last = now
				st.step_at = now + 0.001
			end
		end
	end
	if st.leap then leap_tick(st, now, dt)
	elseif not st.fly and not st.moving and not st.climbing and not st.navjump and not st.def.nogravity then
		if now >= (st.step_at or 0) - 0.0001 then
			local sdt = now - (st.step_last or (now - dt))
			st.step_last = now
			st.step_at = now + 0.1
			if st.vz and st.vz ~= 0 then
				st.vel = V(st.vel and st.vel.x or 0, st.vel and st.vel.y or 0, st.vz)
				st.vz = 0
			end
			if sdt > 0 then step_phys(st, min(sdt, 0.25)) end
		end
	else
		st.step_last = now
		st.macc = (st.macc or (st.idx % 3) * dt) + dt
		local need = (st.moving or not st.onground or st.pvel) and 0 or 0.2
		if st.macc >= need then
			local mdt = min(st.macc, 0.25)
			st.macc = 0
			if st.fly then fly_tick(st, now, mdt) else ground_tick(st, now, mdt) end
		end
	end
	local og = (st.onground and st.groundflag) and true or false
	if st.flog ~= og then
		st.flog = og
		if og then st.e:AddFlags(1) else st.e:RemoveFlags(1) end
	end
	if st.face_target and IsValid(st.enemy) and not st.moving then face(st, st.enemy:GetPos()) end
	face_tick(st, dt)
	if st.firing then fire_tick(st, now) end
	st.lookn = ((st.lookn or st.idx) + 1) % 3
	if st.lookn == 0 and (st.brain ~= "lua" or st.lookat) then look_poses(st, st.lookat) end
end

local function auto_advance(st, dt)
	local t = TABLES[st.e]
	return st.npc or (t and t.AutomaticFrameAdvance)
end

local CVARS_MADE = false
local function npc_frame(now)
	if not CVARS_MADE then
		CVARS_MADE = true
		cvnum("ai_disabled", 0)
		cvnum("ai_ignoreplayers", 0)
		cvnum("ai_serverragdolls", 0)
	end
	local dt = engine.TickInterval and engine.TickInterval() or 0.015
	local disabled = cvnum("ai_disabled", 0) ~= 0
	local keys = {}
	for i in pairs(ANIM) do keys[#keys + 1] = i end
	for _, i in ipairs(keys) do
		local st = ANIM[i]
		local e = st and st.e
		if not st then
		elseif not valid(e) or IDX[e] ~= i then
			if st.npc then npc_cleanup(st) end
			ANIM[i] = nil
			NPCS[i] = nil
		elseif st.npc then
			if not st.dead then
				if not disabled then
					if now >= st.next_think then
						st.next_think = now + 0.1
						local ok, err = pcall(think, st, now)
						if not ok then ErrorNoHalt("[npc] " .. tostring(err) .. "\n") end
					end
					local ok, err = pcall(npc_tick, st, now, dt)
					if not ok then ErrorNoHalt("[npc] " .. tostring(err) .. "\n") end
				end
				anim_tick(st, dt)
			end
		elseif auto_advance(st, dt) then
			if st.autoadv then anim_tick(st, dt) else st.autoadv = true end
		end
	end
	if #PROJ > 0 then proj_tick(now, dt) end
end

do
local base_think = __lemni_ent_think
function __lemni_ent_think(now)
	base_think(now)
	local ai = __lemni_ai_ctl
	if ai then
		if ai.disabled then return end
		if ai.stepping then
			if (ai.steps or 0) <= 0 then return end
			ai.steps = ai.steps - 1
		end
	end
	local ok, err = pcall(npc_frame, now)
	if not ok then ErrorNoHalt("[npc] " .. tostring(err) .. "\n") end
end

local base_spawn = EntityMeta.Spawn
function EntityMeta:Spawn()
	local i = IDX[self]
	local first = not (STATE[self] and STATE[self].spawned)
	base_spawn(self)
	if not first or not i or i <= 0 or not valid(self) then return end
	local c = CLASSES[self] or ""
	if SCRIPTED[i] then
		if self:IsNPC() then
			local ok, err = pcall(scripted_init, self)
			if not ok then ErrorNoHalt("[npc] " .. tostring(err) .. "\n") end
		end
	elseif c:sub(1, 4) == "npc_" and self:IsNPC() then
		local ok, err = pcall(npc_init, self, c)
		if not ok then ErrorNoHalt("[npc] " .. tostring(err) .. "\n") end
	end
end

local base_setmodel = EntityMeta.SetModel
function EntityMeta:SetModel(m)
	base_setmodel(self, m)
	local st = anim_of(self)
	if st then
		st.m = minfo(self:GetModel() or "")
		st.posev = {}
		local key = st.actkey
		st.actkey = nil
		st.seq = -1
		if st.npc then init_poses(st) end
		if key and st.m then play(st, key, true) end
	end
end

local base_tdi = EntityMeta.TakeDamageInfo
function EntityMeta:TakeDamageInfo(dmg)
	local i = IDX[self]
	local st = i and ANIM[i]
	if st and st.e == self and valid(self) then
		if st.npc then
			if st.dead then return false end
			if st.scripted then
				local r = call_ent(self, "OnTakeDamage", dmg)
				if r == true then return false end
			end
			return npc_damage(st, dmg)
		end
	end
	return base_tdi(self, dmg)
end

local base_remove = EntityMeta.Remove
function EntityMeta:Remove()
	local i = IDX[self]
	local st = i and ANIM[i]
	if st and st.e == self then
		if st.npc then
			npc_cleanup(st)
			if IsValid(st.weapon) and st.weapon:GetOwner() == self then st.weapon:Remove() end
		end
		ANIM[i] = nil
		NPCS[i] = nil
	end
	return base_remove(self)
end

local base_accept = __lemni_accept_input
function __lemni_accept_input(idx, input, param, activator, caller, direct)
	local st = NPCS[idx]
	if st and st.e and valid(st.e) and not st.dead then
		local li = string.lower(tostring(input or ""))
		local e = st.e
		if li == "sethealth" then
			local h = tonumber(param)
			if h then E.setint(idx, "health", floor(h)) if h <= 0 then local d = __lemni_newdmg() d:SetDamage(1) npc_die(st, d) end end
			return true
		elseif li == "setrelationship" then
			e:AddRelationship(tostring(param or ""))
			return true
		elseif li == "setsquad" then
			e:SetSquad(tostring(param or ""))
			return true
		elseif li == "kill" or li == "killhierarchy" then
			if hook.Run("AcceptInput", e, input, activator or NULL, caller or NULL, param) == true then return true end
			local d = __lemni_newdmg()
			d:SetDamage(e:Health())
			d:SetAttacker(IsValid(activator) and activator or e)
			d:SetInflictor(IsValid(caller) and caller or e)
			npc_die(st, d)
			return true
		elseif li == "startpatrolling" then st.wander = true return true
		elseif li == "stoppatrolling" then st.wander = false return true
		elseif li == "setmaxlookdistance" then st.lookdist = tonumber(param) or st.lookdist return true
		elseif li == "gagenable" then st.gag = true return true
		elseif li == "gagdisable" then st.gag = false return true
		end
	end
	return base_accept(idx, input, param, activator, caller, direct)
end

local base_fire = EntityMeta.Fire
function EntityMeta:Fire(input, param, delay, activator, caller)
	local st = NPCS[IDX[self] or -1]
	if st and st.e == self and not st.dead and tostring(input):lower() == "use" and IsValid(activator) and activator:IsPlayer() then
		if st.def.ally and not st.hostile and disp(st, activator) == D_LI then
			if st.follow == activator then st.follow = nil else st.follow = activator end
		end
		if st.scripted then call_ent(self, "Use", activator, caller or activator, 1, 1) end
	end
	return base_fire(self, input, param, delay, activator, caller)
end

local base_setkv = EntityMeta.SetKeyValue
function EntityMeta:SetKeyValue(k, v)
	base_setkv(self, k, v)
	local st = NPCS[IDX[self] or -1]
	if st and st.e == self then
		local lk = tostring(k):lower()
		if lk == "squadname" then self:SetSquad(tostring(v)) end
		if lk == "additionalequipment" and v and v ~= "" and v ~= "none" then npc_give(st, tostring(v)) end
		if lk == "spawnflags" then E.setint(st.idx, "prop:m_spawnflags", tonumber(v) or 0) end
	end
end

end

do
local function hitgroup_for(ent, a, b)
	local i = IDX[ent]
	if not i then return 0, 0 end
	local r = E.get(i, string.format("hitbox_ray:%f %f %f %f %f %f", a.x, a.y, a.z, b.x, b.y, b.z))
	if not r then
		local m = minfo(ent:GetModel() or "")
		if not m or not m.hitboxes or #m.hitboxes == 0 then return 0, 0 end
		local mid = (a + b) * 0.5
		local best, bd, bi = nil, nil, 1
		local o = ent:GetPos()
		for k, h in ipairs(m.hitboxes) do
			local c = o + Vector((h.min[1] + h.max[1]) * 0.5, (h.min[2] + h.max[2]) * 0.5, (h.min[3] + h.max[3]) * 0.5)
			local d = c:DistToSqr(mid)
			if not bd or d < bd then best, bd, bi = h, d, k end
		end
		return best and best.group or 0, bi - 1
	end
	local g, hb = r:match("^(%-?%d+) (%-?%d+)")
	return tonumber(g) or 0, tonumber(hb) or 0
end

local base_tl, base_th = util.TraceLine, util.TraceHull
local function fix_hitgroup(t, tr)
	if __lemni_hbtested and __lemni_hbtested[tr] then return tr end
	local ent = tr.Entity
	if tr.Hit and IsValid(ent) and not ent:IsPlayer() and ANIM[IDX[ent]] and not (ent:IsNPC() or ent:IsNextBot()) and t.mins == nil and bit.band(t.mask or MASK_SOLID or 33570827, 0x40000000) ~= 0 then
		local a = t.start or tr.StartPos
		local b = t.endpos or tr.HitPos
		if a and b then
			local g, hb = hitgroup_for(ent, a, b)
			tr.HitGroup = g
			tr.HitBox = hb
		end
	end
	return tr
end
function util.TraceLine(t)
	local tr = base_tl(t)
	if tr and t then return fix_hitgroup(t, tr) end
	return tr
end
function util.TraceHull(t)
	local tr = base_th(t)
	if tr and t and not (t.filter and ANIM[IDX[t.filter] or -1] and t.mask == MASK_NPCSOLID) then return fix_hitgroup(t, tr) end
	return tr
end

local function npc_st(self) local i = IDX[self] local st = i and NPCS[i] if st and st.e == self then return st end return nil end

function NPCMeta:IsNPC() return true end
function NPCMeta:Classify() local st = npc_st(self) if st then return st.cls end return class_of(self) end
function NPCMeta:GetEnemy() local st = npc_st(self) if st and IsValid(st.enemy) then return st.enemy end end
function NPCMeta:SetEnemy(e, newenemy) local st = npc_st(self) if not st then return end if IsValid(e) then set_enemy(st, e, CurTime()) else st.enemy = NULL end end
function NPCMeta:GetTarget() local st = npc_st(self) if st and IsValid(st.target) then return st.target end end
function NPCMeta:SetTarget(e) local st = npc_st(self) if st then st.target = e end end
function NPCMeta:UpdateEnemyMemory(e, pos) local st = npc_st(self) if st and IsValid(e) then local m = remember(st, e, CurTime()) if pos then m.pos = pos end end end
function NPCMeta:ClearEnemyMemory(e) local st = npc_st(self) if not st then return end if IsValid(e) then st.mem[e] = nil if st.enemy == e then st.enemy = NULL end else st.mem = setmetatable({}, { __mode = "k" }) st.enemy = NULL end end
function NPCMeta:HasEnemyMemory(e) local st = npc_st(self) return st ~= nil and IsValid(e) and st.mem[e] ~= nil end
function NPCMeta:HasEnemyEluded(e) local st = npc_st(self) local m = st and IsValid(e) and st.mem[e] or nil return m ~= nil and m.eluded == true end
function NPCMeta:MarkEnemyAsEluded() local st = npc_st(self) local m = st and IsValid(st.enemy) and st.mem[st.enemy] if m then m.eluded = true end end
function NPCMeta:GetEnemyLastKnownPos(e) local st = npc_st(self) e = e or (st and st.enemy) local m = st and IsValid(e) and st.mem[e] return m and V(m.pos.x, m.pos.y, m.pos.z) or V(0, 0, 0) end
NPCMeta.GetEnemyLastSeenPos = NPCMeta.GetEnemyLastKnownPos
function NPCMeta:GetEnemyLastTimeSeen(e) local st = npc_st(self) e = e or (st and st.enemy) local m = st and IsValid(e) and st.mem[e] return m and m.last or 0 end
function NPCMeta:GetEnemyFirstTimeSeen(e) local st = npc_st(self) e = e or (st and st.enemy) local m = st and IsValid(e) and st.mem[e] return m and m.first or 0 end
function NPCMeta:GetTimeEnemyLastReacquired(e) return self:GetEnemyLastTimeSeen(e) end
function NPCMeta:GetKnownEnemies() local st = npc_st(self) local out = {} if st then for c in pairs(st.mem) do if IsValid(c) then out[#out + 1] = c end end end return out end
function NPCMeta:GetKnownEnemyCount() return #self:GetKnownEnemies() end
function NPCMeta:IgnoreEnemyUntil(e, t) local st = npc_st(self) if st and IsValid(e) then st.ignore[e] = true timer.Simple(math.max(0, (t or CurTime()) - CurTime()), function() if st.ignore then st.ignore[e] = nil end end) end end
function NPCMeta:IsUnforgettable(e) return false end
function NPCMeta:SetUnforgettable(e, b) end
function NPCMeta:MarkTookDamageFromEnemy(e) local st = npc_st(self) if st then st.last_dmg = CurTime() end end
function NPCMeta:GetLastTimeTookDamageFromEnemy(e) local st = npc_st(self) return st and st.last_dmg or 0 end

local function parse_disp(s)
	s = tostring(s or ""):upper()
	if s == "D_HT" or s == "1" then return D_HT end
	if s == "D_FR" or s == "2" then return D_FR end
	if s == "D_LI" or s == "3" then return D_LI end
	if s == "D_NU" or s == "4" then return D_NU end
	if s == "D_ER" or s == "0" then return D_ER end
	return tonumber(s)
end
function NPCMeta:AddRelationship(str)
	local st = npc_st(self)
	if not st then return end
	local target, d, pri = tostring(str or ""):match("^%s*(%S+)%s+(%S+)%s*(%S*)")
	if not target then return end
	local dv = parse_disp(d)
	if not dv then return end
	pri = tonumber(pri) or 0
	local found = false
	for _, e in ipairs(ents.FindByName(target)) do st.entrel[e] = { dv, pri } found = true end
	if not found then st.classrel[target] = { dv, pri } end
	if dv == D_LI or dv == D_NU then
		if IsValid(st.enemy) and (st.enemy:GetClass() == target or st.entrel[st.enemy]) then st.enemy = NULL end
	end
end
function NPCMeta:AddEntityRelationship(e, d, pri)
	local st = npc_st(self)
	if not st or not IsValid(e) then return end
	st.entrel[e] = { tonumber(d) or D_NU, tonumber(pri) or 0 }
	if (d == D_LI or d == D_NU) and st.enemy == e then st.enemy = NULL end
end
function NPCMeta:Disposition(e)
	local st = npc_st(self)
	if not st or not IsValid(e) then return D_NU, 0 end
	return disp(st, e)
end

function NPCMeta:GetActiveWeapon() local st = npc_st(self) return st and IsValid(st.weapon) and st.weapon or NULL end
function NPCMeta:GetWeapons() local w = self:GetActiveWeapon() return IsValid(w) and { w } or {} end
function NPCMeta:GetWeapon(class) local w = self:GetActiveWeapon() if IsValid(w) and w:GetClass() == class then return w end return NULL end
function NPCMeta:Give(class) local st = npc_st(self) if not st then return NULL end return npc_give(st, tostring(class or "")) end
function NPCMeta:DropWeapon(w, target, vel) local st = npc_st(self) if st then drop_weapon(st, w, vel) end end
function NPCMeta:PickupWeapon(w)
	local st = npc_st(self)
	if not st or not IsValid(w) then return false end
	local c = w:GetClass()
	w:Remove()
	return IsValid(npc_give(st, c))
end
function NPCMeta:SelectWeapon(class) local st = npc_st(self) if st and (not IsValid(st.weapon) or st.weapon:GetClass() ~= class) then npc_give(st, class) end end
function NPCMeta:GetCurrentWeaponProficiency() local st = npc_st(self) return st and st.prof or 1 end
function NPCMeta:SetCurrentWeaponProficiency(p) local st = npc_st(self) if st then st.prof = math.Clamp(floor(tonumber(p) or 1), 0, 4) st.prof_forced = true end end
function NPCMeta:GetShootPos() local st = npc_st(self) if st then return muzzle_pos(st) end return self:EyePos() end
function NPCMeta:GetAimVector()
	local st = npc_st(self)
	if not st then return self:GetForward() end
	if st.aimdir then return st.aimdir end
	if IsValid(st.enemy) then return (target_pos(st.enemy) - muzzle_pos(st)):GetNormalized() end
	return fwd_of(st.yaw)
end
function NPCMeta:GetEyeDirection() local st = npc_st(self) return st and fwd_of(st.yaw) or self:GetForward() end
function NPCMeta:GetHeadDirection() return self:GetEyeDirection() end

function NPCMeta:SetSchedule(id)
	local st = npc_st(self)
	if not st then return end
	if st.sched then sched_finish(st) end
	sched_start(st, tonumber(id) or 0, CurTime())
end
function NPCMeta:GetCurrentSchedule() local st = npc_st(self) if not st then return 0 end if st.sched then st.had_sched = true return st.sched.id or 0 end if st.scripted and not st.had_sched then return -1 end return (st.npcstate == 1 and not st.moving and not st.def.nostate) and 1 or 0 end
function NPCMeta:IsCurrentSchedule(id) return self:GetCurrentSchedule() == id end
function NPCMeta:ClearSchedule() local st = npc_st(self) if st then if st.sched then sched_finish(st) end st.task = nil end end
function NPCMeta:StartEngineTask(id, data)
	local st = npc_st(self)
	if not st then return end
	local r = call_ent(self, "StartEngineTask", id, data)
	if r == true then return end
	task_start(st, tonumber(id) or 0, data, CurTime())
end
function NPCMeta:RunEngineTask(id, data)
	local st = npc_st(self)
	if not st then return end
	local r = call_ent(self, "RunEngineTask", id, data)
	if r == true then return end
	if st.task then task_tick(st, CurTime()) end
end
function NPCMeta:TaskComplete(ignore)
	local st = npc_st(self)
	if not st then return end
	st.task = nil
	call_ent(self, "OnTaskComplete")
end
function NPCMeta:TaskFail(why) local st = npc_st(self) if st then task_fail(st, why) end end
function NPCMeta:GetTaskStatus() local st = npc_st(self) return st and st.task and 1 or 0 end
function NPCMeta:SetTaskStatus(s) end
function NPCMeta:IsRunningBehavior() return false end
function NPCMeta:GetNPCState() local st = npc_st(self) return st and (st.dead and 7 or st.npcstate) or 0 end
function NPCMeta:SetNPCState(s) local st = npc_st(self) if st then st.npcstate = tonumber(s) or 1 end end
function NPCMeta:GetActivity() local st = npc_st(self) or anim_of(self) if not st then return -1 end return st.act_num or act_num(st.actname) end
function NPCMeta:SetActivity(act)
	local st = npc_st(self)
	if not st then return end
	scripted_play_act(st, act)
end
function NPCMeta:GetIdealActivity() local st = npc_st(self) return st and (st.ideal_act or st.act_num) or -1 end
function NPCMeta:SetIdealActivity(act) local st = npc_st(self) if st then st.ideal_act = act scripted_play_act(st, act) end end
function NPCMeta:ResetIdealActivity(act) self:SetIdealActivity(act) end
function NPCMeta:MaintainActivity()
	local st = npc_st(self)
	if not st then return end
	if st.moving and not st.attack and not st.firing then return end
	if st.ideal_act and st.act_num ~= st.ideal_act then scripted_play_act(st, st.ideal_act) end
	if not st.moving and not st.attack and not st.firing and not st.task and st.seqdone and st.si and not st.si.looping then
		st.ideal_act = nil
		play(st, "idle", true)
	end
end
function NPCMeta:GetMovementActivity() local st = npc_st(self) return st and act_num(st.run and "ACT_RUN" or "ACT_WALK") or -1 end
function NPCMeta:SetMovementActivity(act) local st = npc_st(self) if st then st.run = act == act_num("ACT_RUN") end end
function NPCMeta:GetIdealSequence() return self:GetSequence() end
function NPCMeta:SetIdealSequence(s) local st = npc_st(self) if st and s ~= st.seq then set_seq(st, s, true) end end
function NPCMeta:GetMovementSequence() return self:GetSequence() end
function NPCMeta:SetMovementSequence(s) end
function NPCMeta:SetArrivalActivity() end
function NPCMeta:GetArrivalActivity() return -1 end
function NPCMeta:SetArrivalSequence() end
function NPCMeta:GetArrivalSequence() return -1 end
function NPCMeta:SetArrivalDirection() end
function NPCMeta:GetArrivalDirection() end
function NPCMeta:SetArrivalDistance() end
function NPCMeta:GetArrivalDistance() return 0 end
function NPCMeta:SetArrivalSpeed() end
function NPCMeta:GetArrivalSpeed() return 0 end
function NPCMeta:UpdateTurnActivity() end
function NPCMeta:AutoMovement() return true end

function NPCMeta:SetLastPosition(p) local st = npc_st(self) if st and p then st.lastpos = V(p.x, p.y, p.z) end end
function NPCMeta:GetLastPosition() local st = npc_st(self) return st and st.lastpos and V(st.lastpos.x, st.lastpos.y, st.lastpos.z) or V(0, 0, 0) end
function NPCMeta:NavSetGoal(p, tol) local st = npc_st(self) if not st or not p then return false end st.navgoal = V(p.x, p.y, p.z) return move_to(st, st.navgoal, st.run, tol or 24) end
function NPCMeta:NavSetGoalPos(p) return self:NavSetGoal(p) end
function NPCMeta:NavSetGoalTarget(e, off) local st = npc_st(self) if not st or not IsValid(e) then return false end local p = e:GetPos() + (off or V(0, 0, 0)) st.navgoal = p return move_to(st, p, st.run, 24, e) end
function NPCMeta:NavSetRandomGoal(minp, dir) local st = npc_st(self) if not st then return false end local p = random_point(st, tonumber(minp) or 64, (tonumber(minp) or 64) * 3) if not p then return false end return self:NavSetGoal(p) end
function NPCMeta:NavSetWanderGoal(mind, maxd) local st = npc_st(self) if not st then return false end local p = random_point(st, tonumber(mind) or 64, tonumber(maxd) or 300) if not p then return false end return self:NavSetGoal(p) end
function NPCMeta:GetGoalPos() local st = npc_st(self) return st and st.goal and V(st.goal.x, st.goal.y, st.goal.z) or V(0, 0, 0) end
function NPCMeta:GetGoalTarget() local st = npc_st(self) return st and IsValid(st.nav_target) and st.nav_target or NULL end
function NPCMeta:ClearGoal() local st = npc_st(self) if st then stop_move(st) st.navgoal = nil end end
function NPCMeta:IsGoalActive() local st = npc_st(self) return st ~= nil and st.moving and st.route ~= nil end
function NPCMeta:GetCurGoalType() local st = npc_st(self) if not st or not st.moving then return 0 end return IsValid(st.nav_target) and 3 or 2 end
function NPCMeta:GetCurWaypointPos() local st = npc_st(self) local w = st and st.route and st.route[1] if w then return V(w.x, w.y, w.z) end return V(0, 0, 0) end
function NPCMeta:GetNextWaypointPos() local st = npc_st(self) local w = st and st.route and (st.route[2] or st.route[1]) if w then return V(w.x, w.y, w.z) end return V(0, 0, 0) end
function NPCMeta:IsCurWaypointGoal() local st = npc_st(self) local r = st and st.route if not r or not r[1] then return false end return #r == 1 and bit.band(r[1].flags, 8) ~= 0 end
function NPCMeta:GetPathDistanceToGoal() local st = npc_st(self) return st and NAV.path_dist(st) or 0 end
function NPCMeta:GetPathTimeToGoal() local st = npc_st(self) if not st or not st.route then return 0 end return NAV.path_dist(st) / max(1, move_speed(st)) end
function NPCMeta:IsMoving() local st = npc_st(self) return st ~= nil and st.moving end
function NPCMeta:StopMoving() local st = npc_st(self) if st then stop_move(st) end end
function NPCMeta:MoveOrder(p) local st = npc_st(self) if st and p then st.lastpos = V(p.x, p.y, p.z) move_to(st, st.lastpos, true, 24) end end
function NPCMeta:TargetOrder(e) local st = npc_st(self) if st and IsValid(e) then set_enemy(st, e, CurTime()) end end
function NPCMeta:MoveStart() end
function NPCMeta:MoveStop() local st = npc_st(self) if st then stop_move(st) end end
function NPCMeta:MovePause() local st = npc_st(self) if st then st.moving = false end end
function NPCMeta:ResetMoveCalc() end
function NPCMeta:AdvancePath() local st = npc_st(self) if st and st.route and #st.route > 0 then st.last_node = st.route[1].node table.remove(st.route, 1) if #st.route == 0 then arrive(st) end end end
function NPCMeta:HasObstacles() local st = npc_st(self) return st ~= nil and (st.blocked or 0) > 0 end
function NPCMeta:GetBlockingEntity() local st = npc_st(self) local b = st and st.blocker return IsValid(b) and b or NULL end
function NPCMeta:ClearBlockingEntity() local st = npc_st(self) if st then st.blocker = nil end end
function NPCMeta:IsUnreachable(e) local st = npc_st(self) local u = st and st.unreachable and st.unreachable[e] return u ~= nil and CurTime() < u.t and (not IsValid(e) or e:GetPos():DistToSqr(u.pos) < 120 * 120) end
function NPCMeta:RememberUnreachable(e, t) local st = npc_st(self) if st and IsValid(e) then st.unreachable = st.unreachable or setmetatable({}, { __mode = "k" }) st.unreachable[e] = { t = CurTime() + (t or 3), pos = e:GetPos() } end end
function NPCMeta:MoveGroundStep(pos, ent, yaw, dist)
	local st = npc_st(self)
	if not st or not pos then return false end
	local cur = self:GetPos()
	local to = pos - cur
	to.z = 0
	local l = to:Length()
	if l < 0.1 then return true end
	local np = step_move(st, cur, to / l, min(l, tonumber(dist) or l))
	if np then set_pos(st, np) return true end
	return false
end
function NPCMeta:MoveClimbStart() end
function NPCMeta:MoveClimbExec() return 0 end
function NPCMeta:MoveClimbStop() end
function NPCMeta:MoveJumpStart(v) local st = npc_st(self) if st and v then st.leap = { vel = V(v.x, v.y, v.z), t0 = CurTime(), hit = true } st.onground = false end end
function NPCMeta:MoveJumpExec() local st = npc_st(self) return (st and st.leap) and 1 or 0 end
function NPCMeta:MoveJumpStop() end
function NPCMeta:GetMoveVelocity() local st = npc_st(self) return st and st.vel and V(st.vel.x, st.vel.y, st.vel.z) or V(0, 0, 0) end
function NPCMeta:SetMoveVelocity(v) local st = npc_st(self) if st and v then st.vel = V(v.x, v.y, v.z) end end
function NPCMeta:GetIdealMoveSpeed() local st = npc_st(self) return st and move_speed(st) or 0 end
function NPCMeta:GetIdealMoveAcceleration() return 400 end
function NPCMeta:GetMoveInterval() return 0.1 end
function NPCMeta:SetMoveInterval() end
function NPCMeta:GetMoveDelay() return 0 end
function NPCMeta:SetMoveDelay() end
function NPCMeta:GetMinMoveCheckDist() return 12 end
function NPCMeta:GetMinMoveStopDist() return 10 end
function NPCMeta:IsMoveYawLocked() return false end
function NPCMeta:SetMoveYawLocked() end
function NPCMeta:GetStepHeight() local st = npc_st(self) return st and st.step or 18 end
function NPCMeta:SetStepHeight(h) local st = npc_st(self) if st then st.step = tonumber(h) or 18 end end
function NPCMeta:GetNavType()
	local st = npc_st(self)
	if not st then return NAV_GROUND end
	if st.fly and st.brain ~= "manhack" then return NAV_FLY end
	if st.navjump then return NAV_JUMP end
	if st.climbing then return NAV_CLIMB end
	return NAV_GROUND
end
function NPCMeta:SetNavType(t) local st = npc_st(self) if st then st.fly = t == 2 end end
function NPCMeta:SetMaxRouteRebuildTime() end
function NPCMeta:GetIdealYaw() local st = npc_st(self) return st and st.ideal_yaw or self:GetAngles().y end
function NPCMeta:SetIdealYaw(y) local st = npc_st(self) if st then st.ideal_yaw = tonumber(y) or st.yaw end end
function NPCMeta:SetIdealYawAndUpdate(y, speed) local st = npc_st(self) if st then st.ideal_yaw = tonumber(y) or st.yaw face_tick(st, 0.1) end end
function NPCMeta:UpdateYaw(speed) local st = npc_st(self) if st then face_tick(st, 0.1) end end
function NPCMeta:IsFacingIdealYaw() local st = npc_st(self) return st == nil or abs(normyaw(st.ideal_yaw - st.yaw)) < 5 end
function NPCMeta:GetMaxLookDistance() local st = npc_st(self) return st and st.lookdist or 2048 end
function NPCMeta:SetMaxLookDistance(d) local st = npc_st(self) if st then st.lookdist = tonumber(d) or 2048 end end
function NPCMeta:GetFOV() local st = npc_st(self) return st and deg(math.acos(st.fovdot)) * 2 or 120 end
function NPCMeta:SetFOV(f) local st = npc_st(self) if st then st.fovdot = cos(rad((tonumber(f) or 120) * 0.5)) end end
function NPCMeta:IsInViewCone(x)
	local st = npc_st(self)
	if not st then return false end
	local p = isvector(x) and x or (IsValid(x) and x:GetPos())
	if not p then return false end
	local to = p - self:GetPos()
	to.z = 0
	local l = to:Length()
	return l < 1 or (to / l):Dot(fwd_of(st.yaw)) >= st.fovdot
end

function NPCMeta:SetHullType(h) local st = npc_st(self) if st then st.hull = tonumber(h) or 0 else state(self).hull = tonumber(h) or 0 end end
function NPCMeta:GetHullType() local st = npc_st(self) return (st and (st.hull or st.def.hull)) or (STATE[self] and STATE[self].hull) or 0 end
function NPCMeta:SetHullSizeNormal()
	local h = HULLS[self:GetHullType()] or HULLS[0]
	local mn, mx = V(h[1], h[2], h[3]), V(h[4], h[5], h[6])
	self:SetCollisionBounds(mn, mx)
	local st = npc_st(self)
	if st then st.mins, st.maxs = mn, mx st.radius = max(abs(h[1]), abs(h[4])) end
end
function NPCMeta:CapabilitiesAdd(c) local st = npc_st(self) local s = st or state(self) s.caps = bit.bor(s.caps or 0, tonumber(c) or 0) end
function NPCMeta:CapabilitiesRemove(c) local st = npc_st(self) local s = st or state(self) s.caps = bit.band(s.caps or 0, bit.bnot(tonumber(c) or 0)) end
function NPCMeta:CapabilitiesClear() local st = npc_st(self) local s = st or state(self) s.caps = 0 end
function NPCMeta:CapabilitiesGet() local st = npc_st(self) local s = st or STATE[self] return s and s.caps or 0 end
function NPCMeta:CapabilitiesHas(c) return bit.band(self:CapabilitiesGet(), tonumber(c) or 0) ~= 0 end

function NPCMeta:SetCondition(c) local st = npc_st(self) if st then st.conds[c] = true end end
function NPCMeta:ClearCondition(c) local st = npc_st(self) if st then st.conds[c] = nil end end
function NPCMeta:HasCondition(c) local st = npc_st(self) return st ~= nil and st.conds[c] == true end
function NPCMeta:ConditionName(c) return "COND_" .. tostring(c) end
function NPCMeta:ConditionID(name) return tonumber(tostring(name):match("(%d+)")) or -1 end
function NPCMeta:SetIgnoreConditions() end
function NPCMeta:RemoveIgnoreConditions() end

function NPCMeta:GetSquad() local st = npc_st(self) return st and st.squad or nil end
function NPCMeta:SetSquad(name)
	local st = npc_st(self)
	if not st then return end
	if st.squad and SQUADS[st.squad] then SQUADS[st.squad][self] = nil end
	if not name or name == "" then st.squad = nil return end
	st.squad = tostring(name)
	SQUADS[st.squad] = SQUADS[st.squad] or setmetatable({}, { __mode = "k" })
	local hostile = false
	for m in pairs(SQUADS[st.squad]) do
		local ms = IsValid(m) and npc_st(m)
		if ms and m ~= self and (disp(st, m) == D_HT or disp(st, m) == D_FR or disp(ms, self) == D_HT or disp(ms, self) == D_FR) then hostile = true break end
	end
	SQUADS[st.squad][self] = true
	if hostile then Msg(string.format("ERROR: Squad '%s' has enemies in it!\n", st.squad)) end
end
function NPCMeta:IsSquadLeader() local st = npc_st(self) if not st or not st.squad then return false end return squad_members(st.squad)[1] == self end
function NPCMeta:GetNearestSquadMember()
	local st = npc_st(self)
	if not st or not st.squad then return end
	local best, bd
	for _, m in ipairs(squad_members(st.squad)) do
		if m ~= self then local d = m:GetPos():DistToSqr(self:GetPos()) if not bd or d < bd then best, bd = m, d end end
	end
	if best then return best end
end

function NPCMeta:IdleSound() local st = npc_st(self) if st then voice(st, "idle") end end
function NPCMeta:AlertSound() local st = npc_st(self) if st then voice(st, "alert") end end
function NPCMeta:FoundEnemySound() self:AlertSound() end
function NPCMeta:LostEnemySound() end
function NPCMeta:FearSound() local st = npc_st(self) if st then voice(st, "pain") end end
function NPCMeta:PlaySentence(name) return -1 end
function NPCMeta:SentenceStop() end
function NPCMeta:GetExpression() return "" end
function NPCMeta:SetExpression(s) return 0 end
function NPCMeta:ClearExpression() end
function NPCMeta:ExitScriptedSequence() end
function NPCMeta:GetBestSoundHint() return nil end
function NPCMeta:IsCrouching() return false end
function NPCMeta:SetForceCrouch() end
function NPCMeta:GetViewOffset() return V(0, 0, num(self, "viewoffset_z", 64)) end
function NPCMeta:SetViewOffset(v) local i = IDX[self] if i then setprop(i, "m_vecViewOffset[2]", v.z) local st = npc_st(self) if st then st.eye = v.z end end end
function NPCMeta:UseActBusyBehavior() return false end
function NPCMeta:UseAssaultBehavior() return false end
function NPCMeta:UseFollowBehavior() return false end
function NPCMeta:UseFuncTankBehavior() return false end
function NPCMeta:UseLeadBehavior() return false end
function NPCMeta:UseNoBehavior() end
function NPCMeta:BecomeRagdoll(dmg) local st = npc_st(self) if st and not st.dead then st.dead = true npc_cleanup(st) end return become_ragdoll(st, self, dmg) end


function EntityMeta:GetBloodColor() return num(self, "prop:m_bloodColor", 0) end
function EntityMeta:SetBloodColor(c) local i = IDX[self] if i and i >= 0 then setpropi(i, "m_bloodColor", tonumber(c) or 0) local st = npc_st(self) if st then st.blood = tonumber(c) or 0 end end end
function EntityMeta:DropToFloor()
	local i = IDX[self]
	if not i or i <= 0 then return end
	local pos = self:GetPos()
	local mn, mx = self:OBBMins(), self:OBBMaxs()
	if (mx - mn):LengthSqr() < 1 then mn, mx = V(-1, -1, 0), V(1, 1, 1) end
	local tr = util.TraceHull({ start = pos + V(0, 0, 1), endpos = pos - V(0, 0, 256), mins = mn, maxs = mx, filter = self, mask = MASK_NPCSOLID })
	if tr.StartSolid or tr.Fraction >= 1 then return end
	self:SetPos(tr.HitPos)
	local st = npc_st(self)
	if st then st.onground = true st.vz = 0 end
end
do
local VISF = {}
local VISC, VISCT = {}, -1
local function vis_raw(self, other, a, b)
	if other:IsFlagSet(FL_NOTARGET or 128) then return false end
	local s = self:EyePos()
	local e = other:EyePos()
	VISF[1], VISF[2] = nil, nil
	local n = 0
	if a and a >= 0 then n = n + 1 VISF[n] = a end
	if b and b >= 0 then n = n + 1 VISF[n] = b end
	local frac, _, _, _, _, _, _, _, bits = E.trace_n(s.x, s.y, s.z, e.x, e.y, e.z, 0, 0, 0, 0, 0, 0, MASK_BLOCKLOS, VISF, 0)
	return frac >= 1 and bit.band(bits, 1) == 0
end
local function combat_char(e)
	return e:IsNPC() or e:IsPlayer() or e:IsNextBot()
end
function EntityMeta:Visible(other)
	if not IsValid(other) then return other == game.GetWorld() and IsValid(self) end
	local a, b = IDX[self], IDX[other]
	if not a or not b or a == b or a < 0 or b < 0 or not combat_char(self) then return vis_raw(self, other, a, b) end
	local ca, cb = CLASSES[self], CLASSES[other]
	if ca == "npc_bullseye" or cb == "npc_bullseye" then return vis_raw(self, other, a, b) end
	local tk = engine.TickCount()
	if tk ~= VISCT then VISC = {} VISCT = tk end
	local key = a < b and a * 65536 + b or b * 65536 + a
	local c = VISC[key]
	if c ~= nil then
		local lo, hi = a < b and self or other, a < b and other or self
		if c[2] == lo and c[3] == hi then return c[1] end
	end
	local r = vis_raw(self, other, a, b)
	VISC[key] = { r, a < b and self or other, a < b and other or self }
	return r
end
end
function EntityMeta:VisibleVec(v)
	local tr = util.TraceLine({ start = self:EyePos(), endpos = v, filter = self, mask = MASK_BLOCKLOS })
	return not tr.Hit
end
function EntityMeta:SetRenderFX(fx) local i = IDX[self] if i and i >= 0 then setpropi(i, "m_nRenderFX", tonumber(fx) or 0) end end
function EntityMeta:GetRenderFX() return num(self, "prop:m_nRenderFX", 0) end
function EntityMeta:SetShouldServerRagdoll(b) local st = anim_of(self) if st then st.serverrag = b and true or false end state(self).serverrag = b end

local base_getvel = EntityMeta.GetVelocity
function EntityMeta:GetVelocity()
	local i = IDX[self]
	local st = i and ANIM[i]
	if st and st.e == self and st.vel and st.npc then return V(st.vel.x, st.vel.y, st.vel.z) end
	return base_getvel(self)
end

local base_resetseq = EntityMeta.ResetSequence
local function reset_info(st)
	st.rate = 1
	setprop(st.idx, "m_flPlaybackRate", 1)
	st.loops = st.si and st.si.looping and true or false
	st.seqdone = false
	st.evc = -1
	st.par = (st.par + 1) % 8
	setpropi(st.idx, "m_nNewSequenceParity", st.par)
	setpropi(st.idx, "m_nResetEventsParity", st.par)
end
function EntityMeta:ResetSequence(seq)
	local st = anim_get(self)
	if type(seq) == "string" then seq = self:LookupSequence(seq) end
	seq = floor(tonumber(seq) or -1)
	if seq < 0 then seq = 0 end
	if not st.m then st.m = minfo(self:GetModel() or "") end
	st.actkey = nil
	local loops = st.loops
	if not loops then
		st.cycle = 0
		setprop(st.idx, "m_flCycle", 0)
		E.setint(st.idx, "animtime", 0)
	end
	local changed = seq ~= st.seq
	if changed then
		st.seq = seq
		st.si = st.m and st.m.sequences[seq + 1]
		setpropi(st.idx, "m_nSequence", seq)
	end
	if changed or not loops then reset_info(st) end
end
function EntityMeta:SetSequence(seq)
	local st = anim_get(self)
	if type(seq) == "string" then seq = self:LookupSequence(seq) end
	seq = floor(tonumber(seq) or -1)
	if seq < 0 then
		st.seq, st.si = -1, nil
		setpropi(st.idx, "m_nSequence", -1)
		return self:SequenceDuration(-1)
	end
	if not st.m then st.m = minfo(self:GetModel() or "") end
	st.actkey = nil
	set_seq(st, seq, seq ~= st.seq)
	return self:SequenceDuration(seq)
end
function EntityMeta:ResetSequenceInfo()
	local st = anim_get(self)
	if not st.m then st.m = minfo(self:GetModel() or "") end
	if st.seq < 0 then
		local q = num(self, "prop:m_nSequence")
		st.seq = q
		st.si = st.m and st.m.sequences[q + 1]
	end
	reset_info(st)
end
function EntityMeta:SetCycle(c)
	local i = IDX[self]
	if not i or i < 0 then return end
	c = tonumber(c) or 0
	local st = anim_of(self)
	if st then st.cycle = c st.seqdone = false end
	setprop(i, "m_flCycle", c)
	E.setint(i, "animtime", 0)
end
function EntityMeta:GetCycle() local st = anim_of(self) if st then return st.cycle end return num(self, "prop:m_flCycle") end
function EntityMeta:SetPlaybackRate(r) local i = IDX[self] if not i or i < 0 then return end local st = anim_get(self) st.rate = tonumber(r) or 1 setprop(i, "m_flPlaybackRate", st.rate) end
function EntityMeta:GetPlaybackRate() return num(self, "prop:m_flPlaybackRate", 1) end
function EntityMeta:FrameAdvance(interval)
	local st = anim_get(self)
	if not st.m then st.m = minfo(self:GetModel() or "") end
	if st.seq < 0 then
		local s = num(self, "prop:m_nSequence")
		if st.m and st.m.sequences[s + 1] then st.seq = s st.si = st.m.sequences[s + 1] end
	end
	local now = CurTime()
	local last = st.lastadv
	if not last then st.lastadv = now return 0 end
	local dt = now - last
	if dt <= 0.001 then return 0 end
	st.lastadv = now
	if dt > 0.2 then dt = 0.2 end
	anim_tick(st, dt)
	return dt
end
function EntityMeta:IsSequenceFinished() local st = anim_of(self) return st ~= nil and st.seqdone == true end
function EntityMeta:GetSequenceGroundSpeed(seq) local m = minfo(self:GetModel() or "") local s = m and m.sequences[(tonumber(seq) or self:GetSequence()) + 1] return s and s.speed or 0 end
function EntityMeta:GetSequenceMoveDist(seq) local m = minfo(self:GetModel() or "") local s = m and m.sequences[(tonumber(seq) or self:GetSequence()) + 1] if not s or not s.move then return 0 end return sqrt(s.move[1] ^ 2 + s.move[2] ^ 2) end
function EntityMeta:GetSequenceMovement(seq, c0, c1)
	local m = minfo(self:GetModel() or "")
	local s = m and m.sequences[(tonumber(seq) or 0) + 1]
	if not s or not s.move then return false, V(0, 0, 0), A(0, 0, 0) end
	local f = (tonumber(c1) or 1) - (tonumber(c0) or 0)
	return true, V(s.move[1] * f, s.move[2] * f, s.move[3] * f), A(0, 0, 0)
end
function EntityMeta:GetSequenceVelocity(seq, cycle)
	local m = minfo(self:GetModel() or "")
	local s = m and m.sequences[(tonumber(seq) or 0) + 1]
	if not s or not s.move or (s.duration or 0) <= 0 then return V(0, 0, 0) end
	return V(s.move[1] / s.duration, s.move[2] / s.duration, s.move[3] / s.duration)
end
function EntityMeta:SetPoseParameter(name, v)
	local st = anim_get(self)
	if not st.m then st.m = minfo(self:GetModel() or "") end
	set_pose(st, name, tonumber(v) or 0)
end
E.npc_setpose = EntityMeta.SetPoseParameter
E.npc_posenote = function(e, pi, v)
	local st = anim_get(e)
	if not st.m then st.m = minfo(e:GetModel() or "") end
	local m = st.m
	if not m then return end
	local p = m.pose[pi + 1]
	if not p then return end
	local n, g = posecalc(p, v)
	local raw = st.poseraw
	if not raw then raw = {} st.poseraw = raw end
	raw[pi] = g
	st.posev[pi] = n
	return n
end
function EntityMeta:GetPoseParameter(name)
	local st = anim_of(self)
	local m = st and st.m or minfo(self:GetModel() or "")
	local idx = type(name) == "number" and name or (m and pose_index(m, tostring(name)))
	if not idx then return 0 end
	if st and st.poseraw and st.poseraw[idx] then return st.poseraw[idx] end
	local s = STATE[self]
	if s and s.pose and s.pose[idx] then return s.pose[idx] end
	local i = IDX[self]
	local p = m and m.pose and m.pose[idx + 1]
	if i and i > 0 and p then
		local n = E.get(i, string.format("prop:m_flPoseParameter.%03d", idx))
		if type(n) == "number" then return posef32(posef32(n * posef32(p["end"] - p.start)) + p.start) end
	end
	return 0
end
function EntityMeta:ClearPoseParameters()
	local st = anim_of(self)
	local m = minfo(self:GetModel() or "")
	if not m then return end
	for k, p in ipairs(m.pose) do
		local zero = (p.start < 0 and p["end"] > 0) and 0 or p.start
		if st then set_pose(st, k - 1, zero) end
	end
end
function EntityMeta:InvalidateBoneCache() end

end

ai = ai or {}
function ai.GetSquadMemberCount(name) return #squad_members(tostring(name or "")) end
function ai.GetSquadMembers(name) return squad_members(tostring(name or "")) end
function ai.GetSquadLeader(name) return squad_members(tostring(name or ""))[1] or NULL end
function ai.GetScheduleID(name)
	if type(name) == "number" then return name end
	local v = _G[tostring(name or "")]
	if type(v) == "number" then return v end
	return -1
end
function ai.GetTaskID(name) return TASKID[tostring(name or "")] or -1 end
function ai.GetNodeCount() return __lemni_ainet and __lemni_ainet.count() or 0 end

__lemni_npc = { NPCS = NPCS, ANIM = ANIM, DEFS = DEFS, NW = NW, play = play, set_pose = set_pose, give = npc_give, die = npc_die, disp = disp,
	BRAINS = BRAINS, SQUADS = SQUADS, NAV = NAV, move_to = move_to, stop_move = stop_move, face = face, facing = facing, has_act = has_act, seq_dur = seq_dur,
	start_burst = start_burst, start_melee = start_melee, start_leap = start_leap, launch_leap = launch_leap, do_melee_hit = do_melee_hit, zap_hit = zap_hit,
	alive = alive, emit = emit, snd_of = snd_of, eye_of = eye_of, center_of = center_of, target_pos = target_pos, visible_from = visible_from,
	squad_members = squad_members, set_enemy = set_enemy, nearest_player = nearest_player, pick_flee_point = pick_flee_point, random_point = random_point,
	idle_behavior = idle_behavior, cvnum = cvnum, trace_hull = trace_hull, move_speed = move_speed, arrive = arrive, act_num = act_num,
	TASKID = TASKID, TASKNAMES = TASKNAMES }

__lemni_npc_api = {
	st = function(e) local i = IDX[e] local st = i and NPCS[i] if st and st.e == e then return st end return nil end,
	face = face, move_to = move_to, stop_move = stop_move, play = play, set_pose = set_pose, look_poses = look_poses,
	disp = function(st, c) return disp(st, c) end, class_of = class_of, all = function() return NPCS end,
}
