use super::super::{err, json_reply, GameState, Reply};
use crate::world::QuestDef;
use serde_json::json;
use tracing::info;

impl GameState {
    /// Ativa a quest disponível dada por um NPC presente na sala.
    /// `target` pode ser o id ou o nome do NPC; devolve erro se não houver quest disponível.
    pub(in crate::state) fn quest(&mut self, username: &str, room: &str, target: &str) -> Reply {
        let Some(npc) = self.data.npcs.iter().find(|n| {
            return self.npc_rooms.get(&n.id).is_some_and(|r| {
                return r == room;
            }) && (n.id.eq_ignore_ascii_case(target)
                || n.name.eq_ignore_ascii_case(target));
        }) else {
            return err(404, "NPC_NOT_FOUND");
        };

        let Some(quest) = self.data.quests.iter().find(|q| {
            return q.giver_npc == npc.id
                && self.players[username].quests.get(&q.id).map_or(true, |s| {
                    return s != "completed";
                });
        }) else {
            return err(406, "NO_QUEST_AVAILABLE");
        };

        self.players
            .get_mut(username)
            .expect("connected player")
            .quests
            .insert(quest.id.clone(), "active".into());

        info!(player = %username, quest = %quest.id, "quest activated");
        return json_reply(
            json!({"quest_id":quest.id,"description":quest.title,"reward":quest.reward_item,"status":"active"}),
        );
    }

    /// Marca `quest` como concluída, consome o item requerido se pedido e atribui a recompensa.
    /// `consume_required` permite quests de entrega consumirem o item, sem afetar quests de combate.
    pub(in crate::state) fn complete_quest(
        &mut self,
        username: &str,
        quest: &QuestDef,
        consume_required: bool,
    ) {
        let reward = quest.reward_item.clone();
        let required = quest.required_item.clone();
        let player = self.players.get_mut(username).expect("connected player");
        player.quests.insert(quest.id.clone(), "completed".into());
        if consume_required {
            if let Some(required) = &required {
                player.inventory.retain(|id| {
                    return id != required;
                });
            }
        }

        if let Some(reward) = reward {
            // A recompensa é única no mundo; não a duplica se já estiver no inventário de alguém.
            if !self.players.values().any(|player| {
                return player.inventory.contains(&reward);
            }) {
                for items in self.room_items.values_mut() {
                    items.retain(|id| {
                        return id != &reward;
                    });
                }
                self.players
                    .get_mut(username)
                    .unwrap()
                    .inventory
                    .push(reward);
            }
        }

        info!(player = %username, quest = %quest.id, "quest completed");
    }
}
