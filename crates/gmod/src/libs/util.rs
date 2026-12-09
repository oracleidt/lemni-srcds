use crate::{ctx, lua_tostring, Runtime};
use base64::Engine;
use mlua::{Lua, Table, Value};
use serde::Serialize;
use serde_json::ser::{CompactFormatter, Formatter, PrettyFormatter};
use sha1::Digest;
use std::io;

struct JsonFormatter<F>(F);

impl<F: Formatter> Formatter for JsonFormatter<F> {
    fn write_f64<W: ?Sized + io::Write>(&mut self, writer: &mut W, value: f64) -> io::Result<()> {
        if value.is_subnormal() {
            write!(writer, "{value:e}")
        } else {
            writer.write_all(dtoa::Buffer::new().format_finite(value).as_bytes())
        }
    }

    fn begin_array<W: ?Sized + io::Write>(&mut self, writer: &mut W) -> io::Result<()> {
        self.0.begin_array(writer)
    }

    fn end_array<W: ?Sized + io::Write>(&mut self, writer: &mut W) -> io::Result<()> {
        self.0.end_array(writer)
    }

    fn begin_array_value<W: ?Sized + io::Write>(&mut self, writer: &mut W, first: bool) -> io::Result<()> {
        self.0.begin_array_value(writer, first)
    }

    fn end_array_value<W: ?Sized + io::Write>(&mut self, writer: &mut W) -> io::Result<()> {
        self.0.end_array_value(writer)
    }

    fn begin_object<W: ?Sized + io::Write>(&mut self, writer: &mut W) -> io::Result<()> {
        self.0.begin_object(writer)
    }

    fn end_object<W: ?Sized + io::Write>(&mut self, writer: &mut W) -> io::Result<()> {
        self.0.end_object(writer)
    }

    fn begin_object_key<W: ?Sized + io::Write>(&mut self, writer: &mut W, first: bool) -> io::Result<()> {
        self.0.begin_object_key(writer, first)
    }

    fn begin_object_value<W: ?Sized + io::Write>(&mut self, writer: &mut W) -> io::Result<()> {
        self.0.begin_object_value(writer)
    }

    fn end_object_value<W: ?Sized + io::Write>(&mut self, writer: &mut W) -> io::Result<()> {
        self.0.end_object_value(writer)
    }
}

fn json_string(value: &serde_json::Value, formatter: impl Formatter) -> String {
    let mut buffer = Vec::new();
    let mut serializer = serde_json::Serializer::with_formatter(&mut buffer, JsonFormatter(formatter));
    if value.serialize(&mut serializer).is_err() {
        return String::new();
    }
    String::from_utf8(buffer).unwrap_or_default()
}

fn vec_parts(lua: &Lua, v: &Value) -> Option<(char, f64, f64, f64)> {
    let isvec: mlua::Function = crate::ienv(&lua).get("__lemni_isvec").ok()?;
    let isang: mlua::Function = crate::ienv(&lua).get("__lemni_isang").ok()?;
    if isvec.call::<bool>(v.clone()).unwrap_or(false) {
        let f: mlua::Function = lua.load("return function(v) return v.x, v.y, v.z end").eval().ok()?;
        let (x, y, z): (f64, f64, f64) = f.call(v.clone()).ok()?;
        return Some(('v', x, y, z));
    }
    if isang.call::<bool>(v.clone()).unwrap_or(false) {
        let f: mlua::Function = lua.load("return function(v) return v.p, v.y, v.r end").eval().ok()?;
        let (x, y, z): (f64, f64, f64) = f.call(v.clone()).ok()?;
        return Some(('a', x, y, z));
    }
    None
}

fn num_json(n: f64) -> serde_json::Value {
    if !n.is_subnormal() && n.fract() == 0.0 && (i32::MIN as f64..=i32::MAX as f64).contains(&n) {
        serde_json::Value::from(n as i32)
    } else if n.is_finite() {
        serde_json::Value::from(n)
    } else {
        serde_json::Value::Null
    }
}

