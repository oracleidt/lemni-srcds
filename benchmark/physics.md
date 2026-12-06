# Physics

Scene: gm_construct, one bot, then 300 props spawned at once in a 10 x 10 x 3 grid (crates, oil drums, melons and chairs, `benchmark/scripts/bench_phys.lua`). CPU is the share of one core used by the server process, measured over 15 to 20 seconds with `sv_hibernate_think 1`. Lower is better.

| Phase | Stock | Lemni 1.1.9 |
|---|---:|---:|
| Idle before spawning | 7.9% | 2.4% |
| 300 props falling and colliding | 96.8% | 28.1% |
| 300 props settled in a pile | 97.9% | 24.5% |

Stock stays pinned near a full core for the whole test: its physics never gets the pile to rest within the measured window. Lemni uses about a quarter of a core for the same scene.

Behaviour is checked separately from speed: a physics replay with jeeps and 300 props runs on every build to catch changes, and prop pushing, bounciness, welds, ropes and explosions were compared against stock in earlier releases.
