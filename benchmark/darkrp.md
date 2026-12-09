# DarkRP with addons

The real case: DarkRP with an addon suite (LVS cars and tanks, Glide, a custom chat box and its library) on gm_construct, 100 headless clients connected over the network. 30 second measurement after all clients are in.

| Run | Stock CPU | Lemni CPU | Stock RAM | Lemni RAM |
|---|---:|---:|---:|---:|
| 1 | 105.3% | 29.8% | 331 MB | 313 MB |
| 2 | 103.9% | 28.4% | 333 MB | 271 MB |

Both servers kept all 100 clients connected and alive at 66.7 ticks per second. Lemni uses about a third of the CPU stock needs, with less memory.
