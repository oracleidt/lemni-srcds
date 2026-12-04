pub const BUILTIN_MATERIALS: &[(&str, u32)] = &[
    ("___error", 13),
    ("___flat", 1),
    ("___buffer_clear_obey_stencil0", 1),
    ("___buffer_clear_obey_stencil1", 1),
    ("___buffer_clear_obey_stencil2", 1),
    ("___buffer_clear_obey_stencil3", 1),
    ("___buffer_clear_obey_stencil4", 1),
    ("___buffer_clear_obey_stencil5", 1),
    ("___buffer_clear_obey_stencil6", 1),
    ("___buffer_clear_obey_stencil7", 1),
    ("___fillrate_0", 1),
    ("___debugnormalmap_1", 1),
    ("___debugdrawenvmapmask_2", 1),
    ("___debugdepth_3", 1),
    ("___debugdepth_4", 1),
    ("___wireframe_dx9_5", 1),
    ("__depthwrite000", 1),
    ("__depthwrite010", 1),
    ("__depthwrite100", 1),
    ("__depthwrite110", 1),
    ("__depthwrite001", 1),
    ("__depthwrite011", 1),
    ("__depthwrite101", 1),
    ("__depthwrite111", 1),
    ("__colordepthwrite000", 1),
    ("__colordepthwrite010", 1),
    ("__colordepthwrite100", 1),
    ("__colordepthwrite110", 1),
    ("__colordepthwrite001", 1),
    ("__colordepthwrite011", 1),
    ("__colordepthwrite101", 1),
    ("__colordepthwrite111", 1),
    ("___glintbuildmaterial", 1),
    ("__particlesdepthwrite", 1),
    ("__depthwrite00", 1),
    ("__depthwrite01", 1),
    ("__depthwrite10", 1),
    ("__depthwrite11", 1),
    ("__colordepthwrite00", 1),
    ("__colordepthwrite01", 1),
    ("__colordepthwrite10", 1),
    ("__colordepthwrite11", 1),
];

pub const BUILTIN_TEXTURES: &[(&str, u32)] = &[
    ("_rt_camera", 1),
    ("_rt_fullframefb", 2),
    ("_rt_fullframefb1", 1),
    ("_rt_poweroftwofb", 1),
    ("_rt_resolvedfullframedepth", 1),
    ("_rt_smallfb0", 1),
    ("_rt_smallfb1", 1),
    ("_rt_teenyfb0", 1),
    ("_rt_teenyfb1", 1),
    ("_rt_teenyfb2", 1),
    ("_rt_waterreflection", 3),
    ("_rt_waterrefraction", 4),
    ("black", 1),
    ("error", 5),
    ("grey", 1),
    ("greyalphazero", 1),
    ("normalize", 1),
    ("normalizesigned", 1),
    ("null-bumpmap", 1),
    ("white", 1),
];

const TEX_KEYS: &[&str] = &["$basetexture", "$basetexture2", "$hdrbasetexture", "$hdrcompressedtexture", "$bumpmap", "$bumpmap2", "$normalmap", "$envmapmask", "$detail", "$blendmodulatetexture", "$phongexponenttexture", "$lightwarptexture", "$selfillummask", "$iris", "$corneatexture", "$ambientoccltexture", "$dudvmap", "$refracttexture", "$reflecttexture", "$flowmap", "$tintmasktexture"];

fn tokens(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let b: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < b.len() {
        let c = b[i];
        if c.is_whitespace() || c == '{' || c == '}' {
            i += 1;
            continue;
        }
        if c == '/' && b.get(i + 1) == Some(&'/') {
            while i < b.len() && b[i] != '\n' {
                i += 1;
            }
            continue;
        }
        let mut t = String::new();
        if c == '"' {
            i += 1;
            while i < b.len() && b[i] != '"' {
                t.push(b[i]);
                i += 1;
            }
            i += 1;
        } else {
            while i < b.len() && !b[i].is_whitespace() && b[i] != '{' && b[i] != '}' && b[i] != '"' {
                t.push(b[i]);
                i += 1;
            }
        }
        out.push(t);
    }
    out
}

pub fn vmt_textures(vfs: &vfs::Vfs, mat: &str) -> Vec<String> {
    let p = format!("materials/{}.vmt", mat.trim_start_matches('/').to_ascii_lowercase());
    let Some(d) = vfs.read(&p, vfs::PathId::Game) else { return Vec::new() };
    let t = tokens(&String::from_utf8_lossy(&d));
    let mut out = Vec::new();
    let mut i = 0;
    while i + 1 < t.len() {
        let k = t[i].to_ascii_lowercase();
        if TEX_KEYS.contains(&k.as_str()) {
            let v = t[i + 1].replace('\\', "/").to_ascii_lowercase();
            let v = v.trim_end_matches(".vtf").to_string();
            if !v.is_empty() && !v.starts_with('_') {
                out.push(v);
            }
            i += 2;
            continue;
        }
        i += 1;
    }
    out
}

pub fn pretty_mem(n: u64) -> String {
    if n < 1024 {
        format!("{n} bytes")
    } else if n < 1024 * 1024 {
        format!("{:.2} KB", n as f64 / 1024.0)
    } else {
        format!("{:.2} MB", n as f64 / 1048576.0)
    }
}

pub struct CacheEntry {
    pub section: &'static str,
    pub kind: &'static str,
    pub name: String,
    pub size: u64,
}

pub fn cache_entries(vfs: &vfs::Vfs, models: &[String]) -> Vec<CacheEntry> {
    let mut out = Vec::new();
    for m in models {
        if !m.to_ascii_lowercase().ends_with(".mdl") {
            continue;
        }
        let Some(sz) = vfs.size(m, vfs::PathId::Game) else { continue };
        out.push(CacheEntry { section: "ModelData", kind: "studiohdr", name: m.clone(), size: sz });
        let base = &m[..m.len() - 4];
        if let Some(v) = vfs.size(&format!("{base}.vvd"), vfs::PathId::Game) {
            out.push(CacheEntry { section: "ModelMesh", kind: "vertexes", name: m.clone(), size: v });
        }
        if let Some(a) = vfs.size(&format!("{base}.ani"), vfs::PathId::Game) {
            out.push(CacheEntry { section: "AnimBlock", kind: "animblock", name: m.clone(), size: a });
        }
    }
    out
}

pub fn cache_summary(e: &[CacheEntry]) -> Vec<String> {
    let mut lines = Vec::new();
    let limit = 512u64 * 1048576;
    let mut tot = 0u64;
    for sec in ["ModelData", "ModelMesh", "AnimBlock", "ColorMesh"] {
        let n = e.iter().filter(|x| x.section == sec).count();
        let s: u64 = e.iter().filter(|x| x.section == sec).map(|x| x.size).sum();
        tot += s;
        lines.push(format!("Section [{sec}]: {n} resources total {}, {:.2} % of limit (512 MB)", pretty_mem(s), s as f64 * 100.0 / limit as f64));
    }
    lines.push(format!("Summary: {} resources total {}, {:.2} % of capacity", e.len(), pretty_mem(tot), tot as f64 * 100.0 / limit as f64));
    lines
}

pub fn cache_line(i: usize, e: &CacheEntry, lru: bool) -> String {
    let h = format!("0x{:04x}0000, 0x{:08X}, 0x{:08X}", i, 0x0200_0000u32.wrapping_add((i as u32) << 11), 0x0001_0001u32 + 2 * i as u32);
    format!("\t{:>16} : {:>12} : {} : {} - {} : {}", pretty_mem(e.size), e.section, h, e.kind, e.name, if lru { "Locked 1" } else { "" })
}
