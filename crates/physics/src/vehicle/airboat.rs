use super::*;

const K_IN: f32 = 39.370_08;
const K_M: f32 = 0.0254;
const RAYCAST_DIST: f32 = 0.35;
const RAYCAST_DIST_WATER_LOW: f32 = 0.1;
const RAYCAST_DIST_WATER_HIGH: f32 = 0.35;
const WATER_NOISE_MIN: f32 = 0.01;
const WATER_NOISE_RANGE: f32 = 0.02;
const WATER_FREQ: f64 = 1.5;
const WATER_PHASE: f64 = 1.5;
const WATER_PHASE_FREQ: f32 = 1.5;
const WATER_PHASE_SPEED: f64 = 0.3;
const FORWARD_SPEED_SCALE: f32 = 0.1;
const SPEED_RATIO_SCALE: f32 = 0.066_666_67;
const INV_NORMAL_NUM: f32 = 1.1;
const INV_NORMAL_BIAS: f32 = 0.1;
const INV_NORMAL_MAX: f32 = 3.0;
const MASK_WATER: i32 = 0x4030;
const WEAK_JUMP_SPEED: f32 = 11.0;
const PONTOON_HEIGHT: f32 = 0.41;
const PONTOON_AREA: f32 = 2.8;
const BUOYANCY_SCALE: f32 = 400.0;
const DEPTH_TRACE: f32 = 1000.0;
const WATER_DRAG_X: f32 = 0.6;
const WATER_DRAG_Y: f32 = 0.0025;
const WATER_DRAG_Z: f32 = 0.005;
const GROUND_DRAG_X: f32 = 2.0;
const GROUND_DRAG_Y: f64 = 0.8;
const DRY_FRICTION_GRAVITY: f32 = 5.886_000_6;
const FRICTION_EVENT_MIN: f32 = 0.05;
const THRUST_MAX: f32 = 11.0;
const THRUST_MAX_REVERSE: f32 = 7.5;
const THRUST_DEADZONE: f32 = 0.01;
const THRUST_PITCH_LIMIT: f32 = 0.5;
const STEER_RATE_MIN: f32 = 0.000_45;
const STEER_RATE_RANGE: f32 = 0.0018;
const STEER_ANGLE_EPS: f64 = 0.01;
const ANALOG_THRUST_DEADZONE: f32 = 2.0;
const ROT_DRAG: f32 = 0.000_04;
const ROT_DAMPING: f32 = 0.001;
const UPRIGHT_Y: f32 = -0.984_807_73;
const UPRIGHT_Z: f32 = 0.173_648_18;
const PITCH_KD: f32 = 0.04;
const PITCH_KP: f32 = 0.1;
const PITCH_MAX: f32 = 0.026_179_94;
const ROLL_KD: f32 = 0.3;
const ROLL_KP: f32 = 0.2;
const ROLL_MAX: f32 = 0.034_906_585;
const ROLL_MIN_ANGLE: f32 = 0.174_532_92;
const AIRBOAT_GRAVITY: f32 = 9.81;
const NORMIZE_EPS: f32 = 1e-10;

