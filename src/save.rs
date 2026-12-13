//! Tiny JSON save file for run progression + stats. No serde needed — the
//! schema is small and fixed, so we hand-roll it.

use crate::game::{Item, RunState, Stats, ALL_ITEMS};
use std::collections::HashMap;

const SAVE_PATH: &str = "save.json";

pub fn load_run() -> RunState {
    let text = match std::fs::read_to_string(SAVE_PATH) {
        Ok(t) => t,
        Err(_) => return RunState::default(),
    };
    parse_run(&text).unwrap_or_default()
}

pub fn save_run(run: &RunState) {
    let _ = std::fs::write(SAVE_PATH, to_json(run));
}

fn to_json(run: &RunState) -> String {
    let items: Vec<String> = run.player_items.iter().map(|i| format!("{:?}", i)).collect();
    let mut per_enemy = String::from("{");
    let mut first = true;
    for (idx, wins) in &run.stats.per_enemy_wins {
        if !first {
            per_enemy.push(',');
        }
        first = false;
        per_enemy.push_str(&format!("\"{}\":{}", idx, wins));
    }
    per_enemy.push('}');
    format!(
        "{{\n  \"unlocked_index\": {},\n  \"chips\": {},\n  \"player_items\": [{}],\n  \"stats\": {{\n    \"duels_played\": {},\n    \"duels_won\": {},\n    \"shots_fired\": {},\n    \"blanks_survived\": {},\n    \"times_died\": {},\n    \"best_streak\": {},\n    \"current_streak\": {},\n    \"total_chips_earned\": {},\n    \"ladders_completed\": {},\n    \"per_enemy_wins\": {}\n  }}\n}}",
        run.unlocked_index,
        run.chips,
        items.join(","),
        run.stats.duels_played,
        run.stats.duels_won,
        run.stats.shots_fired,
        run.stats.blanks_survived,
        run.stats.times_died,
        run.stats.best_streak,
        run.stats.current_streak,
        run.stats.total_chips_earned,
        run.stats.ladders_completed,
        per_enemy,
    )
}

fn parse_run(text: &str) -> Option<RunState> {
    let unlocked_index = extract_int(text, "\"unlocked_index\"")? as usize;
    let chips = extract_int(text, "\"chips\"")?;
    let player_items = parse_items(text);
    let per_enemy_wins = parse_per_enemy(text);
    Some(RunState {
        unlocked_index: unlocked_index.min(6),
        chips,
        player_items,
        stats: Stats {
            duels_played: extract_int(text, "\"duels_played\"").unwrap_or(0),
            duels_won: extract_int(text, "\"duels_won\"").unwrap_or(0),
            shots_fired: extract_int(text, "\"shots_fired\"").unwrap_or(0),
            blanks_survived: extract_int(text, "\"blanks_survived\"").unwrap_or(0),
            times_died: extract_int(text, "\"times_died\"").unwrap_or(0),
            best_streak: extract_int(text, "\"best_streak\"").unwrap_or(0),
            current_streak: extract_int(text, "\"current_streak\"").unwrap_or(0),
            total_chips_earned: extract_int(text, "\"total_chips_earned\"").unwrap_or(0),
            ladders_completed: extract_int(text, "\"ladders_completed\"").unwrap_or(0),
            per_enemy_wins,
        },
    })
}

fn extract_int(text: &str, key: &str) -> Option<i32> {
    let start = text.find(key)? + key.len();
    let rest = &text[start..];
    let colon = rest.find(':')?;
    let number: String = rest[colon + 1..]
        .trim_start()
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '-')
        .collect();
    number.parse().ok()
}

fn parse_items(text: &str) -> Vec<Item> {
    let mut items = Vec::new();
    for item in ALL_ITEMS {
        let name = format!("{:?}", item);
        if text.contains(&format!("\"{}\"", name)) {
            items.push(item);
        }
    }
    items
}

fn parse_per_enemy(text: &str) -> HashMap<usize, i32> {
    let mut map = HashMap::new();
    if let Some(start) = text.find("\"per_enemy_wins\"") {
        let rest = &text[start..];
        if let Some(open) = rest.find('{') {
            if let Some(close) = rest[open..].find('}') {
                let inner = &rest[open + 1..open + close];
                for pair in inner.split(',') {
                    let pair = pair.trim();
                    if pair.is_empty() {
                        continue;
                    }
                    if let Some((k, v)) = pair.split_once(':') {
                        let idx: usize = k.trim().trim_matches('"').parse().unwrap_or(usize::MAX);
                        let wins: i32 = v.trim().parse().unwrap_or(0);
                        if idx != usize::MAX {
                            map.insert(idx, wins);
                        }
                    }
                }
            }
        }
    }
    map
}
