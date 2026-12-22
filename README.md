# Steam Better RPC on Discord

A lightweight Windows app that displays your Steam games in Discord with configurable details, privacy controls, and a live local preview.

**Automatic game discovery is not limited to a fixed list.** The app discovers installed games across your Steam libraries and detects games Steam reports as running. It adds supported details when an integration is available; otherwise, it displays the game name and tracking duration.

## Features

- Discover installed games across multiple Steam libraries.
- Recognize running Steam apps beyond the bundled catalog.
- Look up missing names on the Steam Store in the background and cache results locally.
- Choose shared fields using checkboxes.
- Browse and search discovered games and available integrations.
- See the detected game, App ID, and data source.
- Connect to Discord desktop locally without a Discord user token or Steam Web API key.

## Integration support

| Source | Available information | Limitations |
| --- | --- | --- |
| Auto (Steam) | Game name and tracking duration | Requires Steam's local running flags and manifests; no foreground-window detection |
| Counter-Strike 2 | Map, mode, score, local player's K/D/A through GSI | Requires GSI setup; no reliable party size, server address, or server population |
| Rust server monitor | Selected server's name, map, and population through A2S_INFO | Manual selection; does not verify that you are playing on that server |

Geometry Dash, Garry's Mod, Gorilla Tag, Apex Legends, ARK, Brawlhalla, DayZ, PAYDAY 2, Subnautica, and other Steam titles use the basic fallback unless a detailed adapter is implemented. Geometry Dash level, progress, and attempts are not currently available.

The 30 bundled entries provide known names and adapter mappings, not 30 detailed integrations. A game needs no catalog entry for basic detection. The app does not read game memory or inject into game processes. Anti-cheat compatibility has not been certified.

## Quick start

Download `SteamBetterRPC.exe` from [Releases](https://github.com/SkidderPROMAX/steam-better-rpc-on-discord/releases), or run from source:

```powershell
python -m venv .venv
.\.venv\Scripts\python.exe -m pip install -r requirements.txt
.\.venv\Scripts\python.exe app.py
```

Requirements: Windows, Steam, Discord desktop, and Python 3.12+ when running from source. The UI uses Tkinter; `pypresence` is the only third-party runtime dependency.

1. Open Discord desktop and enable activity sharing.
2. Create an application in the [Discord Developer Portal](https://discord.com/developers/applications).
3. Enter its **Application ID**, select **Auto (Steam)**, and save.
4. Choose the fields to share, save, and launch a game through Steam.

The preview responds immediately; published activity uses saved settings and may take a few seconds to update. Uncheck **Publish to Discord** and save to clear this app's activity.

Server names, population, and personal statistics are disabled by default. The timer measures tracking duration, not actual match duration. Discord's application name is configured in the Developer Portal; the detected game appears in the details field. The basic fallback does not reproduce a game's own native Rich Presence.

## Automatic discovery

Name resolution uses local Steam manifests, bundled names, the local name cache, then a background HTTPS Store lookup for an unresolved running App ID. The UI does not wait for that lookup.

- Manifests refresh every 60 seconds in Auto mode. **Refresh installed games** requests a scan on the next loop.
- Running apps are checked between two-second waits; other network operations can add delay.
- With multiple running games, the lowest numeric App ID is selected. Steam tools and launchers can also appear.
- Only a missing App ID is sent to the Store, never your full library or a Steam user identifier.
- Disable **Look up missing names on Steam** to prevent new requests. A pending request may finish.
- Cached names work offline and become eligible for refresh after 30 days.
- Lookups wait at least three seconds after each response. Network failures delay another attempt for that ID by one hour; missing Store entries delay it by 24 hours.
- If no name is found, the fallback is `Steam App <ID>`.

The Store endpoint may be unavailable or lack older titles. Finding a name does not create a detailed integration. No executable modules or scripts are downloaded.

## Counter-Strike 2 setup

Click **Install CS2 GSI...** and select the correct Steam library's directory:

```text
steamapps/common/Counter-Strike Global Offensive/game/csgo/cfg
```

The app writes `gamestate_integration_steam_better_rpc.cfg`, asking before replacing an existing configuration. Restart CS2 afterward.

The GSI listener binds to `127.0.0.1:37931` with a local authentication secret. Data expires after 40 seconds without a heartbeat. Auto mode uses recent GSI data only when Steam reports CS2 running; manual CS2 mode relies on the heartbeat alone. K/D/A appears only when the player's Steam ID matches the GSI provider's Steam ID, avoiding spectator statistics being presented as your own.

To uninstall GSI, remove the generated configuration from CS2's `cfg` directory.

## Rust server monitoring

Select **Rust**, enter a server address and **UDP query port**, and save. This may differ from the game connection port; check with the server administrator.

The app queries the selected server every 30 seconds, even when Rust is not running. Its activity says **monitored server**. Population is not party size, and a query does not prove that you joined the server. Solo/group status is unavailable without a reliable source.

Simple A2S_INFO replies with an optional challenge are supported. Fragmented/compressed replies are not. An unreachable server is not assumed empty; stale data is cleared.

## Data and performance

Settings, the name cache (`game-names.json`), and the GSI secret are stored in `%LOCALAPPDATA%/SteamBetterRPC/`. Do not share the secret or your generated GSI configuration.

There is no telemetry. Network traffic consists of local Discord RPC, local GSI, the selected Rust server, and optional missing-name requests to the Steam Store. Discord updates are sent only when published fields change, at least five seconds apart. Rust queries use a two-second socket timeout. Background name lookups use a three-second network timeout. The UI runs separately from network work.

Closing the window exits the app. No background service or automatic startup is installed. To remove preferences, close the app and delete its local data directory.

## Development

```powershell
python -m unittest -v
python -m pip install pyinstaller
python -m PyInstaller --noconfirm --onefile --windowed --add-data "games.json;." --name SteamBetterRPC app.py
```

The executable is written to `dist/SteamBetterRPC.exe`. GitHub Actions also runs tests and produces a Windows build artifact.

Tests cover privacy filtering, formatting, A2S parsing, authenticated GSI ingestion, multiple Steam libraries, cache behavior, name lookups, and 600 games outside the bundled catalog. Real Discord publication and game compatibility still require validation with Discord and the games running.

### Adding an integration

Implement and test an adapter using a reliable data source, register it in `catalog.py`, and assign its ID in `games.json`. Return `game` and optional fields: `map`, `mode`, `score`, `stats`, `server`, `population`. Missing fields remain absent. Prefer documented APIs, supported logs, and permitted public server queries. No catalog change is needed for a new game's basic Steam status.

Steamworks Rich Presence functions do not provide a universal external API for reading every game's internal state.

References: [Steam Rich Presence](https://partner.steamgames.com/doc/features/enhancedrichpresence), [Valve GSI](https://developer.valvesoftware.com/wiki/Counter-Strike:_Global_Offensive_Game_State_Integration), [Discord Rich Presence](https://docs.discord.com/developers/discord-social-sdk/development-guides/setting-rich-presence), [Rust servers and ports](https://wiki.facepunch.com/rust/creating-a-server).