#[derive(Debug, Clone, Default)]
pub struct AirboatWheel {
    pub body: Option<BodyId>,
    pub axle: usize,
    pub wheel_local: [f32; 3],
    pub raycast_start_local: [f32; 3],
    pub raycast_dir_local: [f32; 3],
    pub spring_dir_local: [f32; 3],
    pub axis_local: [f32; 3],
    pub raycast_length: f32,
    pub raycast_dist: f32,
    pub spring_len: f32,
    pub spring_constant: f32,
    pub spring_damp_relax: f32,
    pub spring_damp_compress: f32,
    pub radius: f32,
    pub inv_radius: f32,
    pub max_rotation_speed: f32,
    pub friction: f32,
    pub torque: f32,
    pub fixed: bool,
    pub omega: f32,
    pub surface: i32,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct AirboatImpact {
    pub impact: bool,
    pub impact_water: bool,
    pub in_water: bool,
    pub start: [f32; 3],
    pub dir: [f32; 3],
    pub point: [f32; 3],
    pub normal: [f32; 3],
    pub depth: f32,
    pub friction: f32,
    pub dampening: f32,
    pub surface: i32,
    pub inv_normal_dot_dir: f32,
    pub friction_value: f32,
    pub surface_speed: [f32; 3],
    pub projected_surface_speed: [f32; 3],
    pub axis: [f32; 3],
    pub projected_axis: [f32; 3],
}

#[derive(Debug, Clone, Copy, Default)]
pub struct AirboatFriction {
    pub energy: f32,
    pub surface_props: i32,
    pub surface_props_hit: i32,
    pub contact_point: [f32; 3],
    pub normal: [f32; 3],
}

#[derive(Debug, Clone, Default)]
pub struct Airboat {
    pub body: BodyId,
    pub wheels: Vec<AirboatWheel>,
    pub impacts: Vec<AirboatImpact>,
    pub wheels_per_axis: usize,
    pub stabilizer: Vec<f32>,
    pub gravity_sign: f32,
    pub down_force: f32,
    pub steering_angle: f32,
    pub analog_steering: bool,
    pub reverse_steering: bool,
    pub prev_steering_angle: f32,
    pub steer_time: f32,
    pub thrust: f32,
    pub airborne: bool,
    pub air_time: f32,
    pub weak_jump: bool,
    pub pitch_error: f32,
    pub roll_error: f32,
    pub local_velocity: [f32; 3],
    pub speed: f32,
    pub wake_pending: bool,
    pub friction_event: Option<AirboatFriction>,
}

impl Default for BodyId {
    fn default() -> Self {
        BodyId::from_bits(0)
    }
}

fn ivp(v: [f32; 3]) -> [f32; 3] {
    [v[0], -v[2], v[1]]
}

fn src(v: [f32; 3]) -> [f32; 3] {
    [v[0], v[2], -v[1]]
}

fn normize(v: &mut [f32; 3]) -> bool {
    let l2 = dot(*v, *v);
    if l2 < NORMIZE_EPS {
        return false;
    }
    let s = 1.0 / l2.sqrt();
    *v = mul(*v, s);
    true
}

fn length_plus_normize(v: &mut [f32; 3]) -> f32 {
    let l2 = dot(*v, *v);
    if l2 < NORMIZE_EPS {
        return 0.0;
    }
    let s = 1.0 / l2.sqrt();
    *v = mul(*v, s);
    s * l2
}

fn orthogonal_part(v: [f32; 3], n: [f32; 3]) -> [f32; 3] {
    sub(v, mul(n, dot(n, v)))
}

fn remap_clamped(v: f32, a: f32, b: f32, c: f32, d: f32) -> f32 {
    if a == b {
        return if v - b >= 0.0 { d } else { c };
    }
    let t = ((v - a) / (b - a)).clamp(0.0, 1.0);
    (d - c) * t + c
}

fn push_at(w: &mut PhysWorld, b: BodyId, imp: [f32; 3], p: [f32; 3]) {
    if !imp.iter().chain(p.iter()).all(|v| v.is_finite()) {
        return;
    }
    if let Some(rb) = w.raw_mut().bodies.get_mut(handle_of(b)) {
        rb.apply_impulse_at_point(mv(imp), mv(p), false);
    }
}

fn push_center(w: &mut PhysWorld, b: BodyId, imp: [f32; 3]) {
    if !imp.iter().all(|v| v.is_finite()) {
        return;
    }
    if let Some(rb) = w.raw_mut().bodies.get_mut(handle_of(b)) {
        rb.apply_impulse(mv(imp), false);
    }
}

fn push_rot(w: &mut PhysWorld, b: BodyId, imp: [f32; 3]) {
    if !imp.iter().all(|v| v.is_finite()) {
        return;
    }
    if let Some(rb) = w.raw_mut().bodies.get_mut(handle_of(b)) {
        rb.apply_torque_impulse(mv(imp), false);
    }
}

fn energy_hl(w: &PhysWorld, b: BodyId) -> f32 {
    let Some(rb) = w.raw().bodies.get(handle_of(b)) else { return 0.0 };
    let mp = rb.mass_properties();
    let m = if mp.local_mprops.inv_mass > 0.0 { 1.0 / mp.local_mprops.inv_mass } else { 0.0 };
    let v = vm(rb.linvel());
    let frame = *rb.rotation() * mp.local_mprops.principal_inertia_local_frame;
    let wl = vm(frame.inverse() * rb.angvel());
    let i = vm(mp.local_mprops.principal_inertia());
    let e = 0.5 * m * dot(v, v) + 0.5 * (i[0] * wl[0] * wl[0] + i[1] * wl[1] * wl[1] + i[2] * wl[2] * wl[2]);
    e * K_IN * K_IN
}

fn surface_props(w: &PhysWorld, idx: i32) -> (f32, f32) {
    let s = w.surfaces();
    let i = if idx >= 0 && (idx as usize) < s.len() { idx as u16 } else { 0 };
    if s.is_empty() {
        return (0.8, 0.0);
    }
    let d = s.get(i);
    (d.friction, d.dampening)
}

fn point_in_water(ctx: &SimContext, p: [f32; 3]) -> bool {
    (ctx.water)(p, p).is_some()
}

fn trace_solid(ctx: &SimContext, s: [f32; 3], e: [f32; 3]) -> Option<(TraceHit, bool)> {
    (ctx.trace)(s, e).filter(|h| h.fraction < 1.0).map(|h| (h, h.contents & MASK_WATER != 0))
}

fn trace_with_water(ctx: &SimContext, s: [f32; 3], e: [f32; 3]) -> Option<(TraceHit, bool)> {
    let a = trace_solid(ctx, s, e);
    let b = (ctx.water)(s, e).filter(|h| h.fraction < 1.0).map(|h| (h, true));
    match (a, b) {
        (Some(x), Some(y)) => {
            if y.0.fraction < x.0.fraction {
                Some(y)
            } else {
                Some(x)
            }
        }
        (Some(x), None) => Some(x),
        (None, y) => y,
    }
}

fn water_depth(ctx: &SimContext, s: [f32; 3]) -> f32 {
    let top = add(s, [0.0, 0.0, DEPTH_TRACE]);
    match (ctx.water)(top, s) {
        Some(h) => (1.0 - h.fraction.clamp(0.0, 1.0)) * DEPTH_TRACE,
        None => 0.0,
    }
}

impl Airboat {
    pub fn create(w: &mut PhysWorld, p: &VehicleParams, body: BodyId, user_data: u32, body_mass: f32, _gravity: f32) -> Self {
        let wpa = p.wheels_per_axle.max(0) as usize;
        let n_axis = p.axles.len();
        let n_wheels = n_axis * wpa;
        let (pos, ang) = w.get_pos_ang(body).unwrap_or(([0.0; 3], [0.0; 3]));
        let g = w.gravity();
        let gravity_sign = if -g[2] * INCHES_TO_METERS <= 0.0 { -1.0 } else { 1.0 };
        if let Some(rb) = w.raw_mut().bodies.get_mut(handle_of(body)) {
            rb.set_linvel(mv([0.0; 3]), false);
            rb.set_angvel(mv([0.0; 3]), false);
        }
        w.enable_gravity(body, false);
        let mut wheels = Vec::with_capacity(n_wheels);
        let mut idx = 0usize;
        for (ai, a) in p.axles.iter().enumerate() {
            for _ in 0..wpa {
                let odd = idx & 1 != 0;
                idx += 1;
                let wheel_local = if odd { add(a.offset, a.wheel_offset) } else { sub(a.offset, a.wheel_offset) };
                let raycast_start_local = if odd { add(a.raytrace_center_offset, a.raytrace_offset) } else { sub(a.raytrace_center_offset, a.raytrace_offset) };
                let r = a.wheel.radius;
                let wp = local_to_world(wheel_local, pos, ang);
                let bp = BodyParams {
                    mass: a.wheel.mass.max(0.01),
                    inertia_scale: if a.wheel.inertia > 0.0 { a.wheel.inertia } else { 1.0 },
                    rot_inertia_limit: 0.0,
                    damping: a.wheel.damping,
                    rot_damping: a.wheel.rot_damping,
                    drag: 0.0,
                    surface: a.wheel.material_index.max(0) as u16,
                    mass_center: None,
                    unit_inertia: Some([0.4 * (r * INCHES_TO_METERS).powi(2); 3]),
                    ortho_areas: [1.0; 3],
                };
                let wb = w.add_body_with(&CollisionShape::sphere(r.max(0.5)), MotionType::Dynamic, &bp, wp, [0.0; 3], user_data);
                if let Some(b) = wb {
                    w.set_drag_enabled(b, false);
                    w.enable_collisions(b, false);
                    w.enable_gravity(b, false);
                    w.wake(b);
                }
                let radius = r * K_M;
                let ray_dir = src([0.0, gravity_sign, 0.0]);
                wheels.push(AirboatWheel {
                    body: wb,
                    axle: ai,
                    wheel_local,
                    raycast_start_local,
                    raycast_dir_local: ray_dir,
                    spring_dir_local: ray_dir,
                    axis_local: [1.0, 0.0, 0.0],
                    raycast_length: RAYCAST_DIST,
                    raycast_dist: RAYCAST_DIST,
                    spring_len: K_M * a.wheel.spring_additional_length,
                    spring_constant: a.suspension.spring_constant * body_mass,
                    spring_damp_relax: a.suspension.spring_damping * body_mass,
                    spring_damp_compress: a.suspension.spring_damping_compression * body_mass,
                    radius,
                    inv_radius: if radius != 0.0 { 1.0 / radius } else { 0.0 },
                    max_rotation_speed: p.engine.max_speed.max(p.engine.boost_max_speed) / (K_M * r),
                    friction: 1.0,
                    torque: 0.0,
                    fixed: true,
                    omega: 0.0,
                    surface: a.wheel.material_index,
                });
            }
        }
        let mut boat = Airboat {
            body,
            impacts: vec![AirboatImpact::default(); wheels.len()],
            wheels,
            wheels_per_axis: if n_axis > 0 { n_wheels / n_axis } else { 0 },
            stabilizer: p.axles.iter().map(|a| a.suspension.stabilizer_constant * body_mass).collect(),
            gravity_sign,
            steering_angle: -1.0,
            ..Default::default()
        };
        boat.do_steering(w, 0.0, 0.0, wpa);
        boat.steering_angle = 0.0;
        boat
    }

