# Vehicles

Scene: gm_construct with 14 parked LVS vehicles (cars and tanks), one bot, `sv_hibernate_think 1`. Four 20 second windows, share of one core used by the server process. Lower is better.

| Window | Stock | Lemni 1.1.13 |
|---|---:|---:|
| 1 | 10.1% | 6.3% |
| 2 | 10.8% | 6.0% |
| 3 | 11.4% | 5.8% |
| 4 | 10.4% | 6.0% |

Parked LVS vehicles cost a little more than half of what they cost on stock.

What changed in 1.1.11 for vehicles:
- The physics step is skipped while every object is asleep, and the physics bookkeeping only runs again when bodies, constraints or entity parents change.

What changed in 1.1.9:
- Vehicle parts joined with collisions disabled (a car and its wheels, a tank and its tracks) no longer run Touch on each other every tick. Stock never does, since those parts cannot collide.
- The touch pass is skipped entirely on ticks where nothing moved.
