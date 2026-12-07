# CPU usage

All numbers are the share of one CPU core used by the server process (100% = one full core), measured from the process CPU time. Lower is better. Same machine, same map (gm_construct), same addons, tick rate 66.

## 100 real clients (network benchmark)

100 headless clients connect over the network, move and send commands, with 150 props on the map. Three runs each.

| Run | Stock CPU | Lemni CPU | Stock p95 | Lemni p95 |
|---|---:|---:|---:|---:|
| 1 | 105.2% | 31.9% | 112.5% | 40.6% |
| 2 | 105.3% | 32.0% | 110.9% | 42.2% |
| 3 | 105.4% | 30.2% | 110.9% | 37.5% |

Stock needs a full core to hold 66 ticks per second with 100 players. Lemni holds the same tick rate (66.7) with less than a third of a core, using 20 threads where stock uses 39.

## DarkRP with addons

See [darkrp.md](darkrp.md): about 105% to 106% for stock against about 34% to 36% for Lemni with 100 clients.

## 24 bots

24 bots with `sv_hibernate_think 1`, two runs each.

| Run | Stock | Lemni |
|---|---:|---:|
| 1 | 10.7% | 2.4% |
| 2 | 10.2% | 2.7% |

## Idle

Empty server with one bot: stock 10.0%, Lemni 2.2%.

## NPCs, parked vehicles and physics

See [npc.md](npc.md), [vehicles.md](vehicles.md) and [physics.md](physics.md).

## Variance

These numbers move by several percent from run to run and with what else the machine is doing. Stock and Lemni were always measured back to back in the same conditions.