    fn set_wheel_axis(&mut self, i: usize, angle: f32) {
        if let Some(wh) = self.wheels.get_mut(i) {
            let (s, c) = angle.sin_cos();
            wh.axis_local = src([c, 0.0, -s]);
        }
    }

    fn wave_noise(i: usize, speed_ratio: f32, time: f64) -> f32 {
        let scale = (1.0 - speed_ratio).clamp(0.0, 1.0) * WATER_NOISE_RANGE + WATER_NOISE_MIN;
        let phase = if (speed_ratio as f64) < WATER_PHASE_SPEED { ((i as f64 * WATER_PHASE) as f32) * WATER_PHASE_FREQ } else { 0.0 };
        ((time * WATER_FREQ + phase as f64).sin() * scale as f64) as f32
    }

    fn contact_count(&self) -> usize {
        self.impacts.iter().filter(|i| i.impact).count()
    }

    fn pre_and_do_raycasts(&mut self, w: &PhysWorld, st: &BodyState, ctx: &SimContext) {
        let n = self.wheels.len();
        let mut fwd_ratio = (self.local_velocity_ivp()[2] * FORWARD_SPEED_SCALE).clamp(0.0, 1.0);
        let speed_ratio = (self.speed * SPEED_RATIO_SCALE).clamp(0.0, 1.0);
        if self.thrust == 0.0 {
            fwd_ratio *= 0.5;
        }
        let time = w.sim_time() as f64;
        let mut starts = vec![[0.0f32; 3]; n];
        let mut dirs = vec![[0.0f32; 3]; n];
        let mut rays = vec![([0.0f32; 3], [0.0f32; 3]); n];
        let mut front_in_water = 0;
        for i in 0..n {
            let wh = &self.wheels[i];
            let start_m = st.point(mul(wh.raycast_start_local, INCHES_TO_METERS));
            let dir_ws = st.dir(wh.raycast_dir_local);
            let mut length = RAYCAST_DIST;
            let start = mul(start_m, K_IN);
            let mut dir = dir_ws;
            let in_water = point_in_water(ctx, start);
            if in_water {
                dir = mul(dir, -1.0);
            }
            self.impacts[i] = AirboatImpact { start: start_m, dir: dir_ws, in_water, ..Default::default() };
            let mut end = add(start, mul(dir, K_IN * length));
            if point_in_water(ctx, end) {
                length = RAYCAST_DIST_WATER_LOW;
                if i < 2 {
                    front_in_water += 1;
                    length += Self::wave_noise(i, speed_ratio, time);
                } else {
                    end = add(start, mul(dir, K_IN * length));
                }
            }
            self.wheels[i].raycast_length = length;
            starts[i] = start;
            dirs[i] = dir;
            rays[i] = (start, end);
        }
        if front_in_water == 2 {
            for i in 0..2.min(n) {
                let mut length = remap_clamped(fwd_ratio, 0.0, 1.0, RAYCAST_DIST_WATER_LOW, RAYCAST_DIST_WATER_HIGH);
                length += Self::wave_noise(i, speed_ratio, time);
                self.wheels[i].raycast_length = length;
                rays[i] = (starts[i], add(starts[i], mul(dirs[i], length * K_IN)));
            }
        }
        for i in 0..n {
            let (s, e) = rays[i];
            let imp = &mut self.impacts[i];
            let hit = if !imp.in_water {
                trace_with_water(ctx, s, e)
            } else {
                imp.depth = water_depth(ctx, s);
                trace_solid(ctx, s, e)
            };
            imp.impact = false;
            imp.impact_water = false;
            if let Some((h, water)) = hit {
                imp.impact = true;
                imp.impact_water = water;
                imp.depth = 0.0;
                imp.point = mul(h.pos, K_M);
                imp.normal = h.normal;
                imp.surface = h.surface;
                let (f, d) = surface_props(w, h.surface);
                imp.friction = f;
                imp.dampening = d;
            }
        }
    }

