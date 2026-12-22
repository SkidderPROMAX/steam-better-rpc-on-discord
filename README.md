# Steam Better RPC on Discord

Application Windows légère pour afficher ses jeux Steam dans Discord, avec des réglages de confidentialité et un aperçu local. Python 3.12+, interface Tkinter, un seul paquet d’exécution : pypresence. Pas de clé Steam Web API ni de token utilisateur Discord.

## Bibliothèque RPC et analyse locale

Le bouton **Bibliothèque de jeux** ouvre une bibliothèque consultable et filtrable alimentée automatiquement par toutes les bibliothèques d’installation Steam locales. Elle n’est pas limitée aux 30 exemples intégrés : des centaines de jeux installés peuvent être découverts sans les ajouter à la main. `games.json` associe certains App ID à un nom et à un adaptateur implémenté. Le moteur détecte les applications signalées actives par Steam, consulte les adaptateurs, puis publie les détails disponibles ou simplement le nom et la durée du suivi.

Ordre de résolution du nom : manifeste Steam local, catalogue intégré, cache des noms Steam, puis recherche HTTPS en arrière-plan sur le Store Steam si le nom du jeu actif reste inconnu. La détection et l’interface n’attendent pas cette recherche. Seul l’App ID manquant est envoyé, pas la bibliothèque complète ni un identifiant utilisateur. La case « Rechercher les noms manquants sur Steam » permet de couper les nouvelles requêtes (une requête déjà en cours peut se terminer). Les noms trouvés sont conservés dans `game-names.json` dans le dossier des réglages et restent utilisables hors connexion. Un nom en cache devient actualisable au bout de 30 jours.

Les requêtes sont espacées d’au moins trois secondes après chaque réponse ; un échec réseau suspend la recherche du même App ID pendant une heure, un titre absent du Store pendant 24 heures. Le Store peut être indisponible ou ne pas connaître un ancien titre ; en dernier recours, l’application affiche `Steam App <ID>`. Aucun module ni script distant n’est téléchargé. La recherche d’un nom ne crée pas une intégration détaillée.

Le diagnostic visible dans la fenêtre indique le jeu détecté, l’App ID et la source des données. CS2 utilise GSI lorsqu’un état récent est reçu ; les autres entrées utilisent actuellement le nom du jeu et la durée du suivi. Geometry Dash n’expose donc pas encore le niveau, la progression ni le nombre de tentatives dans cette version. Le suivi Rust reste une source manuelle séparée.

La bibliothèque ne prétend pas disposer d’intégrations détaillées pour tous les jeux détectés. Pour un nouvel adaptateur, implémenter et tester sa collecte, l’enregistrer dans `catalog.py`, puis attribuer son identifiant au jeu dans `games.json`. Aucun changement n’est nécessaire pour le statut de base d’un nouveau jeu Steam.

Aucune lecture de mémoire des jeux ni dissimulation aux anti-cheats. La reconnaissance du jeu utilise Steam sans ouvrir son processus. Aucune garantie de compatibilité anti-cheat n’est revendiquée ; les détails dépendent des interfaces accessibles de chaque jeu. Les fonctions Steamworks de Rich Presence ne constituent pas une API universelle permettant à un programme externe de lire tous les états de tous les jeux.

## État de cette première version

| Source | Fonctionne dans cette version | Limites |
| --- | --- | --- |
| Auto (Steam) | Nom du jeu actif et durée du suivi | Dépend du registre local de Steam et de ses manifests ; pas de détection de fenêtre au premier plan |
| CS2 | Carte, mode, score, K/D/A du joueur local via GSI | Installer la configuration ; pas de groupe, d’adresse serveur ni de population fiable |
| Rust | Nom, carte et population d’un serveur sélectionné via A2S_INFO | Suivi manuel, ne prouve pas que le joueur est connecté ; pas de détection automatique ni de groupe |

Garry’s Mod, Gorilla Tag, Apex Legends, ARK, Brawlhalla, DayZ, PAYDAY 2, Subnautica et les autres titres Steam utilisent le mode générique : leur nom est affiché si Steam les signale actifs. **Les informations détaillées ne sont pas universelles.** Chaque jeu nécessite un adaptateur utilisant une source accessible et fiable. Aucun accès à la mémoire des jeux, aucune injection.

Plusieurs jeux ouverts : le premier App ID numérique est choisi. Les outils et launchers signalés actifs par Steam peuvent aussi apparaître. Les manifestes sont relus toutes les 60 secondes en mode Auto ; le bouton d’actualisation demande une relecture au prochain passage. Le nom de l’application Discord reste celui configuré dans le portail développeur ; le nom du jeu se trouve dans le champ détails. Le repli générique est un statut émis par cette application et ne garantit pas de reproduire le RPC natif éventuellement fourni par le jeu.

## Démarrer

