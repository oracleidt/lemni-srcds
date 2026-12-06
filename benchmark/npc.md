# NPCs

40 `npc_citizen` on gm_construct (one faction, so they stay alive and keep thinking), one bot, `sv_hibernate_think 1`. Three 20 second windows. Lower is better.

| Window | Stock CPU | Lemni CPU | Stock RAM | Lemni RAM |
|---|---:|---:|---:|---:|
| 1 | 11.1% | 4.3% | 205 MB | 203 MB |
| 2 | 11.1% | 4.1% | 206 MB | 208 MB |
| 3 | 10.3% | 3.3% | 206 MB | 209 MB |

Lemni runs the 40 NPCs with about a third of the CPU stock needs, with about the same memory.
