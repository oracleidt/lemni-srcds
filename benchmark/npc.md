# NPCs

40 `npc_citizen` on gm_construct (one faction, so they stay alive and keep thinking), one bot, `sv_hibernate_think 1`. Three 20 second windows. Lower is better.

| Window | Stock CPU | Lemni CPU | Stock RAM | Lemni RAM |
|---|---:|---:|---:|---:|
| 1 | 10.4% | 3.1% | 205 MB | 183 MB |
| 2 | 11.0% | 2.4% | 206 MB | 189 MB |
| 3 | 11.8% | 2.2% | 206 MB | 190 MB |

Lemni runs the 40 NPCs with about a quarter of the CPU stock needs and about 15 to 20 MB less memory. Since 1.1.13 animation data is loaded on first use and models with the same animations share their tables.
