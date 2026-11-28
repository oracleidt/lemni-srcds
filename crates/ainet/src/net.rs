use crate::hull::*;

pub const AINET_VERSION_NUMBER: i32 = 37;
pub const MAX_NODES: usize = 1500;
pub const AI_MAX_NODE_LINKS: usize = 30;
pub const NO_NODE: i32 = -1;

pub const NODE_ANY: u8 = 0;
pub const NODE_DELETED: u8 = 1;
pub const NODE_GROUND: u8 = 2;
pub const NODE_AIR: u8 = 3;
pub const NODE_CLIMB: u8 = 4;
pub const NODE_WATER: u8 = 5;

pub const NODE_CLIMB_BOTTOM: u32 = 1 << 0;
pub const NODE_CLIMB_ON: u32 = 1 << 1;
pub const NODE_CLIMB_OFF_FORWARD: u32 = 1 << 2;
pub const NODE_CLIMB_OFF_LEFT: u32 = 1 << 3;
pub const NODE_CLIMB_OFF_RIGHT: u32 = 1 << 4;
pub const NODE_CLIMB_EXIT: u32 = NODE_CLIMB_OFF_FORWARD | NODE_CLIMB_OFF_LEFT | NODE_CLIMB_OFF_RIGHT;
pub const NODE_ENT_FLAGS_SHIFT: u32 = 5;
pub const NODE_DONT_DROP: u32 = 1 << 14;
pub const NODE_FALLEN: u32 = 0x8000_0000;

pub const ZONE_UNKNOWN: i16 = 0;
pub const ZONE_SOLO: i16 = 1;
pub const ZONE_UNIVERSAL: i16 = 3;
pub const ZONE_FIRST: i16 = 4;

pub const LINK_STALE_SUGGESTED: u8 = 0x01;
pub const LINK_OFF: u8 = 0x02;

pub const MAX_NODE_LINK_DIST: f32 = 60.0 * 12.0;
pub const MAX_AIR_NODE_LINK_DIST: f32 = 120.0 * 12.0;
pub const NODE_CLIMB_OFFSET: f32 = 8.0;

#[derive(Clone, Debug)]
pub struct Node {
    pub origin: [f32; 3],
    pub yaw: f32,
    pub voffset: [f32; NUM_HULLS],
    pub ntype: u8,
    pub info: u32,
    pub zone: i16,
    pub links: Vec<u32>,
    pub hint: i32,
    pub next_use: f32,
}

impl Node {
    pub fn new(origin: [f32; 3], yaw: f32) -> Node {
        Node { origin, yaw, voffset: [0.0; NUM_HULLS], ntype: NODE_GROUND, info: 0, zone: ZONE_UNKNOWN, links: Vec::new(), hint: -1, next_use: 0.0 }
    }

    pub fn position(&self, hull: usize) -> [f32; 3] {
        let o = self.origin;
        match self.ntype {
            NODE_CLIMB => {
                let shift = 0.5 * hull_length(hull) + NODE_CLIMB_OFFSET;
                let r = self.yaw.to_radians();
                let dir = [r.cos(), r.sin(), 0.0];
                let left = [dir[1], -dir[0], 0.0];
                let p = if self.info & NODE_CLIMB_OFF_FORWARD != 0 {
                    [o[0] + shift * dir[0], o[1] + shift * dir[1], o[2]]
                } else if self.info & NODE_CLIMB_OFF_LEFT != 0 {
                    [o[0] - 2.0 * shift * left[0] - shift * dir[0], o[1] - 2.0 * shift * left[1] - shift * dir[1], o[2]]
                } else if self.info & NODE_CLIMB_OFF_RIGHT != 0 {
                    [o[0] + 2.0 * shift * left[0] - shift * dir[0], o[1] + 2.0 * shift * left[1] - shift * dir[1], o[2]]
                } else {
                    [o[0] - shift * dir[0], o[1] - shift * dir[1], o[2]]
                };
                [p[0], p[1], p[2] + self.voffset[hull]]
            }
            NODE_GROUND => [o[0], o[1], o[2] + self.voffset[hull]],
            _ => o,
        }
    }

    pub fn is_locked(&self, now: f32) -> bool {
        self.next_use > now
    }
}

#[derive(Clone, Debug)]
pub struct Link {
    pub src: u16,
    pub dst: u16,
    pub moves: [u8; NUM_HULLS],
    pub info: u8,
    pub stale_expires: f32,
    pub dynamic: i32,
}

