use super::super::{err, GameState, Reply};
use tap_protocol::ChatChannel;

impl GameState {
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
        Reply {
            line: "OK".into(),
            close: false,
        }
    }
}
