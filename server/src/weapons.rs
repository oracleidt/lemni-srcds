use crate::game::{Game, EHANDLE_INVALID, TABLE_MODELPRECACHE};
use sendtable::Value;

pub const EF_BONEMERGE: i32 = 1;
pub const EF_NOSHADOW: i32 = 16;
pub const EF_NODRAW: i32 = 32;
pub const EF_BONEMERGE_FASTCULL: i32 = 128;
pub const WEAPON_IS_CARRIED: i32 = 1;
pub const WEAPON_IS_ACTIVE: i32 = 2;
pub const MAX_WEAPONS: usize = 256;

pub struct EngineWeapon {
    pub view: &'static str,
    pub world: &'static str,
    pub ammo1: i32,
    pub ammo2: i32,
    pub clip1: i32,
    pub clip2: i32,
    pub skin: i32,
}

pub fn engine_weapon(class: &str) -> Option<EngineWeapon> {
    let w = |view, world, ammo1, ammo2, clip1, clip2| EngineWeapon { view, world, ammo1, ammo2, clip1, clip2, skin: 0 };
    Some(match class {
        "weapon_crowbar" => w("models/weapons/c_crowbar.mdl", "models/weapons/w_crowbar.mdl", -1, -1, -1, -1),
        "weapon_stunstick" => w("models/weapons/c_stunstick.mdl", "models/weapons/w_stunbaton.mdl", -1, -1, -1, -1),
        "weapon_pistol" => w("models/weapons/c_pistol.mdl", "models/weapons/w_pistol.mdl", 3, -1, 18, -1),
        "weapon_357" => w("models/weapons/c_357.mdl", "models/weapons/w_357.mdl", 5, -1, 6, -1),
        "weapon_smg1" => w("models/weapons/c_smg1.mdl", "models/weapons/w_smg1.mdl", 4, 9, 45, -1),
        "weapon_ar2" => w("models/weapons/c_irifle.mdl", "models/weapons/w_irifle.mdl", 1, 2, 30, -1),
        "weapon_shotgun" => w("models/weapons/c_shotgun.mdl", "models/weapons/w_shotgun.mdl", 7, -1, 6, -1),
        "weapon_crossbow" => w("models/weapons/c_crossbow.mdl", "models/weapons/w_crossbow.mdl", 6, -1, 1, -1),
        "weapon_frag" => w("models/weapons/c_grenade.mdl", "models/weapons/w_grenade.mdl", 10, -1, -1, -1),
        "weapon_rpg" => w("models/weapons/c_rpg.mdl", "models/weapons/w_rocket_launcher.mdl", 8, -1, -1, -1),
        "weapon_slam" => w("models/weapons/c_slam.mdl", "models/weapons/w_slam.mdl", 11, -1, -1, -1),
        "weapon_bugbait" => w("models/weapons/c_bugbait.mdl", "models/weapons/w_bugbait.mdl", -1, -1, -1, -1),
        "weapon_physcannon" => w("models/weapons/c_physcannon.mdl", "models/weapons/w_physics.mdl", -1, -1, -1, -1),
        "weapon_physgun" => EngineWeapon { skin: 1, ..w("models/weapons/c_superphyscannon.mdl", "models/weapons/w_physics.mdl", -1, -1, -1, -1) },
        "weapon_alyxgun" => w("models/weapons/w_alyx_gun.mdl", "models/weapons/w_alyx_gun.mdl", 3, -1, 30, -1),
        "weapon_annabelle" => w("models/weapons/w_annabelle.mdl", "models/weapons/w_annabelle.mdl", 5, -1, 2, -1),
        _ => return None,
    })
}

fn geti(g: &Game, idx: usize, name: &str) -> i32 {
    match g.world.get(idx, name) {
        Some(Value::Int(v)) => *v,
        _ => 0,
    }
}

fn handle_of(g: &Game, idx: Option<usize>) -> i32 {
    match idx {
        Some(i) => g.handle(i) as i32,
        None => EHANDLE_INVALID as i32,
    }
}

