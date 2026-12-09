use crate::game::{Game, TABLE_INSTANCEBASELINE, TABLE_MODELPRECACHE};
use bsp::Entity;
use sendtable::{PropType, Value};
use std::collections::HashMap;

pub const SOLID_BSP: i32 = 1;
pub const SOLID_VPHYSICS: i32 = 6;
pub const SOLID_OBB: i32 = 3;
pub const EF_NOSHADOW: i32 = 16;
pub const EF_NODRAW: i32 = 32;
pub const EF_NORECEIVESHADOW: i32 = 64;
pub const FSOLID_CUSTOMRAYTEST: i32 = 1;
pub const FSOLID_CUSTOMBOXTEST: i32 = 2;
pub const FSOLID_NOT_SOLID: i32 = 4;
pub const FSOLID_VOLUME_CONTENTS: i32 = 32;
pub const FSOLID_TRIGGER_TOUCH_DEBRIS: i32 = 512;
pub const FL_STATICPROP: i32 = 1 << 19;
pub const FL_WORLDBRUSH: i32 = 1 << 25;
pub const FL_UNBLOCKABLE_BY_PLAYER: i32 = 1 << 31;

#[derive(Debug, Clone, Default)]
pub struct MapEnt {
    pub index: Option<usize>,
    pub classname: String,
    pub targetname: String,
    pub kv: Vec<(String, String)>,
}

#[derive(Debug, Clone, Default)]
pub struct SkyCamera {
    pub origin: [f32; 3],
    pub scale: i32,
    pub area: i32,
    pub fog: Option<HashMap<String, String>>,
}

#[derive(Default)]
pub struct MapState {
    pub ents: Vec<MapEnt>,
    pub by_name: HashMap<String, Vec<usize>>,
    pub sky: Option<SkyCamera>,
    pub lua_sents: Vec<usize>,
    pub reserved: HashMap<usize, usize>,
    pub decals_freed: Vec<usize>,
    pub ent_map: HashMap<usize, usize>,
    pub disabled: std::collections::HashSet<usize>,
    pub network: Option<usize>,
    pub static_decals: Vec<([f32; 3], String, bool)>,
}

fn parse_vec(s: &str) -> Option<[f32; 3]> {
    let mut it = s.split_whitespace().map(|x| x.parse::<f32>().unwrap_or(0.0));
    Some([it.next()?, it.next()?, it.next()?])
}

fn parse_color(s: &str, alpha: Option<&str>) -> i32 {
    let mut it = s.split_whitespace().map(|x| x.parse::<f32>().unwrap_or(0.0) as i64 as u32);
    let r = it.next().unwrap_or(255).min(255);
    let g = it.next().unwrap_or(255).min(255);
    let b = it.next().unwrap_or(255).min(255);
    let a = alpha.and_then(|a| a.parse::<f32>().ok()).map(|a| a as u32).or_else(|| it.next()).unwrap_or(255).min(255);
    (r | (g << 8) | (b << 16) | (a << 24)) as i32
}

fn parse_color_noalpha(s: &str) -> i32 {
    let mut it = s.split_whitespace().map(|x| x.parse::<f32>().unwrap_or(0.0) as i64 as u32);
    let r = it.next().unwrap_or(0).min(255);
    let g = it.next().unwrap_or(0).min(255);
    let b = it.next().unwrap_or(0).min(255);
    (r | (g << 8) | (b << 16)) as i32
}

pub fn angle_forward(a: [f32; 3]) -> [f32; 3] {
    let (sp, cp) = movement::sincos_deg(a[0]);
    let (sy, cy) = movement::sincos_deg(a[1]);
    [cp * cy, cp * sy, -sp]
}

pub fn generic_defaults(game: &Game, class: usize) -> Vec<Value> {
    let def = &game.world.reg.classes[class];
    def.flat
        .iter()
        .map(|p| {
            let z = Value::zero(p);
            match (&p.kind, p.name.as_str()) {
                (PropType::Int, "m_clrRender") => Value::Int(-1),
                (PropType::Float, "m_flElasticity") | (PropType::Float, "m_flModelScale") | (PropType::Float, "m_flPlaybackRate") => Value::Float(1.0),
                (PropType::Int, _) if p.bits == 23 => Value::Int(0x7f_ffff),
                (PropType::Array, _) => {
                    if let Some(e) = &p.array_elem {
                        if e.kind == PropType::Int && e.bits == 23 {
                            return Value::Array(std::sync::Arc::new(vec![Value::Int(0x7f_ffff); p.elements as usize]));
                        }
                        return Value::Array(std::sync::Arc::new(vec![Value::zero(e); p.elements as usize]));
                    }
                    z
                }
                _ => z,
            }
        })
        .collect()
}

pub fn class_template(game: &Game, class: usize) -> Vec<Value> {
    let mut v = generic_defaults(game, class);
    let def = &game.world.reg.classes[class];
    if let Some(t) = game.tables.tables.get(TABLE_INSTANCEBASELINE) {
        if let Some(e) = t.find(&def.class_id.to_string()).and_then(|i| t.get(i)) {
            if let Some(ud) = &e.userdata {
                let mut r = bitbuf::BitReader::new(ud);
                let _ = sendtable::read_props(&mut r, &def.flat, |i, val| v[i] = val);
            }
        }
    }
    let singleton = matches!(
        def.name.as_str(),
        "CWorld" | "CPlayerResource" | "CGMODGameRulesProxy" | "CEnvTonemapController" | "CFogController" | "CShadowControl" | "CSun" | "CWaterLODControl" | "CEnvDetailController"
    );
    for (i, p) in def.flat.iter().enumerate() {
        let n = p.name.as_str();
        let instance = matches!(
            n,
            "m_flSimulationTime"
                | "m_flAnimTime"
                | "m_RealClassName"
                | "m_strScriptName"
                | "m_vecOrigin"
                | "m_angRotation"
                | "m_nModelIndex"
                | "m_vecMins"
                | "m_vecMaxs"
                | "m_vecMinsPreScaled"
                | "m_vecMaxsPreScaled"
                | "m_fEffects"
                | "m_CreationTime"
                | "m_iCreationID"
                | "m_iMapCreatedID"
                | "m_nSkin"
                | "m_nBody"
                | "m_iParentAttachment"
                | "m_nSequence"
                | "m_flCycle"
                | "m_iTeamNum"
                | "m_nSolidType"
                | "m_usSolidFlags"
                | "m_CollisionGroup"
                | "m_nSurroundType"
                | "m_triggerBloat"
                | "m_vecSpecifiedSurroundingMins"
                | "m_vecSpecifiedSurroundingMaxs"
                | "m_vecSpecifiedSurroundingMinsPreScaled"
                | "m_vecSpecifiedSurroundingMaxsPreScaled"
                | "m_iHealth"
                | "m_iMaxHealth"
                | "m_takedamage"
                | "m_nRenderMode"
                | "m_nRenderFX"
                | "m_OverrideMaterial"
                | "m_iGModFlags"
                | "m_bOnFire"
                | "m_spawnflags"
                | "movetype"
                | "movecollide"
                | "m_nNewSequenceParity"
                | "m_nResetEventsParity"
                | "m_nMuzzleFlashParity"
                | "m_bClientSideAnimation"
                | "m_iState"
                | "m_flNextPrimaryAttack"
                | "m_flNextSecondaryAttack"
                | "m_flTimeWeaponIdle"
                | "m_iClip1"
                | "m_iClip2"
                | "m_iPrimaryAmmoType"
                | "m_iSecondaryAmmoType"
                | "m_iViewModelIndex"
                | "m_iWorldModelIndex"
                | "m_nViewModelIndex"
        );
        let handle = p.kind == PropType::Int && p.bits == 23;
        let array_handle = p.kind == PropType::Array && p.array_elem.as_ref().map(|e| e.kind == PropType::Int && e.bits == 23).unwrap_or(false);
        let always = matches!(n, "m_flSimulationTime" | "m_flAnimTime" | "m_RealClassName" | "m_strScriptName") || n.starts_with("m_GMOD_");
        if always || (!singleton && (instance || handle || array_handle || n.starts_with("m_flPoseParameter") || n.starts_with("m_flEncodedController"))) {
            v[i] = if array_handle {
                Value::Array(std::sync::Arc::new(vec![Value::Int(0x7f_ffff); p.elements as usize]))
            } else {
                generic_defaults_one(p)
            };
        }
        if !singleton && n == "m_clrRender" {
            v[i] = Value::Int(-1);
        }
    }
    v
}

