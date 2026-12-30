use super::super::{err, GameState, Reply};
use tap_protocol::ChatChannel;

impl GameState {
    /// Distribui `message` aos destinatários do canal global, da sala ou do grupo.
    /// Recebe o jogador, a sala atual, o canal e o texto; rejeita controlos e jogadores sem grupo.
    pub(in crate::state) fn chat(
        &mut self,
        username: &str,
        room: &str,
        channel: ChatChannel,
        message: &str,
    ) -> Reply {
        if message.chars().any(char::is_control) {
            return err(400, "BAD_MESSAGE");
        }

        let recipients = match channel {
            ChatChannel::Global => self.players.keys().cloned().collect(),
            ChatChannel::Room => self.players_in_room(room),
            ChatChannel::Group => {
                let Some(group) = self.players[username].group.as_ref() else {
                    return err(401, "NOT_IN_GROUP");
                };
                self.groups
                    .get(group)
                    .into_iter()
                    .flatten()
                    .cloned()
                    .collect()
            }
        };

        let (scope, kind) = match channel {
            ChatChannel::Global => ("GLOBAL", "CHAT"),
            ChatChannel::Room => ("ROOM", "CHAT"),
            ChatChannel::Group => ("GROUP", "CHAT"),
        };

        let event = format!("EVT {scope} {kind} {username} {message}");

        // O emissor recebe o OK normal; só os outros destinatários recebem o evento de chat.
        self.send_events(
            recipients
                .into_iter()
                .filter(|name| {
                    return name != username;
                })
                .map(|name| {
                    return (name, event.clone());
                })
                .collect(),
        );

        return Reply {
            line: "OK".into(),
            close: false,
        };
    }
}
