# Memory and boot

## Memory

Working set of the server process (RAM in use), same scenes as the other pages. Lower is better.

| Scene | Stock | Lemni 1.1.9 |
|---|---:|---:|
| Idle, gm_construct, one bot | 188 MB | 177 MB |
| 300 props settled in a pile | 202 MB | 194 MB |
| 40 NPCs | 208 to 209 MB | 214 to 223 MB |
| DarkRP with addons, 100 clients | 327 to 328 MB | 347 to 352 MB |
| 100 clients and 150 props, run 1 | 305 MB | 346 MB |
| 100 clients and 150 props, run 2 | 308 MB | 291 MB |
| 100 clients and 150 props, run 3 | 310 MB | 368 MB |

Idle and physics scenes use less memory than stock. With 100 clients Lemni used between 291 and 368 MB against about 308 MB for stock (average 335 MB), and DarkRP with addons about 20 MB more than stock: Lemni trades some memory for much lower CPU (see [cpu.md](cpu.md)). Memory with many clients moves a lot from run to run on Lemni because Lua garbage is collected in steps.

## Boot

Time from starting the process until the map is loaded and Lua answers a command over rcon, gm_construct, two runs each (measured with 1.1.8, startup did not change in 1.1.9).

| Run | Stock | Lemni 1.1.9 |
|---|---:|---:|
| 1 | 3.3 s | 3.0 s |
| 2 | 3.2 s | 2.8 s |

Lemni's time includes the launcher script copying the server binary before starting it.
