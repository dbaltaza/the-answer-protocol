use super::super::{err, json_reply, GameState, Reply};
use serde_json::json;
use tracing::{info, warn};
const PLAYER_DAMAGE: i32 = 10;

impl GameState {
    /// Devolve o diálogo de um NPC identificado pelo id ou nome dentro da sala atual.
    /// `room` limita a procura aos NPCs presentes nessa sala.
    pub(in crate::state) fn talk(&self, room: &str, target: &str) -> Reply {
        let Some(npc) = self.data.npcs.iter().find(|npc| {
            return self.npc_rooms.get(&npc.id).is_some_and(|r| {
                return r == room;
            }) && (npc.id.eq_ignore_ascii_case(target)
                || npc.name.eq_ignore_ascii_case(target));
        }) else {
            return err(404, "NPC_NOT_FOUND");
        };

        info!(npc = %npc.id, room = %room, "player talked to NPC");
        return json_reply(json!({"npc":npc.id,"dialogue":npc.dialogue}));
    }

    /// Aplica um ataque do jogador a um NPC hostil da sala e atualiza combate, HP e quests.
    /// Pode gerar eventos de combate e respawn; devolve o resultado em JSON ou um erro de regra.
    pub(in crate::state) fn attack(&mut self, username: &str, room: &str, target: &str) -> Reply {
        let Some(npc) = self.data.npcs.iter().find(|npc| {
            return self.npc_rooms.get(&npc.id).is_some_and(|r| {
                return r == room;
            }) && (npc.id.eq_ignore_ascii_case(target)
                || npc.name.eq_ignore_ascii_case(target));
        }) else {
            return err(404, "NPC_NOT_FOUND");
        };

        if npc.role != "enemy" {
            return err(405, "NPC_NOT_HOSTILE");
        }

        let id = npc.id.clone();
        let hp = self.npc_hp.get_mut(&id).expect("known NPC");

        if *hp <= 0 {
            return err(404, "NPC_NOT_FOUND");
        }

        *hp = (*hp - PLAYER_DAMAGE).max(0);
        let npc_hp = *hp;
        let mut respawn_room = None;
        let quest_ids = self.players[username]
            .quests
            .iter()
            .filter(|(_, s)| {
                return *s == "active";
            })
            .map(|(id, _)| {
                return id.clone();
            })
            .collect::<Vec<_>>();

        if npc_hp == 0 {
            self.players.get_mut(username).unwrap().combat = None;
            for quest_id in quest_ids {
                if let Some(quest) = self
                    .data
                    .quests
                    .iter()
                    .find(|q| {
                        return q.id == quest_id
                            && q.kind == "defeat"
                            && q.target_npc.as_deref() == Some(id.as_str());
                    })
                    .cloned()
                {
                    self.complete_quest(username, &quest, false);
                }
            }

            self.send_room_event_except(
                room,
                username,
                format!("EVT ROOM COMBAT {username} defeated={id}"),
            );

            info!(player = %username, npc = %id, "combat ended; NPC defeated");
        } else {
            let hit = 25;
            // O contra-ataque só acontece se o NPC sobreviver ao golpe do jogador.
            let respawned = {
                let player = self.players.get_mut(username).expect("connected player");
                player.combat = Some(id.clone());
                player.hp = (player.hp - hit).max(0);
                if player.hp == 0 {
                    player.hp = 50;
                    player.room = self.data.safe_respawn_room.clone();
                    player.combat = None;
                    true
                } else {
                    false
                }
            };

            if respawned {
                self.send_room_event_except(
                    room,
                    username,
                    format!("EVT ROOM PRESENCE LEAVE {username}"),
                );
                let safe_room = self.data.safe_respawn_room.clone();
                respawn_room = Some(safe_room.clone());
                self.send_room_event_except(
                    &safe_room,
                    username,
                    format!("EVT ROOM PRESENCE ENTER {username}"),
                );
                self.send_room_event_except(
                    room,
                    username,
                    format!("EVT ROOM COMBAT {username} respawned"),
                );
                warn!(player = %username, "player defeated and respawned with reduced health");
            }
        }

        let player_hp = self.players[username].hp;
        self.send_room_event_except(room, username, format!("EVT ROOM COMBAT {username} attacked={id} damage={PLAYER_DAMAGE} npc_hp={npc_hp} player_hp={player_hp}"));
        info!(player = %username, npc = %id, damage = PLAYER_DAMAGE, npc_hp, player_hp, "combat result");
        let mut response = json!({"attacker_hp":player_hp,"target_hp":npc_hp,"damage":PLAYER_DAMAGE,"status":if npc_hp == 0 {"victory"} else {"combat"}});
        if let Some(room) = respawn_room {
            response["respawn_room"] = json!(room);
        }

        return json_reply(response);
    }
}
