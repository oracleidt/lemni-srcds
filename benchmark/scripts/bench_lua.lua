local out = {}
local function bench(name, n, f)
	f(1)
	local t = SysTime()
	for i = 1, n do f(i) end
	out[#out + 1] = string.format("%s|%.3f", name, (SysTime() - t) / n * 1e6)
end
local p = Vector(-1600, -600, -100)
local props = {}
for i = 1, 40 do
	local e = ents.Create("prop_physics")
	e:SetModel("models/props_junk/wood_crate001a.mdl")
	e:SetPos(Vector(-2000 + (i % 8) * 60, -1000 + math.floor(i / 8) * 60, -100))
	e:Spawn()
	e:GetPhysicsObject():EnableMotion(false)
	props[#props + 1] = e
end
local e1 = props[1]
hook.Add("ZZBench", "a", function() end)
hook.Add("ZZBench", "b", function() end)
hook.Add("ZZBench", "c", function() end)
util.AddNetworkString("zz_bench")
local tr = { start = p, endpos = p + Vector(800, 0, 0) }
local trh = { start = p, endpos = p + Vector(800, 0, 0), mins = Vector(-16, -16, 0), maxs = Vector(16, 16, 72) }
bench("util.TraceLine 800 units", 20000, function() util.TraceLine(tr) end)
bench("util.TraceHull 800 units (player hull)", 20000, function() util.TraceHull(trh) end)
bench("util.PointContents", 50000, function() util.PointContents(p) end)
bench("ents.FindInSphere r=512", 20000, function() ents.FindInSphere(p, 512) end)
bench("ents.FindByClass", 20000, function() ents.FindByClass("prop_physics") end)
bench("ents.GetAll", 20000, function() ents.GetAll() end)
bench("player.GetAll", 50000, function() player.GetAll() end)
bench("hook.Run with 3 hooks", 100000, function() hook.Run("ZZBench", 1, 2) end)
bench("Entity:GetPos", 200000, function() e1:GetPos() end)
bench("Entity:SetPos", 50000, function(i) e1:SetPos(Vector(-2000, -1000, -100 + (i % 2))) end)
bench("Entity:GetNWInt", 200000, function() e1:GetNWInt("x", 0) end)
bench("Entity:SetNWInt", 100000, function(i) e1:SetNWInt("x", i % 7) end)
bench("Entity:GetPhysicsObject", 100000, function() e1:GetPhysicsObject() end)
bench("PhysObj:GetVelocity", 100000, function() e1:GetPhysicsObject():GetVelocity() end)
bench("Entity:LocalToWorld", 100000, function() e1:LocalToWorld(Vector(1, 2, 3)) end)
bench("Entity:GetTable", 200000, function() e1:GetTable() end)
bench("IsValid", 500000, function() IsValid(e1) end)
bench("Vector math (add, mul, length)", 200000, function() local v = (p + Vector(1, 2, 3)) * 2 return v:Length() end)
bench("Angle:Forward", 200000, function() Angle(10, 20, 0):Forward() end)
bench("string.format", 100000, function(i) string.format("%d %s %.2f", i, "x", i * 0.5) end)
bench("string.Explode", 50000, function() string.Explode(",", "a,b,c,d,e,f,g,h") end)
bench("util.TableToJSON (small)", 20000, function() util.TableToJSON({ a = 1, b = "x", c = { 1, 2, 3 } }) end)
bench("util.JSONToTable (small)", 20000, function() util.JSONToTable('{"a":1,"b":"x","c":[1,2,3]}') end)
bench("util.CRC", 50000, function() util.CRC("hello world benchmark") end)
bench("net.Start/WriteUInt/Broadcast", 20000, function() net.Start("zz_bench") net.WriteUInt(5, 8) net.Broadcast() end)
bench("timer.Simple create", 20000, function() timer.Simple(60, function() end) end)
bench("sql.Query SELECT 1", 20000, function() sql.Query("SELECT 1") end)
bench("CurTime", 500000, function() CurTime() end)
for _, e in ipairs(props) do e:Remove() end
hook.Remove("ZZBench", "a") hook.Remove("ZZBench", "b") hook.Remove("ZZBench", "c")
file.Write("benchlua_" .. jit.arch .. ".txt", table.concat(out, "\n"))
print("BENCHLUA DONE")
