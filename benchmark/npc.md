# NPCs

40 `npc_citizen` on gm_construct (one faction, so they stay alive and keep thinking), one bot, `sv_hibernate_think 1`. Three 20 second windows. Lower is better.

| Window | Stock CPU | Lemni CPU | Stock RAM | Lemni RAM |
|---|---:|---:|---:|---:|
| 1 | 15.1% | 5.6% | 207 MB | 198 MB |
| 2 | 14.9% | 4.6% | 208 MB | 203 MB |
| 3 | 15.5% | 4.7% | 208 MB | 203 MB |

Lemni runs the 40 NPCs with about a third of the CPU stock needs, and now with slightly less memory than stock.
