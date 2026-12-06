# NPCs

40 `npc_citizen` on gm_construct (one faction, so they stay alive and keep thinking), one bot, `sv_hibernate_think 1`. Three 20 second windows. Lower is better.

| Window | Stock CPU | Lemni CPU | Stock RAM | Lemni RAM |
|---|---:|---:|---:|---:|
| 1 | 8.4% | 4.6% | 208 MB | 214 MB |
| 2 | 8.6% | 3.6% | 209 MB | 217 MB |
| 3 | 9.1% | 2.2% | 209 MB | 223 MB |

Lemni runs the 40 NPCs with about half the CPU stock needs or less, with slightly more memory (5 to 14 MB). Part of the NPC logic runs in Lua, whose garbage is collected in steps, so the memory column moves a little between windows.