impl Link {
    pub fn dest_of(&self, from: usize) -> usize {
        if self.src as usize == from {
            self.dst as usize
        } else {
            self.src as usize
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Hint {
    pub name: String,
    pub pos: [f32; 3],
    pub yaw: f32,
    pub hint_type: i32,
    pub group: String,
    pub activity: String,
    pub node: i32,
    pub wc_id: i32,
    pub target_wc: i32,
    pub target_node: i32,
    pub disabled: bool,
    pub ignore_facing: i32,
    pub min_state: i32,
    pub max_state: i32,
    pub fov: f32,
    pub spawnflags: i32,
    pub owner: i32,
    pub next_use: f32,
}

#[derive(Clone, Debug, Default)]
pub struct DynLink {
    pub name: String,
    pub start_wc: i32,
    pub end_wc: i32,
    pub on: bool,
    pub allow_use: String,
    pub invert_allow: bool,
    pub link: i32,
}

#[derive(Clone, Debug, Default)]
pub struct Network {
    pub nodes: Vec<Node>,
    pub links: Vec<Link>,
    pub wc_ids: Vec<i32>,
    pub map_version: i32,
    pub hints: Vec<Hint>,
    pub dynlinks: Vec<DynLink>,
    pub from_file: bool,
    pub rebuilt: bool,
}

#[derive(Debug)]
pub enum AinError {
    OutOfDate,
    MapVersion(i32),
    Corrupt,
}

struct Rd<'a> {
    d: &'a [u8],
    p: usize,
}

impl<'a> Rd<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], AinError> {
        if self.p + n > self.d.len() {
            return Err(AinError::Corrupt);
        }
        let s = &self.d[self.p..self.p + n];
        self.p += n;
        Ok(s)
    }
    fn i32(&mut self) -> Result<i32, AinError> {
        Ok(i32::from_le_bytes(self.take(4)?.try_into().unwrap()))
    }
    fn f32(&mut self) -> Result<f32, AinError> {
        Ok(f32::from_le_bytes(self.take(4)?.try_into().unwrap()))
    }
    fn u16(&mut self) -> Result<u16, AinError> {
        Ok(u16::from_le_bytes(self.take(2)?.try_into().unwrap()))
    }
    fn i16(&mut self) -> Result<i16, AinError> {
        Ok(i16::from_le_bytes(self.take(2)?.try_into().unwrap()))
    }
    fn u8(&mut self) -> Result<u8, AinError> {
        Ok(self.take(1)?[0])
    }
}

impl Network {
    pub fn num_nodes(&self) -> usize {
        self.nodes.len()
    }

    pub fn add_node(&mut self, origin: [f32; 3], yaw: f32) -> usize {
        if self.nodes.len() >= MAX_NODES {
            self.nodes.pop();
            self.wc_ids.truncate(self.nodes.len());
        }
        self.nodes.push(Node::new(origin, yaw));
        self.wc_ids.push(0);
        self.nodes.len() - 1
    }

    pub fn create_link(&mut self, src: usize, dst: usize) -> Option<usize> {
        if src == dst || src >= self.nodes.len() || dst >= self.nodes.len() {
            return None;
        }
        if self.nodes[src].links.len() == AI_MAX_NODE_LINKS || self.nodes[dst].links.len() == AI_MAX_NODE_LINKS {
            return None;
        }
        let id = self.links.len();
        self.links.push(Link { src: src as u16, dst: dst as u16, moves: [0; NUM_HULLS], info: 0, stale_expires: 0.0, dynamic: -1 });
        self.nodes[src].links.push(id as u32);
        self.nodes[dst].links.push(id as u32);
        Some(id)
    }

    pub fn has_link(&self, node: usize, other: usize) -> Option<usize> {
        self.nodes[node].links.iter().map(|&l| l as usize).find(|&l| self.links[l].dest_of(node) == other)
    }

    pub fn load(data: &[u8], map_version: i32) -> Result<Network, AinError> {
        if data.len() >= 3 && &data[0..3] == b"Ver" {
            return Err(AinError::OutOfDate);
        }
        let mut r = Rd { d: data, p: 0 };
        let version = r.i32()?;
        if version != AINET_VERSION_NUMBER {
            return Err(AinError::OutOfDate);
        }
        let mapversion = r.i32()?;
        if mapversion != map_version {
            return Err(AinError::MapVersion(mapversion));
        }
        let n = r.i32()?;
        if n < 0 || n as usize > MAX_NODES {
            return Err(AinError::Corrupt);
        }
        let mut net = Network { map_version: mapversion, from_file: true, ..Default::default() };
        for _ in 0..n {
            let o = [r.f32()?, r.f32()?, r.f32()?];
            let yaw = r.f32()?;
            let id = net.add_node(o, yaw);
            let nd = &mut net.nodes[id];
            for h in 0..NUM_HULLS {
                nd.voffset[h] = r.f32()?;
            }
            nd.ntype = r.u8()?;
            nd.info = r.u16()? as u32;
            nd.zone = r.i16()?;
        }
        let nl = r.i32()?;
        if nl < 0 {
            return Err(AinError::Corrupt);
        }
        for _ in 0..nl {
            let s = r.i16()? as i32;
            let d = r.i16()? as i32;
            let mut moves = [0u8; NUM_HULLS];
            moves.copy_from_slice(r.take(NUM_HULLS)?);
            if s >= 0 && d >= 0 {
                if let Some(l) = net.create_link(s as usize, d as usize) {
                    net.links[l].moves = moves;
                }
            }
        }
        for i in 0..net.nodes.len() {
            net.wc_ids[i] = r.i32()?;
        }
        Ok(net)
    }

