# Physics

Scene: gm_construct, one bot, then 300 props spawned at once in a 10 x 10 x 3 grid (crates, oil drums, melons and chairs, `benchmark/scripts/bench_phys.lua`). CPU is the share of one core used by the server process, measured over 15 to 20 seconds with `sv_hibernate_think 1`. Lower is better.

| Phase | Stock | Lemni 1.2.0 |
|---|---:|---:|
| Idle before spawning | 12.4% | 2.4% |
| 300 props falling and colliding | 97.3% | 25.2% |
| 300 props settled in a pile | 99.9% | 21.0% |
| 3000 frozen props, one player | 15.9% to 17.3% | 6.6% to 6.9% |

The physics step is skipped on ticks where every object is asleep and nothing changed, and since 1.2.0 only awake objects are copied back to their entities after a step.

Behaviour is checked separately from speed: a physics replay with jeeps and 300 props runs on every build to catch changes, and collision groups, prop pushing, bounciness, welds, ropes and explosions are compared against stock with the parity test addon.
