use super::*;

const SPRING_ANCHOR: f32 = 500.0;
const TIRE_GRIP_ITERATIONS: usize = 4;
const WHEEL_SOFT_CCD: f32 = 20.0;
const TIRE_STICTION_SPEED: f32 = 2.0;

#[derive(Debug, Clone)]
pub struct CarWheel {
    pub body: BodyId,
    pub joint: Option<ConstraintId>,
    pub axle: usize,
    pub rest_local: [f32; 3],
    pub radius: f32,
    pub spring_constant: f32,
    pub spring_damping: f32,
    pub spring_damping_compression: f32,
    pub max_body_force: f32,
    pub spring_rest_length: f32,
    pub torque: f32,
    pub omega: f32,
    pub max_rotation_speed: f32,
    pub fixed: bool,
    pub steer: f32,
    pub surface: i32,
    pub friction: f32,
    pub air_time: f32,
    supported_once: bool,
}

#[derive(Debug, Clone)]
pub struct CarSystem {
    pub body: BodyId,
    pub wheels: Vec<CarWheel>,
    pub stabilizer: Vec<f32>,
    pub counter_torque_factor: f32,
    pub body_counter_torque: f32,
    pub extra_gravity_force: f32,
    pub tilt_force: f32,
    pub tilt_force_height: f32,
    pub steering_angle: f32,
    pub booster_force: f32,
    pub booster_time: f32,
    pub booster_delay: f32,
    pub powerslide: (f32, f32),
    pub smooth_yaw: f32,
}

const WHEEL_AIR_GRACE: f32 = 0.08;
const MIN_SUSPENSION_DAMPING_RATIO: f32 = 0.6;
const BODY_TILT_DAMPING: f32 = 6.0;
const SMOOTH_LAT_ACCEL: f32 = 22.0;
const SMOOTH_OVERSTEER_MARGIN: f32 = 1.15;
const SMOOTH_DRIFT_ASSIST: f32 = 0.8;
const SMOOTH_STRAIGHT_ASSIST: f32 = 4.0;
const SMOOTH_ESC_ASSIST: f32 = 4.0;
const SMOOTH_GRIP: f32 = 1.25;
const SMOOTH_OVERSTEER_SLACK: f32 = 6.0;
const SMOOTH_YAW_STRAIGHT: f32 = 0.06;
const SMOOTH_YAW_MIN_SPEED: f32 = 80.0;
const SMOOTH_YAW_ACCEL: f32 = 160.0;
const SMOOTH_YAW_SPIKE: f32 = 40.0;
const TIRE_SLIDE_FACTOR: f32 = 0.8;

fn ackermann(a: f32, track: f32, base: f32) -> f32 {
    if a.abs() < 1e-4 {
        return a;
    }
    let t = a.abs().tan();
    let r = (t * base / (t * track + base)).atan();
    if a < 0.0 {
        -r
    } else {
        r
    }
}

