use super::super::{err, GameState, Reply};
use crate::world::ItemDef;
use tracing::info;

impl GameState {
    /// Retira da sala o item identificado por id ou nome e coloca-o no inventário do jogador.
    /// Também verifica e completa quests fetch que exigem esse item.
    pub(in crate::state) fn take(&mut self, username: &str, room: &str, target: &str) -> Reply {
        let Some(id) = resolve_item(
            &self.data.items,
            target,
            self.room_items
                .get(room)
                .map(|items| {
                    return Vec::as_slice(items);
                })
                .unwrap_or_default(),
        ) else {
            return err(404, "ITEM_NOT_FOUND");
        };

        self.room_items
            .get_mut(room)
            .expect("validated room")
            .retain(|value| {
                return value != &id;
            });
        self.players
            .get_mut(username)
            .expect("connected player")
            .inventory
            .push(id.clone());

        info!(player = %username, item = %id, room = %room, "item taken");

        let mut out = vec![];
        let active = self.players[username]
            .quests
            .iter()
            .filter(|(_, status)| {
                return *status == "active";
            })
            .map(|(id, _)| {
                return id.clone();
            })
            .collect::<Vec<_>>();

        for quest_id in active {
            let quest = self
                .data
                .quests
                .iter()
                .find(|q| {
                    return q.id == quest_id;
                })
                .expect("known quest")
                .clone();
            if quest.kind == "fetch" && quest.required_item.as_deref() == Some(id.as_str()) {
                self.complete_quest(username, &quest, true);
                out.push(format!("EVT ROOM QUEST {username} completed={}", quest.id));
            }
        }

        self.send_room_event_except(
            room,
            username,
            format!("EVT ROOM ITEM TAKE {username} {id}"),
        );

        for event in out {
            self.send_room_event_except(room, username, event);
        }

        return Reply {
            line: format!("OK taken={id}"),
            close: false,
        };
    }

    /// Remove do inventário o item identificado por id ou nome e coloca-o na sala atual.
    pub(in crate::state) fn drop_item(
        &mut self,
        username: &str,
        room: &str,
        target: &str,
    ) -> Reply {
        let Some(id) = resolve_item(&self.data.items, target, &self.players[username].inventory)
        else {
            return err(404, "ITEM_NOT_IN_INVENTORY");
        };

        self.players
            .get_mut(username)
            .expect("connected player")
            .inventory
            .retain(|v| {
                return v != &id;
            });

        self.room_items
            .get_mut(room)
            .expect("validated room")
            .push(id.clone());

        info!(player = %username, item = %id, room = %room, "item dropped");
        self.send_room_event_except(
            room,
            username,
            format!("EVT ROOM ITEM DROP {username} {id}"),
        );

        return Reply {
            line: format!("OK dropped={id}"),
            close: false,
        };
    }
}

/// Procura `target` por id ou nome apenas entre os ids atualmente disponíveis.
fn resolve_item(items: &[ItemDef], target: &str, available: &[String]) -> Option<String> {
    // Aceita id ou nome, mas só resolve itens que estejam no local indicado pelo chamador.
    return items
        .iter()
        .find(|item| {
            return available.contains(&item.id)
                && (item.id.eq_ignore_ascii_case(target.trim())
                    || item.name.eq_ignore_ascii_case(target.trim()));
        })
        .map(|item| {
            return item.id.clone();
        });
}
