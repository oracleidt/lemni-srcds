# Lemni SRCDS benchmarks

Measured results of Lemni SRCDS 1.1.13 against the stock Garry's Mod dedicated server, on the same machine, same map (gm_construct), same addons and same tick rate (66). Lemni was tested with the release build (the same `windows.zip` that is published on the CDN).

Test machine: Intel Core i5-12400F, 32 GB RAM, Windows 10. CPU numbers are the share of one core used by the server process (100% = one full core).

## Summary

| Test | Stock | Lemni 1.1.13 |
|---|---:|---:|
| 100 real clients, 150 props | 105.3% of a core | 31.4% of a core |
| DarkRP with addons, 100 clients | 105.0% to 106.1% | 34.0% to 36.1% |
| 40 NPCs | 10.4% to 11.8% | 2.2% to 3.1% |
| 300 props falling | 97.5% | 22.9% |
| 300 props settled | 99.9% | 18.5% |
| 24 bots | 10.2% to 10.7% | 2.4% to 2.7% |
| Idle with one bot | 10.0% | 2.2% |
| 14 parked LVS vehicles | 10.1% to 11.4% | 5.8% to 6.3% |
| RAM, idle | 185 MB | 155 MB |
| RAM, 100 clients (average) | 306 MB | 251 MB |
| RAM, DarkRP with addons, 100 clients | 326 MB | 258 MB |
| RAM, 40 NPCs | 206 MB | 183 to 190 MB |
| 10 players joining at once | 6 to 8 s | under 2 s |
| Boot until Lua is ready | 3.2 to 3.3 s | 2.8 to 3.0 s |
| `util.TraceLine` | 3.79 us | 1.45 us |
| `ents.FindByClass` | 19.35 us | 2.54 us |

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