impl CarSystem {
    pub fn create(w: &mut PhysWorld, p: &VehicleParams, body: BodyId, user_data: u32, body_mass: f32, gravity: f32) -> Self {
        let (pos, ang) = w.get_pos_ang(body).unwrap_or(([0.0; 3], [0.0; 3]));
        let mut wheels: Vec<CarWheel> = Vec::new();
        let wpa = p.wheels_per_axle.max(0) as usize;
        let mut idx = 0usize;
        for (ai, a) in p.axles.iter().enumerate() {
            for _ in 0..wpa {
                let local = if (idx & 1) == 0 { sub(a.offset, a.wheel_offset) } else { add(a.offset, a.wheel_offset) };
                idx += 1;
                let r = a.wheel.radius;
                let wp = local_to_world(local, pos, ang);
                let inertia_scale = if a.wheel.inertia > 0.0 { a.wheel.inertia } else { 1.0 };
                let bp = BodyParams {
                    mass: a.wheel.mass.max(0.01),
                    inertia_scale,
                    rot_inertia_limit: 0.0,
                    damping: a.wheel.damping,
                    rot_damping: a.wheel.rot_damping,
                    drag: 0.0,
                    surface: a.wheel.material_index.max(0) as u16,
                    mass_center: None,
                    unit_inertia: Some([0.4 * (r * INCHES_TO_METERS).powi(2); 3]),
                    ortho_areas: [1.0; 3],
                };
                let Some(wb) = w.add_body_with(&CollisionShape::sphere(r.max(0.5)), MotionType::Dynamic, &bp, wp, ang, user_data) else { continue };
                w.set_drag_enabled(wb, false);
                if let Some(m) = w.get_material(wb) {
                    w.set_material(wb, crate::Material { friction: m.friction, elasticity: 0.0 });
                }
                w.add_nocollide(body, wb);
                w.set_wheel_chassis(wb, body);
                w.set_soft_ccd(wb, WHEEL_SOFT_CCD);
                w.set_contact_skin(wb, 0.0);
                for o in &wheels {
                    w.add_nocollide(o.body, wb);
                }
                if let Some(v) = w.get_velocity(body) {
                    w.set_velocity(wb, v);
                }
                let joint = w.add_wheel_joint(body, wb, local);
                let sal = a.wheel.spring_additional_length * INCHES_TO_METERS;
                let corner = body_mass / (p.axles.len().max(1) * wpa.max(1)) as f32;
                let min_damp = 2.0 * MIN_SUSPENSION_DAMPING_RATIO * (a.suspension.spring_constant * body_mass * corner).max(0.0).sqrt();
                let rr = (r * INCHES_TO_METERS).max(1e-3);
                wheels.push(CarWheel {
                    body: wb,
                    joint,
                    axle: ai,
                    rest_local: local,
                    radius: r,
                    spring_constant: a.suspension.spring_constant * body_mass,
                    spring_damping: a.suspension.spring_damping.max(0.0) * body_mass,
                    spring_damping_compression: (a.suspension.spring_damping_compression * body_mass).max(min_damp),
                    max_body_force: a.suspension.max_body_force * body_mass,
                    spring_rest_length: SPRING_ANCHOR + sal,
                    torque: 0.0,
                    omega: 0.0,
                    max_rotation_speed: p.engine.max_speed.max(p.engine.boost_max_speed) / rr,
                    fixed: false,
                    steer: 0.0,
                    surface: a.wheel.material_index,
                    friction: 1.0,
                    air_time: 0.0,
                    supported_once: false,
                });
            }
        }
        let stabilizer = p.axles.iter().map(|a| a.suspension.stabilizer_constant * body_mass).collect();
        let mut car = CarSystem {
            body,
            wheels,
            stabilizer,
            counter_torque_factor: p.body.counter_torque_factor,
            body_counter_torque: 0.0,
            extra_gravity_force: gravity * p.body.add_gravity * body_mass,
            tilt_force: 0.0,
            tilt_force_height: p.body.tilt_force_height * INCHES_TO_METERS,
            steering_angle: -1.0,
            booster_force: 0.0,
            booster_time: 0.0,
            booster_delay: 0.0,
            powerslide: (0.0, 0.0),
            smooth_yaw: 0.0,
        };
        car.do_steering(w, 0.0, 0.0, wpa);
        car
    }

    fn wheel_axis_world(&self, st: &BodyState, w: &CarWheel) -> [f32; 3] {
        let (s, c) = w.steer.sin_cos();
        st.dir([-c, s, 0.0])
    }

    fn update_joint(&self, wd: &mut PhysWorld, i: usize) {
        let w = &self.wheels[i];
        if let Some(j) = w.joint {
            wd.set_wheel_joint(j, w.rest_local, w.steer, w.fixed);
        }
    }

    fn track_and_base(&self) -> (f32, f32) {
        if self.wheels.len() < 4 {
            return (1.0, 1.0);
        }
        let track = -(self.wheels[0].rest_local[0] - self.wheels[1].rest_local[0]) * INCHES_TO_METERS;
        let base = (self.wheels[0].rest_local[1] - self.wheels[2].rest_local[1]).abs() * INCHES_TO_METERS;
        (track, base)
    }
}

impl CarSys for CarSystem {
    fn wheel_count(&self) -> usize {
        self.wheels.len()
    }

    fn wheel_body(&self, i: usize) -> Option<BodyId> {
        self.wheels.get(i).map(|w| w.body)
    }

