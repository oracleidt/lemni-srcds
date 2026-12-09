# Lua API timings

Average time per call in microseconds, measured inside the server with `SysTime()` over 20,000 to 500,000 calls (`benchmark/scripts/bench_lua.lua`). Same map (gm_construct), same scene (40 frozen props), same machine, stock Garry's Mod dedicated server against the Lemni SRCDS 1.2.0 release build. Lower is better.

| Call | Stock (us) | Lemni (us) | Lemni |
|---|---:|---:|---|
| `util.TraceLine 800 units` | 3.918 | 0.890 | 4.4x faster |
| `util.TraceHull 800 units (player hull)` | 3.638 | 1.217 | 3.0x faster |
| `util.PointContents` | 0.138 | 0.004 | 34.5x faster |
| `ents.FindInSphere r=512` | 6.780 | 2.631 | 2.6x faster |
| `ents.FindByClass` | 18.982 | 2.594 | 7.3x faster |
| `ents.GetAll` | 14.474 | 3.393 | 4.3x faster |
| `player.GetAll` | 0.301 | 0.002 | more than 100x faster |
| `hook.Run with 3 hooks` | 0.121 | 0.001 | more than 100x faster |
| `Entity:GetPos` | 0.073 | 0.001 | 73.0x faster |
| `Entity:SetPos` | 4.236 | 0.333 | 12.7x faster |
| `Entity:GetNWInt` | 0.111 | 0.000 | more than 100x faster |
| `Entity:SetNWInt` | 0.285 | 0.125 | 2.3x faster |
| `Entity:GetPhysicsObject` | 0.062 | 0.066 | 1.1x slower |
| `PhysObj:GetVelocity` | 0.305 | 0.131 | 2.3x faster |
| `Entity:LocalToWorld` | 0.148 | 0.002 | 74.0x faster |
| `Entity:GetTable` | 0.043 | 0.000 | more than 100x faster |
| `IsValid` | 0.034 | 0.002 | 17.0x faster |
| `Vector math (add, mul, length)` | 0.362 | 0.002 | more than 100x faster |
| `Angle:Forward` | 0.261 | 0.017 | 15.4x faster |
| `string.format` | 0.001 | 0.001 | about the same |
| `string.Explode` | 0.285 | 0.101 | 2.8x faster |
| `util.TableToJSON (small)` | 3.173 | 2.251 | 1.4x faster |
| `util.JSONToTable (small)` | 4.634 | 2.560 | 1.8x faster |
| `util.CRC` | 0.113 | 0.005 | 22.6x faster |
| `net.Start/WriteUInt/Broadcast` | 0.244 | 0.059 | 4.1x faster |
| `timer.Simple create` | 0.456 | 0.270 | 1.7x faster |
| `sql.Query SELECT 1` | 1.111 | 0.474 | 2.3x faster |
| `CurTime` | 0.010 | 0.000 | more than 100x faster |

Notes:
- Lemni runs Lua on 64-bit LuaJIT 2.1 with most engine calls going through FFI, so LuaJIT can compile them into the calling code. When a loop ignores the result of a pure read such as `Entity:GetPos`, the compiler can remove most of the call, which is why some rows show 0.001 us or less. Real addon code that uses the result is still much faster than stock, but not by the full factor shown.
- Each row runs in its own loop, so a call that LuaJIT cannot compile does not slow down the rows after it.
- `string.Explode` remembers recently split short strings and builds the result from them, so the repeated split measured here costs almost nothing. The first split of a new string costs about the same as on stock.
- `timer.Simple` is a native function since 1.2.0, and the crash quarantine check no longer costs anything per call.
- `Entity:GetPhysicsObject` measured alone in its own script (200,000 calls on a frozen prop) takes 0.026 us on Lemni against 0.07 to 0.11 us on stock. Inside this long script the call site becomes polymorphic for LuaJIT and pays a side exit, which is why the row above is close to stock.
- The whole script runs in one go for well over 10 seconds, so it was run with `lua_loop_timeout = 0`. With the default of 10 seconds, Lemni's anti-freeze stops any Lua that runs that long without returning.
