# Lemni SRCDS benchmarks

Measured results of Lemni SRCDS 1.1.8 against the stock Garry's Mod dedicated server, on the same machine, same map (gm_construct), same addons and same tick rate (66). Lemni was tested with the release build (the same `windows.zip` that is published on the CDN).

Test machine: Intel Core i5-12400F, 32 GB RAM, Windows 10. CPU numbers are the share of one core used by the server process (100% = one full core).

## Summary

| Test | Stock | Lemni 1.1.8 |
|---|---:|---:|
| 100 real clients, 150 props | 100.2% of a core | 46.3% of a core |
| DarkRP with addons, 100 clients | 103.1% to 104.1% | 51.2% to 54.2% |
| 40 NPCs | 8.9% to 10.0% | 4.9% to 5.5% |
| 300 props falling | 97.6% | 29.4% |
| 300 props settled | 98.7% | 26.2% |
| 24 bots | 9.7% to 12.5% | 6.4% to 6.8% |
| Idle with one bot | 8.6% | 2.4% |
| 14 parked LVS vehicles | 11.3% to 11.8% | 10.0% to 14.4% (about the same) |
| RAM, idle | 189 MB | 173 MB |
| RAM, 100 clients (average) | 303 MB | 275 MB |
| RAM, DarkRP with addons, 100 clients | 319 MB | 250 MB |
| RAM, 40 NPCs | 208 MB | 211 to 221 MB |
| 10 players joining at once | 6 to 8 s | under 2 s |
| Boot until Lua is ready | 3.2 to 3.3 s | 2.8 to 3.0 s |
| `util.TraceLine` | 4.69 us | 0.94 us |
| `ents.FindByClass` | 5.42 us | 0.48 us |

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
