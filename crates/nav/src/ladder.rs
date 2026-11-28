use crate::area::AreaIdx;
use crate::math::Vec3;
use crate::types::{LadderConnection, NavDir};

#[derive(Clone, Debug, PartialEq)]
pub struct NavLadder {
    pub(crate) id: u32,
    pub width: f32,
    pub top: Vec3,
    pub bottom: Vec3,
    pub length: f32,
    pub dir: u32,
    pub dangling: Option<bool>,
    pub top_forward: Option<AreaIdx>,
    pub top_left: Option<AreaIdx>,
    pub top_right: Option<AreaIdx>,
    pub top_behind: Option<AreaIdx>,
    pub bottom_area: Option<AreaIdx>,
}

impl NavLadder {
    pub(crate) fn blank(id: u32) -> NavLadder {
        NavLadder {
            id,
            width: 0.0,
            top: Vec3::ZERO,
            bottom: Vec3::ZERO,
            length: 0.0,
            dir: 0,
            dangling: None,
            top_forward: None,
            top_left: None,
            top_right: None,
            top_behind: None,
            bottom_area: None,
        }
    }

    #[inline]
    pub fn id(&self) -> u32 {
        self.id
    }

    pub fn direction(&self) -> Option<NavDir> {
        NavDir::from_index(self.dir as usize)
    }

    pub fn normal(&self) -> Vec3 {
        match self.direction() {
            Some(d) => {
                let (x, y) = d.vector_2d();
                Vec3::new(x, y, 0.0)
            }
            None => Vec3::ZERO,
        }
    }

    pub fn connection(&self, which: LadderConnection) -> Option<AreaIdx> {
        match which {
            LadderConnection::TopForward => self.top_forward,
            LadderConnection::TopLeft => self.top_left,
            LadderConnection::TopRight => self.top_right,
            LadderConnection::TopBehind => self.top_behind,
            LadderConnection::Bottom => self.bottom_area,
        }
    }

    pub fn connection_mut(&mut self, which: LadderConnection) -> &mut Option<AreaIdx> {
        match which {
            LadderConnection::TopForward => &mut self.top_forward,
            LadderConnection::TopLeft => &mut self.top_left,
            LadderConnection::TopRight => &mut self.top_right,
            LadderConnection::TopBehind => &mut self.top_behind,
            LadderConnection::Bottom => &mut self.bottom_area,
        }
    }

    pub fn connected_areas(&self) -> [Option<AreaIdx>; 5] {
        [self.top_forward, self.top_left, self.top_right, self.top_behind, self.bottom_area]
    }

    pub(crate) fn connected_areas_mut(&mut self) -> [&mut Option<AreaIdx>; 5] {
        [
            &mut self.top_forward,
            &mut self.top_left,
            &mut self.top_right,
            &mut self.top_behind,
            &mut self.bottom_area,
        ]
    }

    pub fn is_connected_to(&self, area: AreaIdx) -> bool {
        self.connected_areas().contains(&Some(area))
    }

    pub fn pos_at_height(&self, height: f32) -> Vec3 {
        if height < self.bottom.z {
            return self.bottom;
        }
        if height > self.top.z || self.top.z == self.bottom.z {
            return self.top;
        }
        let percent = (height - self.bottom.z) / (self.top.z - self.bottom.z);
        self.top * percent + self.bottom * (1.0 - percent)
    }
}
