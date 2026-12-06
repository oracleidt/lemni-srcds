# Lemni SRCDS benchmarks

Measured results of Lemni SRCDS 1.1.9 against the stock Garry's Mod dedicated server, on the same machine, same map (gm_construct), same addons and same tick rate (66). Lemni was tested with the release build (the same `windows.zip` that is published on the CDN).

Test machine: Intel Core i5-12400F, 32 GB RAM, Windows 10. CPU numbers are the share of one core used by the server process (100% = one full core).

## Summary

| Test | Stock | Lemni 1.1.9 |
|---|---:|---:|
| 100 real clients, 150 props | 100.6% of a core | 36.7% of a core |
| DarkRP with addons, 100 clients | 96.8% to 101.6% | 38.2% to 41.2% |
| 40 NPCs | 8.4% to 9.1% | 2.2% to 4.6% |
| 300 props falling | 96.8% | 28.1% |
| 300 props settled | 97.9% | 24.5% |
| 24 bots | 9.0% to 12.8% | 6.5% to 6.8% |
| Idle with one bot | 7.9% | 2.4% |
| 14 parked LVS vehicles | 10.1% to 11.5% | 7.4% to 7.6% |
| RAM, idle | 188 MB | 177 MB |
| RAM, 100 clients (average) | 308 MB | 335 MB |
| RAM, DarkRP with addons, 100 clients | 327 MB | 350 MB |
| RAM, 40 NPCs | 209 MB | 214 to 223 MB |
| 10 players joining at once | 6 to 8 s | under 2 s |
| Boot until Lua is ready | 3.2 to 3.3 s | 2.8 to 3.0 s |
| `util.TraceLine` | 4.90 us | 1.02 us |
| `ents.FindByClass` | 22.68 us | 3.52 us |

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
