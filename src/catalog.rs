use serde::Deserialize;
use std::{collections::HashMap, sync::LazyLock};

#[derive(Deserialize)]
pub struct Game {
    pub app_id: String,
    pub name: String,
    pub category: String,
    pub peak: u32,
}
#[derive(Deserialize)]
struct Catalog {
    games: Vec<Game>,
}
pub static GAMES: LazyLock<HashMap<u32, Game>> = LazyLock::new(|| {
    let data: Catalog =
        serde_json::from_str(include_str!("../games.json")).expect("Invalid catalog");
    data.games
        .into_iter()
        .map(|g| (g.app_id.parse().expect("Invalid Steam ID"), g))
        .collect()
});

// Recognize explicit activity phrases only. A genre does not imply a live mode.
pub fn mode(id: u32, text: &str) -> Option<&'static str> {
    let game = GAMES.get(&id)?;
    let specific: &[&str] = match id {
        730 => &[
            "Premier",
            "Wingman",
            "Arms Race",
            "Deathmatch",
            "Competitive",
            "Casual",
        ],
        570 => &["All Pick", "Turbo", "Captain's Mode", "Ability Draft"],
        4000 => &[
            "Trouble in Terrorist Town",
            "DarkRP",
            "Prop Hunt",
            "TTT",
            "Sandbox",
        ],
        252490 => &["Building", "Raiding", "Gathering", "Wounded"],
        322170 => &[
            "Practice Mode",
            "Level Editor",
            "Normal Mode",
            "Platformer Mode",
        ],
        440 => &[
            "Mann vs Machine",
            "Payload",
            "King of the Hill",
            "Capture the Flag",
        ],
        291550 => &["Ranked 1v1", "Ranked 2v2", "Free for All"],
        413150 => &["Fishing", "Mining", "Farming"],
        945360 => &["Hide and Seek", "Classic"],
        108600 => &["Apocalypse", "Survivor", "Builder"],
        1172470 => &["Trios", "Duos", "Mixtape", "Firing Range"],
        252950 => &["Doubles", "Standard", "Hoops", "Rumble"],
        620 => &["Community Test Chambers", "Challenge Mode"],
        105600 => &["Journey Mode", "Expert Mode", "Master Mode"],
        _ => &[],
    };
    let shared: &[&str] = match game.category.as_str() {
        "Racing" => &[
            "Time Trial",
            "Qualifying",
            "Free Roam",
            "Racing",
            "Drifting",
        ],
        "Battle royale" => &["Battle Royale", "Duos", "Squads", "Trios"],
        "Tactical shooter" | "Shooter" | "Hero shooter" => &[
            "Team Deathmatch",
            "Deathmatch",
            "Capture the Flag",
            "Ranked",
            "Competitive",
            "Quick Play",
            "Training",
        ],
        "MOBA" | "Combat" | "Sports" => {
            &["Ranked", "Unranked", "Tournament", "Practice", "Quick Play"]
        }
        "Survival" | "Sandbox" => &[
            "Creative Mode",
            "Survival Mode",
            "Building",
            "Exploring",
            "Crafting",
        ],
        "MMO" | "Action RPG" | "RPG" => &["Dungeon", "Raid", "Questing", "Exploring", "Campaign"],
        "Strategy" | "Simulation" | "Automation" => {
            &["Skirmish", "Campaign", "Free Play", "Scenario", "Tutorial"]
        }
        "Platformer" | "Puzzle" | "Arcade" => &[
            "Level Editor",
            "Challenge Mode",
            "Practice Mode",
            "Time Trial",
        ],
        "Cards" | "Roguelike" => &["Daily Challenge", "Daily Run", "Endless Mode", "Draft"],
        "Extraction" => &["In Raid", "Extracting", "Scav Run", "Stash"],
        "Party" | "Co-op" | "Horror" | "Adventure" => &[
            "Story Mode",
            "Challenge Mode",
            "Expedition",
            "Campaign",
            "Tutorial",
        ],
        _ => &[],
    };
    let words = format!(
        " {} ",
        text.split(|c: char| !c.is_ascii_alphanumeric() && c != '\'')
            .filter(|w| !w.is_empty())
            .collect::<Vec<_>>()
            .join(" ")
            .to_ascii_lowercase()
    );
    specific
        .iter()
        .chain(shared)
        .copied()
        .find(|mode| words.contains(&format!(" {} ", mode.to_ascii_lowercase())))
}

#[test]
fn catalog_and_modes() {
    assert_eq!(GAMES.len(), 200);
    assert!(GAMES.values().all(|g| g.peak > 0 && !g.name.is_empty()));
    assert_eq!(mode(1551360, "Playing - Time Trial"), Some("Time Trial"));
    assert_eq!(mode(322170, "In Level Editor"), Some("Level Editor"));
    assert_eq!(mode(730, "NotCompetitive"), None);
    assert_eq!(mode(252490, "Online"), None);
    assert_eq!(mode(u32::MAX, "Ranked"), None);
}
