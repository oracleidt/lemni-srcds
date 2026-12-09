# CPU usage

All numbers are the share of one CPU core used by the server process (100% = one full core), measured from the process CPU time. Lower is better. Same machine, same map (gm_construct), same addons, tick rate 66.

## 100 real clients (network benchmark)

100 headless clients connect over the network, move and send commands, with 150 props on the map.

| Run | Stock CPU | Lemni CPU | Stock p95 | Lemni p95 |
|---|---:|---:|---:|---:|
| 1 | 107.2% | 30.3% | 114.1% | 39.1% |
| 2 | 105.4% | 30.4% | 114.1% | 35.9% |
| 3 | 106.0% | 33.0% | 112.5% | 40.6% |

Stock needs a full core to hold 66 ticks per second with 100 players. Lemni holds the same tick rate with about a third of a core, using 21 threads where stock uses 39.

## DarkRP with addons

See [darkrp.md](darkrp.md).

## 24 bots

24 bots with `sv_hibernate_think 1`.

| Run | Stock | Lemni |
|---|---:|---:|
| 1 | 10.8% | 2.9% |
| 2 | 10.7% | 2.6% |

## Idle

Empty server with one bot: stock 12.4%, Lemni 2.4%.

## 3000 frozen props

3000 frozen props on gm_construct, one bot and one connected client. Stock 15.9% to 17.3%, Lemni 6.6% to 6.9%. Since 1.2.0 frozen and sleeping props are not copied back to their entities every tick, so they cost almost nothing and are not resent to players.

## NPCs, parked vehicles and physics

See [npc.md](npc.md), [vehicles.md](vehicles.md) and [physics.md](physics.md).

## Variance

These numbers move by several percent from run to run and with what else the machine is doing. Stock and Lemni were always measured back to back in the same conditions.
