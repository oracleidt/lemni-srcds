# DarkRP with addons

The real case: DarkRP with an addon suite (LVS cars and tanks, Glide, a custom chat box and its library) on gm_construct, 100 headless clients connected over the network. Two runs each, 30 second measurement after all clients are in.

| Run | Stock CPU | Lemni CPU | Stock RAM | Lemni RAM |
|---|---:|---:|---:|---:|
| 1 | 96.8% | 38.2% | 328 MB | 347 MB |
| 2 | 101.6% | 41.2% | 327 MB | 352 MB |

Both servers kept all 100 clients connected and alive at 66.7 ticks per second. Lemni uses about 40% of what stock needs in CPU, with about 20 MB more memory in these runs.

Note on fairness: in this test the clients fire SMGs. On Lemni they really fire (bullets, impacts, sounds and animations are simulated and sent to the other players), while on the stock server the same clients ended up without a weapon and fired nothing. Lemni was doing more work here and still used well under half the CPU of stock.
