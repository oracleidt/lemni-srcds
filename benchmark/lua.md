# Lua API timings

Average time per call in microseconds, measured inside the server with `SysTime()` over 20,000 to 500,000 calls (`benchmark/scripts/bench_lua.lua`). Same map (gm_construct), same scene (40 frozen props), same machine, stock Garry's Mod dedicated server against the Lemni SRCDS 1.1.9 release build. Lower is better.

| Call | Stock (us) | Lemni (us) | Lemni |
|---|---:|---:|---|
| `util.TraceLine 800 units` | 4.900 | 1.022 | 4.8x faster |
| `util.TraceHull 800 units (player hull)` | 4.068 | 1.651 | 2.5x faster |
| `util.PointContents` | 0.180 | 0.007 | 25.7x faster |
| `ents.FindInSphere r=512` | 8.344 | 3.900 | 2.1x faster |
| `ents.FindByClass` | 22.675 | 3.522 | 6.4x faster |
| `ents.GetAll` | 18.057 | 5.824 | 3.1x faster |
| `player.GetAll` | 0.392 | 0.002 | more than 100x faster |
| `hook.Run with 3 hooks` | 0.179 | 0.001 | more than 100x faster |
| `Entity:GetPos` | 0.112 | 0.001 | more than 100x faster |
| `Entity:SetPos` | 5.566 | 0.563 | 9.9x faster |
| `Entity:GetNWInt` | 0.129 | 0.001 | more than 100x faster |
| `Entity:SetNWInt` | 0.309 | 0.004 | 77.2x faster |
| `Entity:GetPhysicsObject` | 0.066 | 0.031 | 2.1x faster |
| `PhysObj:GetVelocity` | 0.255 | 0.071 | 3.6x faster |
| `Entity:LocalToWorld` | 0.258 | 0.002 | more than 100x faster |
| `Entity:GetTable` | 0.056 | 0.000 | about the same |
| `IsValid` | 0.040 | 0.000 | about the same |
| `Vector math (add, mul, length)` | 0.446 | 0.001 | more than 100x faster |
| `Angle:Forward` | 0.317 | 0.017 | 18.6x faster |
| `string.format` | 0.023 | 0.001 | 23.0x faster |
| `string.Explode` | 0.257 | 0.512 | 2.0x slower |
| `util.TableToJSON (small)` | 3.875 | 2.628 | 1.5x faster |
| `util.JSONToTable (small)` | 5.153 | 2.596 | 2.0x faster |
| `util.CRC` | 0.139 | 0.006 | 23.2x faster |
| `net.Start/WriteUInt/Broadcast` | 0.279 | 0.063 | 4.4x faster |
| `timer.Simple create` | 0.574 | 0.296 | 1.9x faster |
| `sql.Query SELECT 1` | 1.117 | 0.421 | 2.7x faster |
| `CurTime` | 0.026 | 0.048 | 1.8x slower |

Notes:
- Lemni runs Lua on 64-bit LuaJIT 2.1 with most engine calls going through FFI, so LuaJIT can compile them into the calling code. When a loop ignores the result of a pure read such as `Entity:GetPos`, the compiler can remove most of the call, which is why some rows show 0.001 us or less. Real addon code that uses the result is still much faster than stock, but not by the full factor shown.
- `string.Explode` and `CurTime` are slower than stock in this script only. The script runs every test through the same loop, which LuaJIT stops compiling after the first tests, so the last rows run fully interpreted, and LuaJIT 2.1's interpreter is slower than stock's for very small calls. Measured on their own, `CurTime` takes about 0.0003 us when compiled and 0.017 us interpreted (stock 0.026 us), and `string.Explode` takes 0.15 to 0.22 us (stock 0.23 to 0.26 us).
- The whole script runs in one go for well over 10 seconds, so it was run with `lua_loop_timeout = 0`. With the default of 10 seconds, Lemni's anti-freeze stops any Lua that runs that long without returning.
