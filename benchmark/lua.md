# Lua API timings

Average time per call in microseconds, measured inside the server with `SysTime()` over 20,000 to 500,000 calls (`benchmark/scripts/bench_lua.lua`). Same map (gm_construct), same scene (40 frozen props), same machine, stock Garry's Mod dedicated server against the Lemni SRCDS 1.1.8 release build. Lower is better.

| Call | Stock (us) | Lemni (us) | Lemni |
|---|---:|---:|---|
| `util.TraceLine 800 units` | 4.687 | 0.935 | 5.0x faster |
| `util.TraceHull 800 units (player hull)` | 4.558 | 1.356 | 3.4x faster |
| `util.PointContents` | 0.173 | 0.005 | 34.6x faster |
| `ents.FindInSphere r=512` | 4.250 | 2.414 | 1.8x faster |
| `ents.FindByClass` | 5.415 | 0.482 | 11.2x faster |
| `ents.GetAll` | 9.665 | 3.472 | 2.8x faster |
| `player.GetAll` | 0.151 | 0.002 | 75.5x faster |
| `hook.Run with 3 hooks` | 0.158 | 0.001 | more than 100x faster |
| `Entity:GetPos` | 0.071 | 0.001 | 71.0x faster |
| `Entity:SetPos` | 2.697 | 0.488 | 5.5x faster |
| `Entity:GetNWInt` | 0.139 | 0.001 | more than 100x faster |
| `Entity:SetNWInt` | 0.334 | 0.007 | 47.7x faster |
| `Entity:GetPhysicsObject` | 0.166 | 0.080 | 2.1x faster |
| `PhysObj:GetVelocity` | 0.151 | 0.151 | about the same |
| `Entity:LocalToWorld` | 0.293 | 0.002 | more than 100x faster |
| `Entity:GetTable` | 0.060 | 0.000 | about the same |
| `IsValid` | 0.046 | 0.000 | about the same |
| `Vector math (add, mul, length)` | 0.468 | 0.001 | more than 100x faster |
| `Angle:Forward` | 0.340 | 0.018 | 18.9x faster |
| `string.format` | 0.017 | 0.001 | 17.0x faster |
| `string.Explode` | 0.231 | 0.318 | 1.4x slower |
| `util.TableToJSON (small)` | 4.085 | 2.696 | 1.5x faster |
| `util.JSONToTable (small)` | 5.639 | 2.784 | 2.0x faster |
| `util.CRC` | 0.142 | 0.005 | 28.4x faster |
| `net.Start/WriteUInt/Broadcast` | 0.087 | 0.092 | 1.1x slower |
| `timer.Simple create` | 0.473 | 0.297 | 1.6x faster |
| `sql.Query SELECT 1` | 1.427 | 0.577 | 2.5x faster |
| `CurTime` | 0.038 | 0.054 | 1.4x slower |

Notes:
- Lemni runs Lua on 64-bit LuaJIT 2.1 with most engine calls going through FFI, so LuaJIT can compile them into the calling code. When a loop ignores the result of a pure read such as `Entity:GetPos`, the compiler can remove most of the call, which is why some rows show 0.001 us or less. Real addon code that uses the result is still much faster than stock, but not by the full factor shown.
- `string.Explode` and `CurTime` are slightly slower than stock in this test, and `net.Start/WriteUInt/Broadcast` is about the same.
- The whole script runs in one go for well over 10 seconds, so it was run with `lua_loop_timeout = 0`. With the default of 10 seconds, Lemni's anti-freeze stops any Lua that runs that long without returning.
