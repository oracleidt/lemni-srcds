local off, getinfo, getup = __lemni_jitoff, __lemni_dgetinfo, __lemni_dgetup
if off and getinfo and getup then
	local f = hook and hook.Call
	for _ = 1, 8 do
		if type(f) ~= "function" then break end
		local i = getinfo(f, "S")
		local src = i and i.source or ""
		if src:find("ulib/shared/hook.lua", 1, true) or src:find("includes/modules/hook.lua", 1, true) then off(f, true) end
		local nxt
		for u = 1, 40 do
			local n, v = getup(f, u)
			if not n then break end
			if type(v) == "function" and (n == "OriginalHookCall" or n:lower():find("call", 1, true)) then nxt = v break end
		end
		f = nxt
	end
end
if off and __lemni_hook_nojit then
	for _, f in ipairs(__lemni_hook_nojit) do off(f, true) end
end
if __lemni_jitflush then __lemni_jitflush() end