fn generic_defaults_one(p: &sendtable::Prop) -> Value {
    match &p.kind {
        PropType::Int if p.bits == 23 => Value::Int(0x7f_ffff),
        _ => Value::zero(p),
    }
}

fn skip_server_only(cls: &str, e: &Entity) -> bool {
    let named = e.get("targetname").map(|s| !s.is_empty()).unwrap_or(false);
    match cls {
        "light" | "light_spot" | "light_environment" | "light_directional" | "light_glspot" => !named,
        "info_node" | "info_node_air" | "info_node_climb" | "info_node_hint" | "info_node_air_hint" | "info_node_link" | "info_node_link_controller" | "info_hint" | "infodecal"
        | "info_overlay" | "info_overlay_transition" | "env_cubemap" | "func_detail" | "info_lighting" | "prop_static" | "info_no_dynamic_shadow" | "func_viscluster"
        | "info_null" | "env_sprite_clientside" | "func_ladder" | "info_compile_parameters" | "func_instance" | "func_instance_parms" | "func_instance_origin" => true,
        _ => false,
    }
}

pub fn edictless_class(cls: &str) -> bool {
    matches!(
        cls,
        "ai_hint"
            | "env_fade"
            | "env_global"
            | "event_queue_saveload_proxy"
            | "filter_activator_class"
            | "filter_activator_mass_greater"
            | "filter_activator_name"
            | "filter_activator_team"
            | "filter_activator_model"
            | "filter_activator_context"
            | "filter_base"
            | "filter_combineball_type"
            | "filter_damage_type"
            | "filter_enemy"
            | "filter_multi"
            | "info_hint"
            | "info_node"
            | "info_node_air"
            | "info_node_air_hint"
            | "info_node_climb"
            | "info_node_hint"
            | "info_node_link"
            | "info_node_link_controller"
            | "light"
            | "light_environment"
            | "light_glspot"
            | "light_spot"
            | "logic_active_autosave"
            | "logic_autosave"
            | "logic_branch"
            | "logic_branch_listener"
            | "logic_case"
            | "logic_collision_pair"
            | "logic_compare"
            | "logic_lineto"
            | "logic_multicompare"
            | "logic_playerproxy"
            | "logic_relay"
            | "logic_scene_list_manager"
            | "logic_timer"
            | "math_colorblend"
            | "math_counter"
            | "math_remap"
            | "multisource"
            | "phys_ballsocket"
            | "phys_constraint"
            | "phys_constraintsystem"
            | "phys_convert"
            | "phys_hinge"
            | "phys_lengthconstraint"
            | "phys_motor"
            | "phys_pulleyconstraint"
            | "phys_ragdollconstraint"
            | "phys_slideconstraint"
            | "physics_entity_solver"
            | "physics_npc_solver"
            | "point_template"
            | "sky_camera"
            | "hint"
    )
}

pub fn missing_class(cls: &str) -> bool {
    matches!(
        cls,
        "ai_ally_speech_manager"
            | "ai_looktarget"
            | "ai_network_build_helper"
            | "base_zombie"
            | "blob_element"
            | "env_physwire"
            | "game_player_hurt"
            | "game_team_set"
            | "gravity_pellet"
            | "hl2_gamerules"
            | "hydra_impale"
            | "info_ladder"
            | "instanced_scripted_scene"
            | "logic_script"
            | "npc_assassin"
            | "npc_barnacle_tongue_tip"
            | "npc_blob"
            | "npc_bullsquid"
            | "npc_combine_cannon"
            | "npc_houndeye"
            | "npc_hydra"
            | "npc_miniturret"
            | "npc_spotlight"
            | "point_script_template"
            | "simple_bot"
            | "test_effect"
            | "trigger_apply_impulse"
            | "trigger_cdaudio"
    )
}

pub fn class_alias(cls: &str) -> Option<&'static str> {
    Some(match cls {
        "ai_ally_manager" => "ally_manager",
        "ai_battle_line" => "battle_line",
        "ai_changehintgroup" => "changehintgroup",
        "ai_changetarget" => "changetarget",
        "ai_citizen_response_system" => "citizen_response_system",
        "ai_goal_actbusy" => "goal_actbusy",
        "ai_goal_actbusy_queue" => "goal_actbusy_queue",
        "ai_goal_assault" => "goal_assault",
        "ai_goal_follow" => "goal_follow",
        "ai_goal_injured_follow" => "goal_injured_follow",
        "ai_goal_lead" => "goal_lead",
        "ai_goal_lead_weapon" => "goal_lead_weapon",
        "ai_goal_operator" => "goal_operator",
        "ai_goal_police" => "goal_police",
        "ai_goal_standoff" => "goal_standoff",
        "ai_npc_eventresponsesystem" => "npc_eventresponsesystem",
        "ai_relationship" => "relationship",
        "ai_script_conditions" => "script_conditions",
        "ai_sound" => "sound",
        "ai_speechfilter" => "speechfilter",
        _ => return None,
    })
}

pub fn ent_field_slot(key: &str) -> Option<usize> {
    match key {
        "flags" => Some(0),
        "health" => Some(1),
        "maxhealth" => Some(2),
        _ => None,
    }
}

pub fn set_eflags(game: &mut Game, idx: usize, add: i32) {
    let f = game.ent_fields.entry(idx).or_insert([0; 3]);
    f[0] |= add;
}

pub fn spawn_with_template(game: &mut Game, class_name: &str, min_index: usize) -> Option<usize> {
    let ci = game.world.class_index(class_name)?;
    let idx = game.world.spawn(ci, min_index)?;
    let tmpl = class_template(game, ci);
    for (i, v) in tmpl.into_iter().enumerate() {
        game.world.set_index(idx, i, v);
    }
    game.ensure_baseline(idx);
    Some(idx)
}

