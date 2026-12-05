# Vehicles

Scene: gm_construct with 14 parked LVS vehicles (cars and tanks), one bot, `sv_hibernate_think 1`. Four 20 second windows, share of one core used by the server process. Lower is better.

| Window | Stock | Lemni 1.1.8 |
|---|---:|---:|
| 1 | 11.5% | 12.0% |
| 2 | 11.8% | 11.8% |
| 3 | 11.3% | 14.4% |
| 4 | 11.7% | 14.4% |

Two more Lemni runs right after gave 11.3% to 13.4% and 10.0% to 11.2%, and an earlier run of the day 8.1% to 9.4% against 10.3% to 13.7% for stock. Parked LVS vehicles cost about the same on both servers: most of the time goes to the LVS addon's own Lua thinks (turrets, engines, lights), which run every tick on both.

What changed in 1.1.8 for vehicles:
- Parked cars go to sleep even when their wheels jitter slightly on the ground. Before, one car could keep its wheels awake forever.
- Traces no longer test every vehicle wheel. Wheels have no collision bounds of their own, so every trace on the map used to sweep against all of them: about 60 us per trace with these 14 vehicles parked, now about 1 us. This also speeds up every addon that traces (tools, weapons, NPCs, turrets).
