# NPCs

40 `npc_citizen` on gm_construct (one faction, so they stay alive and keep thinking), one bot, `sv_hibernate_think 1`. Three 20 second windows. Lower is better.

| Window | Stock CPU | Lemni CPU | Stock RAM | Lemni RAM |
|---|---:|---:|---:|---:|
| 1 | 8.9% | 4.9% | 208 MB | 211 MB |
| 2 | 9.2% | 5.0% | 208 MB | 211 MB |
| 3 | 10.0% | 5.5% | 208 MB | 221 MB |

Lemni runs the 40 NPCs with about half the CPU stock needs, and about the same memory. In 1.1.8 model animation data is loaded on demand, which cut the Lua memory of a citizen model from about 2.5 MB to about 0.5 MB. Part of the NPC logic runs in Lua, whose garbage is collected in steps, so the memory column moves a little between windows.