pub fn engine_class(classname: &str) -> Option<&'static str> {
    Some(match classname {
        "func_brush" | "func_wall" | "func_illusionary" | "func_breakable" | "func_wall_toggle" | "func_clip_vphysics" | "func_brush_ladder" | "func_pushable"
        | "func_vehicleclip" | "func_areaportal" | "point_spotlight" | "env_soundscape" | "env_soundscape_proxy" | "env_soundscape_triggerable" => "CBaseEntity",
        "func_button" | "func_rot_button" | "momentary_rot_button" | "func_movelinear" | "func_water_analog" | "func_guntarget" | "func_platrot" | "func_plat" | "func_train" => "CBaseToggle",
        "func_breakable_surf" => "CBreakableSurface",
        "spotlight_end" => "CSpotlightEnd",
        "beam" => "CBeam",
        "_firesmoke" => "CFireSmoke",
        "phys_bone_follower" => "CBoneFollower",
        "window_pane" => "CBaseAnimating",
        "trigger_playermovement" => "CTriggerPlayerMovement",
        "trigger_once" | "trigger_multiple" | "trigger_hurt" | "trigger_push" | "trigger_teleport" | "trigger_teleport_relative" | "trigger_look" | "trigger_gravity" | "trigger_remove"
        | "trigger_soundscape" | "trigger_vphysics_motion" | "trigger_wind" | "trigger_weapon_strip" | "trigger_weapon_dissolve" | "trigger_changelevel" | "trigger_transition"
        | "trigger_autosave" | "trigger_proximity" | "trigger_impact" | "trigger_serverragdoll" | "trigger_hierarchy" | "trigger_waterydeath" | "trigger_rpgfire" | "trigger_physics_trap"
        | "trigger_togglesave" | "trigger_super_armor" | "func_nogrenades" => "CBaseTrigger",
        "func_door" | "func_door_rotating" => "CBaseDoor",
        "func_rotating" => "CFuncRotating",
        "func_useableladder" => "CFuncLadder",
        "func_physbox" => "CPhysBox",
        "func_physbox_multiplayer" => "CPhysBoxMultiplayer",
        "func_tracktrain" => "CFuncTrackTrain",
        "func_reflective_glass" => "CFuncReflectiveGlass",
        "func_areaportalwindow" => "CFuncAreaPortalWindow",
        "func_lod" => "CFunc_LOD",
        "func_dustmotes" | "func_dustcloud" => "CFunc_Dust",
        "func_smokevolume" => "CFuncSmokeVolume",
        "func_occluder" => "CFuncOccluder",
        "func_conveyor" => "CFuncConveyor",
        "func_monitor" => "CFuncMonitor",
        "func_precipitation" => "CPrecipitation",
        "func_precipitation_blocker" => "CPrecipitationBlocker",
        "prop_dynamic" | "prop_dynamic_override" | "prop_dynamic_ornament" | "prop_detail" => "CDynamicProp",
        "prop_physics" | "prop_physics_override" | "prop_physics_respawnable" | "prop_sphere" | "weapon_striderbuster" => "CPhysicsProp",
        "prop_physics_multiplayer" => "CPhysicsPropMultiplayer",
        "phys_magnet" => "CPhysMagnet",
        "prop_door_rotating" => "CPropDoorRotating",
        "prop_ragdoll" => "CRagdollProp",
        "prop_ragdoll_attached" => "CRagdollPropAttached",
        "prop_vehicle_jeep" => "CPropJeepEpisodic",
        "prop_vehicle_jeep_old" => "CPropJeep",
        "prop_vehicle_apc" | "prop_vehicle_driveable" => "CPropVehicleDriveable",
        "prop_vehicle_airboat" => "CPropAirboat",
        "prop_vehicle_prisoner_pod" => "CPropVehiclePrisonerPod",
        "prop_vehicle_crane" => "CPropCrane",
        "prop_vehicle_choreo_generic" => "CPropVehicleChoreoGeneric",
        "prop_combine_ball" => "CPropCombineBall",
        "env_fog_controller" => "CFogController",
        "env_sun" => "CSun",
        "shadow_control" => "CShadowControl",
        "env_tonemap_controller" => "CEnvTonemapController",
        "env_sprite" | "env_glow" => "CSprite",
        "env_sprite_oriented" => "CSpriteOriented",
        "env_spritetrail" => "CSpriteTrail",
        "env_lightglow" => "CLightGlow",
        "env_beam" | "env_laser" => "CBeam",
        "prop_scalable" => "CPropScalable",
        "env_steam" => "CSteamJet",
        "env_smokestack" => "CSmokeStack",
        "env_embers" => "CEmbers",
        "env_screeneffect" => "CEnvScreenEffect",
        "env_entity_dissolver" => "CEntityDissolve",
        "env_projectedtexture" => "CEnvProjectedTexture",
        "env_wind" => "CEnvWind",
        "env_detail_controller" => "CEnvDetailController",
        "env_particlesystem" | "info_particle_system" => "CParticleSystem",
        "env_starfield" => "CEnvStarfield",
        "env_screenoverlay" => "CEnvScreenOverlay",
        "env_headcrabcanister" => "CEnvHeadcrabCanister",
        "light_dynamic" => "CDynamicLight",
        "beam_spotlight" => "CBeamSpotlight",
        "point_camera" => "CPointCamera",
        "point_worldtext" => "CPointWorldText",
        "move_rope" | "keyframe_rope" => "CRopeKeyframe",
        "water_lod_control" => "CWaterLODControl",
        "color_correction" => "CColorCorrection",
        "logic_choreographed_scene" | "scripted_scene" | "instanced_scripted_scene" => "CSceneEntity",
        "color_correction_volume" => "CColorCorrectionVolume",
        "material_modify_control" => "CMaterialModifyControl",
        "info_ladder_dismount" => "CInfoLadderDismount",
        "info_lighting_relative" => "CInfoLightingRelative",
        "vgui_screen" => "CVGuiScreen",
        "entityflame" => "CEntityFlame",
        "physgun_beam" => "CPhysBeam",
        "predicted_viewmodel" => "CPredictedViewModel",
        "crossbow_bolt" => "CCrossbowBolt",
        "rpg_missile" => "CRpgRocket",
        "npc_grenade_frag" | "grenade_ar2" | "npc_satchel" | "npc_tripmine" | "npc_grenade_bugbait" => "CBaseGrenade",
        "env_laserdot" => "CLaserDot",
        "weapon_357" => "CWeapon357",
        "weapon_ar2" => "CWeaponAR2",
        "weapon_bugbait" => "CWeaponBugBait",
        "weapon_crossbow" => "CWeaponCrossbow",
        "weapon_crowbar" => "CWeaponCrowbar",
        "weapon_frag" => "CWeaponFrag",
        "weapon_physcannon" => "CWeaponPhysCannon",
        "weapon_physgun" => "CWeaponPhysGun",
        "weapon_pistol" => "CWeaponPistol",
        "weapon_rpg" => "CWeaponRPG",
        "weapon_shotgun" => "CWeaponShotgun",
        "weapon_smg1" => "CWeaponSMG1",
        "weapon_stunstick" => "CWeaponStunStick",
        "weapon_slam" => "CWeapon_SLAM",
        "weapon_alyxgun" => "CWeaponAlyxGun",
        "weapon_annabelle" => "CWeaponAnnabelle",
        "weapon_citizenpackage" => "CWeaponCitizenPackage",
        "weapon_citizensuitcase" => "CWeaponCitizenSuitcase",
        "weapon_oldmanharpoon" => "CWeaponOldManHarpoon",
        "weapon_cubemap" => "CWeaponCubemap",
        "weapon_swep" => "CWeaponSWEP",
        "npc_manhack" => "CNPC_Manhack",
        "npc_rollermine" => "CNPC_RollerMine",
        "npc_barnacle" => "CNPC_Barnacle",
        "npc_antlionguard" => "CNPC_AntlionGuard",
        "npc_combinegunship" => "CNPC_CombineGunship",
        "npc_vortigaunt" => "CNPC_Vortigaunt",
        "npc_barney" => "CNPC_Barney",
        "npc_puppet" => "CNPC_Puppet",
        "npc_rocket_turret" => "CNPC_RocketTurret",
        "gib" | "helicopter_chunk" | "prop_thumper" | "combine_mine" | "grenade_helicopter" => "CBaseAnimating",
        _ if classname.starts_with("npc_") && !classname.starts_with("npc_maker") && classname != "npc_template_maker" && classname != "npc_bullseye" => "CAI_BaseNPC",
        _ if classname.starts_with("item_") => "CBaseAnimating",
        _ => return None,
    })
}