    fn post_raycasts(&mut self, st: &BodyState) -> bool {
        let mut ok = true;
        for i in 0..self.wheels.len() {
            let wh = &mut self.wheels[i];
            let imp = &mut self.impacts[i];
            if imp.in_water {
                imp.dir = mul(imp.dir, -1.0);
            }
            if imp.impact {
                wh.raycast_dist = len(sub(imp.point, imp.start));
                imp.inv_normal_dot_dir = INV_NORMAL_NUM / (dot(imp.normal, imp.dir).abs() + INV_NORMAL_BIAS);
                imp.friction_value = imp.friction * wh.friction;
            } else {
                wh.raycast_dist = wh.raycast_length;
                imp.inv_normal_dot_dir = 1.0;
                imp.normal = mul(imp.dir, -1.0);
                imp.friction_value = 1.0;
            }
            imp.point = add(imp.start, mul(imp.dir, wh.raycast_dist));
            imp.surface_speed = st.vel_at(imp.point);
            imp.projected_surface_speed = orthogonal_part(imp.surface_speed, imp.normal);
            imp.axis = st.dir(wh.axis_local);
            imp.projected_axis = orthogonal_part(imp.axis, imp.normal);
            if !normize(&mut imp.projected_axis) {
                ok = false;
            }
        }
        ok
    }

