# Memory and boot

## Memory

Working set of the server process (RAM in use), same scenes as the other pages. Lower is better.

| Scene | Stock | Lemni 1.1.13 |
|---|---:|---:|
| Idle, gm_construct, one bot | 185 MB | 155 MB |
| 300 props settled in a pile | 201 MB | 176 MB |
| 40 NPCs | 205 to 206 MB | 183 to 190 MB |
| DarkRP with addons, 100 clients | 325 to 326 MB | 246 to 270 MB |
| 100 clients and 150 props, run 1 | 309 MB | 249 MB |
| 100 clients and 150 props, run 2 | 296 MB | 262 MB |
| 100 clients and 150 props, run 3 | 314 MB | 243 MB |

Lemni uses less memory than stock in every scene, including 40 NPCs since 1.1.13. With 100 clients it used 243 to 262 MB against about 306 MB for stock (average 251 MB), and DarkRP with addons 55 to 80 MB less than stock. Until 1.1.10 Lemni was above stock with many clients because Lua garbage piled up between collections; since 1.1.11 the collector runs a bit more often (`lua_gc_pause = 130`, 1 to 2 points of CPU).

## Boot

Time from starting the process until the map is loaded and Lua answers a command over rcon, gm_construct, two runs each (measured with 1.1.8, startup did not change since).

| Run | Stock | Lemni 1.1.13 |
|---|---:|---:|
| 1 | 3.3 s | 3.0 s |
| 2 | 3.2 s | 2.8 s |

Lemni's time includes the launcher script copying the server binary before starting it.
