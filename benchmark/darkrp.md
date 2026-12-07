# DarkRP with addons

The real case: DarkRP with an addon suite (LVS cars and tanks, Glide, a custom chat box and its library) on gm_construct, 100 headless clients connected over the network. Two runs each, 30 second measurement after all clients are in.

| Run | Stock CPU | Lemni CPU | Stock RAM | Lemni RAM |
|---|---:|---:|---:|---:|
| 1 | 105.0% | 34.0% | 326 MB | 246 MB |
| 2 | 106.1% | 36.1% | 325 MB | 270 MB |

Both servers kept all 100 clients connected and alive at 66.7 ticks per second. Lemni uses about a third of the CPU stock needs, and 55 to 80 MB less memory.

Note on fairness: in this test the clients fire SMGs. On Lemni they really fire (bullets, impacts, sounds and animations are simulated and sent to the other players), while on the stock server the same clients ended up without a weapon and fired nothing. Lemni was doing more work here and still used well under half the CPU of stock.
