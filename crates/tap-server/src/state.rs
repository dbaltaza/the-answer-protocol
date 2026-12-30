use crate::world::WorldData;
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use tap_protocol::ClientCommand;
use tokio::sync::mpsc;
use tracing::{info, warn};

mod commands;

const START_HP: i32 = 100;

#[derive(Debug, Clone)]
struct Player {
    room: String,
    hp: i32,
    combat: Option<String>,
    inventory: Vec<String>,
    quests: HashMap<String, String>,
    group: Option<String>,
    invites: HashSet<String>,
    tx: mpsc::Sender<String>,
}

#[derive(Debug)]
pub struct GameState {
    pub data: WorldData,
    players: HashMap<String, Player>,
    room_items: HashMap<String, Vec<String>>,
    npc_hp: HashMap<String, i32>,
    npc_rooms: HashMap<String, String>,
    groups: HashMap<String, HashSet<String>>,
    next_group: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reply {
    pub line: String,
    pub close: bool,
}

impl GameState {
    /// Inicializa o estado mutável a partir dos dados de mundo já validados.
    /// Coloca itens iniciais nas salas e cria os registos de HP dos NPCs.
    pub fn new(data: WorldData) -> Self {
        let room_items = data
            .rooms
            .iter()
            .map(|r| {
                return (r.id.clone(), Vec::new());
            })
            .collect::<HashMap<_, _>>();

        let mut state = Self {
            npc_hp: data
                .npcs
                .iter()
                .map(|n| {
                    return (n.id.clone(), n.hp);
                })
                .collect(),
            npc_rooms: data
                .npcs
                .iter()
                .map(|n| {
                    return (n.id.clone(), n.room.clone());
                })
                .collect(),
            data,
            players: HashMap::new(),
            room_items,
            groups: HashMap::new(),
            next_group: 1,
        };

        for item in &state.data.items {
            if let Some(room) = &item.initial_room {
                state
                    .room_items
                    .get_mut(room)
                    .expect("validated room")
                    .push(item.id.clone());
            }
        }

        return state;
    }

    /// Devolve o número de jogadores autenticados neste estado.
    pub fn player_count(&self) -> usize {
        return self.players.len();
    }

    /// Devolve os ids dos itens na sala ou `None` se a sala não existir.
    pub fn room_items(&self, room: &str) -> Option<&[String]> {
        return self.room_items.get(room).map(Vec::as_slice);
    }

    /// Valida `username` e cria a sessão ligada a `tx` na sala inicial.
    /// Rejeita nomes inválidos ou ocupados e avisa os jogadores ligados sobre a nova contagem.
    pub fn authenticate(
        &mut self,
        username: String,
        tx: mpsc::Sender<String>,
    ) -> Result<(), Reply> {
        if !valid_username(&username) {
            return Err(err(400, "BAD_USERNAME"));
        }
        if self.players.contains_key(&username) {
            return Err(err(201, "NAME_IN_USE"));
        }

        let room = self.data.spawn_room.clone();
        self.players.insert(
            username.clone(),
            Player {
                room: room.clone(),
                hp: START_HP,
                combat: None,
                inventory: Vec::new(),
                quests: HashMap::new(),
                group: None,
                invites: HashSet::new(),
                tx,
            },
        );

        info!(player = %username, %room, "player authenticated");
        let count = self.players.len();
        let events = self
            .players
            .keys()
            .filter(|name| {
                return *name != &username;
            })
            .map(|name| {
                return (name.clone(), format!("EVT STATS players={count}"));
            })
            .collect();

        self.send_events(events);

        return Ok(());
    }

    /// Remove o jogador e devolve eventos de saída para a sala, grupo e servidor.
    /// Se o nome não estiver ligado, devolve uma lista vazia.
    pub fn disconnect(&mut self, username: &str) -> Vec<(String, String)> {
        // Remover primeiro faz com que os eventos de saída só cheguem a jogadores ainda ligados.
        let Some(player) = self.players.remove(username) else {
            return Vec::new();
        };
        let mut group_events = Vec::new();
        if let Some(group) = player.group {
            if let Some(members) = self.groups.get_mut(&group) {
                members.remove(username);
                group_events.extend(members.iter().map(|name| {
                    return (name.clone(), format!("EVT GROUP LEAVE {username}"));
                }));
                if members.is_empty() {
                    self.groups.remove(&group);
                }
            }
        }
        info!(player = %username, room = %player.room, "player disconnected and state removed");
        let mut events = self
            .players_in_room(&player.room)
            .into_iter()
            .map(|name| {
                return (name, format!("EVT ROOM PRESENCE LEAVE {username}"));
            })
            .collect::<Vec<_>>();
        let count = self.players.len();
        events.extend(self.players.keys().map(|name| {
            return (name.clone(), format!("EVT STATS players={count}"));
        }));
        events.extend(group_events);

        return events;
    }

