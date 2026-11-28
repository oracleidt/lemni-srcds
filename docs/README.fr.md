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

### [performance]

| Option | Défaut | Description |
| --- | --- | --- |
| `perf_report` | `false` | Affiche le détail du temps par frame toutes les 10 secondes (comme `lemni_perf 1`). |
| `trim_memory` | `true` | Rend la mémoire inutilisée au système toutes les 30 secondes. |
| `lua_gc_pause` | `150` | Pause du ramasse-miettes Lua en pourcentage (50 à 1000). Plus bas utilise moins de mémoire et plus de CPU. |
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

[performance]
perf_report = false
trim_memory = true
lua_gc_pause = 150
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

## Modules binaires

Les modules binaires (`lua/bin/gmsv_<nom>_win64.dll` sous Windows, `lua/bin/gmsv_<nom>_linux64.dll` sous Linux) se chargent avec `require` comme sur le serveur d'origine. Lemni SRCDS fournit les fonctions `lua_shared` et `tier0` utilisées par ces modules, sur les deux systèmes. Les modules 32 bits ne peuvent pas se charger dans le serveur 64 bits.

## Authentification Steam

Les joueurs sont validés par Steam comme sur le serveur d'origine. Un joueur dont le ticket Steam est refusé, ou qui n'est pas validé dans les 60 secondes alors que Steam est connecté, est déconnecté.

Si Steam est injoignable au démarrage, le serveur réessaie toutes les 60 secondes et refuse les joueurs en attendant, pour que personne ne puisse se connecter avec un faux Steam ID. Lancez le serveur avec `-insecure` pour accepter les joueurs sans validation Steam, ou utilisez `sv_lan 1` pour un serveur LAN.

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

Prérequis :

- Une version stable récente de Rust (toolchain MSVC sous Windows).
- Pour compiler la version Linux depuis Windows : `cargo-zigbuild` et `zig` (le paquet Python `ziglang` fonctionne).

Compiler le serveur :

```sh
cargo build --release -p lemni
```

L'exécutable est `target/release/lemni` (`lemni.exe` sous Windows). Renommez-le en `srcds_win64.exe` sous Windows, ou utilisez-le comme `lemni_srcds` avec les scripts de `dist/linux` sous Linux.

Compiler les paquets de release (les zips Windows et Linux, comme publiés sur le CDN) :

```sh
python dist/package.py release
```

Définissez `LEMNI_SIGNING_KEY` vers un fichier de clé pour signer les paquets (`windows.zip.sig`, `linux.zip.sig`). L'outil de signature se trouve dans `tools/sign` (`lemni-sign keygen`, `lemni-sign sign`).

Certains tests et exemples ont besoin des fichiers du jeu Garry's Mod. Ils les lisent dans un dossier `garrysmod` relatif, ou via la variable d'environnement `GMOD_DIR` quand elle est prise en charge.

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
