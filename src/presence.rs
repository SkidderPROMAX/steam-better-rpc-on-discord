use crate::Settings;
use serde_json::Value;
use std::{io::Read, time::Duration};
use winreg::{enums::HKEY_CURRENT_USER, RegKey};

#[repr(C)]
struct LastInput {
    size: u32,
    time: u32,
}
#[link(name = "user32")]
extern "system" {
    fn GetLastInputInfo(info: *mut LastInput) -> i32;
}
#[link(name = "kernel32")]
extern "system" {
    fn GetTickCount() -> u32;
}
pub fn idle(minutes: u32) -> bool {
    let mut info = LastInput {
        size: std::mem::size_of::<LastInput>() as u32,
        time: 0,
    };
    // Windows supplies the timestamp of the last session input, never its contents.
    unsafe {
        GetLastInputInfo(&mut info) != 0
            && GetTickCount().wrapping_sub(info.time) / 60000 >= minutes.clamp(1, 60)
    }
}

fn matching_status(game: &Value, id: u32, name: &str) -> Option<String> {
    if game["is_non_steam"].as_bool() == Some(true) {
        return None;
    }
    let logo = game["logo"].as_str().unwrap_or("");
    if let Some((_, tail)) = logo.split_once("/apps/") {
        if tail.split('/').next()?.parse::<u32>().ok()? != id {
            return None;
        }
    } else if !game["name"].as_str()?.eq_ignore_ascii_case(name) {
        return None;
    }
    let text = game["rich_presence"].as_str()?.trim();
    (!text.is_empty()).then(|| text.chars().take(512).collect())
}

pub fn fetch(id: u32, name: &str) -> Option<String> {
    let user: u32 = RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey(r"Software\Valve\Steam\ActiveProcess")
        .ok()?
        .get_value("ActiveUser")
        .ok()?;
    if user == 0 {
        return None;
    }
    let response = ureq::get(&format!(
        "https://steamcommunity.com/miniprofile/{user}/json?l=english"
    ))
    .timeout(Duration::from_secs(3))
    .call()
    .ok()?;
    let json: Value = serde_json::from_reader(response.into_reader().take(131072)).ok()?;
    matching_status(&json["in_game"], id, name)
}

