# Vehicles

Scene: gm_construct with 14 parked LVS vehicles (cars and tanks), one bot, `sv_hibernate_think 1`. Four 20 second windows, share of one core used by the server process. Lower is better.

| Window | Stock | Lemni 1.1.11 |
|---|---:|---:|
| 1 | 12.8% | 7.3% |
| 2 | 11.7% | 6.7% |
| 3 | 12.7% | 6.7% |
| 4 | 11.8% | 7.0% |

Parked LVS vehicles cost a bit more than half of what they cost on stock.

What changed in 1.1.11 for vehicles:
- The physics step is skipped while every object is asleep, and the physics bookkeeping only runs again when bodies, constraints or entity parents change. With the bot gone, physics with the 14 vehicles parked dropped from 0.20 to 0.06 ms per tick.

What changed in 1.1.9:
- Vehicle parts joined with collisions disabled (a car and its wheels, a tank and its tracks) no longer run Touch on each other every tick. Stock never does, since those parts cannot collide.
- The touch pass is skipped entirely on ticks where nothing moved.
