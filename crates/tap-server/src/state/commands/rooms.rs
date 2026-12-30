use super::super::{err, json_reply, GameState, Reply};
use serde_json::json;
use tracing::info;

impl GameState {
    /// Constrói a resposta LOOK com detalhes da sala, jogadores, itens e NPCs.
    /// `room_id` identifica uma sala validada do mundo.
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

    /// Move `username` da sala atual na direção pedida e notifica as salas afetadas.
    /// Devolve `NO_EXIT` se `direction` não corresponder a uma saída.
    pub(in crate::state) fn move_player(
        &mut self,
        username: &str,
        old_room: &str,
        direction: &str,
    ) -> Reply {
        let dest = self
            .data
            .rooms
            .iter()
            .find(|r| r.id == old_room)
            .and_then(|r| {
                r.exits
                    .iter()
                    .find(|(d, _)| d.eq_ignore_ascii_case(direction))
                    .map(|(_, dest)| dest.clone())
            });
        let Some(dest) = dest else {
            return err(301, "NO_EXIT");
        };
        let player = self.players.get_mut(username).expect("connected player");
        player.room = dest.clone();
        player.combat = None;
        let mut events = self
            .players_in_room(old_room)
            .into_iter()
            .map(|n| (n, format!("EVT ROOM PRESENCE LEAVE {username}")))
            .collect::<Vec<_>>();
        events.extend(
            self.players_in_room(&dest)
                .into_iter()
                .filter(|n| n != username)
                .map(|n| (n, format!("EVT ROOM PRESENCE ENTER {username}"))),
        );
        self.send_events(events);
        info!(player = %username, from = %old_room, to = %dest, "player moved");
        Reply {
            line: format!("OK room={dest}"),
            close: false,
        }
    }
}
