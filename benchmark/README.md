# Lemni SRCDS benchmarks

Measured results of Lemni SRCDS 1.2.0 against the stock Garry's Mod dedicated server, on the same machine, same map (gm_construct), same addons and same tick rate (66). Lemni was tested with the release build (the same `windows.zip` that is published on the CDN).

Test machine: Intel Core i5-12400F, 32 GB RAM, Windows 10. CPU numbers are the share of one core used by the server process (100% = one full core).

## Summary

| Test | Stock | Lemni 1.2.0 |
|---|---:|---:|
| 100 real clients, 150 props | 106.2% of a core | 31.2% of a core |
| DarkRP with addons, 100 clients | 103.9% to 105.3% | 28.4% to 29.8% |
| 40 NPCs | 10.2% to 11.2% | 2.2% to 2.6% |
| 300 props falling | 97.3% | 25.2% |
| 300 props settled | 99.9% | 21.0% |
| 3000 frozen props, one player | 15.9% to 17.3% | 6.6% to 6.9% |
| 24 bots | 10.7% to 10.8% | 2.6% to 2.9% |
| Idle with one bot | 12.4% | 2.4% |
| 14 parked LVS vehicles | 11.2% to 12.0% | 5.7% to 6.3% |
| RAM, idle | 188 MB | 160 MB |
| RAM, 100 clients (average) | 311 MB | 292 MB |
| RAM, DarkRP with addons, 100 clients | 331 MB to 333 MB | 271 MB to 313 MB |
| RAM, 40 NPCs | 208 MB | 190 MB to 199 MB |
| `util.TraceLine` | 3.92 us | 0.89 us |
| `ents.FindByClass` | 18.98 us | 2.59 us |
| `timer.Simple` | 0.46 us | 0.27 us |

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
