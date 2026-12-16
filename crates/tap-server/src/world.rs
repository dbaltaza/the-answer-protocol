use serde::Deserialize;
use std::{
    collections::{HashMap, HashSet},
    fs,
    path::Path,
};

#[derive(Debug, Clone, Deserialize)]
pub struct WorldData {
    pub spawn_room: String,
    pub safe_respawn_room: String,
    pub rooms: Vec<RoomDef>,
    pub items: Vec<ItemDef>,
    pub npcs: Vec<NpcDef>,
    pub quests: Vec<QuestDef>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RoomDef {
    pub id: String,
    pub name: String,
    pub description: String,
    pub exits: HashMap<String, String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ItemDef {
    pub id: String,
    pub name: String,
    pub description: String,
    pub initial_room: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct NpcDef {
    pub id: String,
    pub name: String,
    pub role: String,
    pub room: String,
    pub hp: i32,
    pub dialogue: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct QuestDef {
    pub id: String,
    pub title: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub giver_npc: String,
    pub required_item: Option<String>,
    pub target_npc: Option<String>,
    pub reward_item: Option<String>,
}

fn unique<'a, T>(
    values: &'a [T],
    id: impl Fn(&'a T) -> &'a String,
    kind: &str,
) -> Result<HashMap<String, &'a T>, String> {
    let mut result = HashMap::new();
    for value in values {
        let key = id(value);
        if key.trim().is_empty() || result.insert(key.clone(), value).is_some() {
            return Err(format!("duplicate or empty {kind} id: {key}"));
        }
    }
    Ok(result)
}
