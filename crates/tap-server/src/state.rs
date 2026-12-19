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
