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

impl WorldData {
    /// Lê o JSON em `path`, descodifica-o e valida as referências do mundo.
    /// Devolve os dados carregados ou uma mensagem com o erro de leitura, JSON ou validação.
    pub fn load(path: impl AsRef<Path>) -> Result<Self, String> {
        let path = path.as_ref();
        let raw = fs::read_to_string(path).map_err(|err| {
            return format!("cannot read world {}: {err}", path.display());
        })?;
        let data: Self = serde_json::from_str(&raw).map_err(|err| {
            return format!("invalid world JSON {}: {err}", path.display());
        })?;

        data.validate()?;

        return Ok(data);
    }

    /// Verifica unicidade, referências, regras mínimas e conectividade do mapa.
    /// Devolve `Ok(())` se o mundo estiver pronto para iniciar ou uma descrição do primeiro erro encontrado.
    pub fn validate(&self) -> Result<(), String> {
        let rooms: HashMap<_, _> = unique(
            &self.rooms,
            |v| {
                return &v.id;
            },
            "room",
        )?;
        let items: HashMap<_, _> = unique(
            &self.items,
            |v| {
                return &v.id;
            },
            "item",
        )?;
        let npcs: HashMap<_, _> = unique(
            &self.npcs,
            |v| {
                return &v.id;
            },
            "NPC",
        )?;
        let _quests = unique(
            &self.quests,
            |v| {
                return &v.id;
            },
            "quest",
        )?;

        if rooms.len() < 8 {
            return Err("world requires at least 8 rooms".into());
        }

        if !rooms.contains_key(&self.spawn_room) {
            return Err("spawn_room does not exist".into());
        }

        if !rooms.contains_key(&self.safe_respawn_room) {
            return Err("safe_respawn_room does not exist".into());
        }

        for room in &self.rooms {
            if room.id.trim().is_empty()
                || room.name.trim().is_empty()
                || room.description.trim().is_empty()
            {
                return Err(format!(
                    "room {} has an empty id, name, or description",
                    room.id
                ));
            }

            for (direction, dest) in &room.exits {
                if direction.trim().is_empty()
                    || direction.chars().any(|character| {
                        return char::is_whitespace(character);
                    })
                {
                    return Err(format!("room {} has an invalid exit direction", room.id));
                }
                if !rooms.contains_key(dest) {
                    return Err(format!("room {} exits to missing room {dest}", room.id));
                }
            }
        }

        for item in &self.items {
            if item.id.trim().is_empty()
                || item.name.trim().is_empty()
                || item.description.trim().is_empty()
            {
                return Err(format!(
                    "item {} has an empty id, name, or description",
                    item.id
                ));
            }

            if let Some(room) = &item.initial_room {
                if !rooms.contains_key(room) {
                    return Err(format!("item {} starts in missing room {room}", item.id));
                }
            }
        }

        let mut item_names = HashSet::new();

        for item in &self.items {
            if !item_names.insert(item.name.to_lowercase()) {
                return Err(format!("duplicate item display name: {}", item.name));
            }
        }

        let mut npc_names = HashSet::new();

        for npc in &self.npcs {
            if npc.name.trim().is_empty()
                || npc.role.trim().is_empty()
                || npc.dialogue.trim().is_empty()
            {
                return Err(format!(
                    "NPC {} has an empty name, role, or dialogue",
                    npc.id
                ));
            }

            if !npc_names.insert(npc.name.to_lowercase()) {
                return Err(format!("duplicate NPC display name: {}", npc.name));
            }

            if !rooms.contains_key(&npc.room) {
                return Err(format!(
                    "NPC {} references missing room {}",
                    npc.id, npc.room
                ));
            }

            if npc.hp <= 0 {
                return Err(format!("NPC {} must have positive HP", npc.id));
            }
        }

        for quest in &self.quests {
            if quest.title.trim().is_empty() {
                return Err(format!("quest {} has an empty title", quest.id));
            }

            if !matches!(quest.kind.as_str(), "fetch" | "defeat") {
                return Err(format!(
                    "quest {} has unsupported type {}",
                    quest.id, quest.kind
                ));
            }

            if !npcs.contains_key(&quest.giver_npc) {
                return Err(format!("quest {} references missing giver", quest.id));
            }

            if let Some(id) = &quest.required_item {
                if !items.contains_key(id) {
                    return Err(format!("quest {} references missing item {id}", quest.id));
                }
            }

            if let Some(id) = &quest.reward_item {
                if !items.contains_key(id) {
                    return Err(format!("quest {} references missing reward {id}", quest.id));
                }
            }

            if let Some(id) = &quest.target_npc {
                if !npcs.contains_key(id) {
                    return Err(format!("quest {} references missing NPC {id}", quest.id));
                }
            }

            if quest.kind == "fetch" && quest.required_item.is_none() {
                return Err(format!("fetch quest {} has no required item", quest.id));
            }

            if quest.kind == "defeat" && quest.target_npc.is_none() {
                return Err(format!("defeat quest {} has no target NPC", quest.id));
            }
        }

        if self
            .items
            .iter()
            .filter(|v| {
                return v.initial_room.is_some();
            })
            .count()
            < 2
            || self.items.len() < 4
        {
            return Err(
                "world requires at least 4 distinct items, including 2 obtainable items".into(),
            );
        }

        if self
            .npcs
            .iter()
            .map(|v| {
                return v.role.as_str();
            })
            .collect::<HashSet<_>>()
            .len()
            < 3
        {
            return Err("world requires at least 3 distinct NPC roles".into());
        }

        if self.quests.len() < 2 {
            return Err("world requires at least 2 quests".into());
        }

        let mut reached = HashSet::new();
        let mut todo = vec![self.spawn_room.as_str()];

        while let Some(room) = todo.pop() {
            if reached.insert(room) {
                todo.extend(rooms[room].exits.values().map(String::as_str));
            }
        }

        if reached.len() != rooms.len() {
            return Err("all rooms must be reachable from spawn_room".into());
        }

        if !self.rooms.iter().any(|r| {
            return r.exits.len() >= 3;
        }) {
            return Err("world requires an optional branch (a room with at least 3 exits)".into());
        }

        // Kahn remove salas sem predecessores; sobrar alguma significa que há um ciclo.
        let mut indegree: HashMap<&str, usize> = rooms
            .keys()
            .map(|id| {
                return (id.as_str(), 0);
            })
            .collect();

        for room in &self.rooms {
            for dest in room.exits.values() {
                *indegree
                    .get_mut(dest.as_str())
                    .expect("validated destination") += 1;
            }
        }

        let mut acyclic = indegree
            .iter()
            .filter(|(_, degree)| {
                return **degree == 0;
            })
            .map(|(id, _)| {
                return *id;
            })
            .collect::<Vec<_>>();

        let mut removed = 0;

        while let Some(room_id) = acyclic.pop() {
            removed += 1;
            for dest in rooms[room_id].exits.values() {
                let degree = indegree
                    .get_mut(dest.as_str())
                    .expect("validated destination");
                *degree -= 1;
                if *degree == 0 {
                    acyclic.push(dest);
                }
            }
        }

        if removed == rooms.len() {
            return Err("room graph requires at least one loop".into());
        }

        return Ok(());
    }
}

/// Cria um índice por id e rejeita ids vazios ou repetidos.
/// `values` fornece os elementos, `id` extrai o respetivo id e `kind` identifica o tipo no erro.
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

    return Ok(result);
}
