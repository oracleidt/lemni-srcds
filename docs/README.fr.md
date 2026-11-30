<p align="center">
  <img src="https://raw.githubusercontent.com/oracleidt/cdn-lemni-srcds/main/logo.jpg" alt="Lemni SRCDS" width="320">
</p>

<h1 align="center">Lemni SRCDS</h1>

<p align="center">Un serveur dédié Garry's Mod haute performance, réécrit en Rust.</p>

<p align="center">
  <a href="https://lemnisrcds.com/">Site web</a> |
  <a href="https://discord.gg/8b3Skdhdtx">Discord</a> |
  <a href="https://github.com/oracleidt/cdn-lemni-srcds">Téléchargements (CDN)</a> |
  <a href="../patch-notes/">Notes de mise à jour</a> |
  <a href="../README.md">English</a> |
  <a href="README.ru.md">Русский</a>
</p>

---

## Sommaire

- [Qu'est-ce que Lemni SRCDS](#quest-ce-que-lemni-srcds)
- [Installation](#installation)
- [Lancer le serveur](#lancer-le-serveur)
- [Configuration : lemni.ini](#configuration--lemniini)
- [Connexion rapide](#connexion-rapide)
- [Véhicules fluides](#véhicules-fluides)
- [Anti-crash](#anti-crash)
- [Pair à pair (P2P)](#pair-à-pair-p2p)
- [Superadmins comme hôte](#superadmins-comme-hôte)
- [Modules binaires](#modules-binaires)
- [Authentification Steam](#authentification-steam)
- [Mises à jour automatiques](#mises-à-jour-automatiques)
- [Commandes console](#commandes-console)
- [Plusieurs serveurs sur une même machine](#plusieurs-serveurs-sur-une-même-machine)
- [Compiler depuis les sources](#compiler-depuis-les-sources)
- [Organisation du projet](#organisation-du-projet)
- [Licence](#licence)

## Qu'est-ce que Lemni SRCDS

Lemni SRCDS remplace l'exécutable du serveur dédié Garry's Mod (`srcds`). Les joueurs se connectent avec le client Garry's Mod normal, sans modification. Vos gamemodes, addons, maps, `server.cfg` et contenus Workshop continuent de fonctionner tels quels.

Ce que vous gagnez par rapport au serveur d'origine :

- Moins de CPU utilisé par joueur, pensé pour beaucoup de joueurs sur de petites machines.
- Une première connexion beaucoup plus rapide : le Lua côté client est envoyé en quelques paquets compressés au lieu de centaines de fichiers.
- Des déplacements et des véhicules plus fluides : les ticks partent à intervalle régulier et la physique des véhicules fait plusieurs pas par tick pendant la conduite.
- Des mises à jour automatiques intégrées.
- Un seul petit fichier de configuration, `lemni.ini`, pour tout ce qui est propre à Lemni.

Testé avec DarkRP, Sandbox, ULX et ULib.

## Installation

Il vous faut une installation fonctionnelle du serveur dédié Garry's Mod (via SteamCMD, app 4020). Lemni SRCDS ne remplace que les exécutables, tous les fichiers du jeu restent en place.

Lemni SRCDS est uniquement en 64 bits. Sous Linux, installez l'app 4020 depuis la branche `x86-64` (`app_update 4020 -beta x86-64`). Si le serveur a été installé depuis la branche 32 bits par défaut, Lemni SRCDS télécharge les bibliothèques Steam 64 bits nécessaires au premier démarrage, mais passer l'installation en `x86-64` reste recommandé.

1. Téléchargez la version pour votre système sur le [CDN](https://github.com/oracleidt/cdn-lemni-srcds) : `windows.zip` ou `linux.zip`.
2. Extrayez-la à la racine de votre serveur (le dossier qui contient `garrysmod`).
   - Windows : `srcds_win64.exe` et `srcds.exe` remplacent ceux d'origine.
   - Linux : `lemni_srcds`, `srcds_run` et `srcds_run_x64` remplacent les scripts d'origine.
3. Lancez le serveur comme avant. Un fichier `lemni.ini` est créé à côté de l'exécutable au premier démarrage.

Pour revenir au serveur d'origine, vérifiez les fichiers du jeu avec SteamCMD (`app_update 4020 validate`).

## Lancer le serveur

Lemni SRCDS accepte les options de lancement habituelles de srcds.

Windows :

```bat
srcds_win64.exe -console -game garrysmod -port 27015 +maxplayers 32 +gamemode darkrp +map gm_construct
```

Linux :

```sh
./srcds_run -game garrysmod -port 27015 +maxplayers 32 +gamemode darkrp +map gm_construct
```

`srcds_run` relance le serveur quand il s'arrête, comme le script d'origine. Ajoutez `-norestart` pour désactiver ce comportement. Les panels d'hébergement qui passent des options srcds supplémentaires (`-autoupdate`, `-debug`, `-pidfile` et similaires) sont pris en charge.

`server.cfg`, `autoexec.cfg`, `sv_password`, `rcon_password`, `host_workshop_collection`, `sv_downloadurl` et les autres variables console habituelles fonctionnent comme sur le serveur d'origine.

## Configuration : lemni.ini

`lemni.ini` se trouve à côté de l'exécutable du serveur. Redémarrez le serveur après l'avoir modifié. Les lignes qui commencent par `;` ou `#` sont des commentaires.

Quand une mise à jour ajoute de nouvelles options, elles sont ajoutées automatiquement à votre fichier existant avec leur valeur par défaut. Vos propres valeurs sont conservées.

Les options liées à une variable console ne changent que sa valeur par défaut : `server.cfg` et la console peuvent toujours la modifier.

### [general]

| Option | Défaut | Description |
| --- | --- | --- |
| `fast_join` | `true` | Envoie le Lua côté client en quelques paquets compressés au lieu de centaines de fichiers. Voir [Connexion rapide](#connexion-rapide). |
| `auto_restart` | `true` | Redémarre automatiquement le serveur quand il crashe. Voir [Anti-crash](#anti-crash). |
| `p2p` | `false` | Permet aux joueurs de rejoindre via le pair à pair de Steam, sans ouvrir de port. Identique à l'option de lancement `-p2p`. Voir [Pair à pair (P2P)](#pair-à-pair-p2p). |

### [updates]

| Option | Défaut | Description |
| --- | --- | --- |
| `auto_update` | `true` | Télécharge et installe automatiquement les nouvelles versions. |
| `check_minutes` | `30` | Fréquence de vérification des nouvelles versions pendant que le serveur tourne, en minutes. `0` vérifie uniquement au démarrage. |
| `restart_when_empty` | `true` | Redémarre sur la mise à jour téléchargée dès que le serveur est vide. |
| `url` | adresse du CDN | D'où sont téléchargés `version.txt` et les builds. |

### [console]

| Option | Défaut | Description |
| --- | --- | --- |
| `banner` | `true` | Affiche la bannière Lemni SRCDS au démarrage. |
| `colors` | `true` | Console en couleur. Désactivez-la si votre panel affiche des caractères bizarres. |
| `verbose` | `false` | Affiche les logs techniques détaillés (statistiques de performance, détails de chargement, étapes de connexion). Désactivé, la console ressemble à celle d'un serveur normal : avertissements, erreurs, sortie Lua, connexions et déconnexions. |
| `show_ip` | `false` | Affiche l'adresse IP des joueurs à leur connexion. |

### [gameplay]

| Option | Défaut | Description |
| --- | --- | --- |
| `smooth_vehicles` | `true` | Conduite plus fluide que celle d'origine. Voir [Véhicules fluides](#véhicules-fluides). `false` redonne la conduite Source d'origine. |
| `bot_wander` | `false` | Les bots ajoutés avec la commande `bot` se déplacent seuls et tournent devant les murs. `false` les laisse immobiles comme sur le serveur d'origine. |
| `superadmin_host` | `false` | Les superadmins comptent comme l'hôte du serveur. Voir [Superadmins comme hôte](#superadmins-comme-hôte). |

### [performance]

| Option | Défaut | Description |
| --- | --- | --- |
| `perf_report` | `false` | Affiche le détail du temps par frame toutes les 10 secondes (comme `lemni_perf 1`). |
| `trim_memory` | `true` | Rend la mémoire inutilisée au système toutes les 30 secondes. |
| `lua_gc_pause` | `200` | Pause du ramasse-miettes Lua en pourcentage (50 à 1000). Plus bas utilise moins de mémoire et plus de CPU. |
| `cpu_cores` | vide | Cœurs CPU réservés à ce serveur. Vide laisse le système décider. Voir [Plusieurs serveurs sur une même machine](#plusieurs-serveurs-sur-une-même-machine). |

### [security]

| Option | Défaut | Description |
| --- | --- | --- |
| `lua_obfuscate` | `0` | Obfuscation du Lua côté client. `0` désactivé, `1` retire les commentaires et les espaces, `2` renomme aussi les variables locales. |

### Exemple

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
bot_wander = false
superadmin_host = false

[performance]
perf_report = false
trim_memory = true
lua_gc_pause = 200
cpu_cores =

[security]
lua_obfuscate = 0
```

## Connexion rapide

Sur un serveur d'origine, un joueur qui rejoint un serveur DarkRP reçoit environ 670 fichiers Lua côté client un par un. Lemni SRCDS les envoie sous forme de paquets compressés.

- **Mode pack** (utilisé quand `sv_allowdownload` est activé et que `sv_downloadurl` est vide) : tout le Lua côté client est envoyé en deux paquets compressés via le téléchargement normal du jeu. Le client les garde dans `garrysmod/data/lemni/<id du serveur>/`, donc se reconnecter ne télécharge rien quand rien n'a changé. La liste de fichiers côté client tombe à environ 6 fichiers.
- **Mode bundle** (utilisé automatiquement quand `sv_downloadurl` est défini ou que les téléchargements sont désactivés) : le Lua côté client est regroupé en quelques bundles compressés envoyés par le canal Lua.

Le téléchargement en jeu sert aussi le contenu `resource.AddFile` quand aucun FastDL n'est configuré.

Mettez `fast_join = false` pour envoyer les fichiers comme le serveur d'origine.

## Véhicules fluides

Avec `smooth_vehicles = true` (par défaut), les véhicules gardent les vitesses et les scripts du jeu d'origine mais sont plus agréables à conduire :

- La direction s'applique progressivement en quelques centièmes de seconde au lieu d'être instantanée.
- L'angle de braquage diminue progressivement avec la vitesse, au lieu de sauter entre le braquage lent et le braquage rapide.
- L'accélérateur monte en un quart de seconde, les démarrages sont moins brusques.
- Une aide à la stabilité garde la voiture sur la trajectoire que vous dirigez à haute vitesse, dans la limite de l'adhérence des pneus, pour que les virages ne dépassent pas puis ne retombent pas.

Les scripts de véhicules, `Vehicle:SetVehicleParams`, `SetMaxThrottle`, `SetSteering` et les addons qui les utilisent continuent de fonctionner : le lissage s'applique par-dessus leurs valeurs.

Mettez `smooth_vehicles = false` pour la conduite exacte d'origine.

## Anti-crash

Avec `auto_restart = true` (par défaut), Lemni SRCDS fait tourner le serveur sous un petit superviseur. Si le serveur crashe ou s'arrête de façon inattendue, il est relancé après quelques secondes avec les mêmes options de lancement. Un arrêt volontaire (`quit`, `exit`, Ctrl+C ou le bouton stop de votre panel) l'arrête définitivement.

Si le serveur crashe juste après chaque démarrage (par exemple un addon cassé ou un port déjà utilisé), le délai entre deux tentatives augmente jusqu'à 60 secondes au lieu de redémarrer en boucle.

Mettez `auto_restart = false`, ou ajoutez `-norestart` aux options de lancement, pour le désactiver.

## Pair à pair (P2P)

Comme le serveur dédié d'origine, Lemni SRCDS peut accueillir les joueurs via le réseau pair à pair de Steam. Les joueurs se connectent alors au Steam ID du serveur au lieu de son adresse IP, donc le serveur fonctionne derrière une box ou un pare-feu sans ouvrir de port.

Activez-le avec l'option de lancement `-p2p`, ou avec `p2p = true` dans la section `[general]` de `lemni.ini`. Une fois le serveur connecté à Steam, la console affiche la commande à utiliser :

```
------------------------ Steam P2P ------------------------
Run the following command in a client's console to connect:
         `connect p2p:90298587634253825`
-----------------------------------------------------------
```

- Le P2P a besoin de Steam, il ne fonctionne donc pas avec `sv_lan 1`.
- Les connexions par IP continuent de fonctionner en même temps.
- Une connexion anonyme donne un nouveau Steam ID au serveur à chaque démarrage. Utilisez `sv_setsteamaccount` avec un jeton de serveur de jeu pour garder la même adresse `p2p:`.
- `status` affiche `address : p2p:<steam id>` et les joueurs P2P ont `p2p:<steam id>` comme adresse.
- `p2p_enabled 0` refuse les nouveaux joueurs P2P. `p2p_force_reliable 1` envoie chaque paquet par le canal P2P fiable (utile sur une mauvaise connexion, au prix d'un peu de latence).

## Superadmins comme hôte

Sur un serveur dédié personne n'est l'hôte, donc `IsListenServerHost()` renvoie toujours false et les options réservées à l'hôte du menu NPCs (Disable Thinking, Ignore Players, Keep Corpses, etc.) restent grisées. C'est pareil sur le serveur d'origine.

Avec `superadmin_host = true` dans la section `[gameplay]` de `lemni.ini`, chaque superadmin compte comme l'hôte : `IsListenServerHost()` renvoie true pour lui sur le serveur et dans son jeu, et ces options du menu fonctionnent pour lui. Ses changements sont appliqués au serveur, sauf les réglages protégés comme `rcon_password` et `sv_password`. Les autres joueurs ne sont pas concernés. C'est désactivé par défaut, ce qui garde le comportement d'origine. La variable console `lemni_superadmin_host` le change pendant que le serveur tourne.

## Modules binaires

Les modules binaires (`lua/bin/gmsv_<nom>_win64.dll` sous Windows, `lua/bin/gmsv_<nom>_linux64.dll` sous Linux) se chargent avec `require` comme sur le serveur d'origine. Lemni SRCDS fournit les fonctions `lua_shared` et `tier0` utilisées par ces modules, sur les deux systèmes. Les modules 32 bits ne peuvent pas se charger dans le serveur 64 bits, utilisez donc les versions 64 bits de vos modules (par exemple `gmsv_mysqloo_linux64.dll`, pas `gmsv_mysqloo_linux.dll`).

Sous Linux, les modules qui cherchent eux-mêmes `lua_shared.so` par son chemin (par exemple le module wOS crypt) le trouvent aussi. Si un module binaire fait crasher le serveur, la console affiche le module et la fonction responsables.

## Authentification Steam

Les joueurs sont validés par Steam comme sur le serveur d'origine. Un joueur dont le ticket Steam est refusé, ou que Steam signale comme banni, connecté ailleurs ou ne possédant plus le jeu, est déconnecté. Un joueur n'est jamais expulsé simplement parce que Steam tarde à répondre.

Les joueurs sont refusés tant que le serveur n'est pas connecté à Steam, pour que personne ne puisse entrer avec un faux Steam ID pendant le démarrage ou quand Steam est en panne. Si Steam ne peut pas être chargé au démarrage, le serveur réessaie toutes les 60 secondes. Lancez le serveur avec `-insecure` pour laisser entrer les joueurs sans connexion Steam fonctionnelle (les tickets restent vérifiés quand Steam est disponible, VAC est désactivé), ou utilisez `sv_lan 1` pour un serveur LAN.

## Mises à jour automatiques

Avec `auto_update = true`, le serveur vérifie le CDN au démarrage et toutes les `check_minutes`. Une nouvelle version est téléchargée en arrière-plan puis installée dès que le serveur est vide (`restart_when_empty`) ou au prochain redémarrage. Votre `lemni.ini` est conservé et les nouvelles options y sont ajoutées.

Chaque version est signée. Avant d'installer une mise à jour, le serveur vérifie sa signature Ed25519, qui couvre le numéro de version et l'empreinte SHA-256 du paquet. Une mise à jour qui n'est pas signée par Lemni SRCDS, ou qui a été modifiée, est refusée.

## Commandes console

| Commande | Description |
| --- | --- |
| `lemni_perf 1` | Affiche le détail du temps par frame, par sous-système, toutes les 10 secondes. `0` le désactive. |

Toutes les commandes et variables console de srcds sont disponibles comme d'habitude.

## Plusieurs serveurs sur une même machine

Donnez à chaque serveur ses propres cœurs CPU avec `cpu_cores` :

```ini
[performance]
cpu_cores = 2,3
```

Le premier cœur de la liste fait tourner le thread principal du jeu, les autres font tourner le réseau et les threads auxiliaires. Les plages fonctionnent aussi : `cpu_cores = 4-7`.

## Compiler depuis les sources

### Windows

1. Installez la [toolchain Rust](https://rustup.rs/) (stable, `x86_64-pc-windows-msvc`) et les Visual Studio Build Tools avec la charge de travail "Développement Desktop en C++".
2. Ouvrez un terminal dans le dossier du dépôt et compilez :

```sh
cargo build --profile dist -p lemni
```

3. Le serveur est `target/dist/lemni.exe`. Copiez-le dans le dossier de votre serveur sous le nom `srcds_win64.exe` (et `srcds.exe` si vous l'utilisez).

Si la compilation de LuaJIT échoue avec une erreur "commande introuvable" dans PowerShell, videz la variable d'environnement `NoDefaultCurrentDirectoryInExePath` pour ce terminal et relancez.

### Linux

1. Installez les outils de compilation et la toolchain Rust :

```sh
sudo apt install build-essential pkg-config git curl
curl https://sh.rustup.rs -sSf | sh
```

2. Compilez dans le dossier du dépôt :

```sh
cargo build --profile dist -p lemni
```

3. Le serveur est `target/dist/lemni`. Copiez-le dans le dossier de votre serveur sous le nom `lemni_srcds`, avec `dist/linux/srcds_run` et `dist/linux/srcds_run_x64`, et rendez-les exécutables (`chmod +x lemni_srcds srcds_run srcds_run_x64`).

### Compiler la version Linux depuis Windows

Le paquet Linux publié est compilé depuis Windows pour glibc 2.17, il fonctionne donc sur les anciennes comme sur les nouvelles distributions :

1. Installez `zig` (par exemple `pip install ziglang`) et `cargo install cargo-zigbuild`.
2. Vérifiez qu'un `make` est dans le `PATH` (MSYS2 `C:/msys64/usr/bin` convient).
3. Compilez :

```sh
rustup target add x86_64-unknown-linux-gnu
set LUAJIT_XCFLAGS=-DLUAJIT_UNWIND_EXTERNAL
cargo zigbuild --profile dist -p lemni --target x86_64-unknown-linux-gnu.2.17
```

### Paquets de version

`python dist/package.py release` compile les deux systèmes et produit `windows.zip`, `linux.zip` et `version.txt` (il fait la compilation Linux ci-dessus à votre place). Définissez `LEMNI_SIGNING_KEY` vers un fichier de clé pour signer les paquets (`windows.zip.sig`, `linux.zip.sig`). L'outil de signature se trouve dans `tools/sign` (`lemni-sign keygen`, `lemni-sign sign`).

Certains tests et exemples ont besoin des fichiers du jeu Garry's Mod. Ils les lisent depuis un dossier `garrysmod` relatif, ou depuis la variable d'environnement `GMOD_DIR` quand elle est prise en charge.

## Organisation du projet

| Chemin | Contenu |
| --- | --- |
| `server/` | L'exécutable du serveur : réseau, boucle de jeu, entités, joueurs, véhicules, liaison avec la physique, configuration, mises à jour. |
| `crates/gmod/` | Runtime Lua et API de Garry's Mod. |
| `crates/glua/` | Traduction de la syntaxe GLua et minifieur du Lua côté client. |
| `crates/physics/` | Monde physique, véhicules, ragdolls et ombres physiques des joueurs. |
| `crates/movement/` | Déplacement des joueurs, identique au game movement de Source. |
| `crates/proto/`, `crates/netchan/`, `crates/bitbuf/` | Protocole réseau Source et net channel. |
| `crates/sendtable/`, `crates/stringtable/`, `crates/world/` | État réseau des entités. |
| `crates/bsp/`, `crates/mdl/`, `crates/vfs/` | Maps, modèles et système de fichiers du jeu. |
| `crates/nav/`, `crates/ainet/` | Navmeshes et graphes de nœuds de l'IA. |
| `crates/steam/`, `crates/steamcontent/` | API serveur Steam et téléchargements Workshop. |
| `crates/a2s/`, `crates/cvar/`, `crates/soundscript/`, `crates/scene/`, `crates/tempent/` | Requêtes serveur, variables console, sons, scènes, entités temporaires. |
| `vendor/` | Copies modifiées de LuaJIT et mlua. |
| `data/` | Données de référence utilisées à la compilation. |
| `dist/` | Scripts de packaging, scripts de lancement Linux, licences tierces. |
| `tools/` | Outils de développement (client de test, proxy de protocole, module de test). |
| `patch-notes/` | Notes de chaque version. |

## Licence

Copyright (c) 2026 Oracle.

Lemni SRCDS est publié en source disponible sous la [PolyForm Noncommercial License 1.0.0](../LICENSE.md) avec une permission supplémentaire :

- **Autorisé :** faire tourner Lemni SRCDS pour vos propres serveurs de jeu et le modifier dans ce but, y compris pour des serveurs qui acceptent des dons ou vendent des grades, des objets ou des avantages.
- **Interdit sans autorisation écrite d'Oracle :** les hébergeurs de serveurs de jeu qui proposent, préinstallent, intègrent ou revendent Lemni SRCDS à leurs clients.

Les composants tiers gardent leurs propres licences, voir [dist/THIRD_PARTY_LICENSES.txt](../dist/THIRD_PARTY_LICENSES.txt) et [NOTICE](../NOTICE).

Garry's Mod est une marque de Facepunch Studios. Lemni SRCDS n'est affilié ni à Facepunch Studios ni à Valve Corporation.
