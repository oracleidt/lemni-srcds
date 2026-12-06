# CPU usage

All numbers are the share of one CPU core used by the server process (100% = one full core), measured from the process CPU time. Lower is better. Same machine, same map (gm_construct), same addons, tick rate 66.

## 100 real clients (network benchmark)

100 headless clients connect over the network, move and send commands, with 150 props on the map. Three runs each.

| Run | Stock CPU | Lemni CPU | Stock p95 | Lemni p95 |
|---|---:|---:|---:|---:|
| 1 | 99.5% | 43.9% | 104.7% | 53.1% |
| 2 | 104.7% | 33.0% | 115.6% | 39.1% |
| 3 | 104.7% | 33.5% | 109.4% | 43.8% |

Stock needs a full core to hold 66 ticks per second with 100 players. Lemni holds the same tick rate (66.7) with about a third of a core, using 20 threads where stock uses 39.

## DarkRP with addons

See [darkrp.md](darkrp.md): about 103% to 104% for stock against about 35% to 37% for Lemni with 100 clients.

## 24 bots

24 bots with `sv_hibernate_think 1`, two runs each.

| Run | Stock | Lemni |
|---|---:|---:|
| 1 | 8.6% | 6.9% |
| 2 | 20.0% | 6.7% |

## Idle

Empty server with one bot: stock 12.1%, Lemni 3.0%.

## NPCs, parked vehicles and physics

See [npc.md](npc.md), [vehicles.md](vehicles.md) and [physics.md](physics.md).

## Variance

These numbers move by several percent from run to run and with what else the machine is doing (the second stock run with 24 bots is an example). Stock and Lemni were always measured back to back in the same conditions.
