use crate::steam::Library;
use serde_json::Value;
use std::{
    collections::HashMap,
    fs,
    io::{Read, Write},
    path::Path,
    sync::{Arc, Mutex},
    thread,
    time::{Duration, Instant},
};
#[derive(Default, Clone)]
pub struct Feed(Arc<Mutex<HashMap<u32, (Instant, Value)>>>);
impl Feed {
    pub fn read(&self, id: u32) -> Option<Value> {
        self.0
            .lock()
            .ok()?
            .get(&id)
            .filter(|(t, _)| t.elapsed() < Duration::from_secs(40))
            .map(|(_, v)| v.clone())
    }
    pub fn start(&self, home: &Path) -> Option<String> {
        let server = tiny_http::Server::http("127.0.0.1:37931").ok()?;
        let file = home.join("gsi-token");
        let key = fs::read_to_string(&file)
            .ok()
            .filter(|s| s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit()))
            .or_else(|| {
                let mut bytes = [0; 32];
                getrandom::fill(&mut bytes).ok()?;
                let key: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
                fs::write(file, &key).ok()?;
                Some(key)
            })?;
        let auth = key.clone();
        let feed = self.clone();
        thread::spawn(move || {
            for mut req in server.incoming_requests() {
                let id = match req.url() {
                    "/570" => 570,
                    "/730" | "/" => 730,
                    _ => 0,
                };
                let mut code = 403;
                if id != 0
                    && req.method() == &tiny_http::Method::Post
                    && req.body_length().is_some_and(|n| n <= 262144)
                {
                    if let Ok(v) = serde_json::from_reader::<_, Value>(req.as_reader().take(262144))
                    {
                        if v["auth"]["token"] == auth
                            && v["provider"]["appid"].as_u64().unwrap_or(id as u64) == id as u64
                        {
                            feed.0.lock().unwrap().insert(id, (Instant::now(), v));
                            code = 204;
                        }
                    }
                }
                let _ = req.respond(tiny_http::Response::empty(code));
            }
        });
        Some(key)
    }
}
pub fn install(games: &Library, key: &str) -> String {
    let mut states = vec![];
    for (id, folder, fields, title) in [
        (
            730,
            "game/csgo/cfg",
            "provider map player_id player_match_stats",
            "CS2",
        ),
        (
            570,
            "game/dota/cfg/gamestate_integration",
            "provider map player hero",
            "Dota 2",
        ),
    ] {
        let Some((_, base)) = games.get(&id) else {
            continue;
        };
        let dir = base.join(folder);
        let file = dir.join("gamestate_integration_steam_better_rpc.cfg");
        let fields = fields
            .split_whitespace()
            .map(|f| format!("    \"{f}\" \"1\"\n"))
            .collect::<String>();
        let content=format!("\"Steam Better RPC\"\n{{\n \"uri\" \"http://127.0.0.1:37931/{id}\"\n \"timeout\" \"5.0\"\n \"buffer\" \"1.0\"\n \"throttle\" \"1.0\"\n \"heartbeat\" \"10.0\"\n \"auth\" {{ \"token\" \"{key}\" }}\n \"data\"\n {{\n{fields} }}\n}}\n");
        let state = if file.exists() {
            if fs::read_to_string(file).unwrap_or_default().contains(key) {
                "configured"
            } else {
                "existing config kept"
            }
        } else if base.join("game").is_dir()
            && fs::create_dir_all(&dir)
                .and_then(|_| fs::File::create_new(file)?.write_all(content.as_bytes()))
                .is_ok()
        {
            "restart game"
        } else {
            "setup unavailable"
        };
        states.push(format!("{title} · {state}"));
    }
    states.join("    ")
}
pub fn details(id: u32, v: &Value, flags: &[bool]) -> Vec<String> {
    let mut out = vec![];
    let m = &v["map"];
    let p = &v["player"];
    let dota = id == 570;
    if flags[0] {
        if let Some(s) = m["name"].as_str() {
            out.push(s.to_string())
        }
    }
    if flags[1] {
        if let Some(s) = m[if dota { "game_state" } else { "mode" }].as_str() {
            out.push(
                s.trim_start_matches("DOTA_GAMERULES_STATE_")
                    .replace('_', " ")
                    .to_lowercase(),
            )
        }
        if dota {
            if let Some(s) = v["hero"]["name"].as_str() {
                out.push(s.trim_start_matches("npc_dota_hero_").replace('_', " "))
            }
        }
    }
    if flags[2] {
        let (a, b) = if dota {
            (&m["radiant_score"], &m["dire_score"])
        } else {
            (&m["team_ct"]["score"], &m["team_t"]["score"])
        };
        if let (Some(a), Some(b)) = (a.as_i64(), b.as_i64()) {
            out.push(if dota {
                format!("Radiant {a}–{b} Dire")
            } else {
                format!("CT {a}–{b} T")
            })
        }
    }
    if flags[3]
        && p["steamid"].as_str().is_some_and(|s| !s.is_empty())
        && p["steamid"] == v["provider"]["steamid"]
    {
        let s = if dota { p } else { &p["match_stats"] };
        if let (Some(k), Some(d), Some(a)) = (
            s["kills"].as_u64(),
            s["deaths"].as_u64(),
            s["assists"].as_u64(),
        ) {
            out.push(format!("K/D/A {k}/{d}/{a}"))
        }
    }
    out
}
#[test]
fn privacy() {
    let v = serde_json::json!({"map":{"name":"de_nuke","mode":"casual"},"player":{"steamid":"other","match_stats":{"kills":1,"deaths":2,"assists":3}},"provider":{"steamid":"me"}});
    assert_eq!(details(730, &v, &[true, false, true, true]), ["de_nuke"]);
}
#[test]
fn dota() {
    let v = serde_json::json!({"map":{"radiant_score":2,"dire_score":5},"hero":{"name":"npc_dota_hero_axe"}});
    assert_eq!(details(570, &v, &[true; 4]), ["axe", "Radiant 2–5 Dire"]);
}
