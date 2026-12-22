# Steam Better RPC on Discord

[Download for Windows x64](https://github.com/SkidderPROMAX/steam-better-rpc-on-discord/releases/latest/download/SteamBetterRPC.exe) · [Release notes](https://github.com/SkidderPROMAX/steam-better-rpc-on-discord/releases/latest)

Open Discord desktop and Steam, then run **SteamBetterRPC.exe**. Start a game and leave the app running. The app includes its Discord Application ID. No developer account, tokens, Python installation or API keys are required.

**Overview** shows the last activity sent to Discord. Use the sharing switch to pause and the individual switches to choose which details appear. Preferences save locally. Discord's own activity sharing settings determine who sees your status. Closing this window disconnects this app. Games may also publish their own activity independently.

## What appears on Discord

Every ten seconds the app checks Steam's active App ID and running flags, reads the latest supported game data and sends an activity to Discord over local IPC. A settings change triggers an earlier update. The app retries if Discord is closed. “Live on Discord” means Discord acknowledged the request. It cannot confirm what another account sees.

| Source | Available details |
| --- | --- |
| Any detected Steam app | Title, Steam artwork when available and optional elapsed time |
| Counter-Strike 2 | Map, mode, CT/T score and optional local K/D/A |
| Dota 2 | Match phase, hero and Radiant/Dire score when supplied by GSI |
| Rust | Basic activity plus an optional selected server's name, map and population |

Steam Better RPC is the Discord application name. The game title appears in the details field. The timer starts when the app detects a game. Switching games resets it. Steam can also report tools or launchers. With multiple running apps, the client prefers Steam's current running App ID and otherwise uses the first running entry.

**Game library** lists local Steam manifests across installed libraries, refreshed once a minute. The bundled catalog provides fallback names. Games outside it also work. For games such as Garry's Mod and Geometry Dash, the app currently shows basic activity. It cannot infer server membership, party size, solo play or level progress from a Steam App ID.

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