    fn do_steering(&mut self, wd: &mut PhysWorld, angle: f32, _speed_ips: f32, wheels_per_axle: usize) {
        let old = self.steering_angle;
        if old == angle {
            return;
        }
        let (track, base) = self.track_and_base();

        wd.wake(self.body);
        self.steering_angle = angle;
        let n = wheels_per_axle.min(self.wheels.len());
        for i in 0..n {
            let mut a = angle;
            if ((i & 1) != 0) != (angle > 0.0) && self.wheels.len() > 3 {
                a = ackermann(self.steering_angle, track, base);
            }
            self.wheels[i].steer = a;
            self.update_joint(wd, i);
        }
        if self.wheels.len() > 4 {
            for i in 4..6.min(self.wheels.len()) {
                self.wheels[i].steer = angle * 0.5;
                self.update_joint(wd, i);
            }
        }
    }

    fn set_wheel_torque(&mut self, i: usize, torque: f32) {
        if let Some(w) = self.wheels.get_mut(i) {
            w.torque = torque;
        }
    }

    fn wheel_torque(&self, i: usize) -> f32 {
        self.wheels.get(i).map(|w| w.torque).unwrap_or(0.0)
    }

    fn wheel_omega(&self, i: usize) -> f32 {
        self.wheels.get(i).map(|w| w.omega).unwrap_or(0.0)
    }

    fn fix_wheel(&mut self, wd: &mut PhysWorld, i: usize, fix: bool) {
        if i >= self.wheels.len() || self.wheels[i].fixed == fix {
            return;
        }
        self.wheels[i].fixed = fix;
        if fix {
            if let Some(bs) = body_state(wd, self.body) {
                let axis = mv(self.wheel_axis_world(&bs, &self.wheels[i]));
                let body_w = mv(bs.angvel);
                if let Some(rb) = wd.raw_mut().bodies.get_mut(handle_of(self.wheels[i].body)) {
                    let w = rb.angvel();
                    let rel = (w - body_w).dot(axis);
                    rb.set_angvel(w - axis * rel, true);
                }
            }
        }
        self.update_joint(wd, i);
    }

    fn activate_booster(&mut self, gravity: f32, thrust: f32, duration: f32, delay: f32) {
        if (self.booster_force == 0.0 || thrust == 0.0) && self.booster_delay <= 0.0 {
            if thrust != 0.0 {
                self.booster_force = gravity * thrust;
            }
            self.booster_time = duration;
            self.booster_delay = duration + delay;
        }
    }

    fn update_booster(&mut self, dt: f32) {
        if self.booster_delay > 0.0 {
            self.booster_delay -= dt;
        }
        if self.booster_time > 0.0 {
            self.booster_time -= dt;
            if self.booster_time <= 0.0 {
                self.booster_force = 0.0;
            }
        }
    }

    fn booster_delay(&self) -> f32 {
        self.booster_delay
    }

    fn booster_time(&self) -> f32 {
        self.booster_time
    }

    fn set_powerslide(&mut self, front: f32, rear: f32) {
        self.powerslide = (front, rear);
    }

    fn set_down_force(&mut self, f: f32) {
        self.tilt_force = f;
    }

    fn update_countertorque(&mut self) {
        let mut t = 0.0;
        for w in &self.wheels {
            t -= w.torque;
        }
        self.body_counter_torque = t * self.counter_torque_factor;
    }

    fn update_throttle(&mut self, _throttle: f32) {}

    fn wheel_contact(&self, w: &PhysWorld, i: usize) -> Option<([f32; 3], i32)> {
        let b = self.wheel_body(i)?;
        let cs = w.body_contacts(b);
        let c = cs.iter().find(|c| c.other != self.body)?;
        Some((c.point, c.other_surface as i32))
    }

    fn set_wheel_surface(&mut self, w: &mut PhysWorld, i: usize, surf: i32) {
        if let Some(wh) = self.wheels.get_mut(i) {
            wh.surface = surf;
            w.set_surface(wh.body, surf.max(0) as u16);
        }
    }

    fn set_spring_length(&mut self, i: usize, length: f32) {
        if let Some(wh) = self.wheels.get_mut(i) {
            wh.spring_rest_length = length;
        }
    }

    fn set_wheel_friction(&mut self, i: usize, friction: f32) {
        if let Some(wh) = self.wheels.get_mut(i) {
            wh.friction = friction;
        }
    }

