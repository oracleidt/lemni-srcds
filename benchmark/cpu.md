# CPU usage

All numbers are the share of one CPU core used by the server process (100% = one full core), measured from the process CPU time. Lower is better. Same machine, same map (gm_construct), same addons, tick rate 66.

## 100 real clients (network benchmark)

100 headless clients connect over the network, move and send commands, with 150 props on the map. Three runs each.

| Run | Stock CPU | Lemni CPU | Stock p95 | Lemni p95 |
|---|---:|---:|---:|---:|
| 1 | 106.2% | 35.2% | 117.2% | 43.8% |
| 2 | 105.1% | 36.7% | 110.9% | 45.3% |
| 3 | 103.9% | 40.6% | 109.4% | 48.4% |

Stock needs a full core to hold 66 ticks per second with 100 players. Lemni holds the same tick rate (66.7) with about a third of a core, using 20 threads where stock uses 38.

## DarkRP with addons

See [darkrp.md](darkrp.md): about 102% to 104% for stock against about 38% to 39% for Lemni with 100 clients.

## 24 bots

24 bots with `sv_hibernate_think 1`, two runs each.

| Run | Stock | Lemni |
|---|---:|---:|
| 1 | 11.6% | 5.2% |
| 2 | 11.2% | 5.1% |

## Idle

Empty server with one bot: stock 11.4%, Lemni 3.0%.

## NPCs, parked vehicles and physics

See [npc.md](npc.md), [vehicles.md](vehicles.md) and [physics.md](physics.md).

## Variance

These numbers move by several percent from run to run and with what else the machine is doing. Stock and Lemni were always measured back to back in the same conditions.
