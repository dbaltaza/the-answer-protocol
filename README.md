*This project has been created as part of the 42 curriculum by [dbaltaza](https://github.com/dbaltaza) and [dbotelho](https://github.com/sylvzzz).*

# TAP — The Answer Protocol

A shared-world retro multiplayer text adventure written in **Rust**: an asynchronous TCP game server (`tap-server`), a real-time terminal client (`tap-cli`), and a native graphical client (`tap-gui`), all communicating over **RFC 42TAP**.

> **Team Workflow & Task Split:** See [`docs/work-division.md`](docs/work-division.md) for the 2-person responsibility breakdown and checklist.

---

## Description

**TAP (The Answer Protocol)** brings classic multi-user dungeons (MUDs) to a clean, line-oriented UTF-8 TCP protocol (**RFC 42TAP**). Multiple players explore a shared static world simultaneously, chat across Global/Room/Group channels, trade or collect unique in-world items, interact with NPCs, complete quests, and engage in turn-based combat—all broadcast in real time to every affected player.

Key goals of this implementation:
- **Memory & Concurrency Safety:** Built in safe Rust (`unsafe_code = "forbid"`) using `tokio` for non-blocking TCP I/O.
- **Shared Protocol Crate:** One authoritative parser/serializer (`tap-protocol`) used across server, CLI, and GUI.
- **Responsive Dual Clients:** Both `tap-cli` and `tap-gui` (`eframe`/`egui`) handle asynchronous server events (`EVT ...`) without freezing user input.
- **Observable Server:** Structured JSON logging (`tracing`) capturing connections, commands, world mutations, quest progress, and abuse patterns.

---

## Instructions

### Prerequisites

- **Rust Toolchain** (`rustc >= 1.75`, `cargo`, `rustfmt`, `clippy`):
  ```sh
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
  ```
- **Make** (`GNU Make` or macOS/Linux standard `make`).
- *(Linux GUI dependencies only)* System packages required by `eframe`/`winit` (e.g., `libxcb`, `libxkbcommon`, `libgtk-3-dev` or Wayland equivalents; macOS works out of the box).

### Quick Start

1. **Fetch dependencies & tooling:**
   ```sh
   make install
   ```
2. **Compile the entire workspace:**
   ```sh
   make compile
   ```
3. **Start the server** (defaults to `127.0.0.1:4242` and `world/world.json`):
   ```sh
   make run-server
   ```
4. **Launch a CLI or GUI client** in additional terminals:
   ```sh
   make run-client
   make run-client-gui
   ```

---

## Architecture

The repository is organized as a **Cargo Workspace** with four focused crates plus static world assets:

```text
the-answer-protocol/
├── Cargo.toml               # Workspace definition & shared lints/dependencies
├── Makefile                 # Standardized build, run, test, lint, and clean targets
├── world/
│   └── world.json           # Static world graph, items, NPCs, and quests
├── docs/
│   ├── subject.md           # Project specification summary (v1.4)
│   └── work-division.md     # 2-person task split and implementation checklist
└── crates/
    ├── tap-protocol/        # RFC 42TAP ABNF parser, wire formatter, serde payloads, errors
    ├── tap-server/          # Async TCP server, authoritative world state, combat, quests, JSON logs
    ├── tap-cli/             # Non-blocking terminal client (simultaneous stdin + async EVT display)
    └── tap-gui/             # Native desktop GUI client built with eframe / egui
```

Inside `tap-server`, `network.rs` owns TCP sessions, `world.rs` loads and validates the static world, `state.rs` owns shared runtime state, and `state/commands/` contains the room/chat, item, combat, quest, and group handlers.

```mermaid
flowchart LR
    CLI["tap-cli (Terminal)"] <-->|"TCP UTF-8 (\n) / RFC 42TAP"| SRV["tap-server (Tokio Engine)"]
    GUI["tap-gui (eframe/egui)"] <-->|"TCP UTF-8 (\n) / RFC 42TAP"| SRV
    SRV <-- "Loads & validates at startup" --> WORLD[("world/world.json")]
    PROTO["tap-protocol crate"] -. "Shared types & parser" .-> CLI
    PROTO -. "Shared types & parser" .-> GUI
    PROTO -. "Shared types & parser" .-> SRV
```

### Concurrency & Disconnect Safety
- Each TCP client runs in an isolated `tokio` task communicating with the authoritative game loop/state.
- On graceful (`QUIT`) or abrupt socket closure, player state is **removed from the room and server registry before** broadcasting `EVT ROOM PRESENCE LEAVE <player>`.
- Outbound broadcasts iterate resiliently over recipient channels so a client disconnecting mid-send never aborts delivery to remaining players.

---

## Protocol Implementation

All wire messages are UTF-8 encoded and terminated by a single newline (`\n`), strictly following **RFC 42TAP**:

- **Handshake:** Server greets connecting sockets with `OK hello proto=1`.
- **Supported Commands (15):**
  `CONNECT`, `LOOK`, `MOVE`, `CHAT` (`GLOBAL` | `ROOM` | `GROUP`), `TAKE`, `DROP`, `INVENTORY`, `TALK`, `ATTACK`, `STATUS`, `QUEST`, `QUESTS`, `WHO`, `GROUP`, `QUIT`.
- **Server Responses & Events:**
  - `OK ...` — Synchronous acknowledgment (key-value tokens or structured JSON payloads for `LOOK`, `TALK`, `INVENTORY`, `WHO`, etc.).
  - `ERR <CODE> <reason>` — RFC codes for defined failures; `400`, `403`, `413`, and `429` cover invalid syntax/state, missing group invitation, oversized lines, and rate limits.
  - `EVT <SCOPE> <TYPE> ...` — Asynchronous `CHAT`, `PRESENCE ENTER/LEAVE`, item and combat updates, plus `EVT STATS players=<count>` after connections and disconnections.
- **Input limits:** UTF-8 lines are capped at 1024 bytes; each connection is limited to 60 commands per 5 seconds and rapid connection bursts are logged and rejected.
- **Defined extensions:** `EVT ROOM ITEM TAKE/DROP`, `EVT ROOM COMBAT`, `EVT ROOM QUEST`, and `STATUS`'s `combat`/`target` fields fill gaps in the RFC so clients can keep shared room and combat views current. `ATTACK` includes `respawn_room` when the player respawns. A group can only be joined after its leader sends an invitation.
- **CLI Command Mode:** `tap-cli` accepts direct RFC 42TAP lines (and optional convenience aliases documented in-client) and prints incoming `EVT` lines asynchronously.

*(Any minor clarification or edge-case interpretation of RFC 42TAP ABNF is documented here as implementation progresses.)*

---

## Combat System

TAP uses a simple turn sequence for shared-room combat:

- **Base Stats:** Every player enters the world with **100 HP**. Hostile NPCs (`role = "enemy"`, e.g., `Ruins Bandit`) define individual max HP pools in `world/world.json`.
- **Engaging (`ATTACK <target>`):**
  - Deals 10 damage to an enemy NPC in the same room. A surviving enemy immediately counter-attacks for 25 damage.
  - The response reports both current HP values; combat updates are logged and broadcast to the room.
- **Inspection (`STATUS`):** Displays current and maximum player HP, `healthy` or `wounded` status, and whether a living enemy is still in combat with the player.
- **Defeat & Respawn:** Reaching **0 HP** respawns the player at `safe_respawn_room` (`loc.sanctuary` — *Quiet Sanctuary*) with reduced health (50 HP). The `ATTACK` response includes `respawn_room` so the acting client can update its room view; other players receive departure/arrival and combat events.

---

## Quest System

Quests are defined declaratively in `world/world.json` and tracked per connected player session:

- **Discovery & Inspection:** `QUEST <npc>` activates that NPC's available quest; `QUESTS` lists active and completed quests.
- **Completion:** The fetch quest completes when its required item is taken, consuming it. The defeat quest completes when its target NPC is defeated. A reward item is placed in the player's inventory if that unique item is not already held.
- **Included Quests (>= 2 distinct archetypes):**
  1. **`quest.herbs` (*Herbs for the Market* — Fetch Quest):** Issued by *Master Elara* (`apothecary` at `loc.market`). Taking `item.herbs` (*Healing Herbs*) from `loc.woods` completes it and awards `item.bread` (*Warm Bread*).
  2. **`quest.bandit` (*Clear the Forgotten Ruins* — Defeat Quest):** Issued by *Town Guard* (`guard` at `loc.gate`). Defeating `bandit` (*Ruins Bandit*) in `loc.ruins` completes it and awards `item.badge` (*Guard Badge*).

---

## World Design

Defined in [`world/world.json`](world/world.json) and validated at server startup (referential integrity of room IDs, bidirectional/loop reachability, item placements, NPC rooms, and quest targets).

- **9 Interconnected Rooms** forming **two full town circuits (loops)** plus **two optional branches**:
  - **East Loop:** `loc.square` ↔ `loc.bakery` ↔ `loc.market` ↔ `loc.gate` ↔ `loc.square`
  - **West Loop:** `loc.square` ↔ `loc.tavern` ↔ `loc.watchtower` ↔ `loc.gate` ↔ `loc.square`
  - **South Branch (Safe Respawn):** `loc.square` ↔ `loc.sanctuary`
  - **North Wilderness Branch:** `loc.gate` ↔ `loc.woods` ↔ `loc.ruins`
- **NPC Roles (3 distinct):**
  - `guard` (*Town Guard* — `dialogue` / quest turn-in at `loc.gate`)
  - `apothecary` (*Master Elara* — `quest_giver` at `loc.market`)
  - `bandit` (*Ruins Bandit* — `enemy`, 60 HP at `loc.ruins`)
- **Unique Items (4 distinct, 3 obtainable directly in-world + 1 quest reward):**
  - `item.herbs` (*Healing Herbs* @ `loc.woods`)
  - `item.bread` (*Warm Bread* @ `loc.bakery`)
  - `item.key` (*Rusty Key* @ `loc.ruins`)
  - `item.badge` (*Guard Badge* — awarded upon completing `quest.bandit`)
  - Items support lookup by **ID** (`item.herbs`) or **multi-word display name** (`Healing Herbs`), and exist as unique instances (`TAKE` removes from room, `DROP` places into current room).

---

## Server Logging

`tap-server` uses `tracing` + `tracing-subscriber` for structured JSON output to stdout, with timestamps and `INFO`, `WARN`, and `ERROR` levels:

- **`INFO`** — Client TCP connect/disconnect with peer IP:port, every received command (player + arguments), every `OK` response sent, room transitions, item `TAKE`/`DROP`, combat hits/respawns, and quest state transitions.
- **`WARN`** — Malformed commands, protocol error responses (`ERR ...`), invalid targets, and **abuse detection** (per-client command flooding / rapid connection bursts per IP).
- **`ERROR`** — Unexpected socket I/O failures or startup world-validation errors.

---

## Group Contributions

| Member | Primary Ownership | Key Modules |
| :--- | :--- | :--- |
| **`dbaltaza`** *(update roles as agreed)* | Server TCP engine, world validation, items/NPCs/combat/quests, structured JSON logging *(or Client/Protocol track — see `docs/work-division.md`)* | `crates/tap-server` |
| **`<login2>`** | RFC 42TAP parser/serializer, async client networking, CLI client, `egui` GUI client, world content authoring | `crates/tap-protocol`, `crates/tap-cli`, `crates/tap-gui`, `world/world.json` |

*(Update the exact login and final ownership split in line 1 and this table before evaluation.)*

---

## Building and Running

All mandatory targets from the subject are provided via the root [`Makefile`](Makefile):

| Command | Description |
| :--- | :--- |
| `make install` *(or `make deps`)* | Adds `rustfmt`/`clippy` via `rustup` (if available) and fetches Cargo dependencies |
| `make compile` | Builds all workspace binaries (`tap-server`, `tap-cli`, `tap-gui`) |
| `make run-server` | Runs `tap-server` on `SERVER_ADDR` (default `127.0.0.1:4242`) with `WORLD_PATH` (`world/world.json`) |
| `make run-client` | Launches the terminal client (`tap-cli`) connected to `SERVER_ADDR` |
| `make run-client-gui` | Launches the graphical client (`tap-gui`) connected to `SERVER_ADDR` |
| `make lint` | Checks formatting (`cargo fmt --check`) and runs `cargo clippy -- -D warnings` |
| `make test` | Executes all unit and integration tests across the workspace |
| `make clean` | Removes `target/` build artifacts |

Custom address or world file example:
```sh
make run-server SERVER_ADDR=0.0.0.0:5000 WORLD_PATH=world/world.json
make run-client SERVER_ADDR=127.0.0.1:5000
```

---

## Testing

Run the game locally and test each server feature through two CLI sessions.

1. Start the server:
   ```sh
   make run-server
   ```

2. Open two other terminals and start a client in each:
   ```sh
   make run-client
   ```
   In the first client, enter `CONNECT alice`; in the second, enter `CONNECT bob`. The server starts each player in `loc.square`.

3. **Multiplayer and room chat:** In Bob's client, enter `MOVE north`. Alice should see Bob's room-leave event and Bob should receive `OK room=loc.gate`. Bob can send `CHAT GLOBAL Hello Alice`; Alice should see the global chat event. Move Bob back with `MOVE south`, then test room chat with `CHAT ROOM Hello nearby players`.

4. **Shared items:** Move Alice and Bob to the bakery with `MOVE east`. Have Alice enter `TAKE Warm Bread`; Bob should see the item-taken event, and `LOOK` should no longer list the bread. Alice can run `DROP item.bread`; Bob should see the drop event and then find the bread in `LOOK`.

5. **Fetch quest:** From the bakery, Alice enters:
   ```text
   MOVE north
   QUEST apothecary
   MOVE south
   MOVE west
   MOVE north
   MOVE north
   TAKE Healing Herbs
   QUESTS
   INVENTORY
   ```
   The herbs quest should show as completed, the herbs should be consumed, and `item.bread` should be awarded if Alice does not already hold it.

6. **Combat and defeat quest:** At `loc.woods`, enter `MOVE south`, then `QUEST guard`, `MOVE north`, and `MOVE east`. Run `ATTACK bandit` repeatedly and check `STATUS` after each turn. The bandit counter-attacks; after the fourth hit Alice should respawn at `loc.sanctuary` with 50 HP. Return to the ruins using `MOVE north`, `MOVE north`, `MOVE north`, `MOVE east`, then attack twice more. `QUESTS` should show the bandit quest completed, and `INVENTORY` should contain `item.badge`.

7. **Groups and disconnects:** Alice can run `GROUP CREATE`, then `GROUP INVITE bob`. Bob enters `GROUP JOIN group.<id>` using the ID returned to Alice, followed by `CHAT GROUP Hello group`. Finally, enter `QUIT` in Bob's client and check that Alice receives the leave event and `WHO` reports one connected player.

Restart the server between repeated runs to reset room items, NPC health, quests, and player state.

---

## Resources

- **Protocol & Networking:**
  - *RFC 42TAP Specification* (`docs/rfc-42tap.*`)
  - [RFC 5234 — Augmented BNF for Syntax Specifications (ABNF)](https://datatracker.ietf.org/doc/html/rfc5234)
  - [Tokio Asynchronous Runtime Documentation](https://tokio.rs/)
- **Rust Ecosystem & GUI:**
  - [The Rust Programming Language Book](https://doc.rust-lang.org/book/)
  - [`eframe` / `egui` Immediate Mode GUI Documentation](https://docs.rs/eframe/latest/eframe/)
  - [`tracing` Structured Diagnostics](https://docs.rs/tracing/latest/tracing/)
- **How AI Was Used:**
  - AI assistance was used to plan the 2-person task division (`docs/work-division.md`), scaffold the initial Cargo workspace/Makefile structure, draft the baseline `world/world.json` topology, and structure the `README.md` template. All protocol logic, game mechanics, and concurrency code are reviewed, tested, and fully understood by every group member.