pub fn spawn_server_only(game: &mut Game, min_index: usize) -> Option<usize> {
    let ci = game.world.class_index("CBaseEntity")?;
    let idx = game.world.spawn(ci, min_index)?;
    game.world.set_dontsend(idx, true);
    Some(idx)
}

pub fn spawn_server_only_for(game: &mut Game, cls: &str, min_index: usize) -> Option<usize> {
    if edictless_class(cls) {
        let ci = game.world.class_index("CBaseEntity")?;
        return game.world.spawn_edictless(ci);
    }
    spawn_server_only(game, min_index)
}

pub fn read_mdl_hull(game_vfs: &vfs::Vfs, model: &str) -> Option<([f32; 3], [f32; 3])> {
    let d = game_vfs.read(model, vfs::PathId::Game)?;
    if d.len() < 128 || &d[0..4] != b"IDST" {
        return None;
    }
    let f = |o: usize| f32::from_le_bytes(d[o..o + 4].try_into().unwrap());
    Some(([f(104), f(108), f(112)], [f(116), f(120), f(124)]))
}

pub fn rebuild_model_precache(game: &mut Game, map: &str, num_models: usize) {
    let Some(old) = game.tables.tables.get(TABLE_MODELPRECACHE).cloned() else { return };
    let mut t = stringtable::StringTable::new(TABLE_MODELPRECACHE, "modelprecache", old.max_entries(), old.userdata_fixed);
    t.filenames = old.filenames;
    let _ = t.add("", Some(vec![0]), 0);
    let _ = t.add(&format!("maps/{map}.bsp"), Some(vec![3]), 0);
    for i in 1..num_models {
        let _ = t.add(&format!("*{i}"), Some(vec![3]), 0);
    }
    for e in old.entries.iter() {
        let s = &e.string;
        if s.is_empty() || s.starts_with("maps/") || s.starts_with('*') {
            continue;
        }
        let _ = t.add(s, Some(vec![3]), 0);
        if s.eq_ignore_ascii_case("models/weapons/c_superphyscannon.mdl") {
            break;
        }
    }
    game.tables.tables[TABLE_MODELPRECACHE] = t;
}

fn set(game: &mut Game, idx: usize, name: &str, v: Value) {
    game.world.set(idx, name, v);
}

pub fn spawn_map(game: &mut Game, b: &bsp::Bsp, map: &str, vfs: &vfs::Vfs, max_players: usize, lua_sent: &dyn Fn(&str) -> bool) -> MapState {
    let ents: Vec<Entity> = b.entities();
    let models = b.models().unwrap_or_default();
    game.brush_bounds = models.iter().map(|m| (m.mins, m.maxs)).collect();
    for i in std::iter::once(0).chain((max_players + 1)..world::MAX_ENTS) {
        if game.world.ents[i].is_some() {
            game.world.remove(i);
        }
    }
    game.ent_fields.retain(|&i, _| i >= 1 && i <= max_players);
    rebuild_model_precache(game, map, models.len());
    let mut st = MapState::default();
    let wcls = game.world.class_index("CWorld");
    if let Some(wc) = wcls {
        game.world.spawn_at(0, wc, None);
        let tmpl = class_template(game, wc);
        for (i, v) in tmpl.into_iter().enumerate() {
            game.world.set_index(0, i, v);
        }
        set(game, 0, "m_nModelIndex", Value::Int(1));
        if let Some(m) = models.first() {
            set(game, 0, "m_WorldMins", Value::Vector(m.mins));
            set(game, 0, "m_WorldMaxs", Value::Vector(m.maxs));
        }
        if let Some(ws) = ents.iter().find(|e| e.classname() == "worldspawn") {
            if let Some(v) = ws.vector("world_mins") {
                set(game, 0, "m_WorldMins", Value::Vector(v));
            }
            if let Some(v) = ws.vector("world_maxs") {
                set(game, 0, "m_WorldMaxs", Value::Vector(v));
            }
            let mat = ws.get("detailmaterial").unwrap_or("detail/detailsprites");
            set(game, 0, "m_iszDetailSpriteMaterial", Value::String(Box::new(mat.as_bytes().to_vec())));
            let w = ws.get("maxpropscreenwidth").and_then(|x| x.parse::<f32>().ok()).unwrap_or(-1.0);
            set(game, 0, "m_flMaxPropScreenSpaceWidth", Value::Float(w));
            set(game, 0, "m_bColdWorld", Value::Int(ws.get("coldworld").map(|x| x != "0").unwrap_or(false) as i32));
        }
        game.classnames.insert(0, "worldspawn".into());
        game.ensure_baseline(0);
    }
    let base = max_players + 1;
    if let Some(i) = spawn_server_only(game, base) {
        game.classnames.insert(i, "soundent".into());
    }
    if let Some(i) = spawn_with_template(game, "CPlayerResource", base) {
        game.classnames.insert(i, "player_manager".into());
        game.player_resource = Some(i);
    }
    if let Some(i) = spawn_with_template(game, "CGMODGameRulesProxy", base) {
        game.classnames.insert(i, "gmod_gamerules".into());
        set(game, i, "m_fTimeScale", Value::Float(1.0));
        set(game, i, "m_iSkillLevel", Value::Int(2));
    }
    if let Some(i) = spawn_server_only(game, base) {
        game.classnames.insert(i, "network".into());
        st.network = Some(i);
    }
    let held: Vec<usize> = (0..2).filter_map(|_| spawn_server_only(game, base)).collect();
    if let Some(i) = spawn_server_only(game, base) {
        game.classnames.insert(i, "scene_manager".into());
    }
    for i in held {
        game.world.remove(i);
    }
    let mut decals_freed: Vec<usize> = Vec::new();
    let mut static_decals: Vec<([f32; 3], String, bool)> = Vec::new();
    for e in &ents {
        let cls = e.classname().to_string();
        let mut me = MapEnt { index: None, classname: cls.clone(), targetname: e.get("targetname").unwrap_or("").to_string(), kv: e.kv.clone() };
        if cls == "sky_camera" {
            let mut fog = HashMap::new();
            for (k, v) in &e.kv {
                fog.insert(k.to_ascii_lowercase(), v.clone());
            }
            let origin = e.vector("origin").unwrap_or([0.0; 3]);
            let area = b.leafs().ok().and_then(|_| {
                let cm = bsp::CollisionModel::from_bsp(b).ok()?;
                cm.leaf_at(origin).map(|l| l.area as i32)
            });
            st.sky = Some(SkyCamera { origin, scale: e.get("scale").and_then(|s| s.parse().ok()).unwrap_or(16), area: area.unwrap_or(0), fog: Some(fog) });
        }
        if cls == "worldspawn" {
            me.index = Some(0);
        } else if missing_class(&cls) && !lua_sent(&cls) {
        } else if let Some(sc) = engine_class(&cls) {
            if let Some(idx) = spawn_with_template(game, sc, base) {
                game.classnames.insert(idx, cls.clone());
                apply_common(game, idx, e, &models, vfs);
                apply_specific(game, idx, &cls, e);
                me.index = Some(idx);
            }
        } else if lua_sent(&cls) {
            if let Some(idx) = spawn_server_only(game, base) {
                st.reserved.insert(st.ents.len(), idx);
            }
            st.lua_sents.push(st.ents.len());
        } else if matches!(cls.as_str(), "info_hint" | "info_node_hint" | "info_node_air_hint") {
            let hint_type = e.get("hinttype").and_then(|s| s.trim().parse::<i32>().ok()).unwrap_or(0);
            let group = e.get("group").map(|s| !s.is_empty()).unwrap_or(false);
            let named = e.get("targetname").map(|s| !s.is_empty()).unwrap_or(false);
            if hint_type != 0 || group || named {
                if let Some(idx) = spawn_server_only_for(game, "ai_hint", base) {
                    game.classnames.insert(idx, "ai_hint".to_string());
                    if let Some(o) = e.vector("origin") {
                        game.set_origin(idx, o);
                    }
                    me.index = Some(idx);
                }
            }
        } else if cls == "infodecal" && e.get("targetname").map(|s| s.is_empty()).unwrap_or(true) {
            let tex = e.get("texture").unwrap_or("").to_string();
            let tex_index = if tex.is_empty() { -1 } else { game.decal_precache(&tex) };
            if let Some(idx) = spawn_server_only(game, base) {
                decals_freed.push(idx);
            }
            let flags = e.get("spawnflags").and_then(|s| s.trim().parse::<i64>().ok()).unwrap_or(0);
            let dm = max_players > 1;
            if tex_index >= 0 && !(dm && flags & 2048 != 0) {
                let low = e.get("LowPriority").or_else(|| e.get("lowpriority")).and_then(|s| s.trim().parse::<i64>().ok()).unwrap_or(0) != 0;
                static_decals.push((e.vector("origin").unwrap_or([0.0; 3]), tex, low));
            }
        } else if cls == "infodecal" {
            if let Some(tex) = e.get("texture").filter(|t| !t.is_empty()) {
                game.decal_precache(tex);
            }
        } else if skip_server_only(&cls, e) {
        } else if let Some(idx) = spawn_server_only_for(game, &cls, base) {
            game.classnames.insert(idx, cls.clone());
            apply_common(game, idx, e, &models, vfs);
            apply_specific(game, idx, &cls, e);
            me.index = Some(idx);
        }
        if let (Some(i), Some(al)) = (me.index, class_alias(&cls)) {
            game.classnames.insert(i, al.to_string());
        }
        let n = st.ents.len();
        if !me.targetname.is_empty() {
            st.by_name.entry(me.targetname.to_ascii_lowercase()).or_default().push(n);
        }
        st.ents.push(me);
    }
    st.decals_freed = decals_freed;
    st.static_decals = static_decals;
    st
}

