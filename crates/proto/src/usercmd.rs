use bitbuf::{BitReader, BitWriter};

pub const MAX_TOTAL_COMMANDS: u32 = 62;

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct UserCmd {
    pub command_number: i32,
    pub tick_count: i32,
    pub viewangles: [f32; 3],
    pub forwardmove: f32,
    pub sidemove: f32,
    pub upmove: f32,
    pub buttons: i32,
    pub impulse: u8,
    pub weaponselect: u32,
    pub weaponsubtype: u32,
    pub mousedx: i16,
    pub mousedy: i16,
    pub extra5: [u8; 5],
    pub mousewheel: i8,
    pub world_click: bool,
    pub world_click_dir: [f32; 3],
    pub flag_3a: bool,
    pub motion_sensor: Option<[[f32; 3]; 20]>,
}

impl UserCmd {
    pub fn read(r: &mut BitReader, from: &UserCmd) -> bitbuf::Result<UserCmd> {
        let mut c = *from;
        c.command_number = if r.read_bit()? { r.read_u32()? as i32 } else { from.command_number.wrapping_add(1) };
        c.tick_count = if r.read_bit()? { r.read_u32()? as i32 } else { from.tick_count.wrapping_add(1) };
        for i in 0..3 {
            if r.read_bit()? {
                c.viewangles[i] = r.read_f32()?;
            }
        }
        if r.read_bit()? {
            c.forwardmove = r.read_f32()?;
        }
        if r.read_bit()? {
            c.sidemove = r.read_f32()?;
        }
        if r.read_bit()? {
            c.upmove = r.read_f32()?;
        }
        if r.read_bit()? {
            c.buttons = r.read_u32()? as i32;
        }
        if r.read_bit()? {
            c.impulse = r.read_u8()?;
        }
        if r.read_bit()? {
            c.weaponselect = r.read_ubits(13)?;
            if r.read_bit()? {
                c.weaponsubtype = r.read_ubits(6)?;
            }
        }
        if r.read_bit()? {
            c.mousedx = r.read_i16()?;
        }
        if r.read_bit()? {
            c.mousedy = r.read_i16()?;
        }
        if r.read_bit()? {
            c.extra5 = [0; 5];
            for i in 0..5 {
                let b = r.read_u8()?;
                if b == 0 {
                    break;
                }
                c.extra5[i] = b;
            }
        }
        if r.read_bit()? {
            c.mousewheel = r.read_i8()?;
        }
        c.world_click = r.read_bit()?;
        if r.read_bit()? {
            c.world_click_dir = [r.read_i16()? as f32 * 0.001, r.read_i16()? as f32 * 0.001, r.read_i16()? as f32 * 0.001];
        }
        c.flag_3a = r.read_bit()?;
        if r.read_bit()? {
            let mut m = [[0.0f32; 3]; 20];
            for v in m.iter_mut() {
                let p = r.read_bit_vec3_coord()?;
                *v = [p[0] / 512.0, p[1] / 512.0, p[2] / 512.0];
            }
            c.motion_sensor = Some(m);
        }
        r.read_bit()?;
        Ok(c)
    }

    pub fn write(&self, w: &mut BitWriter, from: &UserCmd) {
        let changed_i = |w: &mut BitWriter, cond: bool| w.write_bit(cond);
        if self.command_number != from.command_number.wrapping_add(1) {
            changed_i(w, true);
            w.write_u32(self.command_number as u32);
        } else {
            changed_i(w, false);
        }
        if self.tick_count != from.tick_count.wrapping_add(1) {
            changed_i(w, true);
            w.write_u32(self.tick_count as u32);
        } else {
            changed_i(w, false);
        }
        for i in 0..3 {
            if self.viewangles[i] != from.viewangles[i] {
                w.write_bit(true);
                w.write_f32(self.viewangles[i]);
            } else {
                w.write_bit(false);
            }
        }
        for (a, b) in [(self.forwardmove, from.forwardmove), (self.sidemove, from.sidemove), (self.upmove, from.upmove)] {
            if a != b {
                w.write_bit(true);
                w.write_f32(a);
            } else {
                w.write_bit(false);
            }
        }
        if self.buttons != from.buttons {
            w.write_bit(true);
            w.write_u32(self.buttons as u32);
        } else {
            w.write_bit(false);
        }
        if self.impulse != from.impulse {
            w.write_bit(true);
            w.write_u8(self.impulse);
        } else {
            w.write_bit(false);
        }
        if self.weaponselect != from.weaponselect {
            w.write_bit(true);
            w.write_ubits(self.weaponselect, 13);
            if self.weaponsubtype != from.weaponsubtype {
                w.write_bit(true);
                w.write_ubits(self.weaponsubtype, 6);
            } else {
                w.write_bit(false);
            }
        } else {
            w.write_bit(false);
        }
        if self.mousedx != from.mousedx {
            w.write_bit(true);
            w.write_i16(self.mousedx);
        } else {
            w.write_bit(false);
        }
        if self.mousedy != from.mousedy {
            w.write_bit(true);
            w.write_i16(self.mousedy);
        } else {
            w.write_bit(false);
        }
        w.write_bit(false);
        if self.mousewheel != from.mousewheel {
            w.write_bit(true);
            w.write_i8(self.mousewheel);
        } else {
            w.write_bit(false);
        }
        w.write_bit(self.world_click);
        w.write_bit(false);
        w.write_bit(self.flag_3a);
        w.write_bit(false);
        w.write_bit(false);
    }
}

pub fn read_move(data: &[u8], bits: usize, new: u32, backup: u32) -> bitbuf::Result<Vec<UserCmd>> {
    let total = new + backup;
    if total > MAX_TOTAL_COMMANDS || new > total {
        return Err(bitbuf::BitError::Overflow { pos: 0, want: 0, len: 0 });
    }
    let mut r = BitReader::with_bits(data, bits);
    let mut out = Vec::with_capacity(total as usize);
    let mut from = UserCmd::default();
    for _ in 0..total {
        let c = UserCmd::read(&mut r, &from)?;
        out.push(c);
        from = c;
    }
    Ok(out)
}