    /// Aplica um comando já parseado às regras do jogo para `username`.
    /// Devolve a linha de protocolo da resposta e indica se a ligação deve fechar.
    pub fn dispatch(&mut self, username: &str, command: ClientCommand) -> Reply {
        let Some(room) = self.players.get(username).map(|p| {
            return p.room.clone();
        }) else {
            return err(400, "NOT_CONNECTED");
        };

        return match command {
            ClientCommand::Connect { .. } => err(400, "ALREADY_CONNECTED"),
            ClientCommand::Quit => Reply {
                line: "OK bye".into(),
                close: true,
            },
            ClientCommand::Look => self.look(&room),
            ClientCommand::Move { direction } => self.move_player(username, &room, &direction),
            ClientCommand::Chat { channel, message } => {
                self.chat(username, &room, channel, &message)
            }
            ClientCommand::Take { target } => self.take(username, &room, &target),
            ClientCommand::Drop { target } => self.drop_item(username, &room, &target),
            ClientCommand::Inventory => json_reply(json!(self.players[username].inventory)),
            ClientCommand::Talk { npc } => self.talk(&room, &npc),
            ClientCommand::Attack { target } => self.attack(username, &room, &target),
            ClientCommand::Status => {
                let player = &self.players[username];
                json_reply(
                    json!({"hp": player.hp, "max_hp": START_HP, "status": if player.hp == START_HP {"healthy"} else {"wounded"}, "combat": if player.combat.is_some() {"in_combat"} else {"idle"}, "target": player.combat.clone()}),
                )
            }
            ClientCommand::Quest { args } => self.quest(username, &room, &args),
            ClientCommand::Quests => {
                let mut quests = self.players[username].quests.iter().collect::<Vec<_>>();
                quests.sort_by(|left, right| {
                    return left.0.cmp(right.0);
                });
                json_reply(json!(quests
                    .into_iter()
                    .map(|(id, status)| {
                        return json!({"quest_id":id,"status":status});
                    })
                    .collect::<Vec<_>>()))
            }
            ClientCommand::Who => json_reply(
                json!({"room": self.players_in_room(&room), "server": self.players.len()}),
            ),
            ClientCommand::Group { args } => self.group(username, &args),
        };
    }

    /// Tenta colocar cada evento na fila do respetivo jogador e remove sessões sem fila utilizável.
    /// Cada par contém o nome do destinatário e a linha do evento sem newline final.
    pub fn send_events(&mut self, events: Vec<(String, String)>) {
        let mut failed = HashSet::new();
        // try_send não espera com o estado bloqueado; uma fila indisponível remove a sessão.
        for (recipient, event) in events {
            if self.players.get(&recipient).is_some_and(|p| {
                return p.tx.try_send(format!("{event}\n")).is_err();
            }) {
                failed.insert(recipient);
            }
        }
        for name in failed {
            warn!(player = %name, "client event queue unavailable");
            let leave_events = self.disconnect(&name);
            self.send_events(leave_events);
        }
    }

    /// Lista por ordem alfabética os jogadores atualmente na sala indicada.
    fn players_in_room(&self, room: &str) -> Vec<String> {
        let mut names = self
            .players
            .iter()
            .filter(|(_, p)| {
                return p.room == room;
            })
            .map(|(name, _)| {
                return name.clone();
            })
            .collect::<Vec<_>>();
        names.sort();

        return names;
    }

    /// Envia um evento a todos os jogadores da sala, exceto `except`.
    fn send_room_event_except(&mut self, room: &str, except: &str, event: String) {
        let events = self
            .players_in_room(room)
            .into_iter()
            .filter(|name| {
                return name != except;
            })
            .map(|name| {
                return (name, event.clone());
            })
            .collect();
        self.send_events(events);
    }

    /// Envia um evento aos membros do grupo, exceto `except`.
    fn send_group_event_except(&mut self, group: &str, except: &str, event: String) {
        let events = self
            .groups
            .get(group)
            .into_iter()
            .flatten()
            .filter(|name| {
                return name.as_str() != except;
            })
            .map(|name| {
                return (name.clone(), event.clone());
            })
            .collect();
        self.send_events(events);
    }

    /// Enfileira um evento para um jogador; se a fila falhar, remove a sessão.
    fn send_to(&mut self, name: &str, event: String) {
        let failed = self.players.get(name).is_some_and(|player| {
            return player.tx.try_send(format!("{event}\n")).is_err();
        });

        if failed {
            let events = self.disconnect(name);
            self.send_events(events);
        }
    }
}

/// Confirma que o nome não está vazio, não excede 32 bytes e não contém whitespace ou controlos.
fn valid_username(name: &str) -> bool {
    return !name.is_empty()
        && name.len() <= 32
        && !name.chars().any(char::is_control)
        && !name.chars().any(char::is_whitespace);
}

/// Constrói uma resposta de erro do protocolo com o código e a mensagem fornecidos.
fn err(code: u16, message: &str) -> Reply {
    return Reply {
        line: format!("ERR {code} {message}"),
        close: false,
    };
}

/// Serializa um valor JSON no formato de resposta `OK` do protocolo.
fn json_reply(value: Value) -> Reply {
    return Reply {
        line: format!("OK {value}"),
        close: false,
    };
}
