#[derive(Debug, Clone, Default)]
pub struct MeshVertex {
    pub pos: [f32; 3],
    pub normal: [f32; 3],
    pub uv: [f32; 2],
    pub tangent: [f32; 4],
    pub weights: Vec<(u8, f32)>,
}

#[derive(Debug, Clone, Default)]
pub struct Mesh {
    pub material: usize,
    pub triangles: Vec<MeshVertex>,
    pub vertices: Vec<MeshVertex>,
}

struct R<'a>(&'a [u8]);

impl<'a> R<'a> {
    fn i32(&self, o: usize) -> Option<i32> {
        self.0.get(o..o + 4).map(|b| i32::from_le_bytes(b.try_into().unwrap()))
    }
    fn u16(&self, o: usize) -> Option<u16> {
        self.0.get(o..o + 2).map(|b| u16::from_le_bytes(b.try_into().unwrap()))
    }
    fn u8(&self, o: usize) -> Option<u8> {
        self.0.get(o).copied()
    }
    fn f32(&self, o: usize) -> Option<f32> {
        self.0.get(o..o + 4).map(|b| f32::from_le_bytes(b.try_into().unwrap()))
    }
}

fn off(base: usize, rel: i32) -> Option<usize> {
    let v = base as i64 + rel as i64;
    (v >= 0).then_some(v as usize)
}

fn vvd_vertices(vvd: &[u8], lod: usize) -> Option<(Vec<MeshVertex>, usize)> {
    let r = R(vvd);
    if vvd.len() < 64 || &vvd[0..4] != b"IDSV" {
        return None;
    }
    let num_lods = r.i32(12)?.max(1) as usize;
    let lod = lod.min(num_lods - 1);
    let lod_count = r.i32(16 + lod * 4)?.max(0) as usize;
    let num_fixups = r.i32(48)?.max(0) as usize;
    let fixup_start = r.i32(52)?.max(0) as usize;
    let vert_start = r.i32(56)?.max(0) as usize;
    let tan_start = r.i32(60)?.max(0) as usize;
    let read = |i: usize| -> Option<MeshVertex> {
        let o = vert_start + i * 48;
        let nb = r.u8(o + 15)?.min(3) as usize;
        let mut weights = Vec::with_capacity(nb);
        for k in 0..nb {
            weights.push((r.u8(o + 12 + k)?, r.f32(o + k * 4)?));
        }
        let t = tan_start + i * 16;
        Some(MeshVertex {
            pos: [r.f32(o + 16)?, r.f32(o + 20)?, r.f32(o + 24)?],
            normal: [r.f32(o + 28)?, r.f32(o + 32)?, r.f32(o + 36)?],
            uv: [r.f32(o + 40)?, r.f32(o + 44)?],
            tangent: if tan_start > 0 { [r.f32(t)?, r.f32(t + 4)?, r.f32(t + 8)?, r.f32(t + 12)?] } else { [0.0; 4] },
            weights,
        })
    };
    let mut out = Vec::new();
    if num_fixups > 0 {
        for f in 0..num_fixups {
            let o = fixup_start + f * 12;
            let flod = r.i32(o)?;
            if flod < lod as i32 {
                continue;
            }
            let src = r.i32(o + 4)?.max(0) as usize;
            let n = r.i32(o + 8)?.max(0) as usize;
            for i in src..src + n {
                out.push(read(i)?);
            }
        }
    } else {
        let total = r.i32(16)?.max(0) as usize;
        for i in 0..total {
            out.push(read(i)?);
        }
    }
    Some((out, lod_count))
}

