# DarkRP with addons

The real case: DarkRP with an addon suite (LVS cars and tanks, Glide, a custom chat box and its library) on gm_construct, 100 headless clients connected over the network. Two runs each, 30 second measurement after all clients are in.

| Run | Stock CPU | Lemni CPU | Stock RAM | Lemni RAM |
|---|---:|---:|---:|---:|
| 1 | 102.7% | 37.3% | 329 MB | 270 MB |
| 2 | 104.4% | 34.8% | 328 MB | 270 MB |

Both servers kept all 100 clients connected and alive at 66.7 ticks per second. Lemni uses about a third of the CPU stock needs, and about 60 MB less memory. Until 1.1.10 Lemni used about 20 MB more than stock here: since 1.1.11 the Lua garbage collector runs a bit more often (`lua_gc_pause = 130`), which costs 1 to 2 points of CPU.

Note on fairness: in this test the clients fire SMGs. On Lemni they really fire (bullets, impacts, sounds and animations are simulated and sent to the other players), while on the stock server the same clients ended up without a weapon and fired nothing. Lemni was doing more work here and still used about a third of the CPU of stock.