```powershell
python -m venv .venv
.\.venv\Scripts\python.exe -m pip install -r requirements.txt
.\.venv\Scripts\python.exe app.py
```

1. Ouvrir Discord desktop et activer le partage de l’activité dans ses paramètres.
2. Créer une application sur https://discord.com/developers/applications et copier son **Application ID**, pas un token.
3. Le coller dans l’application, choisir **Auto (Steam)** et enregistrer.
4. Cocher les champs désirés puis enregistrer. L’aperçu réagit immédiatement ; la publication utilise les réglages enregistrés et peut prendre quelques secondes.

Nom de serveur, population et statistiques personnelles désactivés par défaut. La durée indique le temps de suivi par l’application, pas la durée réelle du match. Masquer un champ retire celui-ci de la publication suivante. Décocher « Publier sur Discord » puis enregistrer efface cette activité.

## CS2

Cliquer « Installer GSI CS2… » et sélectionner le dossier `steamapps/common/Counter-Strike Global Offensive/game/csgo/cfg` de la bonne bibliothèque Steam. Cela écrit uniquement `gamestate_integration_steam_better_rpc.cfg`, après confirmation si ce fichier existe. Redémarrer CS2.

Le serveur HTTP écoute sur `127.0.0.1:37931`, avec authentification par secret local. Les données CS2 expirent après 40 secondes sans heartbeat. En mode Auto, GSI enrichit le statut uniquement si Steam signale CS2 actif. En mode CS2 manuel, le heartbeat seul fait foi. K/D/A ne s’affiche que lorsque le Steam ID du joueur correspond à celui du fournisseur GSI.

## Rust

Choisir **Rust**, saisir l’adresse et le **port query UDP** du serveur, puis enregistrer. Ce port n’est pas nécessairement le port de connexion du jeu : le demander à l’administrateur du serveur. L’application interroge le serveur toutes les 30 secondes, même si Rust n’est pas lancé ; le statut indique « serveur suivi ». Cela ne constitue pas un statut automatique du joueur.

Seuls les paquets A2S_INFO simples, avec challenge éventuel, sont pris en charge. Les réponses fragmentées/compressées ne le sont pas. Un serveur inaccessible n’autorise pas à déduire qu’il est vide. La population est celle du serveur, jamais la taille du groupe. Les données devenues anciennes sont effacées.

## Données et performances

Réglages, cache de noms et secret GSI dans `%LOCALAPPDATA%/SteamBetterRPC/`. Ne pas partager le secret ou le fichier GSI installé. Aucune télémétrie. Les échanges réseau concernent Discord local, GSI local, le serveur Rust explicitement choisi et le Store Steam pour les noms manquants si cette option est activée. La boucle de détection Steam attend deux secondes entre passages (les opérations réseau peuvent ajouter un délai) ; les appels Discord sont espacés d’au moins cinq secondes et envoyés uniquement quand les champs changent ; requêtes Rust avec timeout de deux secondes. La recherche de noms s’exécute dans un thread distinct avec un timeout réseau de trois secondes.

Fermer la fenêtre quitte l’application. Aucun service de fond ni démarrage automatique. Pour retirer GSI, supprimer le fichier installé dans CS2. Pour retirer les préférences, supprimer le dossier SteamBetterRPC après fermeture.

## Développement et distribution

```powershell
python -m unittest -v
python -m pip install pyinstaller
python -m PyInstaller --noconfirm --onefile --windowed --add-data "games.json;." --name SteamBetterRPC app.py
```

Exécutable dans `dist/SteamBetterRPC.exe`. La publication réelle dans Discord et la compatibilité avec les jeux doivent être vérifiées sur une machine avec Discord et les jeux lancés. Les tests automatiques couvrent le filtrage, le formatage, les paquets A2S et une réception HTTP GSI authentifiée.

Pour ajouter un jeu : créer un adaptateur retournant un dictionnaire avec `game` et les champs optionnels `map`, `mode`, `score`, `stats`, `server`, `population`, puis le raccorder au moteur. Les champs absents restent absents. Préférer les API documentées, journaux locaux documentés et requêtes publiques autorisées.

Sources techniques : [Steam Rich Presence](https://partner.steamgames.com/doc/features/enhancedrichpresence), [GSI Valve](https://developer.valvesoftware.com/wiki/Counter-Strike:_Global_Offensive_Game_State_Integration), [Discord Rich Presence](https://docs.discord.com/developers/discord-social-sdk/development-guides/setting-rich-presence), [serveurs Rust et ports](https://wiki.facepunch.com/rust/creating-a-server).

## GitHub

Dépôt : [SkidderPROMAX/steam-better-rpc-on-discord](https://github.com/SkidderPROMAX/steam-better-rpc-on-discord). Les sources sont à la racine ; les exécutables Windows sont disponibles dans les Releases lorsqu’une version est publiée. Le workflow GitHub Actions permet également de reconstruire l’application.