pub fn apply_common(game: &mut Game, idx: usize, e: &Entity, models: &[bsp::Model], vfs: &vfs::Vfs) {
    if let Some(o) = e.vector("origin") {
        game.set_origin(idx, o);
    }
    if let Some(a) = e.vector("angles") {
        game.set_angles(idx, a);
    }
    let cls = e.classname();
    let movetype = if cls.starts_with("prop_physics") || cls == "func_physbox" || cls == "func_physbox_multiplayer" || cls == "prop_ragdoll" {
        6
    } else if matches!(
        cls,
        "func_door"
            | "func_door_rotating"
            | "func_rotating"
            | "func_movelinear"
            | "func_water_analog"
            | "func_tracktrain"
            | "func_train"
            | "func_plat"
            | "func_platrot"
            | "func_button"
            | "func_rot_button"
            | "momentary_rot_button"
            | "prop_door_rotating"
            | "func_brush"
            | "func_reflective_glass"
            | "func_wall"
            | "func_wall_toggle"
            | "func_vehicleclip"
            | "func_breakable"
            | "func_breakable_surf"
            | "func_guntarget"
    ) || (cls.starts_with("prop_dynamic") && cls != "prop_dynamic_ornament")
    {
        7
    } else {
        0
    };
    if movetype != 0 {
        set(game, idx, "movetype", Value::Int(movetype));
    }
    if let Some(m) = e.get("model") {
        if let Some(n) = m.strip_prefix('*').and_then(|x| x.parse::<usize>().ok()) {
            let mi = game.precache(TABLE_MODELPRECACHE, m);
            set(game, idx, "m_nModelIndex", Value::Int(mi));
            if let Some(md) = models.get(n) {
                let mins = [md.mins[0] - 1.0, md.mins[1] - 1.0, md.mins[2] - 1.0];
                let maxs = [md.maxs[0] + 1.0, md.maxs[1] + 1.0, md.maxs[2] + 1.0];
                set(game, idx, "m_vecMins", Value::Vector(mins));
                set(game, idx, "m_vecMaxs", Value::Vector(maxs));
                set(game, idx, "m_vecMinsPreScaled", Value::Vector(mins));
                set(game, idx, "m_vecMaxsPreScaled", Value::Vector(maxs));
                set(game, idx, "m_nSolidType", Value::Int(SOLID_BSP));
            }
        } else if m.to_ascii_lowercase().ends_with(".mdl") {
            let mi = game.precache(TABLE_MODELPRECACHE, m);
            set(game, idx, "m_nModelIndex", Value::Int(mi));
            if let Some((mins, maxs)) = read_mdl_hull(vfs, m).or_else(|| read_mdl_hull(vfs, "models/error.mdl")) {
                set(game, idx, "m_vecMins", Value::Vector(mins));
                set(game, idx, "m_vecMaxs", Value::Vector(maxs));
                set(game, idx, "m_vecMinsPreScaled", Value::Vector(mins));
                set(game, idx, "m_vecMaxsPreScaled", Value::Vector(maxs));
            }
            let solid = e.get("solid").and_then(|s| s.parse::<i32>().ok()).unwrap_or(SOLID_VPHYSICS);
            set(game, idx, "m_nSolidType", Value::Int(solid));
        } else if m.to_ascii_lowercase().ends_with(".vmt") || m.to_ascii_lowercase().ends_with(".spr") {
            let mi = game.precache(TABLE_MODELPRECACHE, m);
            set(game, idx, "m_nModelIndex", Value::Int(mi));
        }
    }
    if let Some(c) = e.get("rendercolor") {
        set(game, idx, "m_clrRender", Value::Int(parse_color(c, e.get("renderamt"))));
    }
    for (k, prop) in [("rendermode", "m_nRenderMode"), ("renderfx", "m_nRenderFX"), ("skin", "m_nSkin"), ("spawnflags", "m_spawnflags")] {
        if let Some(v) = e.get(k).and_then(|x| x.parse::<i64>().ok()) {
            set(game, idx, prop, Value::Int(v as i32));
        }
    }
    if let Some(s) = e.get("modelscale").and_then(|x| x.parse::<f32>().ok()) {
        set(game, idx, "m_flModelScale", Value::Float(s));
    }
    let atoi = |k: &str| e.get(k).map(|x| x.trim().parse::<f64>().map(|f| f as i32).unwrap_or(0));
    if let Some(h) = atoi("health") {
        set_int_field(game, idx, "m_iHealth", 1, h);
    }
    if let Some(h) = atoi("max_health") {
        set_int_field(game, idx, "m_iMaxHealth", 2, h);
    }
    let mut effects = 0;
    if e.get("disableshadows").map(|x| x != "0").unwrap_or(false) {
        effects |= EF_NOSHADOW;
    }
    if e.get("disablereceiveshadows").map(|x| x != "0").unwrap_or(false) {
        effects |= EF_NORECEIVESHADOW;
    }
    if (cls.starts_with("prop_dynamic") || cls == "func_brush" || cls == "func_reflective_glass") && e.get("StartDisabled").map(|x| x != "0").unwrap_or(false) {
        effects |= EF_NODRAW;
    }
    if effects != 0 {
        let fx = match game.world.get(idx, "m_fEffects") {
            Some(Value::Int(v)) => *v,
            _ => 0,
        };
        set(game, idx, "m_fEffects", Value::Int(fx | effects));
    }
    if let Some(v) = e.get("fademindist").and_then(|x| x.parse::<f32>().ok()) {
        set(game, idx, "m_fadeMinDist", Value::Float(v));
    }
    if let Some(v) = e.get("fademaxdist").and_then(|x| x.parse::<f32>().ok()) {
        set(game, idx, "m_fadeMaxDist", Value::Float(v));
    }
}