    fn local_velocity_ivp(&self) -> [f32; 3] {
        ivp(self.local_velocity)
    }

    fn update_airborne(&mut self, dt: f32) {
        if self.contact_count() == 0 {
            if !self.airborne {
                self.airborne = true;
                self.air_time = 0.0;
                if self.speed < WEAK_JUMP_SPEED {
                    self.weak_jump = true;
                }
            } else {
                self.air_time += dt;
            }
        } else {
            self.airborne = false;
            self.weak_jump = false;
        }
    }

    fn sim_pontoons(&self, w: &mut PhysWorld, mass: f32, dt: f32) {
        for i in 0..self.wheels.len() {
            let wh = &self.wheels[i];
            let imp = &self.impacts[i];
            if imp.impact {
                let diff = wh.raycast_dist - wh.raycast_length;
                if diff >= 0.0 {
                    continue;
                }
                let invnd = imp.inv_normal_dot_dir.clamp(0.0, INV_NORMAL_MAX);
                let speed = dot(sub(imp.projected_surface_speed, imp.surface_speed), imp.dir);
                let damp = if speed <= 0.0 { wh.spring_damp_compress } else { wh.spring_damp_relax };
                let mut f = -(diff * wh.spring_constant) * invnd - speed * damp;
                if f <= 0.0 {
                    f = 0.0;
                }
                push_at(w, self.body, mul(imp.normal, f * dt), imp.point);
            } else if imp.in_water {
                let depth = imp.depth.clamp(0.0, PONTOON_HEIGHT);
                let f = (((depth * PONTOON_AREA) as f64 * 0.0254) as f32) * mass * BUOYANCY_SCALE * dt;
                push_at(w, self.body, src([0.0, -f, 0.0]), imp.point);
            }
        }
    }

