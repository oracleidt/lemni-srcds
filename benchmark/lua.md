# Lua API timings

Average time per call in microseconds, measured inside the server with `SysTime()` over 20,000 to 500,000 calls (`benchmark/scripts/bench_lua.lua`). Same map (gm_construct), same scene (40 frozen props), same machine, stock Garry's Mod dedicated server against the Lemni SRCDS 1.1.13 release build. Lower is better.

| Call | Stock (us) | Lemni (us) | Lemni |
|---|---:|---:|---|
| `util.TraceLine 800 units` | 3.785 | 1.452 | 2.6x faster |
| `util.TraceHull 800 units (player hull)` | 3.490 | 1.212 | 2.9x faster |
| `util.PointContents` | 0.139 | 0.005 | 27.8x faster |
| `ents.FindInSphere r=512` | 6.779 | 2.656 | 2.6x faster |
| `ents.FindByClass` | 19.353 | 2.540 | 7.6x faster |
| `ents.GetAll` | 15.420 | 3.359 | 4.6x faster |
| `player.GetAll` | 0.278 | 0.002 | more than 100x faster |
| `hook.Run with 3 hooks` | 0.127 | 0.001 | more than 100x faster |
| `Entity:GetPos` | 0.085 | 0.001 | 85.0x faster |
| `Entity:SetPos` | 4.849 | 0.382 | 12.7x faster |
| `Entity:GetNWInt` | 0.110 | 0.000 | more than 100x faster |
| `Entity:SetNWInt` | 0.289 | 0.004 | 72.2x faster |
| `Entity:GetPhysicsObject` | 0.057 | 0.026 | 2.2x faster |
| `PhysObj:GetVelocity` | 0.232 | 0.070 | 3.3x faster |
| `Entity:LocalToWorld` | 0.213 | 0.001 | more than 100x faster |
| `Entity:GetTable` | 0.043 | 0.000 | more than 100x faster |
| `IsValid` | 0.036 | 0.001 | 36.0x faster |
| `Vector math (add, mul, length)` | 0.359 | 0.001 | more than 100x faster |
| `Angle:Forward` | 0.263 | 0.017 | 15.5x faster |
| `string.format` | 0.001 | 0.001 | about the same |
| `string.Explode` | 0.199 | 0.105 | 1.9x faster |
| `util.TableToJSON (small)` | 3.349 | 2.326 | 1.4x faster |
| `util.JSONToTable (small)` | 4.608 | 2.532 | 1.8x faster |
| `util.CRC` | 0.113 | 0.005 | 22.6x faster |
| `net.Start/WriteUInt/Broadcast` | 0.242 | 0.057 | 4.2x faster |
| `timer.Simple create` | 0.455 | 0.286 | 1.6x faster |
| `sql.Query SELECT 1` | 1.057 | 0.611 | 1.7x faster |
| `CurTime` | 0.010 | 0.000 | more than 100x faster |

Notes:
- Lemni runs Lua on 64-bit LuaJIT 2.1 with most engine calls going through FFI, so LuaJIT can compile them into the calling code. When a loop ignores the result of a pure read such as `Entity:GetPos`, the compiler can remove most of the call, which is why some rows show 0.001 us or less. Real addon code that uses the result is still much faster than stock, but not by the full factor shown.
- Each row runs in its own loop (since 1.1.12). Before, all rows shared one loop, so a few calls that LuaJIT cannot compile slowed down every row after them, on both servers.
- `string.Explode` remembers recently split short strings and builds the result from them, so the repeated split measured here costs almost nothing. The first split of a new string costs about the same as on stock.
- The whole script runs in one go for well over 10 seconds, so it was run with `lua_loop_timeout = 0`. With the default of 10 seconds, Lemni's anti-freeze stops any Lua that runs that long without returning.
