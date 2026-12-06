# Lua API timings

Average time per call in microseconds, measured inside the server with `SysTime()` over 20,000 to 500,000 calls (`benchmark/scripts/bench_lua.lua`). Same map (gm_construct), same scene (40 frozen props), same machine, stock Garry's Mod dedicated server against the Lemni SRCDS 1.1.11 release build. Lower is better.

| Call | Stock (us) | Lemni (us) | Lemni |
|---|---:|---:|---|
| `util.TraceLine 800 units` | 4.703 | 1.085 | 4.3x faster |
| `util.TraceHull 800 units (player hull)` | 4.171 | 1.922 | 2.2x faster |
| `util.PointContents` | 0.199 | 0.004 | 49.8x faster |
| `ents.FindInSphere r=512` | 7.687 | 3.266 | 2.4x faster |
| `ents.FindByClass` | 22.231 | 5.223 | 4.3x faster |
| `ents.GetAll` | 17.128 | 9.770 | 1.8x faster |
| `player.GetAll` | 0.339 | 0.002 | more than 100x faster |
| `hook.Run with 3 hooks` | 0.140 | 0.001 | more than 100x faster |
| `Entity:GetPos` | 0.115 | 0.001 | more than 100x faster |
| `Entity:SetPos` | 5.733 | 0.325 | 17.6x faster |
| `Entity:GetNWInt` | 0.134 | 0.001 | more than 100x faster |
| `Entity:SetNWInt` | 0.343 | 0.003 | more than 100x faster |
| `Entity:GetPhysicsObject` | 0.075 | 0.078 | about the same |
| `PhysObj:GetVelocity` | 0.276 | 0.178 | 1.6x faster |
| `Entity:LocalToWorld` | 0.283 | 0.003 | 94.3x faster |
| `Entity:GetTable` | 0.056 | 0.001 | 56.0x faster |
| `IsValid` | 0.055 | 0.000 | about the same |
| `Vector math (add, mul, length)` | 0.433 | 0.001 | more than 100x faster |
| `Angle:Forward` | 0.306 | 0.021 | 14.6x faster |
| `string.format` | 0.019 | 0.001 | 19.0x faster |
| `string.Explode` | 0.233 | 0.401 | 1.7x slower |
| `util.TableToJSON (small)` | 4.058 | 3.212 | 1.3x faster |
| `util.JSONToTable (small)` | 5.409 | 3.620 | 1.5x faster |
| `util.CRC` | 0.133 | 0.005 | 26.6x faster |
| `net.Start/WriteUInt/Broadcast` | 0.286 | 0.060 | 4.8x faster |
| `timer.Simple create` | 0.608 | 0.559 | 1.1x faster |
| `sql.Query SELECT 1` | 1.257 | 0.804 | 1.6x faster |
| `CurTime` | 0.025 | 0.053 | 2.1x slower |

Notes:
- Lemni runs Lua on 64-bit LuaJIT 2.1 with most engine calls going through FFI, so LuaJIT can compile them into the calling code. When a loop ignores the result of a pure read such as `Entity:GetPos`, the compiler can remove most of the call, which is why some rows show 0.001 us or less. Real addon code that uses the result is still much faster than stock, but not by the full factor shown.
- `string.Explode` and `CurTime` are slower than stock in this script only. The script calls every test through the same loop, so by the last rows LuaJIT has given up on compiling that loop's call site and every call leaves compiled code and comes back, which costs more than the call itself. Measured on their own, `CurTime` takes about 0 us when compiled and 0.017 us interpreted (stock 0.017 us interpreted, 0.025 us in this script), and `string.Explode` takes 0.17 to 0.26 us (stock 0.23 to 0.26 us in this script, 0.57 us interpreted). With `jit.flush()` before the `CurTime` row, the same script gives 0.000 us on Lemni.
- The whole script runs in one go for well over 10 seconds, so it was run with `lua_loop_timeout = 0`. With the default of 10 seconds, Lemni's anti-freeze stops any Lua that runs that long without returning.
