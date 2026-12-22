use super::super::{err, json_reply, GameState, Reply};
use serde_json::json;
use tracing::info;

impl GameState {
    pub(in crate::state) fn look(&self, room_id: &str) -> Reply {
        let room = self
            .data
            .rooms
            .iter()
            .find(|r| r.id == room_id)
            .expect("validated room");
        let items = self.room_items.get(room_id).cloned().unwrap_or_default();
        let mut exits = serde_json::Map::new();
        for (dir, dest) in &room.exits {
            exits.insert(dir.clone(), json!(dest));
        }
        let mut npcs = self
            .npc_rooms
            .iter()
            .filter(|(_, place)| place.as_str() == room_id)
            .map(|(id, _)| id.clone())
            .collect::<Vec<_>>();
        npcs.sort();
        json_reply(
            json!({"room":{"id":room.id,"name":room.name,"description":room.description,"exits":exits},"players":self.players_in_room(room_id),"items":items,"npcs":npcs}),
        )
    }

}
