use crate::luasend::Hash;
use proto::gmod;
use sha2::Digest;

pub const LOADER_HOST: &str = "lua/includes/init.lua";
const CHUNK_DIR: &str = "lua/lemni_bundle/";

const LOADER: &str = r##"local B = __LEMNI_BUNDLE or {}
__LEMNI_BUNDLE = B
B.src = B.src or {}
B.ver = B.ver or {}
B.loaded = B.loaded or {}
B.cn = B.cn or {}
B.rn = B.rn or {}
if not B.ogi then
	local ogi, gsub1, sub1 = debug.getinfo, string.sub, string.sub
	B.ogi = ogi
	debug.getinfo = function(a, b, c)
		local i
		if type(a) == "number" then
			i = ogi(a >= 0 and a + 1 or a, b)
		elseif a == nil then
			i = ogi(2, b)
		elseif c ~= nil or (type(a) == "thread") then
			i = ogi(a, b, c)
		else
			i = ogi(a, b)
		end
		if i and i.source then
			local s = i.source
			local at = sub1(s, 1, 1) == "@"
			local p = B.rn[at and sub1(s, 2) or s]
			if p then
				i.source = at and ("@" .. p) or p
				i.short_src = p
			end
		end
		return i
	end
end
B.chunks = {CHUNKS}
B.pack = {PACK}
B.ent = {ENTRIES}
B.real = {REAL}
B.stack = B.stack or {}
B.req = B.req or {}
B.gm = B.gm or {}
B.gmreg = B.gmreg or {}
local ccomp, err, lower, gsub, match, sub, find = CompileString, error, string.lower, string.gsub, string.match, string.sub, string.find
local function nop() end
local function compile(src, name, h)
	if type(src) ~= "string" or not find(src, "%S") then return nop end
	local f = ccomp(src, name, h)
	if type(f) == "string" and find(f, "Invalid script", 1, true) then return nop end
	return f
end
local xpcall, pcall, unpack, sort, type, pairs, ipairs, tostring = xpcall, pcall, unpack, table.sort, type, pairs, ipairs, tostring
local oinc, oreq, ocomp = B.oinc or include, B.oreq or require, B.ocomp or CompileFile
B.oinc, B.oreq, B.ocomp = oinc, oreq, ocomp
local ofile = B.ofile or { Find = file.Find, Exists = file.Exists, IsDir = file.IsDir, Size = file.Size }
B.ofile = ofile
local S = B.stack
local idx, dirs
local function norm(n)
	n = lower(gsub(n, "\\", "/"))
	n = gsub(n, "/+", "/")
	if sub(n, 1, 1) == "/" then n = sub(n, 2) end
	return n
end
local function index()
	idx, dirs = {}, {}
	for k in pairs(B.src) do
		local l = lower(k)
		idx[l] = k
		local d, f = match(l, "^(.*)/([^/]+)$")
		if d then
			local e = dirs[d]
			if not e then e = { f = {}, d = {} } dirs[d] = e end
			e.f[f] = true
			while true do
				local pd, pn = match(d, "^(.*)/([^/]+)$")
				if not pd then break end
				local pe = dirs[pd]
				if not pe then pe = { f = {}, d = {} } dirs[pd] = pe end
				if pe.d[pn] then break end
				pe.d[pn] = true
				d = pd
			end
		end
	end
end
local function report(e)
	local f = ErrorNoHaltWithStack or ErrorNoHalt
	if f then f(tostring(e) .. "\n") end
	return e
end
function B.load()
	local fresh = false
	for _, pk in ipairs(B.pack) do
		if not B.loaded[pk] then
			B.loaded[pk] = true
			fresh = true
			local f = file.Open(pk, "rb", "GAME")
			local data = f and f:Read(f:Size())
			if f then f:Close() end
			local text = data and util.Decompress(data)
			local fn = text and compile(text, "lemni_luapack", false)
			if type(fn) == "function" then
				local ok, e = pcall(fn)
				if not ok then report("Lemni Lua pack failed: " .. tostring(e)) B.packfail = true end
			else
				B.packfail = true
			end
		end
	end
	for _, c in ipairs(B.chunks) do
		if not B.loaded[c] then
			B.loaded[c] = true
			oinc(c)
			fresh = true
		end
	end
	if B.packfail and not B.askedfallback then
		B.askedfallback = true
		if RunConsoleCommand then RunConsoleCommand("lemni_nopack") end
	end
	if fresh or not idx then index() end
