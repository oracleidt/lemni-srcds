# Vehicles

Scene: gm_construct with 14 parked LVS vehicles (cars and tanks), one bot, `sv_hibernate_think 1`. Four 20 second windows, share of one core used by the server process. Lower is better.

| Window | Stock | Lemni 1.1.9 |
|---|---:|---:|
| 1 | 10.7% | 7.4% |
| 2 | 10.1% | 7.5% |
| 3 | 11.4% | 7.6% |
| 4 | 11.5% | 7.5% |

Parked LVS vehicles now cost about a third less than on stock. In 1.1.8 they cost about the same.

What changed in 1.1.9 for vehicles:
- Vehicle parts joined with collisions disabled (a car and its wheels, a tank and its tracks) no longer run Touch on each other every tick. Stock never does, since those parts cannot collide.
- The touch pass is skipped entirely on ticks where nothing moved, so a map full of parked vehicles costs almost nothing there.

What changed in 1.1.8:
- Parked cars go to sleep even when their wheels jitter slightly on the ground.
- Traces no longer test every vehicle wheel (about 60 us per trace with 14 vehicles parked, now about 1 us).
