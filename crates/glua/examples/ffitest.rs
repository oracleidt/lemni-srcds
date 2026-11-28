fn main() {
    let lua = unsafe { mlua::Lua::unsafe_new() };
    let code = r#"
local ffi = require("ffi")
ffi.cdef[[ typedef struct { float x, y, z; } gm_vector; ]]
local meta = {}
meta.__index = meta
meta.MetaName = "Vector"
function meta.__add(a, b) return ffi.new("gm_vector", a.x + b.x, a.y + b.y, a.z + b.z) end
function meta.__tostring(v) return string.format("%f %f %f", v.x, v.y, v.z) end
local V = ffi.metatype("gm_vector", meta)
local v = V(1, 2, 3)
meta.Length = function(s) return math.sqrt(s.x*s.x + s.y*s.y + s.z*s.z) end
local out = {}
out[#out+1] = "type=" .. type(v)
out[#out+1] = "getmt_is_meta=" .. tostring(getmetatable(v) == meta)
out[#out+1] = "dbg_getmt_is_meta=" .. tostring(debug.getmetatable(v) == meta)
out[#out+1] = "tostring=" .. tostring(v + V(1,1,1))
out[#out+1] = "len=" .. v:Length()
out[#out+1] = "x=" .. v.x
v.x = 0.1
out[#out+1] = "x2=" .. v.x
local t0 = os.clock()
local acc = V(0,0,0)
for i = 1, 5000000 do acc = acc + v end
out[#out+1] = string.format("5M adds %.3fs", os.clock() - t0)
local ok, err = pcall(function() return v.nope end)
out[#out+1] = "missing field ok=" .. tostring(ok) .. " " .. tostring(err)
return table.concat(out, "\n")
"#;
    let s: String = lua.load(code).eval().unwrap();
    println!("{s}");
}
