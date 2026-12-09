# NPCs

40 `npc_citizen` on gm_construct (one faction, so they stay alive and keep thinking), one bot, `sv_hibernate_think 1`. Three 20 second windows. Lower is better.

| Window | Stock CPU | Lemni CPU | Stock RAM | Lemni RAM |
|---|---:|---:|---:|---:|
| 1 | 11.2% | 2.6% | 208 MB | 190 MB |
| 2 | 10.6% | 2.3% | 208 MB | 194 MB |
| 3 | 10.2% | 2.2% | 208 MB | 199 MB |

Lemni runs the 40 NPCs with about a quarter of the CPU stock needs and less memory.
