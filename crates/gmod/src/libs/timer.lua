local fns, addr, raw, ids, addr_create, addr_remove, raw_create, raw_remove, raw_exists = ...
local c_simple, c_create, c_remove
function __lemni_timer_ffibind(cf)
	c_simple = cf(addr, "double(*)(double)")
	c_create = cf(addr_create, "double(*)(const char*, size_t, double, double)")
	c_remove = cf(addr_remove, "double(*)(const char*, size_t)")
end
function __lemni_timer_tables() return fns, ids end
local type = type
timer.Simple = function(...)
	local delay, f = ...
	if c_simple and type(delay) == "number" and type(f) == "function" then
		local o = c_simple(delay)
		if o >= 0 then
			fns[o] = f
			return
		end
	end
	return raw(...)
end
timer.Create = function(...)
	local id, delay, reps, f = ...
	if c_create and type(id) == "string" and type(delay) == "number" and type(f) == "function" and type(reps) == "number" then
		local old = ids[id]
		local o = c_create(id, #id, delay, reps or 1)
		if o >= 0 then
			if old then fns[old] = nil end
			fns[o] = f
			ids[id] = o
			return
		end
	end
	local argerr = __lemni_argerr
	if argerr then
		local n = select("#", ...)
		local ti = type(id)
		if ti ~= "string" and ti ~= "number" then argerr(1, "string", id, n >= 1, 2) end
		if tonumber(delay) == nil then argerr(2, "number", delay, n >= 2, 2) end
		if tonumber(reps) == nil then argerr(3, "number", reps, n >= 3, 2) end
		if type(f) ~= "function" then argerr(4, "function", f, n >= 4, 2) end
	end
	return raw_create(...)
end
local function remove(...)
	local id = ...
	if c_remove and type(id) == "string" then
		local o = ids[id]
		if o == nil then return end
		ids[id] = nil
		fns[o] = nil
		c_remove(id, #id)
		return
	end
	local argerr = __lemni_argerr
	if argerr then
		local ti = type(id)
		if ti ~= "string" and ti ~= "number" then argerr(1, "string", id, select("#", ...) >= 1, 2) end
	end
	return raw_remove(...)
end
timer.Remove = remove
timer.Destroy = remove
timer.Exists = function(...)
	local id = ...
	if type(id) == "string" then return ids[id] ~= nil end
	return raw_exists(...)
end