end
local function prefixes()
	local p = { "lua/", "gamemodes/" }
	for _, g in ipairs(B.gm) do p[#p + 1] = "gamemodes/" .. g .. "/entities/" end
	return p
end
local function islua(path)
	return path == "LUA" or path == "lsv" or path == "lcl"
end
local function current()
	local c = S[#S]
	if c then return lower(c) end
	for l = 4, 14 do
		local i = debug.getinfo(l, "S")
		if not i then break end
		local src = i.source or ""
		if sub(src, 1, 1) == "@" then src = sub(src, 2) end
		src = B.rn[src] or src
		if find(src, "^lua/") or find(src, "^gamemodes/") then return lower(src) end
	end
end
local function candidates(n, cur)
	local out = {}
	local d = cur and match(cur, "^(.*)/[^/]*$")
	if d then out[#out + 1] = d .. "/" .. n end
	local pre = prefixes()
	for _, p in ipairs(pre) do out[#out + 1] = p .. n end
	if d then
		local root, ld
		if d == "lua" then
			root, ld = "lua/", ""
		elseif sub(d, 1, 4) == "lua/" then
			root, ld = "lua/", sub(d, 5)
		elseif sub(d, 1, 10) == "gamemodes/" then
			local rest = sub(d, 11)
			local i = find(rest, "/entities/", 1, true)
			if i then
				root, ld = "gamemodes/" .. sub(rest, 1, i - 1) .. "/entities/", sub(rest, i + 10)
			else
				root, ld = "gamemodes/", rest
			end
		end
		if ld and ld ~= "" then
			for _, p in ipairs(pre) do out[#out + 1] = p .. ld .. "/" .. n end
			out[#out + 1] = root .. ld .. "/" .. n
		end
	end
	return out
end
local function resolve(name)
	B.load()
	local cs = candidates(norm(name), current())
	for _, c in ipairs(cs) do
		local k = idx[c]
		if k then return k, cs end
	end
	return nil, cs
end
local function pop(d, ...)
	for i = #S, d + 1, -1 do S[i] = nil end
	return ...
end
local function after(d, ok, ...)
	pop(d)
	if ok then return ... end
end
local function exec(k)
	local f = compile(B.src[k], B.cn[k] or k, false)
	if type(f) == "string" then
		report(f)
		return
	end
	local d = #S
	S[d + 1] = k
	if k == "lua/includes/extensions/file.lua" then
		local r = { after(d, xpcall(f, report)) }
		B.wrapread()
		return unpack(r)
	end
	return after(d, xpcall(f, report))
end
local function relof(c)
	local best
	for _, p in ipairs(prefixes()) do
		if sub(c, 1, #p) == p and (not best or #p > #best) then best = p end
	end
	if best then return sub(c, #best + 1) end
end
local function fallback(cs, name)
	for _, c in ipairs(cs) do
		local rel = relof(c)
		if rel and ofile.Exists(rel, "LUA") then
			local d = #S
			S[d + 1] = c
			return pop(d, oinc(rel))
		end
	end
	return oinc(name)
end
function include(name)
	if type(name) ~= "string" then return oinc(name) end
	local k, cs = resolve(name)
	if k then return exec(k) end
	return fallback(cs, name)
end
function require(name)
	if type(name) ~= "string" then return oreq(name) end
	B.load()
	local k = idx["lua/includes/modules/" .. norm(name) .. ".lua"]
	if not k then return oreq(name) end
	if B.req[k] then return end
	B.req[k] = true
	exec(k)
	if k == "lua/includes/modules/gamemode.lua" then B.wrapgm() end
	if k == "lua/includes/modules/weapons.lua" then B.wraploaded("weapons", 1) end
	if k == "lua/includes/modules/scripted_ents.lua" then B.wraploaded("scripted_ents", 2, 3) end
end
function CompileFile(name, ...)
	if type(name) ~= "string" then return ocomp(name, ...) end
	local k = resolve(name)
	if not k then return ocomp(name, ...) end
	local f = compile(B.src[k], B.cn[k] or k, false)
	if type(f) == "string" then
		report(f)
		return
	end
	return f
end
local function luakeys(name)
	B.load()
	local n = norm(name)
	local out = {}
	for _, p in ipairs(prefixes()) do out[#out + 1] = p .. n end
	return out
end
local function lookup(name)
	for _, c in ipairs(luakeys(name)) do
		local k = idx[c]
		if k then return k end
	end
end
local function isdir(name)
	for _, c in ipairs(luakeys(name)) do
		if dirs[c] then return true end
	end
end
local function glob(p)
	p = gsub(p, "[%^%$%(%)%%%.%[%]%+%-%?]", "%%%0")
	p = gsub(p, "%*", ".*")
	return "^" .. p .. "$"
end
function file.Find(pattern, path, order, ...)
	local f, d = ofile.Find(pattern, path, order, ...)
	if type(pattern) ~= "string" or not islua(path) then return f, d end
	B.load()
	f, d = f or {}, d or {}
	local p = norm(pattern)
	local dir, last = match(p, "^(.*)/([^/]*)$")
	if not dir then dir, last = "", p end
	local lp = glob(last)
	local seenf, seend = {}, {}
	for _, v in ipairs(f) do seenf[lower(v)] = true end
	for _, v in ipairs(d) do seend[lower(v)] = true end
	local added = false
	for _, pre in ipairs(prefixes()) do
		local e = dirs[dir == "" and sub(pre, 1, -2) or pre .. dir]
		if e then
			for nm in pairs(e.f) do
				if not seenf[nm] and match(nm, lp) then
					seenf[nm] = true
					f[#f + 1] = nm
					added = true
				end
			end
			for nm in pairs(e.d) do
				if not seend[nm] and match(nm, lp) then
					seend[nm] = true
					d[#d + 1] = nm
					added = true
				end
			end
		end
	end
	if added then
		if order == "namedesc" then
			sort(f, function(a, b) return a > b end)
			sort(d, function(a, b) return a > b end)
		else
			sort(f)
			sort(d)
		end
	end
	return f, d
end
function file.Exists(name, path, ...)
	if type(name) == "string" and islua(path) and (lookup(name) or isdir(name)) then return true end
	return ofile.Exists(name, path, ...)
end
function file.IsDir(name, path, ...)
	if type(name) == "string" and islua(path) and isdir(name) then return true end
	return ofile.IsDir(name, path, ...)
end
function file.Size(name, path, ...)
	if type(name) == "string" and islua(path) then
		local k = lookup(name)
		if k then return #B.src[k] end
	end
	return ofile.Size(name, path, ...)
end
function B.wrapread()
	local read = file.Read
	if not read or read == B.wread then return end
	B.oread = read
	B.wread = function(name, path, ...)
		if type(name) == "string" and islua(path) then
			local k = lookup(name)
			if k then return B.src[k] end
		end
		return B.oread(name, path, ...)
	end
	file.Read = B.wread
end
local KINDS = {
	{ "weapons", "SWEP", "weapons", { "cl_init.lua", "shared.lua" } },
	{ "entities", "ENT", "scripted_ents", { "cl_init.lua", "shared.lua" } },
	{ "effects", "EFFECT", "effects", { "init.lua" } },
}
local function keys(t)
	local o = {}
	for k in pairs(t or {}) do o[#o + 1] = k end
	sort(o)
	return o
end
local function chain()
	local out, g, n = {}, GAMEMODE or GM, 0
	while type(g) == "table" and n < 32 do
		if type(g.FolderName) == "string" then table.insert(out, 1, lower(g.FolderName)) end
		g = g.BaseClass
		n = n + 1
	end
	return out
end
local function loadone(kind, global, lib, folder, key, cls)
	local t = { Folder = folder }
	if kind ~= "effects" then t.ClassName = cls end
	if kind == "weapons" then
		t.Primary = {}
		t.Secondary = {}
		if cls ~= "weapon_base" then t.Base = "weapon_base" end
	end
	_G[global] = t
	exec(key)
	local v = _G[global]
	_G[global] = nil
	if kind == "entities" and v and v.Type == nil and v.Base == nil then
		MsgN("Refusing to load " .. cls .. " because it is missing Type and Base keys!")
		return
	end
	local L = _G[lib]
	if v and L and L.Register then
		local ok, e = pcall(L.Register, v, cls)
		if not ok then report(e) end
	end
end
B.kdone = B.kdone or {}
local function gmchain()
	if B.gmset then return end
	B.gmset = true
	B.gm = chain()
	local have = {}
	for _, g in ipairs(B.gm) do have[g] = true end
	for _, g in ipairs(B.gmreg) do
		if not have[g] then
			have[g] = true
			B.gm[#B.gm + 1] = g
		end
	end
end
function B.pass(i, onloaded)
	if B.kdone[i] then return end
	B.kdone[i] = true
	B.load()
	gmchain()
	local pre = prefixes()
	local K = KINDS[i]
	local kind, global, lib, entries = K[1], K[2], K[3], K[4]
	local seen = {}
	for r in pairs(B.real) do
		for _, p in ipairs(pre) do
			if p ~= "gamemodes/" and sub(r, 1, #p + #kind + 1) == p .. kind .. "/" then
				local rest = sub(r, #p + #kind + 2)
				local cls = match(rest, "^([^/]+)%.lua$")
				if not cls then
					local c2, en = match(rest, "^([^/]+)/([^/]+)$")
					for _, x in ipairs(entries) do
						if en == x then cls = c2 end
					end
				end
				if cls then seen[cls] = true end
			end
		end
	end
	for _, p in ipairs(pre) do
		local e = dirs[p .. kind]
		if e then
			for _, f in ipairs(keys(e.f)) do
				if sub(f, -4) == ".lua" then
					local cls = sub(f, 1, -5)
					if not seen[cls] then
						seen[cls] = true
						loadone(kind, global, lib, kind .. "/" .. cls, idx[p .. kind .. "/" .. f], cls)
					end
				end
			end
			for _, cls in ipairs(keys(e.d)) do
				if not seen[cls] then
					for _, en in ipairs(entries) do
						local k = idx[p .. kind .. "/" .. cls .. "/" .. en]
						if k then
							seen[cls] = true
							loadone(kind, global, lib, kind .. "/" .. cls, k, cls)
							break
						end
					end
				end
			end
		end
	end
	local L = _G[lib]
	if onloaded and L and L.OnLoaded then
		local ok, e = pcall(L.OnLoaded)
		if not ok then report(e) end
	end
end
function B.refresh(p, s)
	B.load()
	local l = lower(norm(p))
	local k = idx[l]
	if not k then
		k = l
		B.src[k] = s
		index()
	else
		B.src[k] = s
	end
	local done = false
	for _, K in ipairs(KINDS) do
		local kind, global, lib, entries = K[1], K[2], K[3], K[4]
		local base, rest = match(l, "^(lua/" .. kind .. "/)(.+)$")
		if not base then base, rest = match(l, "^(gamemodes/[^/]+/entities/" .. kind .. "/)(.+)$") end
		if base then
			local cls = match(rest, "^([^/]+)%.lua$")
			local key = k
			if not cls then
				cls = match(rest, "^([^/]+)/")
				key = nil
				if cls then
					for _, en in ipairs(entries) do
						local ek = idx[base .. cls .. "/" .. en]
						if ek then key = ek break end
					end
				end
			end
			if cls and key then
				loadone(kind, global, lib, kind .. "/" .. cls, key, cls)
				done = true
			end
			break
		end
	end
	if not done then
		if match(l, "^gamemodes/[^/]+/gamemode/") and GAMEMODE then
			local prev = GM
			GM = GAMEMODE
			exec(k)
			GM = prev
		else
			exec(k)
		end
	end
	if hook and hook.Run then hook.Run("OnReloaded") end
end
function B.scripted()
	if B.sdone then return end
	B.sdone = true
	for i = 1, #KINDS do B.pass(i, true) end
end
function B.wraploaded(lib, before, after)
	local L = _G[lib]
	if not L or not L.OnLoaded or L.OnLoaded == B["wl_" .. lib] then return end
	local orig = L.OnLoaded
	B["wl_" .. lib] = function(...)
		if before then B.pass(before, false) end
		local r = { orig(...) }
		if after then B.pass(after, false) end
		return unpack(r)
	end
	L.OnLoaded = B["wl_" .. lib]
end
local TRIG = { CreateTeams = true, PreGamemodeLoaded = true, OnGamemodeLoaded = true, PostGamemodeLoaded = true, Initialize = true, InitPostEntity = true }
function B.arm()
	if B.sdone or not hook or not hook.Call or hook.Call == B.hc then return end
	local hc = hook.Call
	B.hc = function(name, ...)
		if TRIG[name] and not B.sdone then
			if hook.Call == B.hc then hook.Call = hc end
			B.scripted()
		end
		return hc(name, ...)
	end
	hook.Call = B.hc
end
function B.wrapgm()
	if not gamemode or not gamemode.Register or gamemode.Register == B.greg then return end
	local reg = gamemode.Register
	B.greg = function(t, name, ...)
		if type(name) == "string" then B.gmreg[#B.gmreg + 1] = lower(name) end
		local r = { reg(t, name, ...) }
		B.arm()
		return unpack(r)
	end
	gamemode.Register = B.greg
end
local function runall(dir)
	B.load()
	local e = dirs[dir]
	if not e then return end
	for _, f in ipairs(keys(e.f)) do
		if sub(f, -4) == ".lua" and not B.real[dir .. "/" .. f] and not B.ent[dir .. "/" .. f] then
			local k = idx[dir .. "/" .. f]
			if k then exec(k) end
		end
	end
end
function B.autorun()
	if B.autoran then return end
	B.autoran = true
	if notification == nil and require then pcall(require, "notification") end
	runall("lua/autorun")
	runall("lua/autorun/client")
	runall("lua/postprocess")
	runall("lua/matproxy")
end
function B.afterbase()
	if B.based then return end
	B.based = true
	if net and net.Receive and util and util.Decompress then
		net.Receive("lemni_luarefresh", function()
			local p = net.ReadString()
			local n = net.ReadUInt(32)
			local s = util.Decompress(net.ReadData(n))
			if s then B.refresh(p, s) end
		end)
	end
	B.autorun()
	runall("lua/skins")
end
local function rethrow(d, ok, e, ...)
	pop(d)
	if not ok then err(e, 0) end
	return e, ...
end
function B.run(p, v, ...)
	local s = B.src[p]
	if s == nil or B.ver[p] ~= v then
		B.load()
		s = B.src[p]
	end
	if s == nil then
		if B.packfail then return end
		err("missing bundled Lua file " .. p)
	end
	local f = compile(s, B.cn[p] or p, false)
	if type(f) == "string" then err(f, 0) end
	local d = #S
	S[d + 1] = p
	if p == "lua/includes/extensions/file.lua" then
		local r = { rethrow(d, pcall(f, ...)) }
		B.wrapread()
		return unpack(r)
	end
	if d == 0 and find(lower(p), "^gamemodes/[^/]+/gamemode/cl_init%.lua$") then
		local r = { pcall(f, ...) }
		pop(d)
		B.arm()
		if lower(p) == "gamemodes/base/gamemode/cl_init.lua" then B.afterbase() end
		if not r[1] then err(r[2], 0) end
		return unpack(r, 2, table.maxn(r))
	end
	if d == 0 and lower(p) == "lua/derma/init.lua" then
		local r = { pcall(f, ...) }
		pop(d)
		B.autorun()
		runall("lua/vgui")
		if not r[1] then err(r[2], 0) end
		return unpack(r, 2, table.maxn(r))
	end
	return rethrow(d, pcall(f, ...))
end
B.wrapread()
if #B.pack > 0 then
	B.load()
	if B.packfail then return end
end
"##;

pub fn engine_entry(path: &str) -> bool {
    let p = path.to_ascii_lowercase();
    if p == LOADER_HOST || p == "lua/derma/init.lua" || p == "lua/skins/default.lua" {
        return true;
    }
    match p.strip_prefix("gamemodes/") {
        Some(rest) => {
            let mut it = rest.splitn(3, '/');
            let (_, kind, tail) = (it.next(), it.next(), it.next());
            kind == Some("gamemode") && tail == Some("cl_init.lua")
        }
        None => false,
    }
}

pub struct BundleFile {
    pub path: String,
    pub data: Vec<u8>,
    pub custom: bool,
    pub chunk: Option<String>,
}

pub struct Bundle {
    pub table: Vec<(String, Vec<u8>)>,
    pub chunks: usize,
    pub bundled: usize,
    pub packs: Vec<(String, Vec<u8>)>,
}

fn hex8(h: &[u8]) -> String {
    h.iter().take(4).map(|b| format!("{b:02x}")).collect()
}

fn long_bracket(s: &str) -> usize {
    let mut n = 0;
    loop {
        let close = format!("]{}]", "=".repeat(n));
        if !s.contains(&close) {
            return n;
        }
        n += 1;
    }
}

fn entry_text(path: &str, ver: &str, src: &str, chunk: Option<&str>) -> String {
    let n = long_bracket(src);
    let eq = "=".repeat(n);
    let cn = chunk.map(|c| format!("N[\"{}\"]=\"{}\"\n", lua_escape(path), lua_escape(c))).unwrap_or_default();
    format!("S[\"{}\"]=[{eq}[\n{}]{eq}]\nV[\"{}\"]=\"{}\"\n{cn}", lua_escape(path), src, lua_escape(path), ver)
}

fn lua_escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

fn fits(text: &str, level: u32) -> Option<usize> {
    let c = gmod::lzma_compress(text.as_bytes(), level)?;
    Some(c.len() + gmod::HASH_LEN)
}

pub fn build(files: &[BundleFile], level: u32, pack_dir: Option<&str>) -> Option<Bundle> {
    let use_pack = pack_dir.is_some();
    let host = files.iter().find(|f| f.path.eq_ignore_ascii_case(LOADER_HOST))?;
    let limit = gmod::STOCK_MAX_BLOB - 1024;
    let header = "local S, V, N, R = __LEMNI_BUNDLE.src, __LEMNI_BUNDLE.ver, __LEMNI_BUNDLE.cn, __LEMNI_BUNDLE.rn\n";
    use rayon::prelude::*;
    let checked: Vec<Option<Option<(String, String, String)>>> = files
        .par_iter()
        .map(|f| {
            if f.path.eq_ignore_ascii_case(LOADER_HOST) {
                return Some(None);
            }
            let raw = f.data.strip_suffix(&[0u8]).unwrap_or(&f.data);
            let Ok(src) = std::str::from_utf8(raw) else { return Some(None) };
            let ver = hex8(&sha2::Sha256::digest(raw));
            let text = entry_text(&f.path, &ver, src, f.chunk.as_deref());
            if !use_pack && fits(&format!("{header}{text}"), level)? > limit {
                return Some(None);
            }
            Some(Some((f.path.clone(), ver, text)))
        })
        .collect();
    let mut items: Vec<(String, String, String)> = Vec::new();
    for c in checked {
        if let Some(it) = c? {
            items.push(it);
        }
    }
    items.sort_by(|a, b| a.0.to_ascii_lowercase().cmp(&b.0.to_ascii_lowercase()));
    let mut chunks: Vec<String> = Vec::new();
    let mut packs: Vec<(String, Vec<u8>)> = Vec::new();
    if let Some(dir) = pack_dir {
        let custom: std::collections::HashSet<&str> = files.iter().filter(|f| f.custom).map(|f| f.path.as_str()).collect();
        for want in [false, true] {
            let group: Vec<&(String, String, String)> = items.iter().filter(|x| custom.contains(x.0.as_str()) == want).collect();
            if group.is_empty() {
                continue;
            }
            let text: String = std::iter::once(header.to_string()).chain(group.iter().map(|x| x.2.clone())).collect();
            let data = gmod::lzma_compress(text.as_bytes(), level)?;
            let h = sha2::Sha256::digest(&data);
            packs.push((format!("{dir}/lemni_{}.dat", hex8(&h)), data));
        }
    }
    let mut i = if use_pack { items.len() } else { 0 };
    while i < items.len() {
        let mut take = 1;
        let mut raw: usize = items[i].2.len();
        let mut target = limit * 4;
        while i + take < items.len() && raw + items[i + take].2.len() < target {
            raw += items[i + take].2.len();
            take += 1;
        }
        loop {
            let text: String = std::iter::once(header.to_string()).chain(items[i..i + take].iter().map(|x| x.2.clone())).collect();
            let size = fits(&text, level)?;
            if size <= limit {
                let grow = i + take < items.len() && size < limit * 9 / 10;
                if grow {
                    let ratio = raw as f64 / size as f64;
                    target = (limit as f64 * ratio * 0.97) as usize;
                    let mut extra = 0;
                    let mut r2 = raw;
                    while i + take + extra < items.len() && r2 + items[i + take + extra].2.len() < target {
                        r2 += items[i + take + extra].2.len();
                        extra += 1;
                    }
                    if extra > 0 {
                        let text2: String = std::iter::once(header.to_string()).chain(items[i..i + take + extra].iter().map(|x| x.2.clone())).collect();
                        if fits(&text2, level)? <= limit {
                            take += extra;
                            raw = r2;
                            chunks.push(text2);
                            break;
                        }
                    }
                }
                chunks.push(text);
                break;
            }
            if take == 1 {
                chunks.push(text);
                break;
            }
            take = (take * 3 / 4).max(1);
            raw = items[i..i + take].iter().map(|x| x.2.len()).sum();
        }
        i += take;
    }
    let mut table: Vec<(String, Vec<u8>)> = Vec::new();
    let mut chunk_paths: Vec<String> = Vec::new();
    for c in &chunks {
        let h = hex8(&sha2::Sha256::digest(c.as_bytes()));
        let p = format!("{CHUNK_DIR}{h}_{}.lua", chunk_paths.len());
        chunk_paths.push(p.clone());
        let mut d = c.clone().into_bytes();
        d.push(0);
        table.push((p, d));
    }
    let list = chunk_paths.iter().map(|p| format!("\"{}\"", lua_escape(p.trim_start_matches("lua/")))).collect::<Vec<_>>().join(", ");
    let real = files
        .iter()
        .filter(|f| !f.path.eq_ignore_ascii_case(LOADER_HOST) && !items.iter().any(|x| x.0 == f.path))
        .map(|f| format!("[\"{}\"] = true", lua_escape(&f.path.to_ascii_lowercase())))
        .collect::<Vec<_>>()
        .join(", ");
    let pack_name = format!("{{ {} }}", packs.iter().map(|(n, _)| format!("\"{}\"", lua_escape(n))).collect::<Vec<_>>().join(", "));
    let ents = items
        .iter()
        .filter(|x| engine_entry(&x.0))
        .map(|x| format!("[\"{}\"] = true", lua_escape(&x.0.to_ascii_lowercase())))
        .collect::<Vec<_>>()
        .join(", ");
    let loader = LOADER.replace("{ENTRIES}", &format!("{{ {ents} }}")).replace("{CHUNKS}", &format!("{{ {list} }}")).replace("{REAL}", &format!("{{ {real} }}")).replace("{PACK}", &pack_name);
    let host_raw = host.data.strip_suffix(&[0u8]).unwrap_or(&host.data);
    let mut host_data = loader.into_bytes();
    host_data.extend_from_slice(host_raw);
    host_data.push(0);
    let mut out: Vec<(String, Vec<u8>)> = Vec::with_capacity(files.len() + table.len());
    let mut seen_out: std::collections::HashSet<String> = std::collections::HashSet::new();
    for f in files {
        if !seen_out.insert(f.path.to_ascii_lowercase()) {
            continue;
        }
        if f.path.eq_ignore_ascii_case(LOADER_HOST) {
            out.push((f.path.clone(), host_data.clone()));
            continue;
        }
        match items.iter().find(|x| x.0 == f.path) {
            Some((p, ver, _)) => {
                if !engine_entry(p) {
                    continue;
                }
                let stub = format!("return __LEMNI_BUNDLE.run(\"{}\", \"{}\", ...)\n\0", lua_escape(p), ver);
                out.push((f.path.clone(), stub.into_bytes()));
            }
            None => out.push((f.path.clone(), f.data.clone())),
        }
    }
    let bundled = items.len();
    out.extend(table);
    Some(Bundle { table: out, chunks: chunk_paths.len(), bundled, packs })
}

pub fn input_key(files: &[BundleFile], level: u32, pack_dir: Option<&str>) -> String {
    let mut h = sha2::Sha256::new();
    h.update(b"lemni-bundle-v4");
    h.update(level.to_le_bytes());
    h.update(pack_dir.unwrap_or("").as_bytes());
    h.update([0u8]);
    h.update(LOADER.as_bytes());
    for f in files {
        h.update((f.path.len() as u64).to_le_bytes());
        h.update(f.path.as_bytes());
        h.update((f.data.len() as u64).to_le_bytes());
        h.update(&f.data);
        h.update(f.chunk.as_deref().unwrap_or("").as_bytes());
        h.update([0u8]);
    }
    h.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

pub fn save(path: &std::path::Path, b: &Bundle) -> std::io::Result<()> {
    let mut out: Vec<u8> = Vec::new();
    out.extend_from_slice(b"LEMNBND3");
    out.extend_from_slice(&(b.chunks as u32).to_le_bytes());
    out.extend_from_slice(&(b.bundled as u32).to_le_bytes());
    out.extend_from_slice(&(b.table.len() as u32).to_le_bytes());
    for (p, d) in &b.table {
        out.extend_from_slice(&(p.len() as u32).to_le_bytes());
        out.extend_from_slice(p.as_bytes());
        out.extend_from_slice(&(d.len() as u32).to_le_bytes());
        out.extend_from_slice(d);
    }
    out.extend_from_slice(&(b.packs.len() as u32).to_le_bytes());
    for (p, d) in &b.packs {
        out.extend_from_slice(&(p.len() as u32).to_le_bytes());
        out.extend_from_slice(p.as_bytes());
        out.extend_from_slice(&(d.len() as u32).to_le_bytes());
        out.extend_from_slice(d);
    }
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, &out)?;
    std::fs::rename(&tmp, path)
}

pub fn load(path: &std::path::Path) -> Option<Bundle> {
    let d = std::fs::read(path).ok()?;
    let mut i = 0usize;
    let mut take = |n: usize| -> Option<&[u8]> {
        let s = d.get(i..i + n)?;
        i += n;
        Some(s)
    };
    if take(8)? != b"LEMNBND3" {
        return None;
    }
    let u = |s: &[u8]| u32::from_le_bytes([s[0], s[1], s[2], s[3]]) as usize;
    let chunks = u(take(4)?);
    let bundled = u(take(4)?);
    let n = u(take(4)?);
    let mut table = Vec::with_capacity(n);
    for _ in 0..n {
        let pl = u(take(4)?);
        let p = String::from_utf8(take(pl)?.to_vec()).ok()?;
        let dl = u(take(4)?);
        let data = take(dl)?.to_vec();
        table.push((p, data));
    }
    let mut packs = Vec::new();
    for _ in 0..u(take(4)?) {
        let pl = u(take(4)?);
        let p = String::from_utf8(take(pl)?.to_vec()).ok()?;
        let dl = u(take(4)?);
        packs.push((p, take(dl)?.to_vec()));
    }
    Some(Bundle { table, chunks, bundled, packs })
}

pub fn hash_of(data: &[u8]) -> Hash {
    sha2::Sha256::digest(data).into()
}