    fn simulate(&mut self, wd: &mut PhysWorld, dt: f32, _ctx: &SimContext) {
        let Some(bs) = body_state(wd, self.body) else { return };
        let up = bs.dir([0.0, 0.0, 1.0]);
        let n = self.wheels.len();
        let mut lengths = vec![0.0f32; n];
        let mut loads = vec![0.0f32; n];
        let mut dirs = vec![[0.0f32; 3]; n];
        let mut wpos = vec![[0.0f32; 3]; n];
        for i in 0..n {
            let w = self.wheels[i].clone();
            let Some(ws) = body_state(wd, w.body) else { continue };
            let rest = bs.point(mul(w.rest_local, INCHES_TO_METERS));
            let anchor = add(rest, mul(up, SPRING_ANCHOR));
            let d = sub(anchor, ws.com);
            let l = len(d);
            lengths[i] = l;
            wpos[i] = ws.com;
            if l < 1e-10 {
                continue;
            }
            let dn = mul(d, 1.0 / l);
            dirs[i] = dn;
            let rel = sub(ws.vel, bs.vel_at(rest));
            let vr = dot(rel, dn);
            let damp = if vr >= 0.0 { w.spring_damping_compression } else { w.spring_damping };
            let x = l - w.spring_rest_length;
            let inv_eff = 1.0 / ws.mass.max(1e-3);
            let j = dt * w.spring_constant * x - dt * damp * vr / (1.0 + dt * damp * inv_eff);
            let f = j / dt.max(1e-6);
            let fb = (-f).clamp(-w.max_body_force, w.max_body_force);
            let mut fbd = fb * dt;
            impulse_at(wd, w.body, mul(dn, j), ws.com);
            if wd.body_contacts(w.body).iter().any(|c| c.other != self.body && dot(c.normal, up).abs() >= crate::world::WHEEL_GROUND_DOT) {
                self.wheels[i].air_time = 0.0;
                self.wheels[i].supported_once = true;
            } else {
                self.wheels[i].air_time += dt;
                if self.wheels[i].air_time > WHEEL_AIR_GRACE {
                    fbd *= 0.1;
                }
            }
            if self.wheels[i].supported_once {
                impulse_at(wd, self.body, mul(dn, fbd), rest);
            }
            loads[i] = fb.max(0.0);
        }
        {
            let share = bs.mass / n.max(1) as f32;
            let mut grip: Vec<([f32; 3], [f32; 3], BodyId, f32, f32)> = Vec::new();
            for i in 0..n {
                let w = self.wheels[i].clone();
                if loads[i] <= 0.0 {
                    continue;
                }
                let ground = wd.body_contacts(w.body).into_iter().filter(|c| c.other != self.body && dot(c.normal, up).abs() >= crate::world::WHEEL_GROUND_DOT).max_by(|a, b| dot(a.normal, up).abs().partial_cmp(&dot(b.normal, up).abs()).unwrap_or(std::cmp::Ordering::Equal));
                let Some(c) = ground else { continue };
                let Some(ws) = body_state(wd, w.body) else { continue };
                let axis = self.wheel_axis_world(&bs, &w);
                let cp = mul(c.point, INCHES_TO_METERS);
                let other_v = wd.get_velocity_at_point(c.other, mul(cp, METERS_TO_INCHES)).map(|v| mul(v, INCHES_TO_METERS)).unwrap_or([0.0; 3]);
                let rel = sub(ws.vel_at(cp), other_v);
                let gn = norm(if dot(c.normal, up) < 0.0 { mul(c.normal, -1.0) } else { c.normal });
                let lat_dir = norm(sub(axis, mul(gn, dot(axis, gn))));
                let fwd = norm(cross(lat_dir, gn));
                let lat = dot(rel, lat_dir);
                let lon = dot(rel, fwd);
                let mu = wd.contact_friction(w.body, c.other).unwrap_or(1.0);
                let slip = (lat * lat + lon * lon).sqrt();
                let slide = if crate::vehicle::smooth() { 1.0 - (1.0 - TIRE_SLIDE_FACTOR) * smoothstep((slip - TIRE_STICTION_SPEED * 0.75) / (TIRE_STICTION_SPEED * 1.5)) } else if slip > TIRE_STICTION_SPEED { TIRE_SLIDE_FACTOR } else { 1.0 };
                let lim = mu * loads[i] * dt * slide;
                let rr = (w.radius * INCHES_TO_METERS).max(1e-3);
                let inertia = 0.4 * ws.mass * rr * rr;
                let inv_lon = 1.0 / (share + ws.mass) + rr * rr / inertia.max(1e-6);
                let jl = (-lon / inv_lon).clamp(-lim, lim);
                impulse_at(wd, w.body, mul(fwd, jl), cp);
                impulse_at(wd, c.other, mul(fwd, -jl), cp);
                let lat_lim = if crate::vehicle::smooth() { lim * SMOOTH_GRIP } else { lim };
                grip.push((cp, lat_dir, c.other, lat_lim, 0.0));
            }
            for _ in 0..TIRE_GRIP_ITERATIONS {
                for g in grip.iter_mut() {
                    let (cp, d, other, lim, acc) = *g;
                    let inv = point_inv_mass(wd, self.body, cp, d);
                    if inv <= 0.0 {
                        continue;
                    }
                    let other_v = wd.get_velocity_at_point(other, mul(cp, METERS_TO_INCHES)).map(|v| mul(v, INCHES_TO_METERS)).unwrap_or([0.0; 3]);
                    let lat = dot(sub(point_velocity(wd, self.body, cp), other_v), d);
                    let next = (acc - lat / inv).clamp(-lim, lim);
                    let dj = next - acc;
                    g.4 = next;
                    impulse_at(wd, self.body, mul(d, dj), cp);
                    impulse_at(wd, other, mul(d, -dj), cp);
                }
            }
        }
        if self.wheels.iter().any(|w| w.air_time <= WHEEL_AIR_GRACE) {
            if let Some(av) = wd.get_angular_velocity(self.body) {
                let yaw = dot(av, up);
                let yv = mul(up, yaw);
                let pr = sub(av, yv);
                let keep = (-BODY_TILT_DAMPING * dt).exp();
                let mut yv = yv;
                if crate::vehicle::smooth() {
                    let fwd = bs.dir([0.0, 1.0, 0.0]);
                    let v_fwd = dot(bs.vel, fwd);
                    let speed_ips = v_fwd.abs() * METERS_TO_INCHES;
                    let sa = if self.steering_angle != -1.0 { self.steering_angle } else { 0.0 };
                    if speed_ips > SMOOTH_YAW_MIN_SPEED {
                        let (_, base) = self.track_and_base();
                        let v = v_fwd.abs().max(0.1);
                        let cap = SMOOTH_LAT_ACCEL / v;
                        let target = (-v_fwd * sa.tan() / base.max(0.5)).clamp(-cap, cap).to_degrees();
                        let drifting = self.wheels.iter().any(|w| w.fixed);
                        let fade_in = smoothstep((speed_ips - SMOOTH_YAW_MIN_SPEED) / 300.0);
                        let straight = 1.0 - smoothstep(sa.abs() / SMOOTH_YAW_STRAIGHT);
                        let bound = target.abs() * SMOOTH_OVERSTEER_MARGIN + SMOOTH_OVERSTEER_SLACK;
                        let excess = if yaw * target < 0.0 { yaw.signum() * (yaw.abs() - SMOOTH_OVERSTEER_SLACK).max(0.0) } else { yaw.signum() * (yaw.abs() - bound).max(0.0) };
                        let esc = if drifting { SMOOTH_DRIFT_ASSIST } else { SMOOTH_ESC_ASSIST };
                        let k_esc = fade_in * (1.0 - (-esc * dt).exp());
                        let k_straight = fade_in * straight * (1.0 - (-SMOOTH_STRAIGHT_ASSIST * dt).exp());
                        let y = yaw - excess * k_esc;
                        let mut y = y - (y - target) * k_straight * if drifting { 0.2 } else { 1.0 };
                        let d = y - self.smooth_yaw;
                        if !drifting && d.abs() < SMOOTH_YAW_SPIKE {
                            let m = SMOOTH_YAW_ACCEL * dt / fade_in.max(0.05);
                            y = self.smooth_yaw + d.clamp(-m, m);
                        }
                        yv = mul(up, y);
                    }
                }
                self.smooth_yaw = dot(yv, up);
                wd.set_angular_velocity(self.body, add(yv, mul(pr, keep)));
            }
        }
        for (a, k) in self.stabilizer.clone().iter().enumerate() {
            let (i0, i1) = (a * 2, a * 2 + 1);
            if i1 >= n || *k == 0.0 {
                continue;
            }
            let m0 = body_state(wd, self.wheels[i0].body).map(|s| s.mass).unwrap_or(1.0).max(1e-3);
            let m1 = body_state(wd, self.wheels[i1].body).map(|s| s.mass).unwrap_or(1.0).max(1e-3);
            let f = (lengths[i0] - lengths[i1]) * k * dt / (1.0 + k * dt * dt * (1.0 / m0 + 1.0 / m1));
            for (i, s) in [(i0, 1.0f32), (i1, -1.0f32)] {
                let imp = mul(dirs[i], f * s);
                impulse_at(wd, self.wheels[i].body, imp, wpos[i]);
                let rest = bs.point(mul(self.wheels[i].rest_local, INCHES_TO_METERS));
                impulse_at(wd, self.body, mul(imp, -1.0), rest);
            }
        }
        for i in 0..n {
            let w = self.wheels[i].clone();
            if w.torque == 0.0 {
                self.wheels[i].omega = 0.0;
                continue;
            }
            let Some(ws) = body_state(wd, w.body) else { continue };
            let axis = self.wheel_axis_world(&bs, &w);
            let om = dot(ws.angvel, axis);
            self.wheels[i].omega = om;
            if om.abs() <= w.max_rotation_speed {
                torque_impulse(wd, w.body, mul(axis, w.torque * dt));
            }
        }
        if self.body_counter_torque != 0.0 {
            let axis = bs.dir([-1.0, 0.0, 0.0]);
            let om = dot(bs.angvel, axis);
            if om.abs() <= 314.159_27 {
                torque_impulse(wd, self.body, mul(axis, self.body_counter_torque * dt));
            }
        }
        let gdir = [0.0, 0.0, -1.0];
        if self.extra_gravity_force != 0.0 {
            impulse_at(wd, self.body, mul(gdir, self.extra_gravity_force * dt), bs.com);
        }
        if self.tilt_force != 0.0 {
            let p = sub(bs.com, mul(up, self.tilt_force_height));
            impulse_at(wd, self.body, mul(gdir, self.tilt_force * dt), p);
        }
        if self.booster_force != 0.0 {
            let fwd = bs.dir([0.0, 1.0, 0.0]);
            impulse_at(wd, self.body, mul(fwd, self.booster_force * bs.mass * dt), bs.com);
        }
        let (pf, pr) = self.powerslide;
        if pf != 0.0 || pr != 0.0 {
            let left = bs.dir([-1.0, 0.0, 0.0]);
            let fwd = bs.dir([0.0, 1.0, 0.0]);
            impulse_at(wd, self.body, mul(left, pf * bs.mass * dt), add(bs.com, mul(fwd, 2.0)));
            impulse_at(wd, self.body, mul(left, pr * bs.mass * dt), sub(bs.com, mul(fwd, 2.0)));
        }
    }

