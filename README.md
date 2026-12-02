<p align="center">
  <img src="https://raw.githubusercontent.com/oracleidt/cdn-lemni-srcds/main/logo.jpg" alt="Lemni SRCDS" width="320">
</p>

<h1 align="center">Lemni SRCDS</h1>

<p align="center">A high performance Garry's Mod dedicated server, rewritten in Rust.</p>

<p align="center">
  <a href="https://lemnisrcds.com/">Website</a> |
  <a href="https://discord.gg/8b3Skdhdtx">Discord</a> |
  <a href="https://github.com/oracleidt/cdn-lemni-srcds">Downloads (CDN)</a> |
  <a href="patch-notes/">Patch notes</a> |
  <a href="docs/README.fr.md">Français</a> |
  <a href="docs/README.ru.md">Русский</a>
</p>

---

## Contents

- [What is Lemni SRCDS](#what-is-lemni-srcds)
- [Installation](#installation)
- [Starting the server](#starting-the-server)
- [Configuration: lemni.ini](#configuration-lemniini)
- [Fast join](#fast-join)
- [Smooth vehicles](#smooth-vehicles)
- [Anti-crash](#anti-crash)
- [Peer to peer (P2P)](#peer-to-peer-p2p)
- [Superadmins as host](#superadmins-as-host)
- [Binary modules](#binary-modules)
- [Steam authentication](#steam-authentication)
- [Automatic updates](#automatic-updates)
- [Console commands](#console-commands)
- [Running several servers on one machine](#running-several-servers-on-one-machine)
- [Building from source](#building-from-source)
- [Project layout](#project-layout)
- [License](#license)

## What is Lemni SRCDS

Lemni SRCDS replaces the Garry's Mod dedicated server executable (`srcds`). Players join with the normal, unmodified Garry's Mod client. Your gamemodes, addons, maps, `server.cfg` and Workshop content keep working as they are.

What you get compared to the stock server:

- Lower CPU usage per player, made for many players on small machines.
- Much faster first join: clientside Lua is sent as a few compressed packs instead of hundreds of files.
- Smoother movement and vehicles: ticks go out at a steady interval, vehicle physics run several steps per tick while driving.
- Built-in automatic updates.
- One small configuration file, `lemni.ini`, for everything that is specific to Lemni.

Tested with DarkRP, Sandbox, ULX and ULib.

## Installation

You need a working Garry's Mod dedicated server install (from SteamCMD, app 4020). Lemni SRCDS replaces only the executables, all game files stay where they are.

Lemni SRCDS is 64-bit only. On Linux, install app 4020 from the `x86-64` branch (`app_update 4020 -beta x86-64`). If the server was installed from the default 32-bit branch, Lemni SRCDS downloads the 64-bit Steam libraries it needs on the first start, but switching the install to `x86-64` is still recommended.

1. Download the build for your system from the [CDN](https://github.com/oracleidt/cdn-lemni-srcds): `windows.zip` or `linux.zip`.
2. Extract it into the root folder of your server (the folder that contains `garrysmod`).
   - Windows: `srcds_win64.exe` and `srcds.exe` replace the stock ones.
   - Linux: `lemni_srcds`, `srcds_run` and `srcds_run_x64` replace the stock scripts.
3. Start the server the same way as before. A `lemni.ini` file is created next to the executable on the first start.

To go back to the stock server, verify the game files with SteamCMD (`app_update 4020 validate`).

## Starting the server

Lemni SRCDS accepts the usual srcds launch options.

Windows:

```bat
srcds_win64.exe -console -game garrysmod -port 27015 +maxplayers 32 +gamemode darkrp +map gm_construct
```

Linux:

```sh
./srcds_run -game garrysmod -port 27015 +maxplayers 32 +gamemode darkrp +map gm_construct
```

`srcds_run` restarts the server when it stops, like the stock script. Add `-norestart` to disable that. Host panels that pass extra srcds options (`-autoupdate`, `-debug`, `-pidfile` and similar) are supported.

`server.cfg`, `autoexec.cfg`, `sv_password`, `rcon_password`, `host_workshop_collection`, `sv_downloadurl` and the other usual console variables work as on the stock server.

## Configuration: lemni.ini

`lemni.ini` lives next to the server executable. Restart the server after editing it. Lines starting with `;` or `#` are comments.

When an update adds new options, they are added to your existing file automatically with their default value. Your own values are kept.

Options that map to a console variable only change its default value, so `server.cfg` and the console can still override them.

### [general]

| Option | Default | Description |
| --- | --- | --- |
| `fast_join` | `true` | Send clientside Lua as a few compressed packs instead of hundreds of files. See [Fast join](#fast-join). |
| `auto_restart` | `true` | Restart the server automatically when it crashes. See [Anti-crash](#anti-crash). |
| `p2p` | `false` | Let players join through Steam peer to peer, without port forwarding. Same as the `-p2p` launch option. See [Peer to peer (P2P)](#peer-to-peer-p2p). |

### [updates]

| Option | Default | Description |
| --- | --- | --- |
| `auto_update` | `true` | Download and install new versions automatically. |
| `check_minutes` | `30` | How often a running server checks for a new version, in minutes. `0` checks only at startup. |
| `restart_when_empty` | `true` | Restart into a downloaded update as soon as the server is empty. |
| `url` | CDN address | Where `version.txt` and the builds are downloaded from. |

### [console]

| Option | Default | Description |
| --- | --- | --- |
| `banner` | `true` | Show the Lemni SRCDS banner at startup. |
| `colors` | `true` | Colored console output. Turn it off if your host panel shows odd characters. |
| `verbose` | `false` | Show detailed technical logs (performance stats, loading details, connection steps). Off keeps the console like a normal server: warnings, errors, Lua output, joins and leaves. |
| `show_ip` | `false` | Show the IP address of players when they connect. |

### [gameplay]

| Option | Default | Description |
| --- | --- | --- |
| `smooth_vehicles` | `true` | Smoother vehicle handling than stock. See [Smooth vehicles](#smooth-vehicles). `false` gives the stock Source handling. |
| `bot_wander` | `true` | Bots added with the `bot` command walk around on their own and turn at walls, like on a stock server. `false` keeps them standing still. |
| `superadmin_host` | `false` | Superadmins count as the listen server host. See [Superadmins as host](#superadmins-as-host). |

### [performance]

| Option | Default | Description |
| --- | --- | --- |
| `perf_report` | `false` | Print a frame time breakdown every 10 seconds (`lemni_perf`). |
| `trim_memory` | `true` | Give unused memory back to the system every 30 seconds (`lemni_trim_memory`). |
| `lua_gc_pause` | `200` | Lua garbage collector pause in percent, 50 to 1000. Lower uses less memory and more CPU (`lemni_lua_gc_pause`). |
| `auto_purge_minutes` | `0` | Free unused cached data every N minutes like `lemni_purge`. `0` = off (`lemni_auto_purge`). |
| `entity_streaming` | `false` | Do not send entities farther than `entity_streaming_distance` from a player (`lemni_entity_streaming`). |
| `entity_streaming_distance` | `6000` | Distance used by `entity_streaming`. |
| `entity_hibernation` | `false` | Far scripted entities run their Lua Think less often (`lemni_entity_hibernation`). |
| `entity_hibernation_distance` | `4000` | Distance from the nearest player used by `entity_hibernation`. |
| `entity_hibernation_interval` | `1` | Seconds between two Think calls of a hibernated entity. |
| `cpu_cores` | empty | CPU cores reserved for this server. Empty lets the system decide. See [Running several servers on one machine](#running-several-servers-on-one-machine). |

### [security]

| Option | Default | Description |
| --- | --- | --- |
| `lua_obfuscate` | `3` | Clientside Lua obfuscation level (`sv_lua_obfuscate`), see [Security settings](#security-settings). |
| `anti_decompress_crash` | `true` | Protect `util.Decompress` against decompression bombs (`anti_decompress_crash`). |
| `anti_esp` | `false` | Only send other players to a client when they are visible from its eyes (`anti_esp`). |
| `anti_bhop` | `false` | Bunny hopping does not build speed (`anti_bhop`). |
| `backdoor_guard` | `1` | Runtime backdoor guard: `0` off, `1` log, `2` log and block (`backdoor_guard`), see [Runtime backdoor guard](#runtime-backdoor-guard). |

`lemni.ini` is the main configuration of Lemni SRCDS: every option above is read from it at startup and it wins over `cfg/server.cfg`. Each option also has a console variable, so you can change it live in the console or over rcon; a live change stays until the next restart, then the value from `lemni.ini` is used again. New options are added to your `lemni.ini` automatically with their default value when you update, your values are never changed.

### Example

```ini
[general]
fast_join = true
auto_restart = true
p2p = false

[updates]
auto_update = true
check_minutes = 30
restart_when_empty = true

[console]
banner = true
colors = true
verbose = false
show_ip = false

[gameplay]
smooth_vehicles = true
bot_wander = true
superadmin_host = false

[performance]
perf_report = false
trim_memory = true
lua_gc_pause = 200
auto_purge_minutes = 0
entity_streaming = false
entity_streaming_distance = 6000
entity_hibernation = false
entity_hibernation_distance = 4000
entity_hibernation_interval = 1
cpu_cores =

[security]
lua_obfuscate = 3
anti_decompress_crash = true
anti_esp = false
anti_bhop = false
backdoor_guard = 1
```

## Fast join

On a stock server, a player joining a DarkRP server receives around 670 clientside Lua files one by one. Lemni SRCDS sends them as compressed packs instead.

- **Pack mode** (used when `sv_allowdownload` is on and `sv_downloadurl` is empty): all clientside Lua is shipped as two compressed packs through the normal in-game download. The client keeps them in `garrysmod/data/lemni/<server id>/`, so rejoining downloads nothing when nothing changed. The client file list drops to about 6 files.
- **Bundle mode** (used automatically when `sv_downloadurl` is set or downloads are off): clientside Lua is grouped into a few compressed bundles sent through the Lua channel.

The in-game download also serves `resource.AddFile` content when no FastDL is configured.

Set `fast_join = false` to send files the stock way.

## Smooth vehicles

With `smooth_vehicles = true` (the default), vehicles keep the speeds and scripts of the stock game but feel smoother:

- Steering input eases in over a few hundredths of a second instead of snapping.
- The steering angle narrows gradually as speed rises, instead of jumping between the slow and fast steering cones.
- Throttle builds up over a quarter of a second, so launches are less jerky.
- A stability assist keeps the car on the arc you are steering at speed, limited to what the tires can hold, so turns do not overshoot and sag.

Vehicle scripts, `Vehicle:SetVehicleParams`, `SetMaxThrottle`, `SetSteering` and addons that use them keep working: the smoothing is applied on top of their values.

Set `smooth_vehicles = false` for the exact stock handling.

## Anti-crash

With `auto_restart = true` (the default), Lemni SRCDS runs the server under a small supervisor. If the server crashes or stops unexpectedly, it is started again after a few seconds, with the same launch options. Stopping it on purpose (`quit`, `exit`, Ctrl+C or the stop button of your host panel) stops it for good.

If the server keeps crashing right after starting (for example a broken addon or a port already in use), the delay grows up to 60 seconds between attempts instead of restarting in a loop.

Set `auto_restart = false`, or add `-norestart` to the launch options, to disable it.

## Peer to peer (P2P)

Like the stock dedicated server, Lemni SRCDS can accept players through Steam's peer to peer network. Players then connect to the server's Steam ID instead of its IP address, so the server works behind a router or a firewall without opening any port.

Turn it on with the `-p2p` launch option, or with `p2p = true` in the `[general]` section of `lemni.ini`. Once the server is logged on to Steam, the console shows the command players need:

```
------------------------ Steam P2P ------------------------
Run the following command in a client's console to connect:
         `connect p2p:90298587634253825`
-----------------------------------------------------------
```

- P2P needs Steam, so it does not work with `sv_lan 1`.
- Normal IP connections keep working at the same time.
- An anonymous login gives the server a new Steam ID at every start. Use `sv_setsteamaccount` with a game server token to keep the same `p2p:` address.
- `status` shows `address : p2p:<steam id>` and P2P players show `p2p:<steam id>` as their address.
- `p2p_enabled 0` refuses new P2P players. `p2p_force_reliable 1` sends every packet through the reliable P2P channel (it can help on a bad connection, at the cost of a little latency).

## Superadmins as host

On a dedicated server nobody is the listen server host, so `IsListenServerHost()` is always false and the host only options of the NPCs menu (Disable Thinking, Ignore Players, Keep Corpses, and so on) stay greyed out. This is the same on the stock server.

With `superadmin_host = true` in the `[gameplay]` section of `lemni.ini`, every superadmin counts as the host: `IsListenServerHost()` returns true for them on the server and on their game, and those menu options work for them. The changes they make are applied to the server, except protected settings such as `rcon_password` and `sv_password`. Other players are not affected. It is off by default, which keeps the stock behaviour. The `lemni_superadmin_host` console variable changes it while the server runs.

## Binary modules

Binary modules (`lua/bin/gmsv_<name>_win64.dll` on Windows, `lua/bin/gmsv_<name>_linux64.dll` on Linux) load with `require` as on the stock server. Lemni SRCDS provides the `lua_shared` and `tier0` functions these modules use, on both systems. 32-bit modules cannot load in the 64-bit server, so use the 64-bit builds of your modules (for example `gmsv_mysqloo_linux64.dll`, not `gmsv_mysqloo_linux.dll`).

On Linux, modules that look up `lua_shared.so` by path themselves (for example the wOS crypt module) find it too. If a binary module crashes the server, the console prints the module and the function that caused it.

## Steam authentication

Players are validated by Steam like on the stock server. A player whose Steam ticket is rejected, or whom Steam reports as banned, logged in elsewhere or no longer owning the game, is disconnected. A player is never kicked just because Steam is slow to answer.

Players are refused until the server is logged on to Steam, so nobody can join with a fake Steam ID during startup or while Steam is down. If Steam cannot be loaded at startup, the server retries every 60 seconds. Start the server with `-insecure` to let players in without a working Steam connection (tickets are still checked when Steam is available, VAC is off), or use `sv_lan 1` for a LAN server.

## Automatic updates

With `auto_update = true`, the server checks the CDN at startup and every `check_minutes`. A new version is downloaded in the background and installed the next time the server is empty (`restart_when_empty`) or on the next restart. Your `lemni.ini` is kept and new options are added to it.

Every release is signed. Before installing an update, the server checks its Ed25519 signature, which covers the version number and the SHA-256 hash of the package. An update that is not signed by Lemni SRCDS, or that was modified in any way, is refused.

## Console commands

Every Lemni command and setting below works in the server console, over rcon and in `cfg/server.cfg`. Every setting also has a key in `lemni.ini`, which is where it is configured; the console variable changes it live until the next restart. Options that change how the server behaves are off by default.

### Tools

| Command | Description |
| --- | --- |
| `check_backdoors` | Scans the whole server for backdoors and prints what it finds. See [Backdoor scan](#backdoor-scan). |
| `lemni_profile on` | Starts the Lua profiler. It times every hook, timer, entity Think and net receiver, and groups the time per addon. |
| `lemni_profile off` | Stops the profiler, prints the report and saves it to `garrysmod/data/lemni_profile.txt`. |
| `lemni_profile report` | Prints and saves the report without stopping. |
| `lemni_profile reset` | Clears the counters and keeps profiling. |
| `lemni_purge` | Frees memory that is no longer used without a restart: Lua garbage, data of removed entities, models and physics shapes that nothing uses anymore. Prints what was freed. |
| `lemni_stringtables` | Shows how full every string table is (model, sound and decal precache, network strings, downloads) with a warning when one is almost full. |
| `lemni_stringtables <table> [filter]` | Lists the entries of one table, for example `lemni_stringtables modelprecache weapons`. |

### Performance settings

| Variable | Default | Description |
| --- | --- | --- |
| `lemni_perf` | `0` | `1` prints a frame time breakdown per subsystem every 10 seconds. |
| `lemni_trim_memory` | `1` | Gives unused memory back to the system every 30 seconds. |
| `lemni_lua_gc_pause` | `200` | Lua garbage collector pause in percent (50 to 1000). Lower uses less memory and more CPU. Applied live. |
| `lemni_auto_purge` | `0` | Runs `lemni_purge` every N minutes. `0` turns it off. |
| `lemni_entity_streaming` | `0` | `1` stops sending entities that are farther than `lemni_entity_streaming_distance` from a player. Players, their vehicles and map brushes are always sent. Far entities go dormant on the client exactly like entities outside the PVS. |
| `lemni_entity_streaming_distance` | `6000` | Distance in units used by `lemni_entity_streaming` (minimum 256). |
| `lemni_entity_hibernation` | `0` | `1` slows down scripted entities that are far from every player: their Lua Think runs only every `lemni_entity_hibernation_interval` seconds. They keep their state and physics is not affected. With no player on the server, every scripted entity is far. |
| `lemni_entity_hibernation_distance` | `4000` | Distance in units from the nearest player used by `lemni_entity_hibernation`. |
| `lemni_entity_hibernation_interval` | `1` | Seconds between two Think calls of a hibernated entity. |
| `net_reliable_pipeline` | `8` | Reliable chunks in flight per stream (1 = stock behaviour). Makes joining and large downloads faster. |
| `net_reliable_burst` | `8` | Extra reliable packets per tick while a client has data waiting (0 = stock behaviour). |

### Security settings

| Variable | Default | Description |
| --- | --- | --- |
| `sv_lua_obfuscate` | `3` | Obfuscates clientside and shared Lua from addons and custom gamemodes before it is sent. `3`: locals renamed, every string literal, field name and table key moved into a per-file encrypted string table, numbers encoded, each file packed on one line and compiled under a scrambled name, so Lua dumpers such as glua-steal save unreadable files with no folder structure (client Lua errors are still shown with the real file names on the server). `2`: locals renamed. `1`: comments and whitespace removed. `0`: off. Files that cannot be transformed safely use the next level down. A client always has to receive the code it runs, so this makes dumped code unreadable rather than impossible to dump. |
| `anti_decompress_crash` | `1` | Protects `util.Decompress` against decompression bombs (the "decompress crash" where a client sends a tiny compressed net message that expands to gigabytes and crashes the server). Output is limited to 64 MB unless the addon asks for more, the decoder memory is limited and nothing is allocated from the size the data claims. `0` = stock behaviour. |
| `anti_esp` | `0` | `1` sends another player to a client only when that player is actually visible from the client's eyes. Visibility is tested in Rust against world brushes, terrain, closed doors and opaque props anyone placed (glass, fences and translucent props do not hide anyone). If any part of the player shows, even a hand, a foot or the weapon they hold, they are visible, at any distance. Movement is predicted so players do not pop in late when they come around a corner. Wallhacks and ESP cheats get nothing to draw for players behind walls. |
| `anti_bhop` | `0` | `1` stops bunny hopping from building speed: when a player jumps from the ground, their horizontal speed is capped to their current maximum speed. The same rule runs on the client, so movement stays smooth. Speed given by addons (slides, dashes) is not affected. |
| `backdoor_guard` | `1` | Watches strings that arrive from net messages and HTTP bodies. When one of them reaches `RunString`, `CompileString`, `RunStringEx`, `RunConsoleCommand` or `game.ConsoleCommand`, `1` prints a warning with the source (net message name and the player who sent it, or the URL) and the file and line of the call, and appends it to `garrysmod/data/lemni_backdoor_guard.txt`. `2` does the same and blocks the call. `0` = off. |

### Gameplay settings

| Variable | Default | Description |
| --- | --- | --- |
| `lemni_bot_wander` | `1` | Bots walk around on their own like stock bots (lemni.ini `bot_wander`). |
| `lemni_superadmin_host` | `0` | Superadmins count as the listen server host (lemni.ini `superadmin_host`). |

All stock srcds commands and console variables are available as usual.

### Backdoor scan

`check_backdoors` runs in the background (the server keeps running normally) and looks everywhere code can hide:

- every addon folder and `.gma` in `garrysmod/addons`
- downloaded workshop addons (`garrysmod/cache/workshop` and the Steam workshop cache)
- `garrysmod/lua`, `garrysmod/gamemodes`, `garrysmod/data`, `garrysmod/cfg`
- every content file: models, materials, sounds, maps, particles and resources, loose or inside `.gma`

It looks for:

- code downloaded from the internet and run (`http.Fetch` or `HTTP` with `RunString` or `CompileString`)
- code received from players and run (`net.Read*` with `RunString` or `CompileString`)
- decoded, decompressed or file based code that gets run
- known backdoor net messages and known backdoor panels
- access to `rcon_password` or `cfg/server.cfg`
- hard coded SteamIDs that get superadmin
- obfuscated code: escaped strings, long `string.char(...)` sequences and encoded `_G[...]` lookups, decoded to show what they hide
- Lua hidden in content files (a `.vtf`, `.mdl`, `.txt` and so on that contains Lua that runs strings) and `.lua` files hidden in content folders
- console commands taken from the network, `sv_allowcslua` changes, Discord webhooks and paste sites
- binary modules in `lua/bin`, listed so you can check that you trust each one
- names and code built at runtime to hide from scanners: `"Run" .. "String"`, `string.char`, `string.reverse`, `("..."):reverse()`, `string.format`, `table.concat`, escaped strings, number tables and `util.Base64Decode` / `util.Decompress` payloads are evaluated, and decoded payloads are scanned again as Lua
- globals reached through `_G[...]`, `getfenv()[...]` or `rawget(_G, ...)` with a built name
- data flow inside each file: values from `net.Read*`, `http.Fetch` / `http.Post` / `HTTP` callbacks (also named callback functions), `sql.Query` and `file.Read` followed through variables, aliases (`local R = RunString`), function return values, `pcall` and `xpcall` until they reach `RunString`, `CompileString`, `RunStringEx` or a console command
- `garrysmod/sv.db` and `garrysmod/cl.db`, where some backdoors store their code

The console shows a summary and the full report is saved to `garrysmod/data/lemni_backdoor_report.txt`. Findings are sorted as high (very likely malicious), medium (suspicious, review the code) and low (information). A finding is a pattern match, not proof: open the file and read the code before you delete anything. Matches inside Lua comments are ignored.

Lua is read with a real Lua and GLua tokenizer, so comments (`--`, `--[[ ]]`, `//`, `/* */`) and strings are told apart exactly: code placed after a `"--"` string or inside fake comment markers is still scanned.

### Runtime backdoor guard

A scanner only sees code that is on disk. Many backdoors download their real code when the server starts (a first stage fetches a second stage from a panel). `backdoor_guard` (`backdoor_guard = 1` in `lemni.ini`, on by default) watches this at runtime: every string that comes from a net message (`net.ReadString`, `net.ReadData`, also after `util.Decompress` or `util.Base64Decode`) or from an HTTP body (`http.Fetch`, `http.Post`, `HTTP`) is remembered. When such a string, or code containing it, reaches `RunString`, `CompileString`, `RunStringEx`, `RunConsoleCommand` or `game.ConsoleCommand`, the server prints:

```
[backdoor_guard] detected RunString with code from HTTP https://example.com/stage2.php at addons/someaddon/lua/autorun/server/init.lua:12: <first characters of the code>
```

For net messages it shows the message name and the player who sent it. Each warning is also appended to `garrysmod/data/lemni_backdoor_guard.txt`. With `backdoor_guard 2` the call is blocked as well (`RunString` and `CompileString` act as if the code failed to compile, console commands are not run). Some paid addons load their code over HTTP on purpose (DRM loaders): check the log for those before you switch to `2`. The guard costs nothing measurable and can be changed live.

## Running several servers on one machine

Give each server its own CPU cores with `cpu_cores`:

```ini
[performance]
cpu_cores = 2,3
```

The first core listed runs the main game thread, the others run the network and helper threads. Ranges work too: `cpu_cores = 4-7`.

## Building from source

### Windows

1. Install the [Rust toolchain](https://rustup.rs/) (stable, `x86_64-pc-windows-msvc`) and the Visual Studio Build Tools with the "Desktop development with C++" workload.
2. Open a terminal in the repository folder and build:

```sh
cargo build --profile dist -p lemni
```

3. The server is `target/dist/lemni.exe`. Copy it into your server folder as `srcds_win64.exe` (and `srcds.exe` if you use it).

If the LuaJIT build fails with a "command not found" error in PowerShell, clear the `NoDefaultCurrentDirectoryInExePath` environment variable for that terminal and build again.

### Linux

1. Install the build tools and the Rust toolchain:

```sh
sudo apt install build-essential pkg-config git curl
curl https://sh.rustup.rs -sSf | sh
```

2. Build in the repository folder:

```sh
cargo build --profile dist -p lemni
```

3. The server is `target/dist/lemni`. Copy it into your server folder as `lemni_srcds`, together with `dist/linux/srcds_run` and `dist/linux/srcds_run_x64`, and make them executable (`chmod +x lemni_srcds srcds_run srcds_run_x64`).

### Linux build from Windows

The published Linux package is cross compiled from Windows against glibc 2.17, so it runs on old and new distributions:

1. Install `zig` (for example `pip install ziglang`) and `cargo install cargo-zigbuild`.
2. Make sure a `make` is in the `PATH` (MSYS2 `C:/msys64/usr/bin` works).
3. Build:

```sh
rustup target add x86_64-unknown-linux-gnu
set LUAJIT_XCFLAGS=-DLUAJIT_UNWIND_EXTERNAL
cargo zigbuild --profile dist -p lemni --target x86_64-unknown-linux-gnu.2.17
```

### Release packages

`python dist/package.py release` builds both systems and writes `windows.zip`, `linux.zip` and `version.txt` (it does the Linux cross build above for you). Set `LEMNI_SIGNING_KEY` to a key file to sign the packages (`windows.zip.sig`, `linux.zip.sig`). The signing tool is in `tools/sign` (`lemni-sign keygen`, `lemni-sign sign`).

Some tests and examples need Garry's Mod game files. They read them from a relative `garrysmod` folder, or from the `GMOD_DIR` environment variable where supported.

## Project layout

| Path | Contents |
| --- | --- |
| `server/` | The server executable: networking, game loop, entities, players, vehicles, physics glue, configuration, updater. |
| `crates/gmod/` | Garry's Mod Lua runtime and API. |
| `crates/glua/` | GLua syntax translation and clientside Lua minifier. |
| `crates/physics/` | Physics world, vehicles, ragdolls and player shadows. |
| `crates/movement/` | Player movement, identical to the Source game movement. |
| `crates/proto/`, `crates/netchan/`, `crates/bitbuf/` | Source network protocol and net channel. |
| `crates/sendtable/`, `crates/stringtable/`, `crates/world/` | Networked entity state. |
| `crates/bsp/`, `crates/mdl/`, `crates/vfs/` | Maps, models and the game file system. |
| `crates/nav/`, `crates/ainet/` | Navigation meshes and AI node graphs. |
| `crates/steam/`, `crates/steamcontent/` | Steam server API and Workshop downloads. |
| `crates/a2s/`, `crates/cvar/`, `crates/soundscript/`, `crates/scene/`, `crates/tempent/` | Server queries, console variables, sounds, scenes, temporary entities. |
| `vendor/` | Patched copies of LuaJIT and mlua. |
| `data/` | Reference data used at build time. |
| `dist/` | Packaging scripts, Linux launch scripts, third-party licenses. |
| `tools/` | Development tools (test client, protocol proxy, test module). |
| `patch-notes/` | Release notes for every version. |

## License

Copyright (c) 2026 Oracle.

Lemni SRCDS is source-available under the [PolyForm Noncommercial License 1.0.0](LICENSE.md) with an additional permission:

- **Allowed:** running Lemni SRCDS for your own game servers and modifying it for that purpose, including servers that accept donations or sell ranks, items or perks.
- **Not allowed without written permission from Oracle:** game server hosting providers offering, preinstalling, bundling or reselling Lemni SRCDS to customers.

Third-party components keep their own licenses, see [dist/THIRD_PARTY_LICENSES.txt](dist/THIRD_PARTY_LICENSES.txt) and [NOTICE](NOTICE).

Garry's Mod is a trademark of Facepunch Studios. Lemni SRCDS is not affiliated with Facepunch Studios or Valve Corporation.