impl Game {
    fn spawn_viewmodel(&mut self, slot: usize, n: usize) -> usize {
        let p = slot + 1;
        let ph = self.handle(p) as i32;
        let min = self.players.len() + 1;
        let Some(idx) = crate::mapents::spawn_with_template(self, "CPredictedViewModel", min) else { return 0 };
        self.classnames.insert(idx, "predicted_viewmodel".into());
        self.netstr_pending.push("predicted_viewmodel");
        self.world.set(idx, "m_nViewModelIndex", Value::Int(n as i32));
        self.world.set(idx, "m_hOwner", Value::Int(ph));
        self.world.set(idx, "m_hOwnerEntity", Value::Int(ph));
        self.world.set(idx, "m_hWeapon", Value::Int(EHANDLE_INVALID as i32));
        self.pending_created.push(idx);
        idx
    }

    fn sync_viewmodel_handles(&mut self, slot: usize) {
        let p = slot + 1;
        let Some(Some(pl)) = self.players.get(slot) else { return };
        let vms = pl.viewmodels;
        let handles: Vec<Value> = vms.iter().map(|&i| Value::Int(if i > 0 { self.handle(i) as i32 } else { EHANDLE_INVALID as i32 })).collect();
        self.world.set(p, "m_hViewModel", Value::Array(std::sync::Arc::new(handles)));
    }

    pub fn create_viewmodels(&mut self, slot: usize) {
        let have = self.players.get(slot).and_then(|p| p.as_ref()).map(|p| p.viewmodels[0]).unwrap_or(0);
        if have > 0 && self.world.ents.get(have).map(|e| e.is_some()).unwrap_or(false) {
            return;
        }
        let v = self.spawn_viewmodel(slot, 0);
        if let Some(Some(pl)) = self.players.get_mut(slot) {
            pl.viewmodels = [v, 0, 0];
        }
        self.sync_viewmodel_handles(slot);
    }

    pub fn create_viewmodels_rest(&mut self, slot: usize) {
        for n in 1..3 {
            let have = self.players.get(slot).and_then(|p| p.as_ref()).map(|p| p.viewmodels[n]).unwrap_or(0);
            if have > 0 && self.world.ents.get(have).map(|e| e.is_some()).unwrap_or(false) {
                continue;
            }
            let v = self.spawn_viewmodel(slot, n);
            if let Some(Some(pl)) = self.players.get_mut(slot) {
                pl.viewmodels[n] = v;
            }
        }
        self.sync_viewmodel_handles(slot);
    }

    pub fn player_removal_order(&self, slot: usize) -> Vec<usize> {
        let Some(Some(pl)) = self.players.get(slot) else { return Vec::new() };
        let alive = |i: usize| i > self.players.len() && self.world.ents.get(i).map(|e| e.is_some()).unwrap_or(false);
        let mut out: Vec<usize> = Vec::new();
        let mut vms: Vec<usize> = pl.viewmodels.iter().copied().filter(|&i| alive(i)).collect();
        vms.sort_unstable_by(|a, b| b.cmp(a));
        out.extend(vms);
        if let Some(h) = pl.hands.filter(|&h| alive(h)) {
            out.push(h);
        }
        out.push(slot + 1);
        out.extend(pl.weapons.iter().copied().filter(|&w| alive(w)));
        out
    }

    pub fn remove_player_children(&mut self, slot: usize) {
        let Some(Some(pl)) = self.players.get_mut(slot) else { return };
        let mut kill: Vec<usize> = pl.viewmodels.iter().copied().filter(|&i| i > 0).collect();
        kill.extend(pl.weapons.drain(..));
        kill.extend(pl.hands.take());
        pl.viewmodels = [0; 3];
        pl.active = None;
        self.world.hot_bump(slot + 1, world::HOT_WGEN);
        self.world.hot_set(slot + 1, world::HOT_ACTIVE, 0);
        for i in kill {
            if i > self.players.len() && self.world.ents[i].is_some() {
                self.world.remove(i);
                self.classnames.remove(&i);
            }
        }
    }

