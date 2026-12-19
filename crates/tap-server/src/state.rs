use crate::world::WorldData;
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use tap_protocol::ClientCommand;
use tokio::sync::mpsc;
use tracing::{info, warn};

const START_HP: i32 = 100;

#[derive(Debug, Clone)]
struct Player {
    room: String,
    hp: i32,
    combat: Option<String>,
    inventory: Vec<String>,
    quests: HashMap<String, String>,
    group: Option<String>,
    invites: HashSet<String>,
    tx: mpsc::Sender<String>,
}

#[derive(Debug)]
pub struct GameState {
    pub data: WorldData,
    players: HashMap<String, Player>,
    room_items: HashMap<String, Vec<String>>,
    npc_hp: HashMap<String, i32>,
    npc_rooms: HashMap<String, String>,
    groups: HashMap<String, HashSet<String>>,
    next_group: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reply {
    pub line: String,
    pub close: bool,
}