fn set_int_field(game: &mut Game, idx: usize, prop: &str, slot: usize, v: i32) {
    if !game.world.set(idx, prop, Value::Int(v)) && game.world.get(idx, prop).is_none() {
        game.ent_fields.entry(idx).or_insert([0; 3])[slot] = v;
    }
}

fn geti_prop(game: &Game, idx: usize, prop: &str) -> i32 {
    match game.world.get(idx, prop) {
        Some(Value::Int(v)) => *v,
        _ => 0,
    }
}

fn add_bits(game: &mut Game, idx: usize, prop: &str, bits: i32) {
    let v = geti_prop(game, idx, prop);
    set(game, idx, prop, Value::Int(v | bits));
}

pub fn spawn_profile(game: &mut Game, idx: usize, cls: &str, e: &Entity) {
    let spawnflags = e.get("spawnflags").and_then(|x| x.parse::<i64>().ok()).unwrap_or(0);
    let kvi = |k: &str| e.get(k).and_then(|x| x.trim().parse::<f64>().ok()).map(|f| f as i32).unwrap_or(0);
    match cls {
        "func_brush" | "func_reflective_glass" => {
            set(game, idx, "m_nSolidType", Value::Int(if kvi("solidbsp") != 0 { SOLID_BSP } else { SOLID_VPHYSICS }));
            if kvi("Solidity") == 1 {
                add_bits(game, idx, "m_usSolidFlags", FSOLID_NOT_SOLID);
            }
            if cls == "func_brush" {
                game.brush_solidity.insert(idx, kvi("Solidity"));
            }
            set_eflags(game, idx, FL_WORLDBRUSH);
        }
        "func_wall" | "func_wall_toggle" => {
            set(game, idx, "m_nSolidType", Value::Int(SOLID_BSP));
            set_eflags(game, idx, FL_WORLDBRUSH);
        }
        "func_vehicleclip" => {
            set(game, idx, "m_nSolidType", Value::Int(SOLID_BSP));
            set_eflags(game, idx, FL_WORLDBRUSH);
            add_bits(game, idx, "m_fEffects", EF_NODRAW);
            set(game, idx, "m_CollisionGroup", Value::Int(12));
        }
        "func_clip_vphysics" => {
            set(game, idx, "m_nSolidType", Value::Int(SOLID_VPHYSICS));
            add_bits(game, idx, "m_fEffects", EF_NODRAW);
        }
        "func_illusionary" | "func_precipitation" | "func_precipitation_blocker" | "func_smokevolume" | "func_occluder" | "func_areaportalwindow" | "func_areaportal" => {
            set(game, idx, "m_nSolidType", Value::Int(0));
            set(game, idx, "movetype", Value::Int(0));
            if cls == "func_areaportal" {
                add_bits(game, idx, "m_fEffects", EF_NOSHADOW | EF_NORECEIVESHADOW);
            }
        }
        "func_dustmotes" | "func_dustcloud" => {
            set(game, idx, "m_nSolidType", Value::Int(0));
            add_bits(game, idx, "m_usSolidFlags", FSOLID_VOLUME_CONTENTS);
        }
        "func_door" | "func_door_rotating" => {
            set(game, idx, "m_nSolidType", Value::Int(SOLID_VPHYSICS));
            if spawnflags & 8 != 0 {
                add_bits(game, idx, "m_usSolidFlags", FSOLID_NOT_SOLID);
            }
            if spawnflags & 4 != 0 {
                set(game, idx, "m_CollisionGroup", Value::Int(15));
                set_eflags(game, idx, FL_UNBLOCKABLE_BY_PLAYER);
            } else if kvi("ignoredebris") != 0 {
                set(game, idx, "m_CollisionGroup", Value::Int(4));
            }
        }
        "func_rotating" => {
            set(game, idx, "m_nSolidType", Value::Int(if spawnflags & 192 == 192 { SOLID_BSP } else { SOLID_VPHYSICS }));
            if spawnflags & 64 != 0 {
                add_bits(game, idx, "m_usSolidFlags", FSOLID_NOT_SOLID);
            }
        }
        "func_tracktrain" => {
            set(game, idx, "m_nSolidType", Value::Int(if spawnflags & 128 != 0 { SOLID_BSP } else { SOLID_VPHYSICS }));
            if spawnflags & 8 != 0 {
                add_bits(game, idx, "m_usSolidFlags", FSOLID_NOT_SOLID);
            }
        }
        "func_movelinear" => {
            set(game, idx, "m_nSolidType", Value::Int(SOLID_VPHYSICS));
            if spawnflags & 8 != 0 {
                add_bits(game, idx, "m_usSolidFlags", FSOLID_NOT_SOLID);
            }
        }
        "func_rot_button" | "momentary_rot_button" => {
            set(game, idx, "m_nSolidType", Value::Int(SOLID_VPHYSICS));
            if spawnflags & 1 != 0 {
                add_bits(game, idx, "m_usSolidFlags", FSOLID_NOT_SOLID);
            }
        }
        "func_button" if spawnflags & 16384 != 0 => {
            set(game, idx, "m_nSolidType", Value::Int(0));
            add_bits(game, idx, "m_usSolidFlags", FSOLID_NOT_SOLID);
        }
        "func_button" | "func_breakable" | "func_platrot" | "func_plat" | "func_guntarget" => {
            set(game, idx, "m_nSolidType", Value::Int(SOLID_BSP));
        }
        "func_conveyor" => {
            if spawnflags & 2 != 0 {
                add_bits(game, idx, "m_usSolidFlags", FSOLID_NOT_SOLID);
            }
        }
        "func_useableladder" => {
            set(game, idx, "m_nSolidType", Value::Int(0));
            set(game, idx, "movetype", Value::Int(0));
            add_bits(game, idx, "m_fEffects", EF_NODRAW);
        }
        "path_track" => {
            set(game, idx, "m_vecMins", Value::Vector([-8.0; 3]));
            set(game, idx, "m_vecMaxs", Value::Vector([8.0; 3]));
            set(game, idx, "m_vecMinsPreScaled", Value::Vector([-8.0; 3]));
            set(game, idx, "m_vecMaxsPreScaled", Value::Vector([8.0; 3]));
        }
        "point_spotlight" => {
            add_bits(game, idx, "m_usSolidFlags", FSOLID_NOT_SOLID);
        }
        "env_sprite" | "env_glow" | "env_sprite_oriented" => {
            set(game, idx, "m_nSolidType", Value::Int(0));
            add_bits(game, idx, "m_fEffects", EF_NOSHADOW | EF_NORECEIVESHADOW);
        }
        "env_explosion" | "env_fire" => {
            set(game, idx, "m_nSolidType", Value::Int(0));
            add_bits(game, idx, "m_fEffects", EF_NODRAW);
        }
        "prop_dynamic" | "prop_dynamic_override" | "prop_dynamic_ornament" => {
            if geti_prop(game, idx, "m_nSolidType") == 0 && cls != "prop_dynamic_ornament" && cls != "prop_dynamic_override" {
                set(game, idx, "m_nSolidType", Value::Int(SOLID_OBB));
                add_bits(game, idx, "m_usSolidFlags", FSOLID_NOT_SOLID);
            }
            if spawnflags & 256 != 0 {
                add_bits(game, idx, "m_usSolidFlags", FSOLID_NOT_SOLID);
            }
            let anim = kvi("RandomAnimation") != 0 || e.get("DefaultAnim").map(|s| !s.is_empty()).unwrap_or(false);
            if !anim {
                set_eflags(game, idx, FL_STATICPROP);
            }
            set(game, idx, "m_iHealth", Value::Int(0));
            set(game, idx, "m_iMaxHealth", Value::Int(1));
            if cls == "prop_dynamic_override" {
                game.classnames.insert(idx, "prop_dynamic".into());
            }
        }
        "beam_spotlight" => {
            add_bits(game, idx, "m_usSolidFlags", FSOLID_NOT_SOLID);
        }
        "prop_door_rotating" => {
            add_bits(game, idx, "m_usSolidFlags", FSOLID_CUSTOMRAYTEST | FSOLID_CUSTOMBOXTEST);
            set(game, idx, "m_iMaxHealth", Value::Int(1));
        }
        _ => {}
    }
    if engine_class(cls) == Some("CBaseTrigger") && spawnflags & 0x400 != 0 {
        add_bits(game, idx, "m_usSolidFlags", FSOLID_TRIGGER_TOUCH_DEBRIS);
    }
}

