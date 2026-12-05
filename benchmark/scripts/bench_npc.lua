local n = 0
for i = 0, 39 do
	local e = ents.Create("npc_citizen")
	e:SetPos(Vector(-2400 + (i % 8) * 120, -1200 + math.floor(i / 8) * 120, -140))
	e:Spawn()
	e:Activate()
	n = n + 1
end
print("NPC SPAWNED", n)
