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
  <a href="../benchmark/">Benchmarks</a> |
  <a href="../README.md">English</a> |
  <a href="README.ru.md">Русский</a>
</p>

<p align="center"><b><a href="../benchmark/">Benchmarks</a> : avec 100 joueurs, Lemni utilise moins de la moitié d'un cœur CPU là où le serveur d'origine a besoin d'un cœur entier, environ un quart du CPU pour la physique, et moins de RAM dans la plupart des tests. Tous les tests face au serveur d'origine sont dans le dossier <a href="../benchmark/">benchmark</a>.</b></p>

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
- [Chat vocal acoustique](#chat-vocal-acoustique)
- [Étendre Lemni](#étendre-lemni)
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
| `workshop_auto_download` | `true` | Les joueurs téléchargent automatiquement les addons de `host_workshop_collection` montés par le serveur quand ils contiennent des modèles, matériaux, sons ou maps, plus besoin de fichier `resource.AddWorkshop`. Les addons uniquement Lua sont ignorés (`lemni_workshop_auto_download`). |
| `auto_restart` | `true` | Redémarre automatiquement le serveur quand il crashe. Voir [Anti-crash](#anti-crash). |
| `lua_loop_timeout` | `10` | Arrête le code Lua qui tourne ce nombre de secondes sans rendre la main (une boucle infinie) avec une erreur Lua normale qui donne le fichier et la ligne, au lieu de geler le serveur. `0` le désactive. Voir [Anti-crash](#anti-crash). |
| `crash_quarantine` | `true` | Retire un hook ou un timer qui a fait crasher ou geler le serveur, pour qu'il ne puisse plus le faire tomber. Voir [Anti-crash](#anti-crash). |
| `p2p` | `false` | Permet aux joueurs de rejoindre via le pair à pair de Steam, sans ouvrir de port. Identique à l'option de lancement `-p2p`. Voir [Pair à pair (P2P)](#pair-à-pair-p2p). |

### [updates]

| Option | Défaut | Description |
| --- | --- | --- |
| `auto_update` | `true` | Télécharge et installe automatiquement les nouvelles versions. |
| `check_minutes` | `30` | Fréquence de vérification des nouvelles versions pendant que le serveur tourne, en minutes. `0` vérifie uniquement au démarrage. |
| `restart_when_empty` | `true` | Redémarre sur la mise à jour téléchargée dès que le serveur est vide. |
| `url` | `https://github.com/oracleidt/cdn-lemni-srcds/raw/HEAD` | Adresse d'où `version.txt`, `windows.zip` et `linux.zip` sont téléchargés. |
| `url` | adresse du CDN | D'où sont téléchargés `version.txt` et les builds. |

### [console]

| Option | Défaut | Description |
| --- | --- | --- |
| `banner` | `true` | Affiche la bannière Lemni SRCDS au démarrage. |
| `colors` | `true` | Console en couleur. Désactivez-la si votre panel affiche des caractères bizarres. |
| `verbose` | `false` | Affiche les logs techniques détaillés (statistiques de performance, détails de chargement, étapes de connexion). Désactivé, la console ressemble à celle d'un serveur normal : avertissements, erreurs, sortie Lua, connexions et déconnexions. |
| `show_ip` | `false` | Affiche l'adresse IP des joueurs à leur connexion. |
| `clock` | `auto` | Horloge des horodatages de la console (heure locale du serveur) : `auto` suit les paramètres régionaux de la machine, `12` utilise une horloge 12 heures avec AM/PM, `24` une horloge 24 heures. |

### [gameplay]

| Option | Défaut | Description |
| --- | --- | --- |
| `smooth_vehicles` | `true` | Conduite plus fluide que celle d'origine. Voir [Véhicules fluides](#véhicules-fluides). `false` redonne la conduite Source d'origine. |
| `bot_wander` | `true` | Les bots ajoutés avec la commande `bot` se déplacent seuls et tournent devant les murs, comme sur le serveur d'origine. `false` les laisse immobiles. |
| `superadmin_host` | `false` | Les superadmins comptent comme l'hôte du serveur. Voir [Superadmins comme hôte](#superadmins-comme-hôte). |
| `acoustics` | `false` | Chat vocal acoustique : les murs, portes et bâtiments étouffent et baissent les voix (`lemni_acoustics`), voir [Chat vocal acoustique](#chat-vocal-acoustique). |
| `acoustics_range` | `2000` | Distance maximale en unités pour les calculs acoustiques de la voix (`lemni_acoustics_range`). |

### [performance]

| Option | Défaut | Description |
| --- | --- | --- |
| `perf_report` | `false` | Affiche le détail du temps par frame toutes les 10 secondes (`lemni_perf`). |
| `trim_memory` | `true` | Rend la mémoire inutilisée au système toutes les 30 secondes (`lemni_trim_memory`). |
| `lua_gc_pause` | `200` | Pause du ramasse miettes Lua en pourcentage, de 50 à 1000. Plus bas utilise moins de mémoire et plus de CPU (`lemni_lua_gc_pause`). |
| `auto_purge_minutes` | `0` | Libère les données en cache inutilisées toutes les N minutes comme `lemni_purge`. `0` = désactivé (`lemni_auto_purge`). |
| `entity_streaming` | `false` | N'envoie pas les entités plus loin que `entity_streaming_distance` d'un joueur (`lemni_entity_streaming`). |
| `entity_streaming_distance` | `6000` | Distance utilisée par `entity_streaming`. |
| `entity_hibernation` | `false` | Les entités scriptées lointaines exécutent leur Think Lua moins souvent (`lemni_entity_hibernation`). |
| `entity_hibernation_distance` | `4000` | Distance au joueur le plus proche utilisée par `entity_hibernation`. |
| `entity_hibernation_interval` | `1` | Secondes entre deux Think d'une entité en hibernation. |
| `cpu_cores` | vide | Cœurs CPU réservés à ce serveur. Vide laisse le système décider. Voir [Plusieurs serveurs sur une même machine](#plusieurs-serveurs-sur-une-même-machine). |

### [security]

| Option | Défaut | Description |
| --- | --- | --- |
| `anti_decompress_crash` | `true` | Protège `util.Decompress` contre les bombes de décompression (`anti_decompress_crash`). |
| `anti_esp` | `false` | N'envoie les autres joueurs à un client que s'ils sont visibles depuis ses yeux (`anti_esp`). |
| `anti_esp_bypass` | `superadmin` | Usergroups qui voient toujours tous les joueurs même avec `anti_esp`, pour que les outils staff (spectate, modes admin) continuent de marcher. Séparés par des virgules ; les groupes qui en héritent comptent aussi (`anti_esp_bypass`). |
| `anti_bhop` | `false` | Le bunny hop ne fait pas gagner de vitesse (`anti_bhop`). |
| `backdoor_guard` | `1` | Garde anti backdoor en temps réel : `0` désactivée, `1` journal, `2` journal et blocage (`backdoor_guard`), voir [Garde anti backdoor en temps réel](#garde-anti-backdoor-en-temps-réel). |
| `net_ratelimit` | `0` | Nombre maximal de net messages qu'un joueur peut envoyer par seconde, `0` = désactivé (`net_ratelimit`), voir [Limites de net messages](#limites-de-net-messages). |
| `net_ratelimit_bytes` | `0` | Nombre maximal d'octets de net messages qu'un joueur peut envoyer par seconde, `0` = désactivé (`net_ratelimit_bytes`). |
| `net_ratelimit_overrides` | vide | Limites par message, par joueur et par seconde, par exemple `DarkRP_spawnProp:5, ulx_cmd:10` (`net_ratelimit_overrides`). |
| `addon_permissions` | `0` | Permissions des addons pour HTTP et l'écriture de fichiers : `0` désactivé, `1` journal, `2` appliqué (`addon_permissions`), voir [Permissions des addons](#permissions-des-addons). |

`lemni.ini` est la configuration principale de Lemni SRCDS : chaque option ci dessus y est lue au démarrage et passe avant `cfg/server.cfg`. Chaque option a aussi une variable console, donc on peut la changer en direct dans la console ou en rcon ; un changement en direct reste jusqu'au prochain redémarrage, puis la valeur de `lemni.ini` revient. Les nouvelles options sont ajoutées automatiquement à votre `lemni.ini` avec leur valeur par défaut lors des mises à jour, vos valeurs ne sont jamais modifiées.

### Exemple

```ini
[general]
fast_join = true
workshop_auto_download = true
auto_restart = true
lua_loop_timeout = 10
crash_quarantine = true
p2p = false

[updates]
auto_update = true
check_minutes = 30
restart_when_empty = true
url = https://github.com/oracleidt/cdn-lemni-srcds/raw/HEAD

[console]
banner = true
colors = true
verbose = false
show_ip = false
clock = auto

[gameplay]
smooth_vehicles = true
bot_wander = true
superadmin_host = false
acoustics = false
acoustics_range = 2000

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
anti_decompress_crash = true
anti_esp = false
anti_esp_bypass = superadmin
anti_bhop = false
backdoor_guard = 1
net_ratelimit = 0
net_ratelimit_bytes = 0
net_ratelimit_overrides =
addon_permissions = 0
```

## Connexion rapide

Sur un serveur d'origine, un joueur qui rejoint un serveur DarkRP reçoit environ 670 fichiers Lua côté client un par un. Lemni SRCDS les envoie sous forme de paquets compressés.

- **Mode pack** (utilisé quand `sv_allowdownload` est activé et que `sv_downloadurl` est vide) : tout le Lua côté client est envoyé en deux paquets compressés via le téléchargement normal du jeu. Le client les garde dans `garrysmod/data/lemni/<id du serveur>/`, donc se reconnecter ne télécharge rien quand rien n'a changé. La liste de fichiers côté client tombe à environ 6 fichiers.
- **Mode bundle** (utilisé automatiquement quand `sv_downloadurl` est défini ou que les téléchargements sont désactivés) : le Lua côté client est regroupé en quelques bundles compressés envoyés par le canal Lua.

Le téléchargement en jeu sert aussi le contenu `resource.AddFile` quand aucun FastDL n'est configuré.

Mettez `fast_join = false` pour envoyer les fichiers comme le serveur d'origine.

## Véhicules fluides

Avec `smooth_vehicles = true` (par défaut), les véhicules gardent les vitesses et les scripts du jeu d'origine mais sont plus agréables à conduire :

- La direction est plus réactive que celle d'origine, et l'angle de braquage diminue progressivement avec la vitesse.
- Les pneus accrochent davantage et perdent l'adhérence progressivement quand ils commencent à glisser, au lieu de décrocher d'un coup.
- Un contrôle de stabilité empêche les têtes-à-queue sans limiter le virage : le virage vient des pneus, la voiture s'inscrit naturellement dans les courbes.
- Les glissades au frein à main se rattrapent facilement, et la voiture reste droite quand vous ne tournez pas.
- L'accélérateur monte en un quart de seconde, les démarrages sont moins brusques.

Les scripts de véhicules, `Vehicle:SetVehicleParams`, `SetMaxThrottle`, `SetSteering` et les addons qui les utilisent continuent de fonctionner : le lissage s'applique par-dessus leurs valeurs.

Mettez `smooth_vehicles = false` pour la conduite exacte d'origine.

## Anti-crash

Avec `auto_restart = true` (par défaut), Lemni SRCDS fait tourner le serveur sous un petit superviseur. Si le serveur crashe ou s'arrête de façon inattendue, il est relancé après quelques secondes avec les mêmes options de lancement. Un arrêt volontaire (`quit`, `exit`, Ctrl+C ou le bouton stop de votre panel) l'arrête définitivement.

Si le serveur crashe juste après chaque démarrage (par exemple un addon cassé ou un port déjà utilisé), le délai entre deux tentatives augmente jusqu'à 60 secondes au lieu de redémarrer en boucle.

Mettez `auto_restart = false`, ou ajoutez `-norestart` aux options de lancement, pour le désactiver.

Quand le serveur crashe, la console (et `lemni_crash.log`) affiche le fichier et la ligne Lua qui tournaient, par exemple `addons/monaddon/lua/autorun/server/sv_props.lua:128`, pour savoir quel addon regarder.

Les boucles infinies ne peuvent plus geler le serveur : le code Lua qui tourne `lua_loop_timeout` secondes (10 par défaut) sans que le serveur termine une frame est arrêté avec une erreur Lua normale qui donne le fichier et la ligne, et le serveur continue de tourner. Cela marche aussi dans les boucles compilées par LuaJIT.

Avec `crash_quarantine = true` (par défaut), le hook ou le timer qui a fait crasher ou geler le serveur est retiré après la reprise (tout de suite pour un gel, après le redémarrage pour un crash) et une ligne dans la console le nomme. Ceux qui ont été retirés sont listés dans `garrysmod/data/lemni_quarantine.txt` : supprimez une ligne pour autoriser de nouveau ce hook ou ce timer, par exemple après une mise à jour de l'addon.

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

Toutes les commandes et options Lemni ci dessous marchent dans la console du serveur, en rcon et dans `cfg/server.cfg`. Chaque option a aussi une clé dans `lemni.ini`, c'est là qu'elle se configure ; la variable console la change en direct jusqu'au prochain redémarrage. Les options qui changent le comportement du serveur sont désactivées par défaut.

### Outils

| Commande | Description |
| --- | --- |
| `check_backdoors` | Analyse tout le serveur à la recherche de backdoors et affiche ce qu'il trouve. Voir [Détection de backdoors](#détection-de-backdoors). |
| `lemni_profile on` | Démarre le profileur Lua. Il mesure chaque hook, timer, Think d'entité et réception net, et regroupe le temps par addon. |
| `lemni_profile off` | Arrête le profileur, affiche le rapport et l'enregistre dans `garrysmod/data/lemni_profile.txt`. |
| `lemni_profile report` | Affiche et enregistre le rapport sans arrêter. |
| `lemni_profile reset` | Remet les compteurs à zéro et continue. |
| `lemni_purge` | Libère la mémoire qui ne sert plus sans redémarrer : déchets Lua, données des entités supprimées, modèles et formes physiques que plus rien n'utilise. Affiche ce qui a été libéré. |
| `lemni_stringtables` | Montre le remplissage de chaque string table (précache des modèles, sons et décals, network strings, téléchargements) avec un avertissement quand une table est presque pleine. |
| `lemni_stringtables <table> [filtre]` | Liste les entrées d'une table, par exemple `lemni_stringtables modelprecache weapons`. |
| `lemni -v` | Affiche la version et le build de Lemni SRCDS. |
| `lemni help` | Liste toutes les commandes et options Lemni avec leur valeur actuelle. |
| `tps` | Affiche le vrai nombre de ticks par seconde sur les 1, 10 et 60 dernières secondes, le temps moyen et le pire temps d'un tick sur 10 secondes, et l'utilisation CPU du serveur. |
| `lemni website` | Affiche le site de Lemni SRCDS. |
| `lemni_netprofile on` / `off` / `report` / `reset` | Profileur réseau : bande passante par net message (avec l'addon et le fichier et la ligne qui l'envoie ou le reçoit), par addon et par joueur, `SendLua` et usermessages, plus tout le trafic par joueur (snapshots, sons, voix, fichiers). `off` affiche le rapport et l'enregistre dans `garrysmod/data/lemni_netprofile.txt`. Rien n'est mesuré quand il est arrêté. |
| `lemni_leakprofile on [secondes]` / `off` / `report` / `reset` | Profileur de fuites : échantillonne les entités vivantes par addon créateur, les hooks, timers nommés, net receivers, tables globales et la mémoire Lua toutes les N secondes (30 par défaut) et signale ce qui ne fait que grossir, dans `garrysmod/data/lemni_leakprofile.txt`. Laissez-le tourner une heure ou plus avec des joueurs. |
| `lemni_acoustics_test` | Affiche la perte acoustique en dB et le volume de voix obtenu entre chaque paire de joueurs à portée, et qui est à l'intérieur. |

### Réglages de performance

| Variable | Défaut | Description |
| --- | --- | --- |
| `lemni_perf` | `0` | `1` affiche le détail du temps par frame, par sous-système, toutes les 10 secondes. |
| `lemni_trim_memory` | `1` | Rend la mémoire inutilisée au système toutes les 30 secondes. |
| `lemni_lua_gc_pause` | `200` | Pause du ramasse miettes Lua en pourcentage (50 à 1000). Plus bas utilise moins de mémoire et plus de CPU. Appliqué en direct. |
| `lemni_auto_purge` | `0` | Lance `lemni_purge` toutes les N minutes. `0` le désactive. |
| `lemni_entity_streaming` | `0` | `1` arrête d'envoyer les entités plus loin que `lemni_entity_streaming_distance` d'un joueur. Les joueurs, leurs véhicules et les brushes de la map sont toujours envoyés. Les entités lointaines deviennent dormantes côté client, exactement comme les entités hors du PVS. |
| `lemni_entity_streaming_distance` | `6000` | Distance en unités utilisée par `lemni_entity_streaming` (minimum 256). |
| `lemni_entity_hibernation` | `0` | `1` ralentit les entités scriptées loin de tous les joueurs : leur Think Lua ne tourne que toutes les `lemni_entity_hibernation_interval` secondes. Elles gardent leur état et la physique n'est pas touchée. Sans joueur sur le serveur, toutes les entités scriptées sont loin. |
| `lemni_entity_hibernation_distance` | `4000` | Distance en unités au joueur le plus proche utilisée par `lemni_entity_hibernation`. |
| `lemni_entity_hibernation_interval` | `1` | Secondes entre deux Think d'une entité en hibernation. |
| `net_reliable_pipeline` | `8` | Morceaux fiables en vol par flux (1 = comportement stock). Accélère la connexion et les gros téléchargements. |
| `net_reliable_burst` | `8` | Paquets fiables en plus par tick quand un client a des données en attente (0 = comportement stock). |

### Réglages de sécurité

| Variable | Défaut | Description |
| --- | --- | --- |
| `anti_decompress_crash` | `1` | Protège `util.Decompress` contre les bombes de décompression (le "decompress crash" où un client envoie un petit net message compressé qui se décompresse en plusieurs gigaoctets et fait crasher le serveur). La sortie est limitée à 64 Mo sauf si l'addon demande plus, la mémoire du décodeur est limitée et rien n'est alloué d'après la taille annoncée par les données. `0` = comportement stock. |
| `anti_esp` | `0` | `1` n'envoie un autre joueur à un client que si ce joueur est vraiment visible depuis ses yeux. La visibilité est testée en Rust contre les brushes de la map, le terrain, les portes fermées et les props opaques posés par n'importe qui (vitres, grillages et props transparents ne cachent personne). Si une partie du joueur dépasse, même une main, un pied ou l'arme qu'il tient, il est visible, à n'importe quelle distance. Les mouvements sont anticipés pour que les joueurs n'apparaissent pas en retard au coin d'un mur. Les wallhacks et ESP n'ont rien à afficher pour les joueurs derrière les murs. |
| `anti_esp_bypass` | `superadmin` | Usergroups qui voient toujours tous les joueurs même avec `anti_esp` (séparés par des virgules, les groupes hérités comptent). |
| `lemni_workshop_auto_download` | `1` | Envoie automatiquement aux joueurs les addons workshop montés qui ont du contenu (appliqué au prochain chargement de map). |
| `anti_bhop` | `0` | `1` empêche le bunny hop de faire gagner de la vitesse : quand un joueur saute depuis le sol, sa vitesse horizontale est limitée à sa vitesse maximale actuelle. La même règle tourne côté client, donc le mouvement reste fluide. La vitesse donnée par les addons (glissades, dash) n'est pas touchée. |
| `backdoor_guard` | `1` | Surveille les chaînes qui arrivent par net message et par réponse HTTP. Quand l'une d'elles atteint `RunString`, `CompileString`, `RunStringEx`, `RunConsoleCommand` ou `game.ConsoleCommand`, `1` affiche un avertissement avec la source (nom du net message et joueur qui l'a envoyé, ou l'URL) et le fichier et la ligne de l'appel, et l'ajoute à `garrysmod/data/lemni_backdoor_guard.txt`. `2` fait la même chose et bloque l'appel. `0` = désactivée. |
| `net_ratelimit` | `0` | Nombre maximal de net messages qu'un joueur peut envoyer par seconde. Les messages en trop sont ignorés avant tout receiver Lua et la console nomme le joueur (une fois toutes les 5 secondes par joueur). `0` = désactivé. |
| `net_ratelimit_bytes` | `0` | Nombre maximal d'octets de net messages qu'un joueur peut envoyer par seconde. `0` = désactivé. |
| `net_ratelimit_overrides` | vide | Limites par message, par joueur et par seconde, par exemple `DarkRP_spawnProp:5, ulx_cmd:10`. Utilisé même quand `net_ratelimit` vaut `0` ; un message listé ici n'utilise que sa propre limite. |
| `addon_permissions` | `0` | `1` enregistre chaque requête web et écriture de fichier de chaque addon dans `garrysmod/data/lemni_permissions_log.txt`, avec une ligne prête à copier dans la liste d'autorisation. `2` bloque ce que `cfg/lemni_permissions.txt` n'autorise pas. `0` = désactivé. |

### Réglages de jeu

| Variable | Défaut | Description |
| --- | --- | --- |
| `lemni_bot_wander` | `1` | Les bots se promènent seuls comme les bots stock (lemni.ini `bot_wander`). |
| `lemni_superadmin_host` | `0` | Les superadmins comptent comme l'hôte du listen server (lemni.ini `superadmin_host`). |
| `lemni_acoustics` | `0` | `1` active le chat vocal acoustique. Voir [Chat vocal acoustique](#chat-vocal-acoustique). |
| `lemni_acoustics_range` | `2000` | Distance maximale en unités pour les calculs acoustiques de la voix. |

Toutes les commandes et variables console de srcds sont disponibles comme d'habitude.

### Détection de backdoors

`check_backdoors` tourne en arrière plan (le serveur continue normalement) et cherche partout où du code peut se cacher :

- chaque dossier d'addon et chaque `.gma` de `garrysmod/addons`
- les addons workshop téléchargés (`garrysmod/cache/workshop` et le cache workshop de Steam)
- `garrysmod/lua`, `garrysmod/gamemodes`, `garrysmod/data`, `garrysmod/cfg`
- tous les fichiers de contenu : modèles, matériaux, sons, maps, particules et ressources, en vrac ou dans des `.gma`

Il cherche :

- du code téléchargé depuis internet puis exécuté (`http.Fetch` ou `HTTP` avec `RunString` ou `CompileString`)
- du code reçu des joueurs puis exécuté (`net.Read*` avec `RunString` ou `CompileString`)
- du code décodé, décompressé ou lu depuis un fichier puis exécuté
- les net messages de backdoors connues et les panels de backdoors connus
- l'accès à `rcon_password` ou à `cfg/server.cfg`
- des SteamID écrits en dur qui reçoivent superadmin
- du code obfusqué : chaînes échappées, longues suites `string.char(...)` et accès `_G[...]` encodés, décodés pour montrer ce qu'ils cachent
- du Lua caché dans des fichiers de contenu (un `.vtf`, `.mdl`, `.txt` etc. qui contient du Lua qui exécute des chaînes) et des fichiers `.lua` cachés dans les dossiers de contenu
- des commandes console venant du réseau, des changements de `sv_allowcslua`, des webhooks Discord et des sites de paste
- les modules binaires de `lua/bin`, listés pour que vous vérifiiez que chacun est de confiance
- les noms et le code construits à l'exécution pour échapper aux scanners : `"Run" .. "String"`, `string.char`, `string.reverse`, `("..."):reverse()`, `string.format`, `table.concat`, chaînes échappées, tables de nombres et contenus `util.Base64Decode` / `util.Decompress` sont évalués, et le code décodé est analysé à nouveau comme du Lua
- les globales atteintes via `_G[...]`, `getfenv()[...]` ou `rawget(_G, ...)` avec un nom construit
- le flux de données dans chaque fichier : les valeurs de `net.Read*`, des callbacks `http.Fetch` / `http.Post` / `HTTP` (y compris les fonctions callback nommées), de `sql.Query` et de `file.Read` sont suivies à travers les variables, les alias (`local R = RunString`), les valeurs de retour des fonctions, `pcall` et `xpcall` jusqu'à `RunString`, `CompileString`, `RunStringEx` ou une commande console
- `garrysmod/sv.db` et `garrysmod/cl.db`, où certaines backdoors stockent leur code

La console affiche un résumé et le rapport complet est enregistré dans `garrysmod/data/lemni_backdoor_report.txt`. Les résultats sont classés en high (très probablement malveillant), medium (suspect, à relire) et low (information). Un résultat est une correspondance de motif, pas une preuve : ouvrez le fichier et lisez le code avant de supprimer quoi que ce soit. Les correspondances dans les commentaires Lua sont ignorées.

Le Lua est lu avec un vrai tokenizer Lua et GLua, donc les commentaires (`--`, `--[[ ]]`, `//`, `/* */`) et les chaînes sont distingués exactement : du code placé après une chaîne `"--"` ou dans de faux marqueurs de commentaire est quand même analysé.

### Garde anti backdoor en temps réel

Un scanner ne voit que le code présent sur le disque. Beaucoup de backdoors téléchargent leur vrai code au démarrage du serveur (une première étape récupère une deuxième étape depuis un panel). `backdoor_guard` (`backdoor_guard = 1` dans `lemni.ini`, activé par défaut) surveille cela en temps réel : chaque chaîne qui vient d'un net message (`net.ReadString`, `net.ReadData`, aussi après `util.Decompress` ou `util.Base64Decode`) ou d'une réponse HTTP (`http.Fetch`, `http.Post`, `HTTP`) est mémorisée. Quand une telle chaîne, ou du code qui la contient, atteint `RunString`, `CompileString`, `RunStringEx`, `RunConsoleCommand` ou `game.ConsoleCommand`, le serveur affiche :

```
[backdoor_guard] detected RunString with code from HTTP https://example.com/stage2.php at addons/someaddon/lua/autorun/server/init.lua:12: <premiers caractères du code>
```

Pour les net messages il affiche le nom du message et le joueur qui l'a envoyé. Chaque avertissement est aussi ajouté à `garrysmod/data/lemni_backdoor_guard.txt`. Avec `backdoor_guard 2` l'appel est en plus bloqué (`RunString` et `CompileString` font comme si le code ne compilait pas, les commandes console ne sont pas exécutées). Certains addons payants chargent leur code par HTTP volontairement (loaders DRM) : vérifiez le journal avant de passer à `2`. La garde ne coûte rien de mesurable et peut être changée en direct.

### Limites de net messages

Un client peut inonder un serveur de net messages, pour le faire planter ou pour abuser d'un addon qui fait beaucoup de travail par message. `net_ratelimit` limite le nombre de net messages que chaque joueur peut envoyer par seconde et `net_ratelimit_bytes` le nombre d'octets. La vérification se fait en Rust à l'arrivée du message, avant les callbacks `net.Receive`, donc un message ignoré ne coûte presque rien. Un message peut avoir sa propre limite avec `net_ratelimit_overrides`, même si les limites globales sont désactivées :

```ini
[security]
net_ratelimit = 200
net_ratelimit_bytes = 65536
net_ratelimit_overrides = DarkRP_spawnProp:5, ulx_cmd:10
```

Quand un joueur dépasse, la console affiche le joueur, le message et combien ont été ignorés. Les trois options sont désactivées par défaut.

### Permissions des addons

`addon_permissions` contrôle quels addons peuvent faire des requêtes web (`http.Fetch`, `http.Post`, `HTTP`) et écrire ou supprimer des fichiers (`file.Write`, `file.Append`, `file.Delete`, `file.Rename`, `file.CreateDir` et `file.Open` en écriture). Chaque appel est attribué à l'addon dont le code l'a fait, addons en dossier comme addons workshop `.gma`. Les fichiers Lua isolés, les gamemodes et le jeu de base sont toujours autorisés.

1. Mettez `addon_permissions = 1` et jouez normalement un moment. Chaque accès est écrit une fois dans `garrysmod/data/lemni_permissions_log.txt` avec une ligne suggérée.
2. Copiez les lignes que vous acceptez dans `garrysmod/cfg/lemni_permissions.txt`.
3. Mettez `addon_permissions = 2`. Tout le reste est bloqué : les requêtes web échouent avec l'erreur `blocked by addon_permissions` et les écritures de fichiers ne renvoient rien.

```
; <addon> http=<hôtes> file=<write|none>
; hôtes séparés par des virgules, * autorise tous les hôtes, .exemple.com autorise exemple.com et ses sous-domaines
lvs_base http=raw.githubusercontent.com
darkrpmodification http=none file=write
monaddon http=api.exemple.com,.steampowered.com file=write
* http=none file=none
```

La ligne `*` s'applique aux addons qui n'ont pas leur propre ligne. Le fichier est rechargé automatiquement quand il change.

## Chat vocal acoustique

Avec `acoustics = true` (dans `[gameplay]`, ou `lemni_acoustics 1`), le chat vocal suit la map. Pour chaque joueur qui parle et chaque auditeur à portée, Lemni trace plusieurs chemins entre leurs têtes en Rust, cinq fois par seconde :

- les murs baissent et étouffent la voix selon leur vraie épaisseur,
- les portes fermées et autres entités brush étouffent moins que les murs, les fenêtres et le verre très peu,
- le terrain et les gros props entre les joueurs comptent aussi,
- être dans un bâtiment pendant que l'autre joueur est dehors ajoute l'enveloppe du bâtiment.

Le résultat est appliqué au son de la voix lui-même sur le serveur : Lemni décode une fois la voix de chaque joueur, la filtre (moins d'aigus, volume plus bas) à l'un des cinq niveaux pour les auditeurs concernés, la réencode et envoie à chaque auditeur sa version. Les clients n'ont besoin de rien et aucun Lua ne tourne. Les joueurs derrière des murs très épais ne reçoivent pas la voix du tout, ce qui économise aussi de la bande passante. Le travail tourne sur son propre thread en 16 et 8 kHz avec un réglage d'encodeur rapide, environ 0,2 à 0,3 % d'un cœur par joueur qui parle. `lemni_acoustics_test` affiche les valeurs actuelles entre tous les joueurs.

Les addons peuvent lire le résultat avec `ply:GetAcousticVolume(talker)` et `ply:IsIndoors()`, le remplacer avec `lemni.SetVoiceLevel` et traiter le son de la voix depuis un module binaire, voir [Étendre Lemni](#étendre-lemni).

## Étendre Lemni

Lemni SRCDS peut être étendu sans modifier son code source, en Lua avec la bibliothèque `lemni` et depuis des modules binaires avec l'API native Lemni. Les deux n'existent que sur le serveur, rien n'est envoyé aux clients, et aucune ne donne accès aux mots de passe ni à quoi que ce soit hors du processus du serveur.

### API Lua

| Fonction | Description |
| --- | --- |
| `lemni.Version()` | Version de Lemni SRCDS, par exemple `"1.1.2"`. |
| `lemni.Website()` | `"https://lemnisrcds.com"`. |
| `lemni.Info()` | Table avec `version`, `map`, `tick`, `tickrate`, `curtime`, `uptime`, `players`, `maxplayers`, `entities` et `lua_memory_kb`. |
| `lemni.Traffic(ply)` | Table avec `out_bytes`, `out_packets`, `in_bytes` et `in_packets` : tout ce qui a été envoyé à ce joueur et reçu de lui depuis sa connexion. |
| `lemni.SetStreaming(ent, distance)` | Distance de streaming d'une entité : une distance en unités ne l'envoie qu'aux joueurs aussi proches (fonctionne même si `lemni_entity_streaming` est désactivé), `-1` l'envoie toujours, `0` revient au réglage du serveur. |
| `lemni.SetHibernation(ent, mode)` | `1` n'hiberne jamais cette entité, `2` fait toujours tourner son Think à l'intervalle d'hibernation, `0` revient au réglage du serveur. |
| `lemni.GetHibernation(ent)` | Mode actuel de l'entité (0, 1 ou 2). |
| `lemni.SetClassHibernation(class, mode)` | Comme `SetHibernation` pour toutes les entités d'une classe, par exemple `lemni.SetClassHibernation("npc_vj_zombie", 2)`. |
| `lemni.SetVoiceLevel(listener, talker, level)` | Force comment `listener` entend `talker` : `0` clair, `1` à `5` de plus en plus étouffé, `6` pas envoyé du tout, `nil` retire le forçage. Fonctionne avec ou sans `acoustics`. |
| `lemni.GetVoiceLevel(listener, talker)` | Niveau actuel (forçage ou résultat acoustique). |
| `lemni.AcousticLoss(a, b)` | Perte acoustique en dB entre deux positions, joueurs ou entités. |
| `lemni.IsIndoors(ply)` | `true` quand le joueur est dans un bâtiment (acoustique activée). |
| `lemni.GetSetting(name)` / `lemni.SetSetting(name, value)` / `lemni.Settings()` | Lit et change les options Lemni (`backdoor_guard`, `anti_esp`, `net_ratelimit`, `lemni_acoustics` et les autres variables Lemni). Les variables stock et les mots de passe sont refusés. |
| `lemni.SetNetLimit(name, limit)` | Ajoute, change ou retire (`nil`) la limite d'un net message dans `net_ratelimit_overrides`. Appliqué au tick suivant. |
| `lemni.ScanBackdoors()` | Lance `check_backdoors`. |
| `lemni.Profile(kind, action)` | Lance un profileur : `kind` vaut `"lua"`, `"net"` ou `"leak"`, `action` vaut `"on"`, `"off"`, `"report"` ou `"reset"`. |

```lua
hook.Add("PlayerSay", "radio", function(ply, text)
    if text == "/radio" then
        for _, other in ipairs(player.GetHumans()) do
            if other ~= ply then lemni.SetVoiceLevel(other, ply, 0) end
        end
    end
end)
```

### API native pour les modules binaires

Un module binaire (`gmsv_<nom>_win64.dll` ou `gmsv_<nom>_linux64.dll`) qui exporte `lemni_open` reçoit la table de l'API Lemni à son chargement, avant `gmod13_open`. Le même module fonctionne toujours sur un serveur stock, où `lemni_open` n'est simplement jamais appelé. Incluez [`sdk/lemni_api.h`](../sdk/lemni_api.h) :

```c
#include "lemni_api.h"

static const LemniApi *L;
static unsigned long long ticks;

static void on_tick(void *user) { ticks++; }

static void on_status(int argc, const char *const *argv, void *user) {
    LemniServerInfo info;
    char text[128];
    if (L->server_info(&info) == LEMNI_OK) {
        snprintf(text, sizeof text, "tick %llu, %d/%d joueurs, %d entités\n", info.tick, info.players, info.max_players, info.entities);
        L->print(text);
    }
}

static void on_voice(int talker, float *pcm, int samples, int rate, void *user) {
    for (int i = 0; i < samples; i++) pcm[i] *= 0.8f;
}

LEMNI_EXPORT int lemni_open(const LemniApi *api) {
    if (api->version < LEMNI_API_VERSION || api->size < sizeof(LemniApi)) return -1;
    L = api;
    L->register_tick(on_tick, 0);
    L->register_command("monmodule_status", "Affiche l'état du serveur", on_status, 0);
    L->voice_set_hook(on_voice, 0);
    return 0;
}
```

| Fonction | Description |
| --- | --- |
| `version_string()` | Version de Lemni SRCDS. |
| `print(text)` | Écrit dans la console du serveur. |
| `server_info(out)` | Tick, curtime, intervalle de tick, nombre de joueurs et d'entités. |
| `cvar_get(name, buf, len)` / `cvar_set(name, value)` | Lit et change des variables console. `rcon_password`, `sv_password` et le token du compte Steam sont refusés avec `LEMNI_ERR_DENIED`. |
| `ent_exists(index)`, `ent_serial(index)`, `ent_class(index, buf, len)` | Vérifications d'entités. Gardez le serial avec un index pour détecter qu'un slot a été réutilisé. |
| `ent_count()`, `ent_list(out, max)` | Nombre et index des entités. |
| `ent_get(index, key, out)` / `ent_set(index, key, value)` | Lit et écrit n'importe quelle valeur moteur d'une entité via un `LemniValue` typé. Clés : `origin`, `angles`, `velocity`, `health`, `model`, toute variable réseau en `prop:<nom>` (par exemple `prop:m_iHealth`), les valeurs physiques (`phys_vel`, `phys_angvel`, `phys_mass`, `phys_motion`, `phys_collide`, `phys_gravity`, `phys_damping`, `phys_inertia`, `phys_material`, `phys_asleep`, `phys_wake`, `phys_sleep`, `phys_impulse`, `phys_torque` et d'autres) et les valeurs de véhicule (`veh_speed`, `veh_throttle`, `veh_steering`, `veh_engine`, `veh_gear`, `veh_rpm` et d'autres). Pour un résultat texte, mettez votre buffer dans `s` et `s_len`. |
| `trace(start, end, mask, ignore_entity, out)` | Trace contre le monde et les entités (`mask 0` = solide). |
| `player_traffic(player_index, out4)` | Octets et paquets envoyés et reçus pour un joueur. |
| `register_tick(fn, user)` / `unregister_tick(fn, user)` | Appelé une fois par tick serveur sur le thread principal, après le Lua. |
| `register_command(name, help, fn, user)` | Ajoute une commande console (lettres, chiffres et `_` ; les noms qui existent déjà sont refusés). |
| `set_stream_policy(index, distance)` | Comme `lemni.SetStreaming`. |
| `set_hibernation(index, mode)` | Comme `lemni.SetHibernation`. |
| `acoustic_loss(a, b, out_db)` | Perte acoustique en dB entre deux positions. |
| `voice_set_level(listener, talker, level)` / `voice_get_level(listener, talker)` | Comme les fonctions Lua (`level -1` retire le forçage). |
| `voice_set_hook(fn, user)` | Reçoit le son décodé de chaque joueur qui parle (floats mono 16 kHz, trames de 20 ms) et peut le modifier sur place avant l'envoi. Tourne sur le thread voix : doit être rapide et ne doit pas appeler d'autres fonctions de l'API. `NULL` retire le hook. |

Règles :

- Chaque fonction renvoie `LEMNI_OK` (0) ou une erreur négative : `LEMNI_ERR_ARG` (mauvais argument), `LEMNI_ERR_THREAD` (appel hors du thread principal), `LEMNI_ERR_NOT_FOUND`, `LEMNI_ERR_DENIED`, `LEMNI_ERR_BUFFER` (texte coupé pour tenir dans votre buffer), `LEMNI_ERR_UNAVAILABLE`. Les fonctions qui lisent du texte renvoient la longueur en cas de succès.
- Appelez l'API uniquement depuis le thread principal : depuis `lemni_open`, vos fonctions Lua, les callbacks de tick et de commande. Le hook voix est le seul callback sur un autre thread.
- Chaque pointeur et index passé est vérifié et aucun pointeur interne n'est jamais renvoyé : un mauvais appel renvoie une erreur au lieu de corrompre le serveur. La table `LemniApi` reste valide pendant toute la vie du processus.
- Les nouvelles fonctions sont toujours ajoutées à la fin de `LemniApi` et `version` augmente. Vérifiez `version` et `size` dans `lemni_open` avant d'utiliser des fonctions plus récentes.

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
