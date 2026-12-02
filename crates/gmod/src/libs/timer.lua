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
timer.Create = function(id, delay, reps, f, ...)
	if c_create and type(id) == "string" and type(delay) == "number" and type(f) == "function" and (reps == nil or type(reps) == "number") then
		local old = ids[id]
		local o = c_create(id, #id, delay, reps or 1)
		if o >= 0 then
			if old then fns[old] = nil end
			fns[o] = f
			ids[id] = o
			return
		end
	end
	return raw_create(id, delay, reps, f, ...)
end
local function remove(id, ...)
	if c_remove and type(id) == "string" then
		local o = ids[id]
		if o == nil then return end
		ids[id] = nil
		fns[o] = nil
		c_remove(id, #id)
		return
	end
	return raw_remove(id, ...)
end
timer.Remove = remove
timer.Destroy = remove
timer.Exists = function(id, ...)
	if type(id) == "string" then return ids[id] ~= nil end
	return raw_exists(id, ...)
end