    pub fn weapon_model_indices(&mut self, w: usize) -> (i32, i32) {
        let vm = geti(self, w, "m_iViewModelIndex");
        let wm = geti(self, w, "m_iWorldModelIndex");
        if vm > 0 || wm > 0 {
            return (vm, wm);
        }
        let cls = self.classname(w);
        if let Some(ew) = engine_weapon(&cls) {
            let vm = self.precache(TABLE_MODELPRECACHE, ew.view);
            let wm = self.precache(TABLE_MODELPRECACHE, ew.world);
            self.world.set(w, "m_iViewModelIndex", Value::Int(vm));
            self.world.set(w, "m_iWorldModelIndex", Value::Int(wm));
            if ew.skin != 0 {
                self.world.set(w, "m_nSkin", Value::Int(ew.skin));
            }
            return (vm, wm);
        }
        (0, 0)
    }

    pub fn equip(&mut self, slot: usize, w: usize) -> bool {
        let p = slot + 1;
        if self.world.ents.get(w).map(|e| e.is_none()).unwrap_or(true) || self.world.ents[p].is_none() {
            return false;
        }
        if let Some(Some(pl)) = self.players.get(slot) {
            if pl.weapons.contains(&w) {
                return true;
            }
        }
        self.phys_remove(w);
        let ph = self.handle(p) as i32;
        let (vm, wm) = self.weapon_model_indices(w);
        let cls = self.classname(w);
        let wm_name = if wm > 0 { self.tables.tables.get(TABLE_MODELPRECACHE).and_then(|t| t.get(wm as usize)).map(|e| e.string.clone()).unwrap_or_default() } else { String::new() };
        let has_phy = wm_name.to_ascii_lowercase().strip_suffix(".mdl").is_some_and(|b| self.vfs.as_ref().is_some_and(|v| v.exists(&format!("{b}.phy"), vfs::PathId::Game)));
        let solid = if has_phy && cls != "weapon_bugbait" { 6 } else { 2 };
        let team = geti(self, p, "m_iTeamNum");
        for (k, v) in [
            ("m_hOwner", ph),
            ("m_hOwnerEntity", ph),
            ("moveparent", ph),
            ("m_iParentAttachment", 0),
            ("m_iState", WEAPON_IS_CARRIED),
            ("m_fEffects", EF_BONEMERGE | EF_BONEMERGE_FASTCULL),
            ("m_CollisionGroup", 11),
            ("m_nSolidType", solid),
            ("m_usSolidFlags", 132),
            ("m_triggerBloat", 36),
            ("m_spawnflags", 1 << 30),
            ("m_iTeamNum", team),
            ("m_bSimulatedEveryTick", 1),
            ("m_nNextThinkTick", -1),
            ("movetype", 0),
            ("m_takedamage", 1),
        ] {
            self.world.set(w, k, Value::Int(v));
        }
        if vm > 0 {
            self.world.set(w, "m_nModelIndex", Value::Int(vm));
        } else if wm > 0 {
            self.world.set(w, "m_nModelIndex", Value::Int(wm));
        }
        if let Some(ew) = engine_weapon(&cls) {
            if geti(self, w, "m_iPrimaryAmmoType") == 0 {
                self.world.set(w, "m_iPrimaryAmmoType", Value::Int(ew.ammo1));
                self.world.set(w, "m_iSecondaryAmmoType", Value::Int(ew.ammo2));
                self.world.set(w, "m_iClip1", Value::Int(ew.clip1 + 1));
                self.world.set(w, "m_iClip2", Value::Int(ew.clip2 + 1));
            }
        }
        for k in ["m_iPrimaryAmmoType", "m_iSecondaryAmmoType"] {
            if geti(self, w, k) == 0 {
                self.world.set(w, k, Value::Int(-1));
            }
        }
        self.world.set(w, "m_vecOrigin", Value::Vector([0.0; 3]));
        self.world.set(w, "m_angRotation", Value::Vector([0.0; 3]));
        let wh = self.handle(w) as i32;
        for i in 0..MAX_WEAPONS {
            let name = format!("m_hMyWeapons.{i:03}");
            let cur = geti(self, p, &name);
            if cur & 0x7f_ffff == EHANDLE_INVALID as i32 || cur == 0 {
                self.world.set(p, &name, Value::Int(wh));
                break;
            }
        }
        if let Some(Some(pl)) = self.players.get_mut(slot) {
            pl.weapons.push(w);
        }
        self.world.hot_bump(p, world::HOT_WGEN);
        true
    }