pub fn apply_specific(game: &mut Game, idx: usize, cls: &str, e: &Entity) {
    let f = |k: &str, d: f32| e.get(k).and_then(|x| x.parse::<f32>().ok()).unwrap_or(d);
    let bk = |k: &str, d: bool| e.get(k).map(|x| x != "0").unwrap_or(d);
    let spawnflags = e.get("spawnflags").and_then(|x| x.parse::<i64>().ok()).unwrap_or(0);
    let _ = spawnflags;
    spawn_profile(game, idx, cls, e);
    match cls {
        "env_fog_controller" => {
            let c1 = parse_color_noalpha(e.get("fogcolor").unwrap_or("255 255 255"));
            let c2 = parse_color_noalpha(e.get("fogcolor2").unwrap_or("255 255 255"));
            set(game, idx, "m_fog.enable", Value::Int(bk("fogenable", false) as i32));
            set(game, idx, "m_fog.blend", Value::Int(bk("fogblend", false) as i32));
            let dir = if bk("use_angles", false) {
                let a = e.vector("angles").unwrap_or([0.0; 3]);
                let fw = angle_forward(a);
                [-fw[0], -fw[1], -fw[2]]
            } else {
                e.vector("fogdir").unwrap_or([1.0, 0.0, 0.0])
            };
            set(game, idx, "m_fog.dirPrimary", Value::Vector(dir));
            set(game, idx, "m_fog.colorPrimary", Value::Int(c1));
            set(game, idx, "m_fog.colorSecondary", Value::Int(c2));
            set(game, idx, "m_fog.colorPrimaryLerpTo", Value::Int(c1));
            set(game, idx, "m_fog.colorSecondaryLerpTo", Value::Int(c2));
            set(game, idx, "m_fog.start", Value::Float(f("fogstart", 500.0)));
            set(game, idx, "m_fog.end", Value::Float(f("fogend", 2000.0)));
            set(game, idx, "m_fog.maxdensity", Value::Float(f("fogmaxdensity", 1.0)));
            set(game, idx, "m_fog.farz", Value::Float(f("farz", -1.0)));
            set(game, idx, "m_fog.maxdensityLerpTo", Value::Float(-1.0));
            set(game, idx, "m_fog.HDRColorScale", Value::Float(f("HDRColorScale", 1.0)));
        }
        "shadow_control" => {
            let a = e.vector("angles").unwrap_or([0.0; 3]);
            set(game, idx, "m_shadowDirection", Value::Vector(angle_forward(a)));
            set(game, idx, "m_angRotation", Value::Vector([0.0; 3]));
            set(game, idx, "m_shadowColor", Value::Int(parse_color_noalpha(e.get("color").unwrap_or("64 64 64"))));
            set(game, idx, "m_flShadowMaxDist", Value::Float(f("distance", 75.0)));
            set(game, idx, "m_bDisableShadows", Value::Int(bk("disableallshadows", false) as i32));
        }
        "env_sun" => {
            let mut a = e.vector("angles").unwrap_or([0.0; 3]);
            if let Some(p) = e.get("pitch").and_then(|x| x.parse::<f32>().ok()) {
                a[0] = p;
            }
            a[0] = -a[0];
            let fw = angle_forward(a);
            let dir = if bk("use_angles", false) { [-fw[0], -fw[1], -fw[2]] } else { e.vector("sun_dir").unwrap_or([0.0, 0.0, 1.0]) };
            set(game, idx, "m_vDirection", Value::Vector(dir));
            set(game, idx, "m_clrRender", Value::Int(parse_color(e.get("rendercolor").unwrap_or("100 80 80"), Some("255"))));
            let oc = e.get("overlaycolor").unwrap_or("0 0 0");
            if oc.split_whitespace().any(|x| x != "0") {
                set(game, idx, "m_clrOverlay", Value::Int(parse_color(oc, Some("255"))));
            }
            set(game, idx, "m_bOn", Value::Int(1));
            let size = f("size", 16.0) as i32;
            let osize = f("overlaysize", -1.0) as i32;
            set(game, idx, "m_nSize", Value::Int(size));
            set(game, idx, "m_nOverlaySize", Value::Int(if osize < 0 { size } else { osize }));
            let mat = format!("{}.vmt", e.get("material").unwrap_or("sprites/light_glow02_add_noz"));
            let omat = format!("{}.vmt", e.get("overlaymaterial").unwrap_or("sprites/light_glow02_add_noz"));
            let mi = game.precache(TABLE_MODELPRECACHE, &mat);
            let oi = game.precache(TABLE_MODELPRECACHE, &omat);
            set(game, idx, "m_nMaterial", Value::Int(mi));
            set(game, idx, "m_nOverlayMaterial", Value::Int(oi));
            set(game, idx, "HDRColorScale", Value::Float(f("HDRColorScale", 1.0)));
        }
        "func_rotating" => {
            let speed = f("maxspeed", 100.0);
            set(game, idx, "m_flMaxSpeed", Value::Float(speed));
        }
        _ => {}
    }
}

