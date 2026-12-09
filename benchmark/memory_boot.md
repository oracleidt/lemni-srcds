# Memory and boot

## Memory

Working set of the server process (RAM in use), same scenes as the other pages. Lower is better.

| Scene | Stock | Lemni 1.2.0 |
|---|---:|---:|
| Idle, gm_construct, one bot | 188 MB | 160 MB |
| 300 props settled in a pile | 201 MB | 180 MB |
| 40 NPCs | 208 MB | 190 MB to 199 MB |
| DarkRP with addons, 100 clients | 331 MB to 333 MB | 271 MB to 313 MB |
| 100 clients and 150 props, run 1 | 311 MB | 311 MB |
| 100 clients and 150 props, run 2 | 317 MB | 321 MB |
| 100 clients and 150 props, run 3 | 306 MB | 244 MB |

Lemni uses less memory than stock in almost every scene. With 100 clients it used 244 to 321 MB against 306 to 317 MB for stock: the Windows memory allocator keeps freed pages for a while, so this number moves a lot from run to run. With DarkRP and addons it used 20 to 60 MB less than stock. Since 1.1.11 the Lua garbage collector runs a bit more often (`lua_gc_pause = 130`, 1 to 2 points of CPU) so Lua garbage does not pile up with many players.

## Boot

Time from starting the process until the map is loaded and Lua answers a command over rcon, gm_construct, two runs each (measured with 1.1.8, startup did not change since).

| Run | Stock | Lemni 1.1.13 |
|---|---:|---:|
| 1 | 3.3 s | 3.0 s |
| 2 | 3.2 s | 2.8 s |

Lemni's time includes the launcher script copying the server binary before starting it.
