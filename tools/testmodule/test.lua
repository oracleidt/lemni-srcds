local results = { pass = 0, fail = {} }
local function check(cond, what)
	if cond then
		results.pass = results.pass + 1
	else
		results.fail[#results.fail + 1] = what
	end
end

local loaded = require("gmrstest")
check(loaded == "gmrstest loaded", "require returns gmod13_open result")
check(istable(gmrstest), "global table registered")

local okc, nfail, msg = gmrstest.selftest()
check(nfail == 0, "selftest: " .. tostring(msg))
check(okc and okc >= 50, "selftest ran " .. tostring(okc) .. " checks")

check(gmrstest.add(2, 40) == 42, "add")
local ok, e = pcall(gmrstest.add, "x", 1)
check(not ok and tostring(e):find("number expected", 1, true), "CheckNumber error: " .. tostring(e))

local v = gmrstest.vecadd(Vector(1, 2, 3), Vector(10, 20, 30))
check(isvector(v) and v == Vector(11, 22, 33), "vecadd " .. tostring(v))
local a = gmrstest.angscale(Angle(1, 2, 3), 2)
check(isangle(a) and a == Angle(2, 4, 6), "angscale " .. tostring(a))
ok, e = pcall(gmrstest.angscale, Vector(1, 2, 3), 2)
check(not ok and tostring(e):find("angle expected", 1, true), "CheckType(Angle) rejects vector: " .. tostring(e))

local id, name = gmrstest.typeof(Vector())
check(id == 10 and name == "vector", "typeof vector")
id, name = gmrstest.typeof(Angle())
check(id == 11 and name == "angle", "typeof angle")
check(gmrstest.typeof({}) == 5 and gmrstest.typeof("s") == 4 and gmrstest.typeof(1) == 3 and gmrstest.typeof(nil) == 0 and gmrstest.typeof(true) == 1 and gmrstest.typeof(print) == 6, "typeof builtins")
check(gmrstest.typeof(coroutine.create(print)) == 8, "typeof thread")
check(gmrstest.istype(Vector(), 10) and not gmrstest.istype(Vector(), 11), "istype vector")

ok, e = pcall(gmrstest.throw, "kaboom")
check(not ok and tostring(e):find("kaboom", 1, true), "ThrowError")
ok, e = pcall(gmrstest.argerr)
check(not ok and tostring(e):find("bad argument #1", 1, true) and tostring(e):find("custom complaint", 1, true), "ArgError: " .. tostring(e))
ok, e = pcall(gmrstest.checktable, 5)
check(not ok and tostring(e):find("table expected", 1, true), "CheckType: " .. tostring(e))
check(gmrstest.checktable({}) == true, "CheckType pass")

local t = gmrstest.newthing(7)
check(type(t) == "LemniThing", "type(usertype) " .. type(t))
check(TypeID(t) == gmrstest.THING_TYPE, "TypeID(usertype)")
check(t:Value() == 7, "usertype method")
check(gmrstest.thingvalue(t) == 7, "GetUserType")
check(FindMetaTable("LemniThing") == getmetatable(t), "FindMetaTable sees CreateMetaTable")
check(tostring(t) == "LemniThing [7]", "usertype __tostring")
check(gmrstest.typeof(t) == gmrstest.THING_TYPE, "GetType(usertype)")
gmrstest.killthing(t)
check(gmrstest.thingvalue(t) == nil, "SetUserType(NULL)")
for i = 1, 200 do gmrstest.newthing(i) end
collectgarbage()
collectgarbage()

check(gmrstest.callback(function(x) return x * 2 end, 21) == 42, "ReferenceCreate/Push/PCall")
local rc, m = gmrstest.pcallerr(function() error("inner failure") end)
check(rc ~= 0 and tostring(m):find("inner failure", 1, true), "PCall error code")
rc = gmrstest.pcallerr(function() end)
check(rc == 0, "PCall success code")

local sum, count = gmrstest.iter({ a = 1, b = 2, 3, "x" })
check(sum == 6 and count == 4, "Next iteration " .. tostring(sum) .. " " .. tostring(count))
local l1, l2 = gmrstest.strlen("a\0bc")
check(l1 == 4 and l2 == 4, "GetString length / ObjLen")

local c = gmrstest.counter()
c()
c()
check(c() == 3, "PushCClosure upvalues")

check(gmrstest.shared("hello") == "hello:5", "lua_shared imports + lua_pushfstring varargs")
check(gmrstest.sharedmeta() == 1, "luaL_newmetatable_type created")
check(gmrstest.sharedmeta() == 0, "luaL_newmetatable_type existing")
check(FindMetaTable("LemniShared") and FindMetaTable("LemniShared").MetaID == 201, "luaL_newmetatable_type registers FindMetaTable")
local prc, pres = gmrstest.sharedpcall(function(x) return x + 1 end, 41)
check(pres == 0 and prc == 42, "lua_pcall import")

local co = coroutine.create(function() return gmrstest.luabase_ok() end)
local cok, same, inthread = coroutine.resume(co)
check(cok and same and inthread, "luabase inherited by coroutine")
local wrapped = coroutine.wrap(function() return gmrstest.add(20, 22) end)
check(wrapped() == 42, "call from coroutine.wrap")
local co2 = coroutine.create(function()
	local inner = coroutine.create(function() return gmrstest.luabase_ok() end)
	local _, s = coroutine.resume(inner)
	return s
end)
local _, nested = coroutine.resume(co2)
check(nested == true, "luabase inherited by nested coroutine")

local world = game.GetWorld and game.GetWorld()
if world ~= nil and type(world) == "Entity" then
	check(gmrstest.typeof(world) == TypeID(world) and gmrstest.istype(world, TypeID(world)), "typeof(world entity) " .. tostring(gmrstest.typeof(world)) .. " TypeID " .. tostring(TypeID(world)) .. " IsEntity " .. tostring(IsEntity(world)))
else
	print("world entity check skipped: " .. type(world))
end

local enull, etype = gmrstest.entitynull(NULL)
check(enull == true and etype == TypeID(NULL) % 256, "GetUserType on engine proxy userdata is NULL-safe " .. tostring(enull) .. " " .. tostring(etype))
check(gmrstest.typeof(NULL) == TypeID(NULL), "GetType(NULL entity) matches TypeID")

check(require("gmrstest") == nil, "second require is a no-op")
ok, e = pcall(require, "lemni_does_not_exist")
check(not ok, "missing module errors")

local failed = #results.fail
print(string.format("NATIVE TEST %s: %d passed, %d failed", failed == 0 and "PASS" or "FAIL", results.pass, failed))
for _, f in ipairs(results.fail) do print("  FAILED: " .. f) end
return failed
