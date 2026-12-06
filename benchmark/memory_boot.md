# Memory and boot

## Memory

Working set of the server process (RAM in use), same scenes as the other pages. Lower is better.

| Scene | Stock | Lemni 1.1.11 |
|---|---:|---:|
| Idle, gm_construct, one bot | 188 MB | 162 MB |
| 300 props settled in a pile | 203 MB | 182 MB |
| 40 NPCs | 207 to 208 MB | 198 to 203 MB |
| DarkRP with addons, 100 clients | 328 to 329 MB | 270 MB |
| 100 clients and 150 props, run 1 | 308 MB | 273 MB |
| 100 clients and 150 props, run 2 | 312 MB | 245 MB |
| 100 clients and 150 props, run 3 | 307 MB | 295 MB |

Lemni now uses less memory than stock in every scene. With 100 clients it used 245 to 295 MB against about 309 MB for stock (average 271 MB), and DarkRP with addons about 60 MB less than stock. Until 1.1.10 Lemni was above stock with many clients because Lua garbage piled up between collections; since 1.1.11 the collector runs a bit more often (`lua_gc_pause = 130`, 1 to 2 points of CPU).

## Boot

Time from starting the process until the map is loaded and Lua answers a command over rcon, gm_construct, two runs each (measured with 1.1.8, startup did not change since).

| Run | Stock | Lemni 1.1.11 |
|---|---:|---:|
| 1 | 3.3 s | 3.0 s |
| 2 | 3.2 s | 2.8 s |

Lemni's time includes the launcher script copying the server binary before starting it.
