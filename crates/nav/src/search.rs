use std::cmp::Ordering;
use std::collections::BinaryHeap;

use crate::area::AreaIdx;
use crate::mesh::NavMesh;
use crate::types::Traverse;

pub(crate) const NO_PARENT: u32 = u32::MAX;

#[derive(Clone, Copy, Debug)]
struct OpenEntry {
    cost: f32,
    seq: u64,
    idx: u32,
    ver: u32,
}

impl PartialEq for OpenEntry {
    fn eq(&self, o: &Self) -> bool {
        self.cmp(o) == Ordering::Equal
    }
}

impl Eq for OpenEntry {}

impl PartialOrd for OpenEntry {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}

impl Ord for OpenEntry {
    fn cmp(&self, o: &Self) -> Ordering {
        o.cost.total_cmp(&self.cost).then_with(|| o.seq.cmp(&self.seq))
    }
}

#[derive(Clone, Debug)]
pub(crate) struct SearchState {
    pub(crate) master: u32,
    pub(crate) mark: Vec<u32>,
    pub(crate) open_mark: Vec<u32>,
    pub(crate) cost_so_far: Vec<f32>,
    pub(crate) total_cost: Vec<f32>,
    pub(crate) path_length: Vec<f32>,
    pub(crate) parent: Vec<u32>,
    pub(crate) parent_how: Vec<u8>,
    ver: Vec<u32>,
    heap: BinaryHeap<OpenEntry>,
    seq: u64,
    open_count: usize,
}

impl SearchState {
    pub(crate) fn new(n: usize) -> SearchState {
        let mut s = SearchState {
            master: 1,
            mark: Vec::new(),
            open_mark: Vec::new(),
            cost_so_far: Vec::new(),
            total_cost: Vec::new(),
            path_length: Vec::new(),
            parent: Vec::new(),
            parent_how: Vec::new(),
            ver: Vec::new(),
            heap: BinaryHeap::new(),
            seq: 0,
            open_count: 0,
        };
        s.resize(n);
        s
    }

    pub(crate) fn resize(&mut self, n: usize) {
        self.mark.resize(n, 0);
        self.open_mark.resize(n, 0);
        self.cost_so_far.resize(n, 0.0);
        self.total_cost.resize(n, 0.0);
        self.path_length.resize(n, 0.0);
        self.parent.resize(n, NO_PARENT);
        self.parent_how.resize(n, Traverse::NumTraverseTypes as u8);
        self.ver.resize(n, 0);
    }

    pub(crate) fn remove_at(&mut self, i: usize) {
        self.mark.remove(i);
        self.open_mark.remove(i);
        self.cost_so_far.remove(i);
        self.total_cost.remove(i);
        self.path_length.remove(i);
        self.parent.remove(i);
        self.parent_how.remove(i);
        self.ver.remove(i);
        let r = i as u32;
        for p in self.parent.iter_mut() {
            if *p == r {
                *p = NO_PARENT;
            } else if *p != NO_PARENT && *p > r {
                *p -= 1;
            }
        }
        self.heap.clear();
        self.open_count = 0;
        self.new_marker();
    }

    pub(crate) fn new_marker(&mut self) {
        self.master = self.master.wrapping_add(1);
        if self.master == 0 {
            self.mark.iter_mut().for_each(|m| *m = 0);
            self.open_mark.iter_mut().for_each(|m| *m = 0);
            self.master = 1;
        }
    }

    pub(crate) fn clear(&mut self) {
        self.new_marker();
        self.heap.clear();
        self.open_count = 0;
    }

    #[inline]
    pub(crate) fn is_open(&self, i: usize) -> bool {
        self.open_mark[i] == self.master
    }

    #[inline]
    pub(crate) fn is_marked(&self, i: usize) -> bool {
        self.mark[i] == self.master
    }

    #[inline]
    pub(crate) fn push_open(&mut self, i: usize) {
        if self.is_open(i) {
            return;
        }
        self.open_mark[i] = self.master;
        self.open_count += 1;
        self.push_entry(i);
    }