    fn teleport(&mut self, w: &mut PhysWorld, old_pos: [f32; 3], old_ang: [f32; 3], new_pos: [f32; 3], new_ang: [f32; 3]) {
        let q_old = crate::world::angles_to_quat(old_ang);
        let q_new = crate::world::angles_to_quat(new_ang);
        let bv = w.get_velocity(self.body).unwrap_or([0.0; 3]);
        let bw = w.get_angular_velocity(self.body).unwrap_or([0.0; 3]);
        for wh in &self.wheels {
            let Some(p) = w.get_pos(wh.body) else { continue };
            let lp = world_to_local(p, old_pos, old_ang);
            let np = local_to_world(lp, new_pos, new_ang);
            if let Some(rb) = w.raw_mut().bodies.get_mut(handle_of(wh.body)) {
                let rel = q_old.inverse() * *rb.rotation();
                let mut pose = *rb.position();
                pose.translation = rapier3d::math::Vector::new(np[0] * INCHES_TO_METERS, np[1] * INCHES_TO_METERS, np[2] * INCHES_TO_METERS);
                pose.rotation = q_new * rel;
                rb.set_position(pose, true);
            }
            w.set_velocity(wh.body, bv);
            w.set_angular_velocity(wh.body, bw);
            w.wake(wh.body);
        }
    }

    fn destroy(&mut self, w: &mut PhysWorld) {
        for wh in self.wheels.drain(..) {
            w.remove_body(wh.body);
        }
    }

    fn debug_kv(&self) -> String {
        let mut o = String::new();
        for (i, w) in self.wheels.iter().enumerate() {
            o.push_str(&format!("wheel{i} torque={} omega={} fixed={} steer={} surf={}\n", w.torque, w.omega, w.fixed, w.steer, w.surface));
        }
        o
    }
}