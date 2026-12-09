local gen = __lemni_loadstring
__lemni_loadstring = nil
local getinfo, getup = debug.getinfo, debug.getupvalue
local NOJIT = {}
__lemni_hook_nojit = NOJIT
local type, pairs, rawget, rawset, select, tostring = type, pairs, rawget, rawset, select, tostring
local format, concat = string.format, table.concat
local clock = os.clock

local FNK = "fn"
local KNOWN = { ["686832227765d8cd"] = "base", ["2bd82674240b8d83"] = "ulib" }

local function upv(f, name)
	for i = 1, 60 do
		local n, v = getup(f, i)
		if not n then return nil end
		if n == name then return v end
	end
end

local function key_literal(k, keys)
	if type(k) == "string" then return format("%q", k) end
	keys[#keys + 1] = k
	return "K[" .. #keys .. "]"
end

local function liner(LS, LE)
	local cur = 1
	return function(want)
		want = want or cur
		if want <= cur then return " " end
		local n = want - cur
		cur = want
		return string.rep(string.char(10), n)
	end
end

local function build_ulib(name, T, IsValid, BH, inval, slow, LS, LE, LD)
	local keys, out = {}, {}
	local at = liner()
	out[#out + 1] = "local T, K, IsValid, BH, name, inval, slow, ver0 = ..." .. at(LD) .. "return function(gm, ...) local v, a, b, c, d, e, f, P, k"
	for i = -2, 2 do
		local P = T[i]
		if i > -2 then out[#out + 1] = format("if inval() ~= ver0 then return slow(name, gm, %d, ...) end", i) end
		out[#out + 1] = format("P = T[%d]", i)
		if P ~= nil then
			for key in pairs(P) do
				local lit = key_literal(key, keys)
				local ret = (i > -2 and i < 2) and " if a ~= nil then return a, b, c, d, e, f end" or ""
				out[#out + 1] = format("k = %s v = P[k] if v then if v.isstring then%sa, b, c, d, e, f = v.fn(...)%s elseif IsValid(k) then%sa, b, c, d, e, f = v.fn(k, ...)%s else P[k] = nil BH[name][k] = nil inval(true) end end", lit, at(type(key) == "string" and LS or LE), ret, at(type(key) ~= "string" and LE or nil), ret)
			end
		end
	end
	out[#out + 1] = "if not gm then return end local G = gm[name] if G == nil then return end return G(gm, ...) end"
	return keys, concat(out, " ")
end

local function build_base(name, T, IsValid, isstring, inval, LS, LE, LD)
	local keys, out = {}, {}
	local at = liner()
	out[#out + 1] = "local T, K, IsValid, isstring, name, inval = ..." .. at(LD) .. "return function(gm, ...) local v, a, b, c, d, e, f, k"
	for key in pairs(T) do
		local lit = key_literal(key, keys)
		out[#out + 1] = format("k = %s v = T[k] if v then if isstring(k) then%sa, b, c, d, e, f = v(...) elseif IsValid(k) then%sa, b, c, d, e, f = v(k, ...) else T[k] = nil inval(true) end if a ~= nil then return a, b, c, d, e, f end end", lit, at(type(key) == "string" and LS or LE), at(type(key) ~= "string" and LE or nil))
	end
	out[#out + 1] = "if not gm then return end local G = gm[name] if G == nil then return end return G(gm, ...) end"
	return keys, concat(out, " ")
end

local function accel(kind, H, orig, chunkname, LS, LE, LD)
	local Hooks = upv(orig, "Hooks")
	local IsValid = upv(orig, "IsValid")
	if type(Hooks) ~= "table" or type(IsValid) ~= "function" then return false end
	local BH, isstring
	if kind == "ulib" then
		BH = upv(orig, "BackwardsHooks")
		if type(BH) ~= "table" then return false end
	else
		isstring = upv(orig, "isstring")
		if type(isstring) ~= "function" then return false end
	end
	local origAdd, origRemove = rawget(H, "Add"), rawget(H, "Remove")
	if type(origAdd) ~= "function" or type(origRemove) ~= "function" then return false end
	NOJIT[#NOJIT + 1] = orig
	local VER, CACHE, DYN, BUILDS = {}, {}, {}, {}
	local function slow(name, gm, from, ...)
		local HookTable = Hooks[name]
		if HookTable ~= nil then
			for i = from, 2 do
				for k, v in pairs(HookTable[i]) do
					if v.isstring then
						local a, b, c, d, e, f = v.fn(...)
						if a ~= nil and i > -2 and i < 2 then return a, b, c, d, e, f end
					else
						if IsValid(k) then
							local a, b, c, d, e, f = v.fn(k, ...)
							if a ~= nil and i > -2 and i < 2 then return a, b, c, d, e, f end
						else
							HookTable[i][k] = nil
							BH[name][k] = nil
						end
					end
				end
			end
		end
		if not gm then return end
		local G = gm[name]
		if G == nil then return end
		return G(gm, ...)
	end
	NOJIT[#NOJIT + 1] = slow
	local function build(name, T)
		local now = clock()
		local b = BUILDS[name]
		if not b or now - b[1] > 10 then b = { now, 0 } BUILDS[name] = b end
		b[2] = b[2] + 1
		if b[2] > 40 then DYN[name] = true return nil end
		local cell = VER[name] or 0
		local function inval(bump)
			if bump then VER[name] = (VER[name] or 0) + 1 end
			return VER[name] or 0
		end
		local keys, src
		if kind == "ulib" then
			keys, src = build_ulib(name, T, IsValid, BH, inval, slow, LS, LE, LD)
		else
			keys, src = build_base(name, T, IsValid, isstring, inval, LS, LE, LD)
		end
		local chunk = gen(src, chunkname or "=lemni_hookcall")
		if not chunk then DYN[name] = true return nil end
		local fn
		if kind == "ulib" then
			fn = chunk(T, keys, IsValid, BH, name, inval, slow, cell)
		else
			fn = chunk(T, keys, IsValid, isstring, name, inval)
		end
		local c = { T = T, ver = cell, fn = fn }
		CACHE[name] = c
		return c
	end
	local fast = function(name, gm, ...)
		local T = Hooks[name]
		if T ~= nil then
			if DYN[name] then return orig(name, gm, ...) end
			local c = CACHE[name]
			if c == nil or c.T ~= T or c.ver ~= (VER[name] or 0) then
				c = build(name, T)
				if c == nil then return orig(name, gm, ...) end
			end
			return c[FNK](gm, ...)
		end
		if not gm then return end
		local G = gm[name]
		if G == nil then return end
		return G(gm, ...)
	end
	local add = function(event_name, name, func, priority)
		if event_name ~= nil and event_name == event_name then VER[event_name] = (VER[event_name] or 0) + 1 end
		return origAdd(event_name, name, func, priority)
	end
	local remove = function(event_name, name)
		if event_name ~= nil and event_name == event_name then VER[event_name] = (VER[event_name] or 0) + 1 end
		return origRemove(event_name, name)
	end
	rawset(H, "Call", fast)
	rawset(H, "Add", add)
	rawset(H, "Remove", remove)
	return true
end

do
	local EI = __lemni_int and __lemni_int.E
	local ft = EI and EI.ffifn
	local cf, f64buf, tnew = __lemni_cfunc, __lemni_f64buf, __lemni_tnew
	local cexp, obuf, ohold
	if ft and ft.explode and cf and f64buf then
		cexp = cf(ft.explode, "int(*)(const char*, size_t, const char*, size_t, uint32_t*, int)")
		local h, a = f64buf(4096)
		ohold = h
		obuf = a and cf(a, "uint32_t*")
	end
	function __lemni_string_accel(hash)
		if hash ~= "e1b2002b679a49a9" then return end
		local otrim = rawget(string, "Trim")
		if type(otrim) == "function" then
			local byte, sub2, rt = string.byte, string.sub, type
			string.Trim = function(s, char)
				if char ~= nil or rt(s) ~= "string" then return otrim(s, char) end
				local n = #s
				local i = 1
				while i <= n do
					local c = byte(s, i)
					if c == 32 or (c >= 9 and c <= 13) then i = i + 1 else break end
				end
				if i > n then return "" end
				local j = n
				while j > i do
					local c = byte(s, j)
					if c == 32 or (c >= 9 and c <= 13) then j = j - 1 else break end
				end
				return sub2(s, i, j)
			end
		end
		local cx = __lemni_explode_c
		if not cx and (not cexp or not obuf or not tnew) then return end
		local orig = rawget(string, "Explode")
		if type(orig) ~= "function" then return end
		local rawtype, sub, hold = type, string.sub, ohold
		local ecache, ecount = {}, 0
		string.Explode = function(separator, str, withpattern)
			if not withpattern and rawtype(separator) == "string" and rawtype(str) == "string" and separator ~= "" then
				local c1 = ecache[separator]
				local hit = c1 and c1[str]
				if hit then
					local m = hit[0]
					if m == 1 then return { hit[1] }
					elseif m == 2 then return { hit[1], hit[2] }
					elseif m == 3 then return { hit[1], hit[2], hit[3] }
					elseif m == 4 then return { hit[1], hit[2], hit[3], hit[4] }
					elseif m == 5 then return { hit[1], hit[2], hit[3], hit[4], hit[5] }
					elseif m == 6 then return { hit[1], hit[2], hit[3], hit[4], hit[5], hit[6] }
					elseif m == 7 then return { hit[1], hit[2], hit[3], hit[4], hit[5], hit[6], hit[7] }
					elseif m == 8 then return { hit[1], hit[2], hit[3], hit[4], hit[5], hit[6], hit[7], hit[8] } end
					local ret = tnew(m, 0)
					for k = 1, m do ret[k] = hit[k] end
					return ret
				end
				if cx then
					local ret = cx(separator, str)
					if #str <= 256 and rawtype(ret) == "table" then
						if ecount >= 2048 then ecache, ecount = {}, 0 end
						if not c1 then c1 = {} ecache[separator] = c1 end
						local m = #ret
						local copy = tnew(m, 1)
						copy[0] = m
						for k = 1, m do copy[k] = ret[k] end
						c1[str] = copy
						ecount = ecount + 1
					end
					return ret
				end
				local sl = #separator
				local n = cexp(separator, sl, str, #str, obuf, 8192)
				if n >= 0 then
					local ret = tnew(n + 1, 0)
					local pos = 1
					for k = 0, n - 1 do
						local st = obuf[k] + 1
						ret[k + 1] = sub(str, pos, st - 1)
						pos = st + sl
					end
					ret[n + 1] = sub(str, pos)
					if #str <= 256 then
						if ecount >= 2048 then ecache, ecount = {}, 0 end
						if not c1 then c1 = {} ecache[separator] = c1 end
						local copy = tnew(n + 1, 1)
						copy[0] = n + 1
						for k = 1, n + 1 do copy[k] = ret[k] end
						c1[str] = copy
						ecount = ecount + 1
					end
					return ret
				end
			end
			if hold == nil then return end
			return orig(separator, str, withpattern)
		end
	end
end

do
	local nkeys, hasval = __lemni_tlnkeys, __lemni_tlhasval
	function __lemni_table_accel(hash)
		if hash ~= "9028b1b8656a555c" then return end
		local rt = type
		local ocount, ohas = rawget(table, "Count"), rawget(table, "HasValue")
		if nkeys and type(ocount) == "function" then
			table.Count = function(t)
				if rt(t) ~= "table" then return ocount(t) end
				return nkeys(t)
			end
		end
		if hasval and type(ohas) == "function" then
			table.HasValue = function(t, val)
				local vt = rt(val)
				if rt(t) ~= "table" or (vt ~= "number" and vt ~= "string" and vt ~= "boolean") then return ohas(t, val) end
				return hasval(t, val)
			end
		end
	end
end

function __lemni_hook_accel(path, hash, text)
	local kind = KNOWN[hash]
	if not kind or not gen then return end
	local H = rawget(_G, "hook")
	if type(H) ~= "table" then return end
	local orig = rawget(H, "Call")
	if type(orig) ~= "function" then return end
	local info = getinfo(orig, "S")
	local src = info and info.source or ""
	if src:sub(-#path) ~= path then return end
	local LS, LE
	if type(text) == "string" and src:sub(1, 1) == "@" then
		local n = 0
		local NL, CR = string.char(10), string.char(13)
		for line in (text:gsub(CR, "") .. NL):gmatch("([^" .. NL .. "]*)" .. NL) do
			n = n + 1
			if line:find("=%s*v%.?f?n?%(%s*k%s*,%s*%.%.%.%s*%)") then
				LE = LE or n
			elseif line:find("=%s*v%.?f?n?%(%s*%.%.%.%s*%)") then
				LS = LS or n
			end
		end
	end
	local LD = info.linedefined
	if LS and LE and type(LD) == "number" and LD > 0 and LD < LS and LD < LE then
		accel(kind, H, orig, src, LS, LE, LD)
	else
		accel(kind, H, orig)
	end
end