fn to_json(lua: &Lua, v: &Value, depth: usize) -> serde_json::Value {
    if depth > 64 {
        return serde_json::Value::Null;
    }
    match v {
        Value::Nil => serde_json::Value::Null,
        Value::Boolean(b) => serde_json::Value::Bool(*b),
        Value::Integer(i) => num_json(*i as f64),
        Value::Number(n) => num_json(*n),
        Value::String(s) => serde_json::Value::String(s.to_string_lossy()),
        Value::Table(t) => {
            let len = t.raw_len();
            let mut count = 0usize;
            let mut all_seq = true;
            for (k, _) in t.clone().pairs::<Value, Value>().flatten() {
                count += 1;
                match k {
                    Value::Integer(i) if i >= 1 && (i as usize) <= len => {}
                    Value::Number(n) if n.fract() == 0.0 && n >= 1.0 && (n as usize) <= len => {}
                    _ => all_seq = false,
                }
            }
            if all_seq && count == len {
                let mut arr = Vec::with_capacity(len);
                for i in 1..=len {
                    let item: Value = t.raw_get(i).unwrap_or(Value::Nil);
                    arr.push(to_json(lua, &item, depth + 1));
                }
                serde_json::Value::Array(arr)
            } else {
                let mut map = serde_json::Map::new();
                for (k, val) in t.clone().pairs::<Value, Value>().flatten() {
                    if matches!(val, Value::Function(_) | Value::Thread(_)) {
                        continue;
                    }
                    let key = match &k {
                        Value::String(s) => s.to_string_lossy(),
                        Value::Integer(i) => i.to_string(),
                        Value::Number(n) => lua_tostring(lua, &Value::Number(*n)),
                        Value::Boolean(b) => b.to_string(),
                        _ => continue,
                    };
                    map.insert(key, to_json(lua, &val, depth + 1));
                }
                serde_json::Value::Object(map)
            }
        }
        other => match vec_parts(lua, other) {
            Some(('v', x, y, z)) => serde_json::Value::String(format!("[{} {} {}]", fmtn(x), fmtn(y), fmtn(z))),
            Some((_, x, y, z)) => serde_json::Value::String(format!("{{{} {} {}}}", fmtn(x), fmtn(y), fmtn(z))),
            None => serde_json::Value::Null,
        },
    }
}

fn fmtn(n: f64) -> String {
    let s = format!("{:.4}", n);
    let s = s.trim_end_matches('0').trim_end_matches('.').to_string();
    if s == "-0" {
        "0".into()
    } else {
        s
    }
}

fn from_json(lua: &Lua, v: &serde_json::Value, convert: bool) -> mlua::Result<Value> {
    Ok(match v {
        serde_json::Value::Null => Value::Nil,
        serde_json::Value::Bool(b) => Value::Boolean(*b),
        serde_json::Value::Number(n) => Value::Number(n.as_f64().unwrap_or(0.0)),
        serde_json::Value::String(s) => {
            if convert {
                if let Some(inner) = s.strip_prefix('[').and_then(|r| r.strip_suffix(']')) {
                    let p: Vec<f64> = inner.split_whitespace().filter_map(|x| x.parse().ok()).collect();
                    if p.len() == 3 {
                        let f: mlua::Function = lua.globals().get("Vector")?;
                        return f.call((p[0], p[1], p[2]));
                    }
                }
                if let Some(inner) = s.strip_prefix('{').and_then(|r| r.strip_suffix('}')) {
                    let p: Vec<f64> = inner.split_whitespace().filter_map(|x| x.parse().ok()).collect();
                    if p.len() == 3 {
                        let f: mlua::Function = lua.globals().get("Angle")?;
                        return f.call((p[0], p[1], p[2]));
                    }
                }
            }
            Value::String(lua.create_string(s)?)
        }
        serde_json::Value::Array(a) => {
            let t = lua.create_table_with_capacity(a.len(), 0)?;
            for (i, item) in a.iter().enumerate() {
                t.raw_set(i + 1, from_json(lua, item, convert)?)?;
            }
            Value::Table(t)
        }
        serde_json::Value::Object(m) => {
            let t = lua.create_table_with_capacity(0, m.len())?;
            for (k, item) in m {
                let val = from_json(lua, item, convert)?;
                if convert {
                    if let Ok(n) = k.parse::<f64>() {
                        if n.is_finite() && !k.starts_with('+') && !k.is_empty() {
                            t.raw_set(n, val)?;
                            continue;
                        }
                    }
                }
                t.raw_set(k.as_str(), val)?;
            }
            Value::Table(t)
        }
    })
}