    #[inline]
    fn push_entry(&mut self, i: usize) {
        self.ver[i] = self.ver[i].wrapping_add(1);
        let e = OpenEntry { cost: self.total_cost[i], seq: self.seq, idx: i as u32, ver: self.ver[i] };
        self.seq += 1;
        self.heap.push(e);
    }

    #[inline]
    pub(crate) fn update_open(&mut self, i: usize) {
        if self.is_open(i) {
            self.push_entry(i);
        }
    }

    #[inline]
    pub(crate) fn pop_open(&mut self) -> Option<usize> {
        while let Some(e) = self.heap.pop() {
            let i = e.idx as usize;
            if i < self.open_mark.len() && self.open_mark[i] == self.master && self.ver[i] == e.ver {
                self.open_mark[i] = 0;
                self.open_count -= 1;
                return Some(i);
            }
        }
        None
    }

    pub(crate) fn remove_open(&mut self, i: usize) {
        if self.is_open(i) {
            self.open_mark[i] = 0;
            self.open_count -= 1;
        }
    }

    #[inline]
    pub(crate) fn open_is_empty(&self) -> bool {
        self.open_count == 0
    }
}

impl NavMesh {
    pub fn clear_search_lists(&mut self) {
        self.search.clear();
    }

    pub fn make_new_marker(&mut self) {
        self.search.new_marker();
    }

    pub fn add_to_open_list(&mut self, a: AreaIdx) {
        self.search.push_open(a.index());
    }

    pub fn update_on_open_list(&mut self, a: AreaIdx) {
        self.search.update_open(a.index());
    }

    pub fn remove_from_open_list(&mut self, a: AreaIdx) {
        self.search.remove_open(a.index());
    }

    pub fn pop_open_list(&mut self) -> Option<AreaIdx> {
        self.search.pop_open().map(|i| AreaIdx(i as u32))
    }

    pub fn is_open_list_empty(&self) -> bool {
        self.search.open_is_empty()
    }

    pub fn is_open(&self, a: AreaIdx) -> bool {
        self.search.is_open(a.index())
    }

    pub fn is_closed(&self, a: AreaIdx) -> bool {
        self.search.is_marked(a.index()) && !self.search.is_open(a.index())
    }

    pub fn is_marked(&self, a: AreaIdx) -> bool {
        self.search.is_marked(a.index())
    }

    pub fn mark(&mut self, a: AreaIdx) {
        let m = self.search.master;
        self.search.mark[a.index()] = m;
    }

    pub fn add_to_closed_list(&mut self, a: AreaIdx) {
        self.mark(a);
    }

    pub fn remove_from_closed_list(&mut self, _a: AreaIdx) {}

    pub fn cost_so_far(&self, a: AreaIdx) -> f32 {
        self.search.cost_so_far[a.index()]
    }

    pub fn set_cost_so_far(&mut self, a: AreaIdx, v: f32) {
        self.search.cost_so_far[a.index()] = v;
    }

    pub fn total_cost(&self, a: AreaIdx) -> f32 {
        self.search.total_cost[a.index()]
    }

    pub fn set_total_cost(&mut self, a: AreaIdx, v: f32) {
        self.search.total_cost[a.index()] = v;
    }

    pub fn path_length_so_far(&self, a: AreaIdx) -> f32 {
        self.search.path_length[a.index()]
    }

    pub fn set_path_length_so_far(&mut self, a: AreaIdx, v: f32) {
        self.search.path_length[a.index()] = v;
    }

    pub fn parent(&self, a: AreaIdx) -> Option<AreaIdx> {
        let p = self.search.parent[a.index()];
        if p == NO_PARENT || p as usize >= self.areas.len() {
            None
        } else {
            Some(AreaIdx(p))
        }
    }

    pub fn parent_how(&self, a: AreaIdx) -> Traverse {
        Traverse::from_u8(self.search.parent_how[a.index()])
    }

    pub fn set_parent(&mut self, a: AreaIdx, parent: Option<AreaIdx>, how: Traverse) {
        self.search.parent[a.index()] = parent.map(|p| p.0).unwrap_or(NO_PARENT);
        self.search.parent_how[a.index()] = how as u8;
    }
}
