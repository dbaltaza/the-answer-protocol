//! TAP GUI client entry point using `eframe` / `egui` (Person 2).

use eframe::egui;
use std::env;
use tap_protocol::ChatChannel;

fn main() -> eframe::Result<()> {
    let server_addr = env::args().nth(1).unwrap_or_else(|| {
        return "127.0.0.1:4242".to_owned();
    });

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("TAP — The Answer Protocol")
            .with_inner_size([1024.0, 720.0]),
        ..Default::default()
    };

    return eframe::run_native(
        "TAP — The Answer Protocol",
        options,
        Box::new(move |_cc| {
            return Ok(Box::new(TapGuiApp::new(server_addr)));
        }),
    );
}

struct TapGuiApp {
    server_addr: String,
    username: String,
    connected: bool,
    room_players: usize,
    server_players: usize,
    active_channel: ChatChannel,
    chat_input: String,
    target_input: String,
    chat_messages: Vec<String>,
    system_logs: Vec<String>,
    inventory: Vec<String>,
    room_items: Vec<String>,
    npc_dialogue: String,
}

impl TapGuiApp {
    fn new(server_addr: String) -> Self {
        return Self {
            server_addr,
            username: "traveler".to_owned(),
            connected: false,
            room_players: 0,
            server_players: 0,
            active_channel: ChatChannel::Global,
            chat_input: String::new(),
            target_input: String::new(),
            chat_messages: Vec::new(),
            system_logs: vec!["GUI initialized. Ready to connect.".to_owned()],
            inventory: Vec::new(),
            room_items: Vec::new(),
            npc_dialogue: String::new(),
        };
    }

    fn push_log(&mut self, msg: impl Into<String>) {
        self.system_logs.push(msg.into());
    }
}

impl eframe::App for TapGuiApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("top_bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("TAP Client");
                ui.separator();
                ui.label("Server:");
                ui.text_edit_singleline(&mut self.server_addr);
                ui.label("User:");
                ui.text_edit_singleline(&mut self.username);
                if ui
                    .button(if self.connected {
                        "Reconnect"
                    } else {
                        "CONNECT"
                    })
                    .clicked()
                {
                    self.push_log(format!(
                        "TODO(Person 2): connect to {} as {}",
                        self.server_addr, self.username
                    ));
                }
                if ui.button("QUIT").clicked() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
                ui.separator();
                ui.label(format!(
                    "Players — Room: {} | Server: {}",
                    self.room_players, self.server_players
                ));
            });
        });

        egui::SidePanel::right("inventory_and_actions")
            .min_width(280.0)
            .show(ctx, |ui| {
                ui.heading("Commands");
                ui.horizontal_wrapped(|ui| {
                    for cmd in [
                        "LOOK", "MOVE", "TAKE", "DROP", "TALK", "ATTACK", "STATUS", "QUEST",
                        "QUESTS", "WHO", "GROUP",
                    ] {
                        if ui.button(cmd).clicked() {
                            self.push_log(format!(
                                "Queued command: {cmd} {}",
                                self.target_input.trim()
                            ));
                        }
                    }
                });

                ui.horizontal(|ui| {
                    ui.label("Target / Arg:");
                    ui.text_edit_singleline(&mut self.target_input);
                });

                ui.separator();
                ui.heading("Inventory");
                if self.inventory.is_empty() {
                    ui.label("(empty)");
                }
                for item in self.inventory.clone() {
                    ui.horizontal(|ui| {
                        ui.label(&item);
                        if ui.small_button("DROP").clicked() {
                            self.push_log(format!("DROP {item}"));
                        }
                    });
                }

                ui.separator();
                ui.heading("Room Items");
                if self.room_items.is_empty() {
                    ui.label("(none)");
                }
                for item in self.room_items.clone() {
                    ui.horizontal(|ui| {
                        ui.label(&item);
                        if ui.small_button("TAKE").clicked() {
                            self.push_log(format!("TAKE {item}"));
                        }
                    });
                }
            });

        egui::TopBottomPanel::bottom("chat_and_logs")
            .min_height(220.0)
            .show(ctx, |ui| {
                ui.columns(2, |columns| {
                    columns[0].heading("Chat");
                    columns[0].horizontal(|ui| {
                        ui.selectable_value(
                            &mut self.active_channel,
                            ChatChannel::Global,
                            "Global",
                        );
                        ui.selectable_value(&mut self.active_channel, ChatChannel::Room, "Room");
                        ui.selectable_value(&mut self.active_channel, ChatChannel::Group, "Group");
                    });
                    egui::ScrollArea::vertical()
                        .id_salt("chat_scroll")
                        .max_height(130.0)
                        .show(&mut columns[0], |ui| {
                            for msg in &self.chat_messages {
                                ui.label(msg);
                            }
                        });
                    columns[0].horizontal(|ui| {
                        ui.text_edit_singleline(&mut self.chat_input);
                        if ui.button("Send").clicked() && !self.chat_input.trim().is_empty() {
                            self.chat_messages.push(format!(
                                "[{:?}] {}: {}",
                                self.active_channel,
                                self.username,
                                self.chat_input.trim()
                            ));
                            self.chat_input.clear();
                        }
                    });

                    columns[1].heading("System & Event Log");
                    egui::ScrollArea::vertical()
                        .id_salt("log_scroll")
                        .max_height(180.0)
                        .show(&mut columns[1], |ui| {
                            for entry in &self.system_logs {
                                ui.monospace(entry);
                            }
                        });
                });
            });

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Current Room");
            ui.label("Connect to a TAP server to load room details, exits, and NPCs.");
            if !self.npc_dialogue.is_empty() {
                ui.separator();
                ui.group(|ui| {
                    ui.strong("NPC Dialogue:");
                    ui.label(&self.npc_dialogue);
                });
            }
        });
    }
}
