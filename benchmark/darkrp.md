# DarkRP with addons

The real case: DarkRP with an addon suite (LVS cars and tanks, Glide, a custom chat box and its library) on gm_construct, 100 headless clients connected over the network, 150 props on the map. Two runs each, 30 second measurement after all clients are in.

| Run | Stock CPU | Lemni CPU | Stock RAM | Lemni RAM |
|---|---:|---:|---:|---:|
| 1 | 104.1% | 51.2% | 319 MB | 249 MB |
| 2 | 103.1% | 54.2% | 319 MB | 250 MB |

Both servers kept all 100 clients connected and alive at 66.5 to 66.8 ticks per second.

Note on fairness: in this test the clients fire SMGs. On Lemni they really fire (bullets, impacts, sounds and animations are simulated and sent to the other players), while on the stock server the same clients ended up without a weapon and fired nothing. Lemni was doing more work here and still used about half the CPU of stock, with about 70 MB less memory.
