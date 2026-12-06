# Vehicles

Scene: gm_construct with 14 parked LVS vehicles (cars and tanks), one bot, `sv_hibernate_think 1`. Four 20 second windows, share of one core used by the server process. Lower is better.

| Window | Stock | Lemni 1.1.12 |
|---|---:|---:|
| 1 | 14.8% | 11.4% |
| 2 | 13.9% | 10.7% |
| 3 | 14.5% | 9.9% |
| 4 | 14.8% | 11.2% |

Parked LVS vehicles cost about a quarter less than on stock. Both servers measured higher than in the 1.1.11 run because of other load on the machine; they were measured back to back.

What changed in 1.1.11 for vehicles:
- The physics step is skipped while every object is asleep, and the physics bookkeeping only runs again when bodies, constraints or entity parents change.

What changed in 1.1.9:
- Vehicle parts joined with collisions disabled (a car and its wheels, a tank and its tracks) no longer run Touch on each other every tick. Stock never does, since those parts cannot collide.
- The touch pass is skipped entirely on ticks where nothing moved.
