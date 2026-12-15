# TAP — A shared-world retro text adventure (subject v1.4)

**Summary:** Build a small multiplayer text adventure with a TCP server and two clients: one CLI, one GUI. Follow the attached protocol (RFC 42TAP). Group project (2-3 learners).

## Global rules
- Language: **C, C++, Rust, Go or Zig only. Python is forbidden** (automatic failure).
- TCP sockets, UTF-8, one message per line (`\n` terminated).
- Strict RFC 42TAP compliance (ABNF, error codes, message formats). Any deviation is documented in the README.
- Standard linting practices and type annotations where supported.
- Server handles disconnects gracefully and removes player state **before** broadcasting leave events.
- Both clients stay responsive while receiving async events.
- No persistence required.

## Deliverables
- Server implementing every command/event of the protocol: CONNECT, LOOK, MOVE, CHAT, TAKE, DROP, INVENTORY, TALK, ATTACK, STATUS, QUEST, QUESTS, WHO, GROUP, QUIT.
- CLI client.
- GUI client (any toolkit; curses does NOT count as GUI).
- Static world data (YAML or JSON).
- Build tool with targets: install deps, compile, `run-server`, `run-client`, `run-client-gui`, `lint`, `clean`.
- `README.md` in English.

## Server
- Loads world from YAML/JSON; validates exits and references.
- Malformed commands -> protocol-compliant error responses.
- Broadcasts continue if a client disconnects mid-send.
- Item system: unique instances, TAKE removes from room, DROP makes available, reference by ID or display name, multi-word names.
- World: >= 8 interconnected rooms with loops + >= 1 optional branch; full circuit possible.
- NPCs: >= 3 distinct roles (dialogue, quest-giver, enemy).
- Items: >= 4 distinct, >= 2 obtainable in-world.
- Quests: >= 2 (fetch, defeat, deliver...). Design progression, validation, rewards; document.
- Combat: players start at 100 HP; enemies vary in HP; ATTACK damages and may trigger counter-attacks; STATUS shows HP/combat state; 0 HP -> respawn at safe location with reduced health; results logged and broadcast to relevant players. Design turn-based mechanics (damage formula, initiative, DEFEND, FLEE...) and document.
- Logging (structured, JSON recommended, with levels INFO/WARN/ERROR, precise timestamps):
  - client connections/disconnections with IP
  - every command received (player + params)
  - every response/error code sent
  - world state changes (items, NPCs, combat)
  - quest progress/completion
  - abuse patterns (command flooding, rapid connections)
  - must not hurt performance

## CLI client
- Real-time display of incoming messages; keeps receiving while waiting for input.
- Either raw RFC syntax or friendly commands translated to RFC packets; document the choice.

## GUI client
- Room details, items, NPCs, exits with real-time updates.
- Inventory with TAKE/DROP buttons; accepts IDs or display names.
- Room view auto-updates after TAKE/DROP.
- Chat view (Global, Room, Group) separate from log view.
- Buttons: LOOK, MOVE, TAKE, DROP, TALK, ATTACK, STATUS, QUEST, QUESTS, WHO, GROUP, QUIT.
- Counters: players in room and on server.
- TALK shows NPC dialogue.

## Example interactions
```
S: OK hello proto=1
C: CONNECT alice
S: OK connected
C: LOOK
S: OK { "room": { ... }, "players":["alice"], "items":[], "npcs":[] }
C: CHAT GLOBAL Hello everyone
S: OK
S: EVT GLOBAL CHAT alice Hello everyone
C: MOVE north
S: OK room=loc.bakery
S(old room): EVT ROOM PRESENCE LEAVE alice
S(new room): EVT ROOM PRESENCE ENTER alice
C: TAKE Herbs
S: OK taken=item.herbs
C: DROP item.herbs
S: OK dropped=item.herbs
C: TALK guard
S: OK { "npc": "guard", "dialogue": "Stay safe, traveler." }
C: INVENTORY
S: OK ["item.herbs", "item.bread"]
C: WHO
S: OK { "room": ["alice", "bob"], "server": 5 }
```

## README requirements
- First line, italic: *This project has been created as part of the 42 curriculum by <login1>[, <login2>[, <login3>]].*
- Sections: Description, Instructions, Resources (incl. how AI was used), Architecture, Protocol Implementation, Combat System, Quest System, World Design, Server Logging, Group Contributions, Building and Running, Testing.

## Group / evaluation
- 2-3 learners, everyone has commits; proper commit messages and branches.
- A brief live modification may be requested at evaluation.
- Use AI only for content you fully understand and can explain.

> RFC 42TAP is not included here. Add it as `docs/rfc-42tap.*` when available.