    pub fn strip_weapon(&mut self, slot: usize, w: usize) {
        let p = slot + 1;
        let was_active = matches!(self.players.get(slot), Some(Some(pl)) if pl.active == Some(w));
        if let Some(Some(pl)) = self.players.get_mut(slot) {
            pl.weapons.retain(|&x| x != w);
        }
        self.world.hot_bump(p, world::HOT_WGEN);
        if was_active {
            self.set_active_weapon(slot, None);
        }
        if self.world.ents[w].is_some() {
            let wh = self.handle(w) as i32;
            for i in 0..MAX_WEAPONS {
                let name = format!("m_hMyWeapons.{i:03}");
                if geti(self, p, &name) == wh {
                    self.world.set(p, &name, Value::Int(EHANDLE_INVALID as i32));
                }
            }
            for (k, v) in [("m_hOwner", EHANDLE_INVALID as i32), ("m_hOwnerEntity", EHANDLE_INVALID as i32), ("moveparent", EHANDLE_INVALID as i32), ("m_iState", 0), ("m_fEffects", 0), ("m_CollisionGroup", 0)] {
                self.world.set(w, k, Value::Int(v));
            }
            let (_, wm) = self.weapon_model_indices(w);
            if wm > 0 {
                self.world.set(w, "m_nModelIndex", Value::Int(wm));
            }
        } else {
            let live: Vec<i32> = (0..MAX_WEAPONS).map(|i| geti(self, p, &format!("m_hMyWeapons.{i:03}"))).collect();
            for (i, h) in live.into_iter().enumerate() {
                let idx = (h & 0x1fff) as usize;
                if h & 0x7f_ffff != EHANDLE_INVALID as i32 && h != 0 && self.world.ents.get(idx).map(|e| e.is_none()).unwrap_or(true) {
                    self.world.set(p, &format!("m_hMyWeapons.{i:03}"), Value::Int(EHANDLE_INVALID as i32));
                }
            }
        }
    }

    pub fn set_active_weapon(&mut self, slot: usize, w: Option<usize>) {
        let p = slot + 1;
        let Some(Some(pl)) = self.players.get(slot) else { return };
        let old = pl.active;
        let vm0 = pl.viewmodels[0];
        if old == w {
            return;
        }
        if let Some(o) = old {
            if self.world.ents[o].is_some() {
                self.world.set(o, "m_iState", Value::Int(WEAPON_IS_CARRIED));
                let fx = geti(self, o, "m_fEffects");
                self.world.set(o, "m_fEffects", Value::Int(fx | EF_NODRAW));
            }
        }
        let w = w.filter(|&x| self.world.ents.get(x).map(|e| e.is_some()).unwrap_or(false));
        if let Some(n) = w {
            self.world.set(n, "m_iState", Value::Int(WEAPON_IS_ACTIVE));
            let fx = geti(self, n, "m_fEffects");
            self.world.set(n, "m_fEffects", Value::Int(fx & !EF_NODRAW));
        }
        let oh = handle_of(self, old.filter(|&o| self.world.ents[o].is_some()));
        let nh = handle_of(self, w);
        self.world.set(p, "m_hActiveWeapon", Value::Int(nh));
        if old.is_some() {
            self.world.set(p, "m_hLastWeapon", Value::Int(oh));
        }
        if vm0 > 0 && self.world.ents[vm0].is_some() {
            let vm_model = match w {
                Some(n) => self.weapon_model_indices(n).0,
                None => 0,
            };
            self.world.set(vm0, "m_nModelIndex", Value::Int(vm_model));
            self.world.set(vm0, "m_hWeapon", Value::Int(nh));
        }
        if let Some(Some(pl)) = self.players.get_mut(slot) {
            pl.active = w;
        }
        self.world.hot_set(slot + 1, world::HOT_ACTIVE, w.map(|x| x as i32 + 1).unwrap_or(0));
    }

    pub fn owner_slot_of_weapon(&self, w: usize) -> Option<usize> {
        self.players.iter().position(|p| p.as_ref().map(|p| p.weapons.contains(&w)).unwrap_or(false))
    }
}

