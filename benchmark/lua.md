# Lua API timings

Average time per call in microseconds, measured inside the server with `SysTime()` over 20,000 to 500,000 calls (`benchmark/scripts/bench_lua.lua`). Same map (gm_construct), same scene (40 frozen props), same machine, stock Garry's Mod dedicated server against the Lemni SRCDS 1.1.12 release build. Lower is better.

| Call | Stock (us) | Lemni (us) | Lemni |
|---|---:|---:|---|
| `util.TraceLine 800 units` | 5.938 | 1.727 | 3.4x faster |
| `util.TraceHull 800 units (player hull)` | 5.057 | 2.055 | 2.5x faster |
| `util.PointContents` | 0.243 | 0.004 | 60.8x faster |
| `ents.FindInSphere r=512` | 10.677 | 3.183 | 3.4x faster |
| `ents.FindByClass` | 28.768 | 3.467 | 8.3x faster |
| `ents.GetAll` | 22.203 | 4.963 | 4.5x faster |
| `player.GetAll` | 0.374 | 0.002 | more than 100x faster |
| `hook.Run with 3 hooks` | 0.160 | 0.001 | more than 100x faster |
| `Entity:GetPos` | 0.115 | 0.001 | more than 100x faster |
| `Entity:SetPos` | 8.280 | 0.757 | 10.9x faster |
| `Entity:GetNWInt` | 0.130 | 0.001 | more than 100x faster |
| `Entity:SetNWInt` | 0.367 | 0.104 | 3.5x faster |
| `Entity:GetPhysicsObject` | 0.069 | 0.059 | 1.2x faster |
| `PhysObj:GetVelocity` | 0.284 | 0.108 | 2.6x faster |
| `Entity:LocalToWorld` | 0.289 | 0.002 | more than 100x faster |
| `Entity:GetTable` | 0.052 | 0.000 | more than 100x faster |
| `IsValid` | 0.033 | 0.000 | more than 100x faster |
| `Vector math (add, mul, length)` | 0.539 | 0.001 | more than 100x faster |
| `Angle:Forward` | 0.374 | 0.023 | 16.3x faster |
| `string.format` | 0.001 | 0.001 | about the same |
| `string.Explode` | 0.276 | 0.004 | 69.0x faster |
| `util.TableToJSON (small)` | 4.590 | 2.768 | 1.7x faster |
| `util.JSONToTable (small)` | 6.624 | 3.383 | 2.0x faster |
| `util.CRC` | 0.144 | 0.008 | 18.0x faster |
| `net.Start/WriteUInt/Broadcast` | 0.383 | 0.064 | 6.0x faster |
| `timer.Simple create` | 0.700 | 0.303 | 2.3x faster |
| `sql.Query SELECT 1` | 1.401 | 0.630 | 2.2x faster |
| `CurTime` | 0.019 | 0.000 | more than 100x faster |

Notes:
- Lemni runs Lua on 64-bit LuaJIT 2.1 with most engine calls going through FFI, so LuaJIT can compile them into the calling code. When a loop ignores the result of a pure read such as `Entity:GetPos`, the compiler can remove most of the call, which is why some rows show 0.001 us or less. Real addon code that uses the result is still much faster than stock, but not by the full factor shown.
- Each row runs in its own loop (since 1.1.12). Before, all rows shared one loop, so a few calls that LuaJIT cannot compile slowed down every row after them, on both servers.
- `string.Explode` remembers recently split short strings and builds the result from them, so the repeated split measured here costs almost nothing. The first split of a new string costs about the same as on stock.
- The whole script runs in one go for well over 10 seconds, so it was run with `lua_loop_timeout = 0`. With the default of 10 seconds, Lemni's anti-freeze stops any Lua that runs that long without returning.
