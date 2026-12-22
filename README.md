# Better Steam RPC

[Download for Windows x64](https://github.com/SkidderPROMAX/steam-better-rpc-on-discord/releases/latest/download/SteamBetterRPC.exe) · [Release notes](https://github.com/SkidderPROMAX/steam-better-rpc-on-discord/releases/latest)

Open Discord desktop and Steam, then run **SteamBetterRPC.exe**. Start a game and leave the app running. The app includes its Discord Application ID. No developer account, tokens, Python installation or API keys are required.

**Overview** shows the last activity sent to Discord. Use the sharing switch to pause and the individual switches to choose which details appear. Preferences save locally. Discord's own activity sharing settings determine who sees your status. Closing this window disconnects this app. Games may also publish their own activity independently.

## Overview

The dark overview uses artwork from your own Steam library. The violet waveform identifies Better Steam RPC in the sidebar and on Windows. The game icon and banner change automatically with the active game. If Steam has no cached artwork, the app uses a built-in background.

**Sharing** controls the map, game mode, timer, Steam server name and AFK status. **Discord Preview** shows a local approximation of your activity. The profile avatar is illustrative. Discord controls the final layout. Additional controls for scores, personal stats and the optional Rust server monitor are under **Settings**.

## What appears on Discord

Every ten seconds the app checks Steam's active App ID and running flags, reads the latest supported game data and sends an activity to Discord over local IPC. A settings change triggers an earlier update. The app retries if Discord is closed. “Live on Discord” means Discord acknowledged the request. It cannot confirm what another account sees.

| Source | Available details |
| --- | --- |
| Any detected Steam app | Game title, square Steam icon when cached, optional timer and AFK |
| Public Steam activity | Recognized menu, hub, lobby, in-game, solo, local multiplayer, online multiplayer, Sandbox, roleplay, PvE, PvP, co-op and optional server labels |
| Garry's Mod | Steam activity such as Singleplayer - gm_construct (Sandbox) becomes In game · Solo · Sandbox · gm_construct |
| Counter-Strike 2 | Map, mode, CT/T score and optional local K/D/A |
| Dota 2 | Match phase, hero and Radiant/Dire score when supplied by GSI |
| Rust | Basic activity plus an optional selected server's name, map and population |

The activity title is the game name. The subtitle reads **Better Steam RPC**. Discord controls the font sizes and final layout. Square icons come from Steam Community using the hash in the local library cache. If unavailable, the app omits the image instead of cropping a banner. The timer starts when the game is detected and resets on game changes. Steam can also report tools and launchers. The current running App ID takes priority.

**Game library** lists local Steam manifests, refreshed once a minute. Games outside the bundled catalog also work.

## Automatic game profiles

The [200-game catalog](GAMES.md) groups games into 26 categories. The app selects a profile using the active Steam App ID. You never need to select a game or genre. The library search is for browsing only.

Steam profile text can identify a race, dungeon, practice session or other specific mode. The game and genre narrow the phrases to recognize. A category alone never sets a live activity. For example, Forza Horizon 5 can show Time Trial only when Steam reports that mode. Switch off Game mode on Overview to hide these details. Games without a catalog entry keep automatic detection and standard Steam activity parsing.

## Steam activity and AFK

**Read public Steam activity** is enabled by default while sharing. The app reads your active account number from Steam and requests the corresponding public Steam Community mini-profile in English with each refresh. No login cookies or Web API key are needed. It checks the game identity before using recognized labels. Private, missing, delayed or unfamiliar activity may give incomplete results. The app never publishes the entire profile text. Game names alone cannot determine a match type, party size or server.

Choose phase, session type, icon and server sharing in **Settings**. Map and mode switches are on **Overview**. Steam server names and AFK are off by default. Server names require a recognized explicit server label. The separate Rust monitor describes a selected server. AFK uses the Windows session's last input timestamp, with a threshold of 1–60 minutes (default 5). It cannot measure character movement and may miss controller input. No keystrokes or mouse positions are recorded.

## Game data and privacy

- On startup and library refresh, the app creates a Game State Integration file for installed CS2 and Dota 2 clients if absent. Restart an already running game once. Existing files are preserved. A local HTTP listener on `127.0.0.1:37931` checks a per-install secret. Game updates expire after 40 seconds. No game memory is read.
- Personal K/D/A is off by default. It requires a matching player and provider Steam ID. Player IDs are not included in the Discord activity.
- In **Settings**, the optional Rust monitor accepts a server address and UDP query port such as `example.org:28017`. Click **Apply** and enable a server field. While Rust is detected and sharing is enabled, the app sends an A2S_INFO query about every 30 seconds. Only simple replies with an optional challenge are supported. The monitor identifies the selected server, not the player's connection or party size.
- Missing titles can be resolved through the Steam Store using only the unresolved App ID. Turn off lookups in Settings to keep name resolution local. Discord may fetch Steam artwork using the App ID. No telemetry is collected.
- Local data lives in `%LOCALAPPDATA%\SteamBetterRPC`. Keep the GSI secret and generated configs private. The Rust version uses a new preferences file. Review your sharing choices when upgrading.

To remove the integration, close the app and delete `gamestate_integration_steam_better_rpc.cfg` from the relevant game folders below. Then remove the local data directory if desired.

- CS2 — `game/csgo/cfg/`
- Dota 2 — `game/dota/cfg/gamestate_integration/`

## Build from source

Use stable Rust on Windows x64 with a compatible native linker.

```powershell
cargo test --locked
cargo build --release --locked
```

The executable is written to `target/release/steam-better-rpc.exe`. The optional desktop test requires a running Steam game and Discord. It briefly sends the active title and clears the test activity.

```powershell
cargo test --release desktop_check -- --ignored --nocapture
```

The desktop UI uses egui and eframe. Steam discovery, local feeds, server queries and Discord IPC run off the UI thread. To add game details, implement a supported data source and tests in `src/`. A catalog entry alone only supplies a name.
