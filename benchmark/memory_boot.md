# Memory and boot

## Memory

Working set of the server process (RAM in use), same scenes as the other pages. Lower is better.

| Scene | Stock | Lemni 1.1.12 |
|---|---:|---:|
| Idle, gm_construct, one bot | 182 MB | 162 MB |
| 300 props settled in a pile | 198 MB | 182 MB |
| 40 NPCs | 205 to 206 MB | 203 to 209 MB |
| DarkRP with addons, 100 clients | 323 to 324 MB | 272 to 274 MB |
| 100 clients and 150 props, run 1 | 292 MB | 241 MB |
| 100 clients and 150 props, run 2 | 302 MB | 238 MB |
| 100 clients and 150 props, run 3 | 301 MB | 272 MB |

Lemni uses less memory than stock in every scene except 40 NPCs, where both are about the same. With 100 clients it used 238 to 272 MB against about 298 MB for stock (average 250 MB), and DarkRP with addons about 50 MB less than stock. Until 1.1.10 Lemni was above stock with many clients because Lua garbage piled up between collections; since 1.1.11 the collector runs a bit more often (`lua_gc_pause = 130`, 1 to 2 points of CPU).

## Boot

Time from starting the process until the map is loaded and Lua answers a command over rcon, gm_construct, two runs each (measured with 1.1.8, startup did not change since).

| Run | Stock | Lemni 1.1.12 |
|---|---:|---:|
| 1 | 3.3 s | 3.0 s |
| 2 | 3.2 s | 2.8 s |

Lemni's time includes the launcher script copying the server binary before starting it.
