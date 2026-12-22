use std::{collections::BTreeMap, fs, path::PathBuf, time::Duration};
use winreg::{enums::HKEY_CURRENT_USER, RegKey};

pub type Library = BTreeMap<u32, (String, PathBuf)>;
pub fn artwork(id: u32) -> Option<PathBuf> {
    let root: String = steam()?.get_value("SteamPath").ok()?;
    Some(
        PathBuf::from(root)
            .join("appcache/librarycache")
            .join(id.to_string()),
    )
}
pub fn icon_hash(id: u32) -> Option<String> {
    fs::read_dir(artwork(id)?)
        .ok()?
        .flatten()
        .filter_map(|f| {
            let file = f.file_name().into_string().ok()?;
            let hash = file.strip_suffix(".jpg")?;
            (hash.len() == 40 && hash.bytes().all(|c| c.is_ascii_hexdigit()))
                .then(|| hash.to_owned())
        })
        .next()
}
pub fn icon(id: u32) -> Option<String> {
    let hash = icon_hash(id)?;
    Some(format!(
        "https://shared.fastly.steamstatic.com/community_assets/images/apps/{id}/{hash}.jpg"
    ))
}
fn steam() -> Option<RegKey> {
    RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey(r"Software\Valve\Steam")
        .ok()
}
fn field<'a>(s: &'a str, key: &str) -> Option<&'a str> {
    let mut q = s.split('"');
    q.next();
    if q.next()? != key {
        return None;
    }
    q.next();
    q.next()
}
pub fn scan() -> Library {
    let mut games = Library::new();
    let Some(path) = steam().and_then(|k| k.get_value::<String, _>("SteamPath").ok()) else {
        return games;
    };
    let base = PathBuf::from(path).join("steamapps");
    let folders = fs::read_to_string(base.join("libraryfolders.vdf")).unwrap_or_default();
    let mut roots = vec![base];
    for line in folders.lines() {
        if let Some(p) = field(line, "path") {
            let dir = PathBuf::from(p.replace("\\\\", "\\")).join("steamapps");
            if !roots.contains(&dir) {
                roots.push(dir)
            }
        }
    }
    for dir in roots {
        for entry in fs::read_dir(&dir).into_iter().flatten().flatten() {
            let path = entry.path();
            if path.extension().is_none_or(|x| x != "acf") {
                continue;
            }
            let Ok(s) = fs::read_to_string(path) else {
                continue;
            };
            let get = |k| s.lines().find_map(|l| field(l, k));
            if let (Some(id), Some(name), Some(folder)) = (
                get("appid").and_then(|i| i.parse().ok()),
                get("name"),
                get("installdir"),
            ) {
                if folder.contains(['\\', '/']) || folder == ".." {
                    continue;
                }
                games.insert(id, (name.to_owned(), dir.join("common").join(folder)));
            }
        }
    }
    games
}
pub fn active() -> Option<(u32, String)> {
    let k = steam()?;
    let apps = k.open_subkey("Apps").ok()?;
    let current = k.get_value::<u32, _>("RunningAppID").unwrap_or_default();
    let running = |id: u32| {
        let app = apps.open_subkey(id.to_string()).ok()?;
        (app.get_value::<u32, _>("Running").ok()? == 1)
            .then(|| (id, app.get_value::<String, _>("Name").unwrap_or_default()))
    };
    if current != 0 {
        if let Some(a) = running(current) {
            return Some(a);
        }
    }
    apps.enum_keys()
        .flatten()
        .filter_map(|s| s.parse().ok())
        .find_map(running)
}
pub fn lookup(id: u32) -> Option<String> {
    let res = ureq::get(&format!(
        "https://store.steampowered.com/api/appdetails?appids={id}&filters=basic"
    ))
    .timeout(Duration::from_secs(3))
    .call()
    .ok()?;
    use std::io::Read;
    let v: serde_json::Value = serde_json::from_reader(res.into_reader().take(1048576)).ok()?;
    v[id.to_string()]["data"]["name"]
        .as_str()
        .map(str::to_owned)
}
#[test]
fn manifest() {
    assert_eq!(field("  \"name\"\t\"Game 123\"", "name"), Some("Game 123"));
}
