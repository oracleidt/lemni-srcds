local AC, INDOOR = setmetatable({}, { __mode = "k" }), setmetatable({}, { __mode = "k" })

function __lemni_acoustics_send(t, ind)
	for i = 1, #t, 3 do
		local l, tk = Entity(t[i]), Entity(t[i + 1])
		if IsValid(l) and IsValid(tk) then
			local m = AC[l]
			if not m then m = setmetatable({}, { __mode = "k" }) AC[l] = m end
			m[tk] = t[i + 2]
		end
	end
	for i, v in pairs(ind) do
		local p = Entity(i)
		if IsValid(p) then INDOOR[p] = v end
	end
end

local PM = (__lemni_metas and __lemni_metas.Player) or FindMetaTable("Player")
function PM:GetAcousticVolume(talker)
	local t = AC[self]
	local v = t and t[talker]
	if v == nil then return 1 end
	return v
end
function PM:IsIndoors()
	return INDOOR[self] == true
end