    fn sim_drag(&mut self, w: &mut PhysWorld, st: &BodyState, mass: f32, dt: f32) {
        let Some(cur) = body_state(w, self.body) else { return };
        let speed = len(cur.vel);
        let lv = self.local_velocity_ivp();
        let mut ground = 0usize;
        let mut water = 0usize;
        let mut total_friction = 0.0f32;
        let mut surfaces: Vec<(i32, i32)> = Vec::new();
        let mut best = 0usize;
        let mut point = [0.0f32; 3];
        for imp in &self.impacts {
            if !imp.impact {
                continue;
            }
            if imp.impact_water {
                water += 1;
                continue;
            }
            total_friction += imp.friction;
            ground += 1;
            let k = match surfaces.iter().position(|(s, _)| *s == imp.surface) {
                Some(k) => k,
                None => {
                    surfaces.push((imp.surface, 0));
                    surfaces.len() - 1
                }
            };
            surfaces[k].1 += 1;
            if surfaces[best].1 < surfaces[k].1 {
                best = k;
            }
            point = add(point, mul(imp.point, K_IN));
        }
        let surface_hit = surfaces.get(best).map(|s| s.0).unwrap_or(0);
        if ground > 0 {
            point = mul(point, 1.0 / ground as f32);
        }
        if water != 0 {
            let f = speed * mass * dt;
            let d = [-lv[0] * WATER_DRAG_X * f, -lv[1] * WATER_DRAG_Y * f, -lv[2] * WATER_DRAG_Z * f];
            push_center(w, self.body, st.dir(src(d)));
        }
        if ground != 0 && speed > 0.0 {
            let e0 = energy_hl(w, self.body);
            let f = (((total_friction / ground as f32) * mass * DRY_FRICTION_GRAVITY) / speed) * dt;
            let d = [-lv[0] * GROUND_DRAG_X * f, ((-lv[1] as f64) * GROUND_DRAG_Y) as f32 * f, -lv[2] * f];
            push_center(w, self.body, st.dir(src(d)));
            let e1 = energy_hl(w, self.body);
            let energy = (dt / mass) * (e0 - e1);
            if energy > FRICTION_EVENT_MIN {
                let v = cur.vel;
                self.friction_event = Some(AirboatFriction {
                    energy,
                    surface_props: w.surface_of(self.body) as i32,
                    surface_props_hit: surface_hit,
                    contact_point: point,
                    normal: v,
                });
            }
        }
    }

    fn sim_turbine(&self, w: &mut PhysWorld, st: &BodyState, mass: f32, dt: f32) {
        let mut thrust = self.thrust;
        if self.weak_jump || (self.airborne && thrust < 0.0) {
            thrust *= 0.5;
        }
        let fwd = st.dir([0.0, 1.0, 0.0]);
        let fy = ivp(fwd)[1];
        if fy < -THRUST_PITCH_LIMIT && thrust > 0.0 {
            thrust *= fy + 1.0;
        } else if fy > THRUST_PITCH_LIMIT && thrust < 0.0 {
            thrust *= 1.0 - fy;
        }
        push_center(w, self.body, mul(fwd, thrust * mass * dt));
    }

    fn sim_steering(&mut self, w: &mut PhysWorld, st: &BodyState, mass: f32, dt: f32) {
        let idt = 1.0 / dt;
        let a = self.steering_angle;
        let vz = self.local_velocity_ivp()[2];
        if a == 0.0 || self.thrust != 0.0 {
            if !self.analog_steering {
                if self.thrust < 0.0 {
                    self.reverse_steering = true;
                } else if self.thrust > 0.0 || vz > 0.0 {
                    self.reverse_steering = false;
                }
            } else if self.thrust < -ANALOG_THRUST_DEADZONE {
                self.reverse_steering = true;
            } else if self.thrust > ANALOG_THRUST_DEADZONE || vz > 0.0 {
                self.reverse_steering = false;
            }
        }
        let mut force_steer = 0.0f32;
        if (a.abs() as f64) > STEER_ANGLE_EPS {
            let mut sign = if a < 0.0 { -1.0f32 } else { 1.0 };
            if self.reverse_steering {
                sign = -sign;
            }
            let prev_sign = if self.prev_steering_angle < 0.0 { -1.0f32 } else { 1.0 };
            if (self.prev_steering_angle.abs() as f64) < STEER_ANGLE_EPS || sign != prev_sign {
                self.steer_time = 0.0;
            }
            let x = if self.analog_steering { a.abs() } else { self.steer_time };
            let t = (x + x).clamp(0.0, 1.0);
            let scale = t * STEER_RATE_RANGE + STEER_RATE_MIN;
            self.steer_time += dt;
            force_steer = -(scale * mass * idt * sign);
        }
        self.prev_steering_angle = ((a as f64) * if self.reverse_steering { -1.0 } else { 1.0 }) as f32;
        let Some(cur) = body_state(w, self.body) else { return };
        let wy = ivp(cur.to_local_dir(cur.angvel))[1];
        let rsign = if wy < 0.0 { -1.0f32 } else { 1.0 };
        let f = wy.abs() * ROT_DAMPING * mass * idt * rsign + wy * ROT_DRAG * wy * mass * idt * rsign + force_steer;
        push_rot(w, self.body, st.dir(src([0.0, -f, 0.0])));
    }

