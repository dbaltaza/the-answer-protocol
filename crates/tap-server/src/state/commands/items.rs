use super::super::{err, GameState, Reply};
use crate::world::ItemDef;
use tracing::info;

impl GameState {
    pub(in crate::state) fn take(&mut self, username: &str, room: &str, target: &str) -> Reply {
        let Some(id) = resolve_item(
            &self.data.items,
            target,
            self.room_items
                .get(room)
                .map(Vec::as_slice)
                .unwrap_or_default(),
        ) else {
            return err(404, "ITEM_NOT_FOUND");
        };
        self.room_items
            .get_mut(room)
            .expect("validated room")
            .retain(|value| value != &id);
        self.players
            .get_mut(username)
            .expect("connected player")
            .inventory
            .push(id.clone());
        info!(player = %username, item = %id, room = %room, "item taken");
        self.send_room_event_except(
            room,
            username,
            format!("EVT ROOM ITEM TAKE {username} {id}"),
        );
        Reply {
            line: format!("OK taken={id}"),
            close: false,
        }
    }
}

fn resolve_item(items: &[ItemDef], target: &str, available: &[String]) -> Option<String> {
    items
        .iter()
        .find(|item| {
            available.contains(&item.id)
                && (item.id.eq_ignore_ascii_case(target.trim())
                    || item.name.eq_ignore_ascii_case(target.trim()))
        })
        .map(|item| item.id.clone())
}
