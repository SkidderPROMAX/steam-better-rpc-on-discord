#![cfg_attr(not(test), windows_subsystem = "windows")]
mod gsi;
mod presence;
mod rpc;
mod server;
mod steam;
mod ui;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    collections::HashMap,
    fs,
    path::PathBuf,
    sync::mpsc::{self, Receiver, Sender},
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

#[derive(Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
struct Settings {
    profile: bool,
    stage: bool,
    session: bool,
    share_server: bool,
    show_idle: bool,
    idle_minutes: u32,
    icons: bool,
    enabled: bool,
    fields: [bool; 8],
    server: String,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            enabled: true,
            profile: true,
            stage: true,
            session: true,
            share_server: false,
            show_idle: false,
            idle_minutes: 5,
            icons: true,
            fields: [true, true, true, false, true, true, false, false],
            server: String::new(),
        }
    }
}
#[derive(Default)]
struct View {
    id: u32,
    name: String,
    source: String,
    status: String,
    live: bool,
    details: String,
    config: String,
    games: Vec<(u32, String)>,
    start: u64,
}
fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
fn worker(home: PathBuf, mut prefs: Settings, rx: Receiver<Settings>, tx: Sender<View>) {
    let feed = gsi::Feed::default();
    let key = feed.start(&home);
    let mut rpc = rpc::Rpc::default();
    let mut library = steam::Library::new();
    let mut refresh = Instant::now();
    let mut config = String::new();
    let (mut last, mut start) = (0, now());
    let cache = home.join("names.json");
    let mut names: HashMap<u32, String> =
        serde_json::from_slice(&fs::read(&cache).unwrap_or_default()).unwrap_or_default();
    let mut retry = HashMap::new();
    let mut monitor = None;
    let mut next_query = Instant::now();
    let bundled: Value = serde_json::from_str(include_str!("../games.json")).unwrap();
    loop {
        let due = Instant::now() + Duration::from_secs(10);
        if Instant::now() >= refresh {
            library = steam::scan();
            config = key
                .as_ref()
                .map(|k| gsi::install(&library, k))
                .unwrap_or_else(|| "Local game feed unavailable".into());
            refresh = Instant::now() + Duration::from_secs(60);
        }
        let mut v = View {
            config: config.clone(),
            games: library
                .iter()
                .map(|(&id, (s, _))| (id, s.clone()))
                .collect(),
            ..Default::default()
        };
        v.games.sort_by_cached_key(|(_, name)| name.to_lowercase());
        let mut activity = Value::Null;
        if let Some((id, local)) = steam::active() {
            if last != id {
                last = id;
                start = now();
                monitor = None;
                next_query = Instant::now()
            }
            let mut name = library.get(&id).map(|p| p.0.clone()).unwrap_or(local);
            if name.is_empty() {
                let needle = id.to_string();
                name = bundled["games"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|g| g["app_id"] == needle)
                    .and_then(|g| g["name"].as_str())
                    .map(str::to_owned)
                    .or_else(|| names.get(&id).cloned())
                    .unwrap_or_default();
                if name.is_empty()
                    && prefs.fields[5]
                    && retry.get(&id).is_none_or(|t| Instant::now() >= *t)
                {
                    retry.insert(id, Instant::now() + Duration::from_secs(3600));
                    if let Some(n) = steam::lookup(id) {
                        name = n.clone();
                        names.insert(id, n);
                        let _ = fs::write(&cache, serde_json::to_vec(&names).unwrap());
                    }
                }
            }
            if name.is_empty() {
                name = format!("Steam App {id}")
            }
            v.id = id;
            v.name = name;
            v.start = start;
            v.source = "Steam".into();
            let mut fields = vec![];
            if prefs.enabled && prefs.profile {
                if let Some(text) = presence::fetch(id, &v.name) {
                    fields = presence::parse(id, &text, &prefs);
                    v.source = "Steam profile".into();
                    #[cfg(test)]
                    println!("Detected fields {:?}", fields);
                }
            }
            if let Some(data) = feed.read(id) {
                if prefs.stage {
                    let phase = match id {
                        730 if data["player"]["activity"] == "menu" => Some("Main menu"),
                        730 if data["map"]["name"].is_string() => Some("In game"),
                        570 if data["map"]["game_state"]
                            == "DOTA_GAMERULES_STATE_HERO_SELECTION" =>
                        {
                            Some("Hero selection")
                        }
                        570 if data["map"]["game_state"] == "DOTA_GAMERULES_STATE_PRE_GAME" => {
                            Some("Pre-game")
                        }
                        570 if data["map"]["game_state"] == "DOTA_GAMERULES_STATE_POST_GAME" => {
                            Some("Post-game")
                        }
                        570 if data["map"]["game_state"]
                            == "DOTA_GAMERULES_STATE_GAME_IN_PROGRESS" =>
                        {
                            Some("In game")
                        }
                        _ => None,
                    };
                    if let Some(s) = phase {
                        fields.retain(|f| {
                            !matches!(
                                f.as_str(),
                                "Main menu"
                                    | "Hub"
                                    | "Lobby"
                                    | "Loading"
                                    | "Matchmaking"
                                    | "In game"
                            )
                        });
                        fields.insert(0, s.into());
                    }
                }
                for detail in gsi::details(id, &data, &prefs.fields) {
                    if !fields.iter().any(|f| f.eq_ignore_ascii_case(&detail)) {
                        fields.push(detail)
                    }
                }
                v.source = "Game State Integration".into()
            }
            if id == 252490
                && !prefs.server.trim().is_empty()
                && prefs.enabled
                && (prefs.fields[6] || prefs.fields[7])
            {
                if Instant::now() >= next_query {
                    monitor = server::query(prefs.server.trim());
                    next_query = Instant::now() + Duration::from_secs(30)
                }
                if let Some((s, map, pop)) = &monitor {
                    v.source = "Rust server monitor".into();
                    fields.push("Monitored server".into());
                    if prefs.fields[0] {
                        fields.push(map.clone())
                    }
                    if prefs.fields[6] {
                        fields.push(s.clone())
                    }
                    if prefs.fields[7] {
                        fields.push(pop.clone())
                    }
                } else {
                    v.source = "Steam · server unavailable".into()
                }
            }
            if prefs.show_idle && presence::idle(prefs.idle_minutes) {
                fields.insert(0, "AFK".into())
            }
            activity = rpc::payload(id, &v.name, &fields, start, prefs.fields[4], prefs.icons);
            v.details = activity["state"].as_str().unwrap_or("").into();
        } else {
            last = 0
        }
        if !prefs.enabled {
            activity = Value::Null
        }
        match rpc.publish(activity) {
            Ok(()) => {
                v.live = prefs.enabled && v.id != 0;
                v.status = if !prefs.enabled {
                    "Paused"
                } else if v.live {
                    "Live on Discord"
                } else {
                    "Discord connected"
                }
                .into()
            }
            Err(e) => {
                v.status = if e.to_string().contains("rejected") {
                    "Activity rejected"
                } else {
                    "Waiting for Discord"
                }
                .into();
                rpc = rpc::Rpc::default()
            }
        }
        if tx.send(v).is_err() {
            break;
        }
        match rx.recv_timeout(due.saturating_duration_since(Instant::now())) {
            Ok(mut next) => {
                while let Ok(n) = rx.try_recv() {
                    next = n
                }
                if prefs.server != next.server {
                    monitor = None;
                    next_query = Instant::now()
                }
                prefs = next;
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
            _ => {}
        }
    }
}
fn main() -> eframe::Result {
    let home =
        PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default()).join("SteamBetterRPC");
    let _ = fs::create_dir_all(&home);
    let path = home.join("preferences.json");
    let prefs: Settings =
        serde_json::from_slice(&fs::read(&path).unwrap_or_default()).unwrap_or_default();
    let (tx, rx) = mpsc::channel();
    let (updates, views) = mpsc::channel();
    let initial = prefs.clone();
    thread::spawn(move || worker(home, initial, rx, updates));
    ui::run(prefs, path, tx, views)
}
#[test]
#[ignore]
fn desktop_check() {
    let (id, name) = steam::active().unwrap();
    let games = steam::scan();
    assert!(games.contains_key(&id));
    println!("Active {id} {name} · {} manifests", games.len());
    let (tx, rx) = mpsc::channel();
    let (updates, views) = mpsc::channel();
    let home = PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap()).join("SteamBetterRPC");
    let handle = thread::spawn(move || worker(home, Settings::default(), rx, updates));
    let read = || views.recv_timeout(Duration::from_secs(16)).unwrap();
    let first = read();
    assert!(first.live, "{}", first.status);
    let started = Instant::now();
    let second = read();
    println!("Second update after {:?}", started.elapsed());
    assert!(second.live && second.id == id && second.start == first.start);
    tx.send(Settings {
        enabled: false,
        ..Default::default()
    })
    .unwrap();
    assert_eq!(read().status, "Paused");
    drop(tx);
    handle.join().unwrap();
}
