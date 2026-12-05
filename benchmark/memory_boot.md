# Memory and boot

## Memory

Working set of the server process (RAM in use), same scenes as the other pages. Lower is better.

| Scene | Stock | Lemni 1.1.8 |
|---|---:|---:|
| Idle, gm_construct, one bot | 189 MB | 173 MB |
| 300 props settled in a pile | 203 MB | 191 MB |
| 40 NPCs | 208 MB | 211 to 221 MB |
| DarkRP with addons, 100 clients | 319 MB | 249 to 250 MB |
| 100 clients and 150 props, run 1 | 304 MB | 255 MB |
| 100 clients and 150 props, run 2 | 306 MB | 266 MB |
| 100 clients and 150 props, run 3 | 299 MB | 305 MB |

With 100 clients the average is 303 MB for stock and 275 MB for Lemni (one run slightly above stock, two well below), DarkRP with addons uses about 70 MB less than stock, and 40 NPCs use about the same as stock.

## Boot

Time from starting the process until the map is loaded and Lua answers a command over rcon, gm_construct, two runs each.

| Run | Stock | Lemni 1.1.8 |
|---|---:|---:|
| 1 | 3.3 s | 3.0 s |
| 2 | 3.2 s | 2.8 s |

Lemni's time includes the launcher script copying the server binary before starting it.