pub fn install(rt: &Runtime) -> mlua::Result<()> {
    let lua = &rt.lua;
    let u = lua.create_table()?;

    u.set(
        "AddNetworkString",
        lua.create_function(|lua, name: String| Ok(ctx(lua).shared.lock().pool_string(&name)))?,
    )?;
    u.set(
        "NetworkStringToID",
        lua.create_function(|lua, name: mlua::String| Ok(match name.to_str() { Ok(n) => ctx(lua).shared.lock().net_lookup.get(&n.to_ascii_lowercase()).copied().unwrap_or(0), Err(_) => 0 }))?,
    )?;
    u.set(
        "NetworkIDToString",
        lua.create_function(|lua, id: Option<f64>| {
            let c = ctx(lua);
            let sh = c.shared.lock();
            let id = id.unwrap_or(0.0) as i64;
            Ok(if id > 0 { sh.net_strings.get(id as usize).cloned() } else { None })
        })?,
    )?;

    u.set(
        "TableToJSON",
        lua.create_function(|lua, (t, pretty): (Value, Option<bool>)| {
            let j = to_json(lua, &t, 0);
            Ok(if pretty.unwrap_or(false) { json_string(&j, PrettyFormatter::new()) } else { json_string(&j, CompactFormatter) })
        })?,
    )?;
    u.set(
        "JSONToTable",
        lua.create_function(|lua, (s, _ignore_limits, ignore_conv): (String, Option<bool>, Option<bool>)| {
            match serde_json::from_str::<serde_json::Value>(&s) {
                Ok(v @ serde_json::Value::Object(_)) | Ok(v @ serde_json::Value::Array(_)) => from_json(lua, &v, !ignore_conv.unwrap_or(false)),
                _ => Ok(Value::Nil),
            }
        })?,
    )?;

    u.set("CRC", lua.create_function(|_, s: mlua::String| Ok(crc32fast::hash(&s.as_bytes()).to_string()))?)?;
    u.set("MD5", lua.create_function(|_, s: mlua::String| Ok(hex(&md5::Md5::digest(&*s.as_bytes()))))?)?;
    u.set("SHA1", lua.create_function(|_, s: mlua::String| Ok(hex(&sha1::Sha1::digest(&*s.as_bytes()))))?)?;
    u.set("SHA256", lua.create_function(|_, s: mlua::String| Ok(hex(&sha2::Sha256::digest(&*s.as_bytes()))))?)?;
    u.set(
        "Base64Encode",
        lua.create_function(|_, (s, inline): (mlua::String, Option<bool>)| {
            let e = base64::engine::general_purpose::STANDARD.encode(&*s.as_bytes());
            if inline.unwrap_or(false) {
                return Ok(e);
            }
            let mut out = String::with_capacity(e.len() + e.len() / 72 + 1);
            for (i, ch) in e.chars().enumerate() {
                if i > 0 && i % 72 == 0 {
                    out.push('\n');
                }
                out.push(ch);
            }
            Ok(out)
        })?,
    )?;
    u.set(
        "Base64Decode",
        lua.create_function(|lua, s: String| {
            let clean: String = s.chars().filter(|c| !c.is_whitespace()).collect();
            let d = base64::engine::general_purpose::STANDARD.decode(clean).unwrap_or_default();
            Ok(Some(lua.create_string(d)?))
        })?,
    )?;
    u.set(
        "SteamIDTo64",
        lua.create_function(|_, s: String| {
            let parts: Vec<&str> = s.trim().split(':').collect();
            if parts.len() == 3 {
                if let (Ok(y), Ok(z)) = (parts[1].parse::<u64>(), parts[2].parse::<u64>()) {
                    return Ok((76561197960265728u64 + z * 2 + y).to_string());
                }
            }
            Ok("0".to_string())
        })?,
    )?;
    u.set(
        "SteamIDFrom64",
        lua.create_function(|_, s: Value| {
            let n: u64 = match s {
                Value::String(s) => s.to_str().ok().and_then(|x| x.parse().ok()).unwrap_or(0),
                Value::Number(n) => n as u64,
                Value::Integer(i) => i as u64,
                _ => 0,
            };
            let acc = n & 0xFFFF_FFFF;
            Ok(format!("STEAM_0:{}:{}", acc & 1, acc >> 1))
        })?,
    )?;
    u.set(
        "IsValidModel",
        lua.create_function(|lua, m: String| {
            let c = ctx(lua);
            let exists = c.shared.lock().vfs.exists(&m, vfs::PathId::Game);
            Ok(m.to_ascii_lowercase().ends_with(".mdl") && exists)
        })?,
    )?;
    u.set(
        "DateStamp",
        lua.create_function(|lua, ()| {
            let f: mlua::Function = lua.load("return function() return os.date('%Y-%m-%d %H-%M-%S') end").eval()?;
            f.call::<String>(())
        })?,
    )?;
    u.set(
        "IsBinaryModuleInstalled",
        lua.create_function(|lua, name: String| {
            let c = ctx(lua);
            let p = if cfg!(windows) { format!("lua/bin/gmsv_{name}_win64.dll") } else { format!("lua/bin/gmsv_{name}_linux64.dll") };
            let exists = c.shared.lock().vfs.exists(&p, vfs::PathId::Game);
            Ok(exists)
        })?,
    )?;
    u.set("IsValidProp", lua.create_function(|_, m: String| Ok(m.to_ascii_lowercase().ends_with(".mdl")))?)?;
    u.set("IsValidRagdoll", lua.create_function(|_, m: String| Ok(m.to_ascii_lowercase().ends_with(".mdl")))?)?;
    u.set(
        "GetModelMeshes",
        lua.create_function(|lua, (model, lod, body): (String, Option<f64>, Option<f64>)| {
            let c = ctx(lua);
            let vfs = c.shared.lock().vfs.clone();
            let key = model.to_ascii_lowercase().replace(char::from(92u8), "/");
            let Some(base) = key.strip_suffix(".mdl").map(str::to_string) else { return Ok(mlua::MultiValue::new()) };
            let read = |p: &str| vfs.read(p, vfs::PathId::Game);
            let (Some(mdl), Some(vvd)) = (read(&key), read(&format!("{base}.vvd"))) else { return Ok(mlua::MultiValue::new()) };
            let Some(vtx) = [".dx90.vtx", ".vtx", ".dx80.vtx", ".sw.vtx"].iter().find_map(|e| read(&format!("{base}{e}"))) else { return Ok(mlua::MultiValue::new()) };
            let Some(info) = mdl::parse(&mdl) else { return Ok(mlua::MultiValue::new()) };
            let Some(meshes) = mdl::mesh::model_meshes(&mdl, &vvd, &vtx, lod.unwrap_or(0.0).max(0.0) as usize, body.unwrap_or(0.0) as i32) else { return Ok(mlua::MultiValue::new()) };
            let rd16 = |o: usize| mdl.get(o..o + 2).map(|b| i16::from_le_bytes([b[0], b[1]]));
            let rd32 = |o: usize| mdl.get(o..o + 4).map(|b| i32::from_le_bytes([b[0], b[1], b[2], b[3]]));
            let numskinref = rd32(220).unwrap_or(0).max(0) as usize;
            let skinindex = rd32(228).unwrap_or(0).max(0) as usize;
            let dirs: Vec<String> = info.material_dirs.iter().map(|d| d.replace(char::from(92u8), "/").to_ascii_lowercase()).collect();
            let material_path = |mi: usize| -> String {
                let ti = if mi < numskinref { rd16(skinindex + mi * 2).map(|v| v.max(0) as usize).unwrap_or(mi) } else { mi };
                let name = info.materials.get(ti).cloned().unwrap_or_default().replace(char::from(92u8), "/").to_ascii_lowercase();
                let dir = dirs.iter().find(|d| vfs.exists(&format!("materials/{d}{name}.vmt"), vfs::PathId::Game)).or(dirs.first()).cloned().unwrap_or_default();
                format!("{dir}{name}")
            };
            let vector: mlua::Function = lua.globals().get("Vector")?;
            let matrix: mlua::Function = lua.globals().get("Matrix")?;
            let vert = |v: &mdl::mesh::MeshVertex| -> mlua::Result<Table> {
                let t = lua.create_table()?;
                t.set("pos", vector.call::<Value>((v.pos[0], v.pos[1], v.pos[2]))?)?;
                t.set("normal", vector.call::<Value>((v.normal[0], v.normal[1], v.normal[2]))?)?;
                t.set("tangent", vector.call::<Value>((v.tangent[0], v.tangent[1], v.tangent[2]))?)?;
                t.set("u", v.uv[0])?;
                t.set("v", v.uv[1])?;
                t.set("userdata", lua.create_sequence_from(v.tangent)?)?;
                let w = lua.create_table()?;
                for (i, (bone, weight)) in v.weights.iter().enumerate() {
                    let e = lua.create_table()?;
                    e.set("bone", *bone)?;
                    e.set("weight", *weight)?;
                    w.raw_set(i + 1, e)?;
                }
                t.set("weights", w)?;
                Ok(t)
            };
            let out = lua.create_table()?;
            for (i, m) in meshes.iter().enumerate() {
                let t = lua.create_table()?;
                t.set("material", material_path(m.material))?;
                let tris = lua.create_table_with_capacity(m.triangles.len(), 0)?;
                for (k, v) in m.triangles.iter().enumerate() {
                    tris.raw_set(k + 1, vert(v)?)?;
                }
                t.set("triangles", tris)?;
                let vs = lua.create_table_with_capacity(m.vertices.len(), 0)?;
                for (k, v) in m.vertices.iter().enumerate() {
                    vs.raw_set(k + 1, vert(v)?)?;
                }
                t.set("verticies", vs)?;
                out.raw_set(i + 1, t)?;
            }
            let binds = lua.create_table()?;
            for (i, b) in info.bones.iter().enumerate() {
                let p = b.pose_to_bone;
                let rows = lua.create_sequence_from([
                    lua.create_sequence_from([p[0], p[1], p[2], p[3]])?,
                    lua.create_sequence_from([p[4], p[5], p[6], p[7]])?,
                    lua.create_sequence_from([p[8], p[9], p[10], p[11]])?,
                    lua.create_sequence_from([0.0f32, 0.0, 0.0, 1.0])?,
                ])?;
                let e = lua.create_table()?;
                if b.parent >= 0 {
                    e.set("parent", b.parent)?;
                }
                e.set("matrix", matrix.call::<Value>(rows)?)?;
                binds.raw_set(i, e)?;
            }
            Ok(mlua::MultiValue::from_vec(vec![Value::Table(out), Value::Table(binds)]))
        })?,
    )?;
    u.set(
        "KeyValuesToTable",
        lua.create_function(|lua, (text, escapes, preserve_case): (String, Option<bool>, Option<bool>)| {
            fn conv(lua: &Lua, items: &[(String, crate::kv::KvValue)], keep: bool) -> mlua::Result<Table> {
                let t = lua.create_table()?;
                for (k, v) in items {
                    let key = if keep { k.clone() } else { k.to_ascii_lowercase() };
                    let val = match v {
                        crate::kv::KvValue::Str(s) => match s.parse::<f64>() {
                            Ok(n) if !s.trim().is_empty() => Value::Number(n),
                            _ => Value::String(lua.create_string(s)?),
                        },
                        crate::kv::KvValue::Block(b) => Value::Table(conv(lua, b, keep)?),
                    };
                    match key.parse::<f64>() {
                        Ok(n) if n.fract() == 0.0 => t.set(n as i64, val)?,
                        _ => t.set(key, val)?,
                    }
                }
                Ok(t)
            }
            match crate::kv::parse(&text, escapes.unwrap_or(false)) {
                Some((_, crate::kv::KvValue::Block(b))) => Ok(Value::Table(conv(lua, &b, preserve_case.unwrap_or(false))?)),
                _ => Ok(Value::Table(lua.create_table()?)),
            }
        })?,
    )?;
    u.set(
        "KeyValuesToTablePreserveOrder",
        lua.create_function(|lua, (text, escapes, preserve_case): (String, Option<bool>, Option<bool>)| {
            fn conv(lua: &Lua, items: &[(String, crate::kv::KvValue)], keep: bool) -> mlua::Result<Table> {
                let t = lua.create_table()?;
                for (i, (k, v)) in items.iter().enumerate() {
                    let e = lua.create_table()?;
                    e.set("Key", if keep { k.clone() } else { k.to_ascii_lowercase() })?;
                    match v {
                        crate::kv::KvValue::Str(s) => e.set("Value", s.as_str())?,
                        crate::kv::KvValue::Block(b) => e.set("Value", conv(lua, b, keep)?)?,
                    }
                    t.set(i + 1, e)?;
                }
                Ok(t)
            }
            match crate::kv::parse(&text, escapes.unwrap_or(false)) {
                Some((_, crate::kv::KvValue::Block(b))) => Ok(Value::Table(conv(lua, &b, preserve_case.unwrap_or(false))?)),
                _ => Ok(Value::Table(lua.create_table()?)),
            }
        })?,
    )?;
    lua.globals().set("util", u)?;
    let _ = lua.globals().get::<Table>("util")?;
    Ok(())
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}
