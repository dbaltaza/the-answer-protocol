//! Shared RFC 42TAP protocol types, parser, and formatter.

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Protocol version advertised during the initial server greeting.
pub const PROTOCOL_VERSION: u8 = 1;

/// Chat channels defined by RFC 42TAP.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ChatChannel {
    Global,
    Room,
    Group,
}

/// Every client command required by the subject specification.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClientCommand {
    Connect {
        username: String,
    },
    Look,
    Move {
        direction: String,
    },
    Chat {
        channel: ChatChannel,
        message: String,
    },
    Take {
        target: String,
    },
    Drop {
        target: String,
    },
    Inventory,
    Talk {
        npc: String,
    },
    Attack {
        target: String,
    },
    Status,
    Quest {
        args: String,
    },
    Quests,
    Who,
    Group {
        args: String,
    },
    Quit,
}

/// Errors produced when parsing incoming protocol lines.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum ProtocolError {
    #[error("empty command line")]
    EmptyCommand,
    #[error("unknown command: {0}")]
    UnknownCommand(String),
    #[error("missing required argument for {0}")]
    MissingArgument(&'static str),
    #[error("invalid chat channel: {0}")]
    InvalidChannel(String),
}

/// Room payload returned by `LOOK`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LookPayload {
    pub room: RoomSummary,
    pub players: Vec<String>,
    pub items: Vec<String>,
    pub npcs: Vec<String>,
}

/// Basic room details inside `LookPayload`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoomSummary {
    pub id: String,
    pub name: String,
    pub description: String,
    pub exits: Vec<String>,
}

/// Dialogue payload returned by `TALK`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TalkPayload {
    pub npc: String,
    pub dialogue: String,
}

/// Presence counter payload returned by `WHO`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WhoPayload {
    pub room: Vec<String>,
    pub server: usize,
}

impl ClientCommand {
    /// Parse a single `\n`-stripped UTF-8 line into a [`ClientCommand`].
    pub fn parse(line: &str) -> Result<Self, ProtocolError> {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            return Err(ProtocolError::EmptyCommand);
        }

        let mut parts = trimmed.splitn(2, char::is_whitespace);
        let verb = parts.next().unwrap_or_default().to_ascii_uppercase();
        let rest = parts.next().map(str::trim).unwrap_or_default();

        // Cada braço valida os argumentos e constrói o tipo correspondente.
        return match verb.as_str() {
            "CONNECT" => {
                if rest.is_empty() {
                    return Err(ProtocolError::MissingArgument("CONNECT"));
                }
                Ok(Self::Connect {
                    username: rest.to_owned(),
                })
            }
            "LOOK" => Ok(Self::Look),
            "MOVE" => {
                if rest.is_empty() {
                    return Err(ProtocolError::MissingArgument("MOVE"));
                }
                Ok(Self::Move {
                    direction: rest.to_owned(),
                })
            }
            "CHAT" => {
                let mut chat_parts = rest.splitn(2, char::is_whitespace);
                let raw_channel = chat_parts.next().unwrap_or_default();
                let message = chat_parts.next().map(str::trim).unwrap_or_default();

                if raw_channel.is_empty() || message.is_empty() {
                    return Err(ProtocolError::MissingArgument("CHAT"));
                }

                let channel = match raw_channel.to_ascii_uppercase().as_str() {
                    "GLOBAL" => ChatChannel::Global,
                    "ROOM" => ChatChannel::Room,
                    "GROUP" => ChatChannel::Group,
                    other => return Err(ProtocolError::InvalidChannel(other.to_owned())),
                };
                Ok(Self::Chat {
                    channel,
                    message: message.to_owned(),
                })
            }
            "TAKE" => {
                if rest.is_empty() {
                    return Err(ProtocolError::MissingArgument("TAKE"));
                }
                Ok(Self::Take {
                    target: rest.to_owned(),
                })
            }
            "DROP" => {
                if rest.is_empty() {
                    return Err(ProtocolError::MissingArgument("DROP"));
                }
                Ok(Self::Drop {
                    target: rest.to_owned(),
                })
            }
            "INVENTORY" => Ok(Self::Inventory),
            "TALK" => {
                if rest.is_empty() {
                    return Err(ProtocolError::MissingArgument("TALK"));
                }
                Ok(Self::Talk {
                    npc: rest.to_owned(),
                })
            }
            "ATTACK" => {
                if rest.is_empty() {
                    return Err(ProtocolError::MissingArgument("ATTACK"));
                }
                Ok(Self::Attack {
                    target: rest.to_owned(),
                })
            }
            "STATUS" => Ok(Self::Status),
            "QUEST" => Ok(Self::Quest {
                args: rest.to_owned(),
            }),
            "QUESTS" => Ok(Self::Quests),
            "WHO" => Ok(Self::Who),
            "GROUP" => Ok(Self::Group {
                args: rest.to_owned(),
            }),
            "QUIT" => Ok(Self::Quit),
            _ => Err(ProtocolError::UnknownCommand(verb)),
        };
    }

    /// Format the command as a `\n`-terminated wire packet.
    #[must_use]
    pub fn to_wire_line(&self) -> String {
        return match self {
            Self::Connect { username } => format!("CONNECT {username}\n"),
            Self::Look => "LOOK\n".to_owned(),
            Self::Move { direction } => format!("MOVE {direction}\n"),
            Self::Chat { channel, message } => {
                let chan = match channel {
                    ChatChannel::Global => "GLOBAL",
                    ChatChannel::Room => "ROOM",
                    ChatChannel::Group => "GROUP",
                };
                format!("CHAT {chan} {message}\n")
            }
            Self::Take { target } => format!("TAKE {target}\n"),
            Self::Drop { target } => format!("DROP {target}\n"),
            Self::Inventory => "INVENTORY\n".to_owned(),
            Self::Talk { npc } => format!("TALK {npc}\n"),
            Self::Attack { target } => format!("ATTACK {target}\n"),
            Self::Status => "STATUS\n".to_owned(),
            Self::Quest { args } if args.is_empty() => "QUEST\n".to_owned(),
            Self::Quest { args } => format!("QUEST {args}\n"),
            Self::Quests => "QUESTS\n".to_owned(),
            Self::Who => "WHO\n".to_owned(),
            Self::Group { args } if args.is_empty() => "GROUP\n".to_owned(),
            Self::Group { args } => format!("GROUP {args}\n"),
            Self::Quit => "QUIT\n".to_owned(),
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_multi_word_take_and_chat() {
        assert_eq!(
            ClientCommand::parse("TAKE Healing Herbs"),
            Ok(ClientCommand::Take {
                target: "Healing Herbs".to_owned()
            })
        );
        assert_eq!(
            ClientCommand::parse("CHAT GLOBAL Hello everyone"),
            Ok(ClientCommand::Chat {
                channel: ChatChannel::Global,
                message: "Hello everyone".to_owned()
            })
        );
    }
}
