use super::super::{err, GameState, Reply};
use std::collections::HashSet;
use tracing::info;

impl GameState {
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
            _ => err(400, "BAD_GROUP_COMMAND"),
        }
    }
}
