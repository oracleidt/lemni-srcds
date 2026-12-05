local models = { "models/props_junk/wood_crate001a.mdl", "models/props_c17/oildrum001.mdl", "models/props_junk/watermelon01.mdl", "models/props_c17/FurnitureChair001a.mdl" }
local n = 0
for x = 0, 9 do for y = 0, 9 do for z = 0, 2 do
	local e = ents.Create("prop_physics")
	e:SetModel(models[(x + y + z) % #models + 1])
	e:SetPos(Vector(-2600 + x * 50, -900 + y * 50, -60 + z * 60))
	e:Spawn()
	n = n + 1
end end end
print("PHYS SPAWNED", n)
