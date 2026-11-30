local fns, addr, raw = ...
local c_simple
function __lemni_timer_ffibind(cf) c_simple = cf(addr, "double(*)(double)") end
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