    fn upright_angle(up: &mut [f32; 3]) -> ([f32; 3], f32) {
        normize(up);
        let yaxis = [0.0, UPRIGHT_Y, UPRIGHT_Z];
        let mut axis = cross(yaxis, *up);
        let c = dot(yaxis, *up);
        let s = length_plus_normize(&mut axis);
        (axis, s.atan2(c))
    }

    fn sim_pitch(&mut self, w: &mut PhysWorld, st: &BodyState, mass: f32, dt: f32) {
        if self.weak_jump {
            return;
        }
        let mut up = ivp(st.to_local_dir([0.0, 0.0, 1.0]));
        up[0] = 0.0;
        let (axis, angle) = Self::upright_angle(&mut up);
        if !self.wheels.is_empty() && self.contact_count() > 0 {
            self.pitch_error = angle;
            return;
        }
        let m = ((angle - self.pitch_error) * (1.0 / dt) * PITCH_KD + angle * PITCH_KP) * mass;
        self.pitch_error = angle;
        let mut imp = mul(axis, m);
        let l = length_plus_normize(&mut imp);
        let imp = mul(imp, l.min(mass * PITCH_MAX));
        push_rot(w, self.body, st.dir(src(imp)));
    }

    fn sim_roll(&mut self, w: &mut PhysWorld, st: &BodyState, mass: f32, dt: f32) {
        let mut up = ivp(st.to_local_dir([0.0, 0.0, 1.0]));
        up[1] = UPRIGHT_Y;
        let (axis, angle) = Self::upright_angle(&mut up);
        let contacts = !self.wheels.is_empty() && self.contact_count() > 0;
        if contacts || angle.abs() < ROLL_MIN_ANGLE {
            self.roll_error = angle;
            return;
        }
        let m = ((angle - self.roll_error) * (1.0 / dt) * ROLL_KD + angle * ROLL_KP) * mass;
        self.roll_error = angle;
        let mut imp = mul(axis, m);
        let l = length_plus_normize(&mut imp);
        let imp = mul(imp, l.min(mass * ROLL_MAX));
        push_rot(w, self.body, st.dir(src(imp)));
    }
}

impl CarSys for Airboat {
    fn wheel_count(&self) -> usize {
        self.wheels.len()
    }

    fn wheel_body(&self, i: usize) -> Option<BodyId> {
        self.wheels.get(i).and_then(|w| w.body)
    }

    fn do_steering(&mut self, w: &mut PhysWorld, angle_rad: f32, _speed_ips: f32, _wpa: usize) {
        if angle_rad == self.steering_angle {
            return;
        }
        self.steering_angle = angle_rad;
        self.analog_steering = false;
        w.wake(self.body);
        for i in 0..self.wheels_per_axis.min(self.wheels.len()) {
            self.set_wheel_axis(i, angle_rad);
        }
    }

    fn set_wheel_torque(&mut self, i: usize, torque: f32) {
        if let Some(w) = self.wheels.get_mut(i) {
            w.torque = torque;
            self.wake_pending = true;
        }
    }

    fn wheel_torque(&self, i: usize) -> f32 {
        self.wheels.get(i).map(|w| w.torque).unwrap_or(0.0)
    }

    fn wheel_omega(&self, i: usize) -> f32 {
        self.wheels.get(i).map(|w| w.omega).unwrap_or(0.0)
    }

    fn fix_wheel(&mut self, _w: &mut PhysWorld, i: usize, fix: bool) {
        if let Some(wh) = self.wheels.get_mut(i) {
            wh.fixed = fix;
        }
    }

    fn activate_booster(&mut self, _gravity: f32, _thrust: f32, _duration: f32, _delay: f32) {}

    fn update_booster(&mut self, _dt: f32) {}

    fn booster_delay(&self) -> f32 {
        0.0
    }

    fn booster_time(&self) -> f32 {
        0.0
    }

    fn set_powerslide(&mut self, _front: f32, _rear: f32) {}

    fn set_down_force(&mut self, f: f32) {
        self.down_force = f;
    }

    fn update_countertorque(&mut self) {}

    fn update_throttle(&mut self, throttle: f32) {
        if throttle.abs() < THRUST_DEADZONE {
            self.thrust = 0.0;
        } else if throttle > 0.0 {
            self.thrust = throttle * THRUST_MAX;
        } else if throttle < 0.0 {
            self.thrust = throttle * THRUST_MAX_REVERSE;
        }
    }

