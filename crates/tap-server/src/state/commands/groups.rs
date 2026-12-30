use super::super::{err, GameState, Reply};
use std::collections::HashSet;
use tracing::info;

impl GameState {
    /// Executa CREATE, INVITE, JOIN ou LEAVE a partir de `args` para o jogador indicado.
    /// Valida pertença e convites e envia eventos aos membros afetados.
    pub(in crate::state) fn group(&mut self, username: &str, args: &str) -> Reply {
        let mut words = args.splitn(2, char::is_whitespace);
        let action = words.next().unwrap_or_default().to_ascii_uppercase();
        let value = words.next().unwrap_or_default().trim();
        match action.as_str() {
            "CREATE" => {
                if self.players[username].group.is_some() {
                    return err(402, "ALREADY_IN_GROUP");
                }
                let id = format!("group.{}", self.next_group);
                self.next_group += 1;
                self.groups
                    .insert(id.clone(), HashSet::from([username.to_owned()]));
                self.players.get_mut(username).unwrap().group = Some(id.clone());
                info!(player = %username, group = %id, "group created");
                Reply {
                    line: format!("OK group={id}"),
                    close: false,
                }
            }
            "INVITE" => {
                let Some(group) = self.players[username].group.clone() else {
                    return err(401, "NOT_IN_GROUP");
                };
                if value.is_empty() || !self.players.contains_key(value) {
                    return err(404, "PLAYER_NOT_FOUND");
                }
                if self.players[value].group.as_deref() == Some(group.as_str()) {
                    return err(402, "ALREADY_IN_GROUP");
                }
                self.players
                    .get_mut(value)
                    .unwrap()
                    .invites
                    .insert(group.clone());
                self.send_to(value, format!("EVT GROUP INVITE {username} {group}"));
                info!(player = %username, target = %value, group = %group, "group invitation sent");
                Reply {
                    line: "OK".into(),
                    close: false,
                }
            }
            "JOIN" => {
                let Some((group, _)) = self
                    .groups
                    .iter()
                    .find(|(id, _)| id.eq_ignore_ascii_case(value))
                else {
                    return err(404, "GROUP_NOT_FOUND");
                };
                // Conhecer o id do grupo não basta: só um convite permite entrar.
                if !self.players[username].invites.contains(group) {
                    return err(403, "INVITE_REQUIRED");
                }
                if self.players[username].group.is_some() {
                    return err(402, "ALREADY_IN_GROUP");
                }
                let group = group.clone();
                self.players
                    .get_mut(username)
                    .unwrap()
                    .invites
                    .remove(&group);
                self.groups.get_mut(&group).unwrap().insert(username.into());
                self.players.get_mut(username).unwrap().group = Some(group.clone());
                self.send_group_event_except(
                    &group,
                    username,
                    format!("EVT GROUP JOIN {username}"),
                );
                info!(player = %username, group = %group, "player joined group");
                Reply {
                    line: format!("OK group={group}"),
                    close: false,
                }
            }
            "LEAVE" => {
                let Some(group) = self.players.get_mut(username).unwrap().group.take() else {
                    return err(401, "NOT_IN_GROUP");
                };
                if let Some(members) = self.groups.get_mut(&group) {
                    members.remove(username);
                }
                self.send_group_event_except(
                    &group,
                    username,
                    format!("EVT GROUP LEAVE {username}"),
                );
                if self.groups.get(&group).is_some_and(HashSet::is_empty) {
                    self.groups.remove(&group);
                }
                info!(player = %username, group = %group, "player left group");
                Reply {
                    line: "OK".into(),
                    close: false,
                }
            }
            _ => err(400, "BAD_GROUP_COMMAND"),
        }
    }
}