pub fn fire_input(game: &mut Game, idx: usize, input: &str, param: &str) -> bool {
    let lower = input.to_ascii_lowercase();
    if idx == 0 || game.world.ents.get(idx).map(|e| e.is_none()).unwrap_or(true) {
        return false;
    }
    let classname = game.classname(idx);
    let pf = param.parse::<f32>().unwrap_or(0.0);
    match (classname.as_str(), lower.as_str()) {
        ("env_tonemap_controller", "setautoexposuremin") => {
            set(game, idx, "m_bUseCustomAutoExposureMin", Value::Int(1));
            set(game, idx, "m_flCustomAutoExposureMin", Value::Float(pf));
        }
        ("env_tonemap_controller", "setautoexposuremax") => {
            set(game, idx, "m_bUseCustomAutoExposureMax", Value::Int(1));
            set(game, idx, "m_flCustomAutoExposureMax", Value::Float(pf));
        }
        ("env_tonemap_controller", "setbloomscale") => {
            set(game, idx, "m_bUseCustomBloomScale", Value::Int(1));
            set(game, idx, "m_flCustomBloomScale", Value::Float(pf));
            set(game, idx, "m_flCustomBloomScaleMinimum", Value::Float(pf));
        }
        ("env_tonemap_controller", "usedefaultautoexposure") => {
            set(game, idx, "m_bUseCustomAutoExposureMin", Value::Int(0));
            set(game, idx, "m_bUseCustomAutoExposureMax", Value::Int(0));
        }
        ("env_tonemap_controller", "usedefaultbloomscale") => set(game, idx, "m_bUseCustomBloomScale", Value::Int(0)),
        ("env_fog_controller", "turnon") => set(game, idx, "m_fog.enable", Value::Int(1)),
        ("env_fog_controller", "turnoff") => set(game, idx, "m_fog.enable", Value::Int(0)),
        ("env_fog_controller", "setstartdist") => set(game, idx, "m_fog.start", Value::Float(pf)),
        ("env_fog_controller", "setenddist") => set(game, idx, "m_fog.end", Value::Float(pf)),
        ("env_fog_controller", "setcolor") => set(game, idx, "m_fog.colorPrimary", Value::Int(parse_color_noalpha(param))),
        ("env_fog_controller", "setcolorsecondary") => set(game, idx, "m_fog.colorSecondary", Value::Int(parse_color_noalpha(param))),
        ("env_sun", "turnon") => set(game, idx, "m_bOn", Value::Int(1)),
        ("env_sun", "turnoff") => set(game, idx, "m_bOn", Value::Int(0)),
        (_, "enable") | (_, "turnon") | (_, "showsprite") => {
            let fx = match game.world.get(idx, "m_fEffects") {
                Some(Value::Int(v)) => *v,
                _ => 0,
            };
            set(game, idx, "m_fEffects", Value::Int(fx & !EF_NODRAW));
        }
        (_, "disable") | (_, "turnoff") | (_, "hidesprite") => {
            let fx = match game.world.get(idx, "m_fEffects") {
                Some(Value::Int(v)) => *v,
                _ => 0,
            };
            set(game, idx, "m_fEffects", Value::Int(fx | EF_NODRAW));
        }
        (_, "kill") | (_, "killhierarchy") => {
            if idx <= game.players.len() {
                return false;
            }
            game.world.remove(idx);
            game.classnames.remove(&idx);
        }
        (_, "color") => set(game, idx, "m_clrRender", Value::Int(parse_color(param, None))),
        (_, "skin") => set(game, idx, "m_nSkin", Value::Int(pf as i32)),
        _ => return false,
    }
    true
}

pub fn apply_player_map_props(game: &mut Game, st: &MapState, idx: usize) {
    match &st.sky {
        Some(sky) => {
            let fog = sky.fog.clone().unwrap_or_default();
            let g = |k: &str| fog.get(k).map(|s| s.as_str());
            let f = |k: &str, d: f32| g(k).and_then(|x| x.parse::<f32>().ok()).unwrap_or(d);
            let b = |k: &str| g(k).map(|x| x != "0").unwrap_or(false);
            set(game, idx, "m_skybox3d.scale", Value::Int(sky.scale));
            set(game, idx, "m_skybox3d.origin", Value::Vector(sky.origin));
            set(game, idx, "m_skybox3d.area", Value::Int(sky.area));
            set(game, idx, "m_skybox3d.fog.enable", Value::Int(b("fogenable") as i32));
            set(game, idx, "m_skybox3d.fog.blend", Value::Int(b("fogblend") as i32));
            let dir = if b("use_angles") {
                let a = g("angles").and_then(parse_vec).unwrap_or([0.0; 3]);
                let fw = angle_forward(a);
                [-fw[0], -fw[1], -fw[2]]
            } else {
                g("fogdir").and_then(parse_vec).unwrap_or([1.0, 0.0, 0.0])
            };
            set(game, idx, "m_skybox3d.fog.dirPrimary", Value::Vector(dir));
            set(game, idx, "m_skybox3d.fog.colorPrimary", Value::Int(parse_color_noalpha(g("fogcolor").unwrap_or("255 255 255"))));
            set(game, idx, "m_skybox3d.fog.colorSecondary", Value::Int(parse_color_noalpha(g("fogcolor2").unwrap_or("255 255 255"))));
            set(game, idx, "m_skybox3d.fog.start", Value::Float(f("fogstart", 500.0)));
            set(game, idx, "m_skybox3d.fog.end", Value::Float(f("fogend", 2000.0)));
            set(game, idx, "m_skybox3d.fog.maxdensity", Value::Float(f("fogmaxdensity", 1.0)));
            set(game, idx, "m_skybox3d.fog.HDRColorScale", Value::Float(f("hdrcolorscale", 1.0)));
        }
        None => {
            set(game, idx, "m_skybox3d.area", Value::Int(255));
            set(game, idx, "m_skybox3d.fog.enable", Value::Int(0));
        }
    }
    let fogctl = st.ents.iter().find(|e| e.classname == "env_fog_controller").and_then(|e| e.index);
    let h = match fogctl {
        Some(i) if game.world.ents[i].is_some() => game.handle(i) as i32,
        _ => crate::game::EHANDLE_INVALID as i32,
    };
    set(game, idx, "m_PlayerFog.m_hCtrl", Value::Int(h));
}

pub fn set_lightstyle(game: &mut Game, style: usize, pattern: &str) {
    let Some(ti) = game.tables.tables.iter().position(|t| t.name == "lightstyles") else { return };
    let stamp = game.next_stamp();
    let t = &mut game.tables.tables[ti];
    let mut data = pattern.as_bytes().to_vec();
    data.push(0);
    let idx = match t.find(&style.to_string()) {
        Some(i) => i,
        None => match t.add(&style.to_string(), Some(data.clone()), stamp) {
            Ok(i) => i,
            Err(_) => return,
        },
    };
    let _ = t.set_userdata(idx, Some(data), stamp);
}

fn light_style(me: &MapEnt) -> Option<usize> {
    let s = me.kv.iter().find(|(k, _)| k.eq_ignore_ascii_case("style")).and_then(|(_, v)| v.parse::<usize>().ok())?;
    if s >= 32 {
        Some(s)
    } else {
        None
    }
}

pub fn init_lightstyles(game: &mut Game, st: &mut MapState) {
    for (i, me) in st.ents.iter().enumerate() {
        if !me.classname.starts_with("light") || me.targetname.is_empty() {
            continue;
        }
        let Some(style) = light_style(me) else { continue };
        let flags = me.kv.iter().find(|(k, _)| k == "spawnflags").and_then(|(_, v)| v.parse::<i32>().ok()).unwrap_or(0);
        let off = flags & 1 != 0;
        if off {
            st.disabled.insert(i);
        }
        let pattern = me.kv.iter().find(|(k, _)| k == "pattern").map(|(_, v)| v.clone()).unwrap_or_else(|| "m".into());
        set_lightstyle(game, style, if off { "a" } else { &pattern });
    }
}