    pub fn save(&self) -> Vec<u8> {
        let mut b = Vec::with_capacity(16 + self.nodes.len() * 65 + self.links.len() * 14);
        b.extend_from_slice(&AINET_VERSION_NUMBER.to_le_bytes());
        b.extend_from_slice(&self.map_version.to_le_bytes());
        b.extend_from_slice(&(self.nodes.len() as i32).to_le_bytes());
        let mut total = 0i32;
        for (i, n) in self.nodes.iter().enumerate() {
            for v in n.origin {
                b.extend_from_slice(&v.to_le_bytes());
            }
            b.extend_from_slice(&n.yaw.to_le_bytes());
            for v in n.voffset {
                b.extend_from_slice(&v.to_le_bytes());
            }
            b.push(n.ntype);
            b.extend_from_slice(&(n.info as u16).to_le_bytes());
            b.extend_from_slice(&n.zone.to_le_bytes());
            total += n.links.iter().filter(|&&l| self.links[l as usize].src as usize == i).count() as i32;
        }
        b.extend_from_slice(&total.to_le_bytes());
        for (i, n) in self.nodes.iter().enumerate() {
            for &l in &n.links {
                let lk = &self.links[l as usize];
                if lk.src as usize == i {
                    b.extend_from_slice(&(lk.src as i16).to_le_bytes());
                    b.extend_from_slice(&(lk.dst as i16).to_le_bytes());
                    b.extend_from_slice(&lk.moves);
                }
            }
        }
        for i in 0..self.nodes.len() {
            b.extend_from_slice(&self.wc_ids.get(i).copied().unwrap_or(0).to_le_bytes());
        }
        b
    }

    pub fn init_zones(&mut self) {
        let n = self.nodes.len();
        for nd in &mut self.nodes {
            nd.zone = ZONE_UNKNOWN;
        }
        for nd in &mut self.nodes {
            if nd.links.is_empty() {
                nd.zone = ZONE_SOLO;
            }
        }
        let mut cur = ZONE_FIRST;
        let mut stack = Vec::new();
        for i in 0..n {
            if self.nodes[i].zone != ZONE_UNKNOWN {
                continue;
            }
            stack.push(i);
            self.nodes[i].zone = cur;
            while let Some(k) = stack.pop() {
                for li in 0..self.nodes[k].links.len() {
                    let l = self.nodes[k].links[li] as usize;
                    let o = self.links[l].dest_of(k);
                    if self.nodes[o].zone == ZONE_UNKNOWN {
                        self.nodes[o].zone = cur;
                        stack.push(o);
                    }
                }
            }
            cur += 1;
        }
    }

    pub fn is_connected(&self, a: usize, b: usize) -> bool {
        if a >= self.nodes.len() || b >= self.nodes.len() {
            return false;
        }
        if a == b {
            return true;
        }
        let za = self.nodes[a].zone;
        let zb = self.nodes[b].zone;
        if za == ZONE_SOLO || zb == ZONE_SOLO {
            return false;
        }
        if za == ZONE_UNIVERSAL || zb == ZONE_UNIVERSAL {
            return true;
        }
        za == zb
    }

    pub fn node_by_wc(&self, wc: i32) -> Option<usize> {
        self.wc_ids.iter().position(|&w| w == wc)
    }

    pub fn attach_dynlinks(&mut self) {
        for di in 0..self.dynlinks.len() {
            let (a, b) = (self.node_by_wc(self.dynlinks[di].start_wc), self.node_by_wc(self.dynlinks[di].end_wc));
            self.dynlinks[di].link = -1;
            if let (Some(a), Some(b)) = (a, b) {
                if let Some(l) = self.has_link(a, b) {
                    self.dynlinks[di].link = l as i32;
                    self.links[l].dynamic = di as i32;
                    if self.dynlinks[di].on {
                        self.links[l].info &= !LINK_OFF;
                    } else {
                        self.links[l].info |= LINK_OFF;
                    }
                }
            }
        }
    }

    pub fn set_dynlink(&mut self, di: usize, on: bool) {
        if let Some(d) = self.dynlinks.get_mut(di) {
            d.on = on;
            if d.link >= 0 {
                let l = &mut self.links[d.link as usize];
                if on {
                    l.info &= !LINK_OFF;
                } else {
                    l.info |= LINK_OFF;
                }
            }
        }
    }

    pub fn attach_hints(&mut self) {
        for n in &mut self.nodes {
            n.hint = -1;
        }
        for (hi, h) in self.hints.iter_mut().enumerate() {
            if h.node >= 0 && (h.node as usize) < self.nodes.len() {
                self.nodes[h.node as usize].hint = hi as i32;
                h.pos = self.nodes[h.node as usize].origin;
                h.yaw = self.nodes[h.node as usize].yaw;
            } else {
                h.node = -1;
            }
        }
        for hi in 0..self.hints.len() {
            let t = self.hints[hi].target_wc;
            self.hints[hi].target_node = if t > 0 { self.node_by_wc(t).map(|n| n as i32).unwrap_or(-1) } else { -1 };
        }
    }
}