pub fn model_meshes(mdl: &[u8], vvd: &[u8], vtx: &[u8], lod: usize, body: i32) -> Option<Vec<Mesh>> {
    let m = R(mdl);
    let x = R(vtx);
    if mdl.len() < 408 || &mdl[0..4] != b"IDST" || vtx.len() < 36 {
        return None;
    }
    let (verts, _) = vvd_vertices(vvd, lod)?;
    let num_bp = m.i32(232)?.clamp(0, 256) as usize;
    let bp_index = m.i32(236)?.max(0) as usize;
    let vtx_bp_count = x.i32(28)?.max(0) as usize;
    let vtx_bp_off = x.i32(32)?.max(0) as usize;
    let vtx_lods = x.i32(20)?.max(1) as usize;
    let lod = lod.min(vtx_lods - 1);
    let mut out = Vec::new();
    for bp in 0..num_bp.min(vtx_bp_count) {
        let b = bp_index + bp * 16;
        let num_models = m.i32(b + 4)?.max(0) as usize;
        let base = m.i32(b + 8)?.max(1);
        let model_index = m.i32(b + 12)?;
        let choice = ((body / base) as usize) % num_models.max(1);
        let vb = vtx_bp_off + bp * 8;
        let vtx_models = x.i32(vb)?.max(0) as usize;
        let vtx_model_off = off(vb, x.i32(vb + 4)?)?;
        if choice >= vtx_models {
            continue;
        }
        let mo = off(b, model_index)? + choice * 148;
        let num_meshes = m.i32(mo + 72)?.max(0) as usize;
        let mesh_index = m.i32(mo + 76)?;
        let model_vert_base = m.i32(mo + 84)?.max(0) as usize / 48;
        let vm = vtx_model_off + choice * 8;
        let vm_lods = x.i32(vm)?.max(0) as usize;
        if lod >= vm_lods {
            continue;
        }
        let vl = off(vm, x.i32(vm + 4)?)? + lod * 12;
        let vl_meshes = x.i32(vl)?.max(0) as usize;
        let vl_mesh_off = off(vl, x.i32(vl + 4)?)?;
        for me in 0..num_meshes.min(vl_meshes) {
            let mm = off(mo, mesh_index)? + me * 116;
            let material = m.i32(mm)?.max(0) as usize;
            let mesh_vert_count = m.i32(mm + 8)?.max(0) as usize;
            let mesh_vert_off = m.i32(mm + 12)?.max(0) as usize;
            let vme = vl_mesh_off + me * 9;
            let num_sg = x.i32(vme)?.max(0) as usize;
            let sg_off = off(vme, x.i32(vme + 4)?)?;
            let mut mesh = Mesh { material, ..Default::default() };
            for sg in 0..num_sg {
                let g = sg_off + sg * 25;
                let nv = x.i32(g)?.max(0) as usize;
                let vo = off(g, x.i32(g + 4)?)?;
                let ni = x.i32(g + 8)?.max(0) as usize;
                let io = off(g, x.i32(g + 12)?)?;
                let ns = x.i32(g + 16)?.max(0) as usize;
                let so = off(g, x.i32(g + 20)?)?;
                let mut local = Vec::with_capacity(nv);
                for v in 0..nv {
                    let orig = x.u16(vo + v * 9 + 4)? as usize;
                    let vert = verts.get(model_vert_base + mesh_vert_off + orig)?.clone();
                    local.push(vert);
                }
                for s in 0..ns {
                    let st = so + s * 27;
                    let sni = x.i32(st)?.max(0) as usize;
                    let sio = x.i32(st + 4)?.max(0) as usize;
                    let flags = x.u8(st + 18)?;
                    let idx = |k: usize| -> Option<usize> { x.u16(io + (sio + k) * 2).map(|v| v as usize) };
                    if flags & 2 != 0 {
                        for k in 0..sni.saturating_sub(2) {
                            let (a, b2, c) = if k % 2 == 0 { (idx(k)?, idx(k + 1)?, idx(k + 2)?) } else { (idx(k + 1)?, idx(k)?, idx(k + 2)?) };
                            for i in [a, b2, c] {
                                mesh.triangles.push(local.get(i)?.clone());
                            }
                        }
                    } else {
                        for k in 0..sni.min(ni) {
                            mesh.triangles.push(local.get(idx(k)?)?.clone());
                        }
                    }
                }
            }
            let start = model_vert_base + mesh_vert_off;
            mesh.vertices = verts.get(start..(start + mesh_vert_count).min(verts.len())).map(|v| v.to_vec()).unwrap_or_default();
            out.push(mesh);
        }
    }
    Some(out)
}
