use super::super::{err, json_reply, GameState, Reply};
use serde_json::json;
use tracing::{info, warn};
const PLAYER_DAMAGE: i32 = 10;

impl GameState {
    pub(in crate::state) fn talk(&self, room: &str, target: &str) -> Reply {
        let Some(npc) = self.data.npcs.iter().find(|npc| {
            self.npc_rooms.get(&npc.id).is_some_and(|r| r == room)
                && (npc.id.eq_ignore_ascii_case(target) || npc.name.eq_ignore_ascii_case(target))
        }) else {
            return err(404, "NPC_NOT_FOUND");
        };
        info!(npc = %npc.id, room = %room, "player talked to NPC");
        json_reply(json!({"npc":npc.id,"dialogue":npc.dialogue}))
    }

}