    fn wheel_contact(&self, _w: &PhysWorld, _i: usize) -> Option<([f32; 3], i32)> {
        None
    }

    fn set_wheel_surface(&mut self, w: &mut PhysWorld, i: usize, surf: i32) {
        if let Some(wh) = self.wheels.get_mut(i) {
            wh.surface = surf;
            if let Some(b) = wh.body {
                w.set_surface(b, surf.max(0) as u16);
            }
        }
    }

    fn set_spring_length(&mut self, i: usize, length: f32) {
        if let Some(w) = self.wheels.get_mut(i) {
            w.spring_len = length;
        }
    }

    fn set_wheel_friction(&mut self, i: usize, friction: f32) {
        if let Some(w) = self.wheels.get_mut(i) {
            w.friction = friction;
        }
    }

    fn simulate(&mut self, w: &mut PhysWorld, dt: f32, ctx: &SimContext) {
        self.friction_event = None;
        if dt <= 0.0 || !w.is_motion_enabled(self.body) {
            return;
        }
        if self.wake_pending {
            self.wake_pending = false;
            w.wake(self.body);
        }
        if w.is_asleep(self.body) {
            return;
        }
        let Some(st) = body_state(w, self.body) else { return };
        if let Some((bp, ba)) = w.get_pos_ang(self.body) {
            let bv = w.get_velocity(self.body).unwrap_or([0.0; 3]);
            for wh in &self.wheels {
                if let Some(b) = wh.body {
                    w.set_pos_ang(b, local_to_world(wh.wheel_local, bp, ba), ba);
                    w.set_velocity(b, bv);
                }
            }
        }
        let mass = st.mass;
        self.speed = len(st.vel);
        self.local_velocity = st.to_local_dir(st.vel);
        self.pre_and_do_raycasts(w, &st, ctx);
        if self.post_raycasts(&st) {
            self.update_airborne(dt);
            self.sim_pontoons(w, mass, dt);
            self.sim_drag(w, &st, mass, dt);
            self.sim_turbine(w, &st, mass, dt);
            self.sim_steering(w, &st, mass, dt);
            self.sim_pitch(w, &st, mass, dt);
            self.sim_roll(w, &st, mass, dt);
        }
        push_center(w, self.body, [0.0, 0.0, -AIRBOAT_GRAVITY * mass * dt]);
    }

    fn teleport(&mut self, w: &mut PhysWorld, old_pos: [f32; 3], old_ang: [f32; 3], new_pos: [f32; 3], new_ang: [f32; 3]) {
        for wh in &self.wheels {
            let Some(b) = wh.body else { continue };
            let Some((p, a)) = w.get_pos_ang(b) else { continue };
            let lp = world_to_local(p, old_pos, old_ang);
            let np = local_to_world(lp, new_pos, new_ang);
            w.set_pos_ang(b, np, add(new_ang, sub(a, old_ang)));
        }
    }

    fn destroy(&mut self, w: &mut PhysWorld) {
        let g = w.gravity();
        let gl = len(g) * INCHES_TO_METERS;
        if g[0] == 0.0 && g[1] == 0.0 && g[2] < 0.0 && gl > 0.0 {
            w.set_gravity_scale(self.body, AIRBOAT_GRAVITY / gl);
        } else {
            w.enable_gravity(self.body, true);
        }
        for wh in self.wheels.drain(..) {
            if let Some(b) = wh.body {
                w.remove_body(b);
            }
        }
        self.impacts.clear();
    }

    fn in_water(&self) -> bool {
        self.impacts.iter().any(|i| i.in_water || (i.impact && i.impact_water))
    }

    fn debug_kv(&self) -> String {
        let mut o = format!(
            "thrust={} steer={} rev={} steer_time={} airborne={} air_time={} weak_jump={} pitch_err={} roll_err={} speed={}\n",
            self.thrust, self.steering_angle, self.reverse_steering, self.steer_time, self.airborne, self.air_time, self.weak_jump, self.pitch_error, self.roll_error, self.speed
        );
        for (i, (wh, imp)) in self.wheels.iter().zip(self.impacts.iter()).enumerate() {
            o.push_str(&format!(
                "pontoon{i} impact={} water={} in_water={} len={} dist={} depth={} surf={} fric={}\n",
                imp.impact, imp.impact_water, imp.in_water, wh.raycast_length, wh.raycast_dist, imp.depth, imp.surface, imp.friction
            ));
        }
        o
    }
}