fn clean_server(name: &str) -> Option<String> {
    let name = name.trim();
    let no_address = !name.contains(['@', '/', '\\', ':'])
        && !name
            .split(|c: char| !c.is_ascii_digit() && c != '.')
            .any(|s| s.parse::<std::net::Ipv4Addr>().is_ok());
    (!name.is_empty() && no_address && !name.chars().any(char::is_control))
        .then(|| name.chars().take(60).collect())
}
pub fn parse(id: u32, text: &str, p: &Settings) -> Vec<String> {
    let mut out = vec![];
    let (left, right) = text.rsplit_once(" - ").unwrap_or((text, ""));
    let mut server = None;
    let mut map = None;
    let mut mode = None;
    let mut session = None;
    let mut phase = None;
    let mut status = left.trim();
    for prefix in [
        "Playing on server ",
        "Playing on ",
        "Multiplayer on ",
        "In server ",
        "Server: ",
        "Connected to ",
    ] {
        if status
            .get(..prefix.len())
            .is_some_and(|s| s.eq_ignore_ascii_case(prefix))
        {
            server = clean_server(&status[prefix.len()..]);
            status = "Multiplayer";
            break;
        }
    }
    if let Some((head, tail)) = status.split_once(" | Server: ") {
        status = head;
        server = clean_server(tail);
    }
    if let Some(tail) = right.strip_prefix("Server: ") {
        server = clean_server(tail);
    }
    if id == 4000 {
        if let Some((level, kind)) = right.strip_suffix(')').and_then(|r| r.rsplit_once(" (")) {
            if level.len() <= 64
                && level
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || b"_-".contains(&c))
            {
                map = Some(level)
            }
            if kind.len() <= 36
                && kind
                    .chars()
                    .all(|c| c.is_alphanumeric() || " -_".contains(c))
            {
                mode = Some(kind)
            }
        }
    }
    let lower = status.to_ascii_lowercase().replace("co-op", "coop");
    let tokens = lower
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>();
    let has = |word| tokens.contains(&word);
    if has("menu") || has("menus") {
        phase = Some("Main menu")
    } else if has("hub") {
        phase = Some("Hub")
    } else if has("lobby") {
        phase = Some("Lobby")
    } else if has("loading") {
        phase = Some("Loading")
    } else if has("matchmaking") || lower.contains("searching for") {
        phase = Some("Matchmaking")
    } else if has("playing")
        || has("ingame")
        || lower.contains("in game")
        || lower.contains("in-game")
        || has("match")
    {
        phase = Some("In game")
    }
    if has("singleplayer")
        || has("solo")
        || lower.contains("single player")
        || lower.contains("single-player")
    {
        session = Some("Solo");
        server = None;
    } else if lower.contains("local multiplayer") || has("lan") || lower.contains("local server") {
        session = Some("Local multiplayer")
    } else if has("multiplayer") || server.is_some() {
        session = Some("Multiplayer")
    }
    if session.is_some() || map.is_some() {
        phase = phase.or(Some("In game"))
    }
    if p.stage {
        if let Some(s) = phase {
            out.push(s.to_string())
        }
    }
    if p.session {
        if let Some(s) = session {
            out.push(s.to_string())
        }
    }
    if p.fields[1] {
        let extra = if id != 4000 && !right.starts_with("Server: ") {
            right.to_ascii_lowercase()
        } else {
            String::new()
        };
        if let Some(s) = mode {
            out.push(s.to_string())
        } else if let Some(s) = crate::catalog::mode(id, &format!("{lower} {extra}")) {
            out.push(s.to_string())
        }
        for (word, label) in [
            ("pve", "PvE"),
            ("pvp", "PvP"),
            ("sandbox", "Sandbox"),
            ("roleplay", "Roleplay"),
            ("rp", "Roleplay"),
            ("coop", "Co-op"),
        ] {
            if (has(word)
                || extra
                    .split(|c: char| !c.is_ascii_alphanumeric())
                    .any(|s| s == word))
                && !out.iter().any(|s| s.eq_ignore_ascii_case(label))
            {
                out.push(label.into())
            }
        }
    }
    if p.fields[0] {
        if let Some(s) = map {
            out.push(s.into())
        }
    }
    if p.share_server {
        if let Some(s) = server {
            out.push(s)
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn gmod() {
        let mut p = Settings::default();
        let s = "Singleplayer - gm_construct (Sandbox)";
        assert_eq!(
            parse(4000, s, &p),
            ["In game", "Solo", "Sandbox", "gm_construct"]
        );
        p.fields[0] = false;
        p.session = false;
        p.stage = false;
        assert_eq!(parse(4000, s, &p), ["Sandbox"]);
    }
    #[test]
    fn servers() {
        let mut p = Settings::default();
        let s = "Playing on server Test RP - gm_city (DarkRP)";
        assert!(!parse(4000, s, &p).join(" ").contains("Test"));
        p.share_server = true;
        assert!(parse(4000, s, &p).contains(&"Test RP".into()));
        assert!(!parse(4000, "Server: 192.168.1.1:1234", &p)
            .join(" ")
            .contains("192"));
    }
    #[test]
    fn phases() {
        let p = Settings::default();
        for (s, r) in [
            ("In the Main Menu", "Main menu"),
            ("At the Hub", "Hub"),
            ("Local multiplayer", "Local multiplayer"),
            ("In lobby", "Lobby"),
            ("Playing PvE", "PvE"),
            ("PvP match", "PvP"),
        ] {
            assert!(parse(1, s, &p).contains(&r.to_string()));
        }
        assert!(parse(1, "Online", &p).is_empty());
    }
    #[test]
    fn stale() {
        let g = serde_json::json!({"logo":"https://host/apps/99/header.jpg","rich_presence":"Solo","name":"Same"});
        assert!(matching_status(&g, 1, "Same").is_none());
    }
}
