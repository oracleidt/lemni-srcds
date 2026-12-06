# Lemni SRCDS benchmarks

Measured results of Lemni SRCDS 1.1.12 against the stock Garry's Mod dedicated server, on the same machine, same map (gm_construct), same addons and same tick rate (66). Lemni was tested with the release build (the same `windows.zip` that is published on the CDN).

Test machine: Intel Core i5-12400F, 32 GB RAM, Windows 10. CPU numbers are the share of one core used by the server process (100% = one full core).

## Summary

| Test | Stock | Lemni 1.1.12 |
|---|---:|---:|
| 100 real clients, 150 props | 105.1% of a core | 37.5% of a core |
| DarkRP with addons, 100 clients | 102.4% to 103.5% | 37.6% to 39.0% |
| 40 NPCs | 10.3% to 11.1% | 3.3% to 4.3% |
| 300 props falling | 97.3% | 34.1% |
| 300 props settled | 96.9% | 31.2% |
| 24 bots | 11.2% to 11.6% | 5.1% to 5.2% |
| Idle with one bot | 11.4% | 3.0% |
| 14 parked LVS vehicles | 13.9% to 14.8% | 9.9% to 11.4% |
| RAM, idle | 182 MB | 162 MB |
| RAM, 100 clients (average) | 298 MB | 250 MB |
| RAM, DarkRP with addons, 100 clients | 324 MB | 273 MB |
| RAM, 40 NPCs | 206 MB | 203 to 209 MB |
| 10 players joining at once | 6 to 8 s | under 2 s |
| Boot until Lua is ready | 3.2 to 3.3 s | 2.8 to 3.0 s |
| `util.TraceLine` | 5.94 us | 1.73 us |
| `ents.FindByClass` | 28.77 us | 3.47 us |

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
