# Networking

The network benchmark connects 100 headless clients over UDP to each server. The clients complete the full connection (signon, string tables, Lua files), then move and send commands for 30 seconds while the server streams entity snapshots. Both servers keep every client connected and alive.

| | Stock | Lemni 1.1.13 |
|---|---:|---:|
| Clients connected and alive | 100 / 100 | 100 / 100 |
| Server ticks per second | 66.6 to 66.8 | 66.7 |
| CPU (average of 3 runs) | 105.3% of a core | 31.4% of a core |
| CPU p95 (worst of 3 runs) | 112.5% | 42.2% |
| Threads | 39 | 20 |

Network snapshots share unchanged data between clients, and clientside Lua is sent as a few compressed bundles for faster joins (`fast_join` in `lemni.ini`).

## Bandwidth

Measured on the client side with the same headless clients (`rate 30000`, `cl_updaterate 66`), 10 clients moving on an empty sandbox map so neither server is short on CPU:

| | Stock | Lemni 1.1.13 |
|---|---:|---:|
| Snapshots per second per client | about 53 | 66 |
| Average snapshot size | about 233 bytes | about 252 bytes |

Snapshots are about the same size. Lemni sends the full 66 updates per second the client asks for, while stock delivers about 53 because of how its send timer rounds against the tick, so Lemni uses about a quarter more bandwidth for smoother updates. Real players on the default `cl_updaterate 30` get 30 updates per second on both. When a client's `rate` is the limit, Lemni paces packets exactly like stock (packet size plus UDP header at the client's rate), so it never sends more than the client allows.

## Joining

10 clients joining at once (Lua already cached):

| | Stock | Lemni 1.1.13 |
|---|---:|---:|
| Fully in game | after 6 to 8 s, 8 of 10 admitted by the connection rate limit | all 10 within 2 s |
