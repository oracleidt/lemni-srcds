use crate::game::Game;
use parking_lot::Mutex;
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, OnceLock};

pub static STREAM_POLICY: Mutex<Option<HashMap<usize, (f32, u32)>>> = Mutex::new(None);
pub static VOICE_OVERRIDE: Mutex<Option<HashMap<(usize, usize), u8>>> = Mutex::new(None);
pub static VOICE_LEVELS: Mutex<Option<HashMap<(usize, usize), u8>>> = Mutex::new(None);
pub static TRAFFIC: Mutex<Vec<Option<[u64; 4]>>> = Mutex::new(Vec::new());
static MAX_PLAYERS: AtomicUsize = AtomicUsize::new(0);
static GAME: OnceLock<Arc<Mutex<Game>>> = OnceLock::new();

fn traffic(slot: usize) -> Option<[u64; 4]> {
    TRAFFIC.lock().get(slot).copied().flatten()
}

fn acoustic_loss(a: [f32; 3], b: [f32; 3]) -> Option<f32> {
    let g = GAME.get()?;
    let mut g = g.try_lock()?;
    let np = g.players.len();
    let occ = g.esp_occluders(np);
    Some(g.ac_pair_loss(&occ, a, b))
}

fn voice_set_level(listener: usize, talker: usize, level: i32) -> bool {
    let mut o = VOICE_OVERRIDE.lock();
    let m = o.get_or_insert_with(HashMap::new);
    if level < 0 {
        m.remove(&(listener, talker));
    } else {
        m.insert((listener, talker), level.clamp(0, crate::voicefx::MUTED as i32) as u8);
    }
    true
}

fn voice_get_level(listener: usize, talker: usize) -> i32 {
    if let Some(v) = VOICE_OVERRIDE.lock().as_ref().and_then(|m| m.get(&(listener, talker)).copied()) {
        return v as i32;
    }
    VOICE_LEVELS.lock().as_ref().and_then(|m| m.get(&(listener, talker)).copied()).unwrap_or(0) as i32
}

fn stream_policy(index: usize, distance: f32) -> bool {
    let Some(g) = GAME.get() else { return false };
    let Some(g) = g.try_lock() else { return false };
    let Some(serial) = g.world.ents.get(index).and_then(|e| e.as_ref()).map(|e| e.serial) else { return false };
    drop(g);
    let mut p = STREAM_POLICY.lock();
    let m = p.get_or_insert_with(HashMap::new);
    if distance == 0.0 {
        m.remove(&index);
    } else {
        m.insert(index, (distance, serial));
    }
    true
}

fn max_players() -> usize {
    MAX_PLAYERS.load(Ordering::Relaxed)
}

pub fn install(game: Arc<Mutex<Game>>, max: usize) {
    MAX_PLAYERS.store(max, Ordering::Relaxed);
    let _ = GAME.set(game);
    let _ = gmod::native::api::HOST.set(gmod::native::api::Host { traffic, acoustic_loss, voice_set_level, voice_get_level, stream_policy, max_players });
}

pub fn voice_override(listener: usize, talker: usize) -> Option<u8> {
    VOICE_OVERRIDE.lock().as_ref().and_then(|m| m.get(&(listener, talker)).copied())
}

pub fn has_voice_overrides() -> bool {
    VOICE_OVERRIDE.lock().as_ref().is_some_and(|m| !m.is_empty())
}
