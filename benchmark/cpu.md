# CPU usage

All numbers are the share of one CPU core used by the server process (100% = one full core), measured from the process CPU time. Lower is better. Same machine, same map (gm_construct), same addons, tick rate 66.

## 100 real clients (network benchmark)

100 headless clients connect over the network, move and send commands, with 150 props on the map. Three runs each.

| Run | Stock CPU | Lemni CPU | Stock p95 | Lemni p95 |
|---|---:|---:|---:|---:|
| 1 | 99.3% | 44.8% | 107.8% | 54.7% |
| 2 | 101.6% | 46.9% | 107.8% | 54.7% |
| 3 | 99.8% | 47.3% | 103.1% | 54.7% |

Stock needs a full core to hold 66 ticks per second with 100 players. Lemni holds the same tick rate (66.7) with less than half a core, using 20 threads where stock uses 39.

## DarkRP with addons

See [darkrp.md](darkrp.md): about 104% for stock against about 53% for Lemni with 100 clients.

## 24 bots

24 bots with `sv_hibernate_think 1`, two runs each.

| Run | Stock | Lemni |
|---|---:|---:|
| 1 | 9.7% | 6.8% |
| 2 | 12.5% | 6.4% |

## Idle

Empty server with one bot: stock 8.6%, Lemni 2.4%.

## NPCs, parked vehicles and physics

See [npc.md](npc.md), [vehicles.md](vehicles.md) and [physics.md](physics.md).

## Variance

These numbers move by several percent from run to run and with what else the machine is doing. The same Lemni build measured 38% to 42% with 100 clients earlier in the day, on a quieter machine. Stock and Lemni were always measured back to back in the same conditions.
