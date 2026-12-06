# Lemni SRCDS benchmarks

Measured results of Lemni SRCDS 1.1.11 against the stock Garry's Mod dedicated server, on the same machine, same map (gm_construct), same addons and same tick rate (66). Lemni was tested with the release build (the same `windows.zip` that is published on the CDN).

Test machine: Intel Core i5-12400F, 32 GB RAM, Windows 10. CPU numbers are the share of one core used by the server process (100% = one full core).

## Summary

| Test | Stock | Lemni 1.1.11 |
|---|---:|---:|
| 100 real clients, 150 props | 103.0% of a core | 36.8% of a core |
| DarkRP with addons, 100 clients | 102.7% to 104.4% | 34.8% to 37.3% |
| 40 NPCs | 14.9% to 15.5% | 4.6% to 5.6% |
| 300 props falling | 95.4% | 29.4% |
| 300 props settled | 98.6% | 25.9% |
| 24 bots | 8.6% to 20.0% | 6.7% to 6.9% |
| Idle with one bot | 12.1% | 3.0% |
| 14 parked LVS vehicles | 11.7% to 12.8% | 6.7% to 7.3% |
| RAM, idle | 188 MB | 162 MB |
| RAM, 100 clients (average) | 309 MB | 271 MB |
| RAM, DarkRP with addons, 100 clients | 329 MB | 270 MB |
| RAM, 40 NPCs | 208 MB | 198 to 203 MB |
| 10 players joining at once | 6 to 8 s | under 2 s |
| Boot until Lua is ready | 3.2 to 3.3 s | 2.8 to 3.0 s |
| `util.TraceLine` | 4.70 us | 1.08 us |
| `ents.FindByClass` | 22.23 us | 5.22 us |

## Details

- [CPU usage](cpu.md): 100 clients, bots, idle
- [Physics](physics.md): prop piles
- [Vehicles](vehicles.md): parked LVS vehicles and traces
- [DarkRP with addons](darkrp.md): the real case, 100 clients
- [NPCs](npc.md): 40 NPCs
- [Networking](networking.md): 100 clients, bandwidth, joining
- [Lua API timings](lua.md): 28 common calls, stock against Lemni
- [Memory and boot](memory_boot.md)

The Lua test scripts are in [scripts](scripts). Numbers move a few percent from run to run on any server; where it matters, every run is listed.
