# Plano de Divisão de Trabalho — TAP (Rust)

Este documento define a arquitetura do workspace em **Rust** e a divisão de tarefas para **2 pessoas** no projeto **TAP — The Answer Protocol**, garantindo trabalho paralelo sem bloqueios e commits equilibrados para a avaliação da 42.

---

## Stack Tecnológica Recomendada (Rust)

Para manter o código limpo, partilhar tipos entre servidor e clientes, e cumprir todos os targets pedidos no [subject.md](docs/subject.md):

- **Arquitetura de Repositório:** Cargo Workspace com 4 crates:
  - `crates/tap-protocol` — Parser/serializer RFC 42TAP, structs `serde` dos payloads JSON, códigos de erro (partilhado por todos).
  - `crates/tap-server` — Servidor TCP, estado do mundo, combate, quests, logging estruturado.
  - `crates/tap-cli` — Cliente de terminal assíncrono (input não-bloqueante + eventos em tempo real).
  - `crates/tap-gui` — Cliente gráfico nativo (ex.: **`eframe` / `egui`** ou **`iced`** — `egui` é geralmente mais rápido para criar painéis de chat, inventário, logs e botões).
- **Crates principais sugeridas:**
  - Rede / Async: `tokio` (`net`, `sync`, `io`, `time`)
  - Dados / Mundo: `serde`, `serde_json` (ou `serde_yaml`)
  - Logging do Servidor: `tracing` + `tracing-subscriber` (com feature `json` para logs estruturados com timestamps precisos)
  - CLI: `rustyline` ou `crossterm` (para ler input sem partir as linhas de `EVT` que chegam em tempo real)
  - GUI: `eframe` (`egui`)
  - Build / Linting: `Makefile` na raiz a envolver `cargo build`, `cargo run -p ...`, `cargo clippy -- -D warnings` e `cargo fmt --check`.

---

## Fase 0 — Trabalho Conjunto (Dia 1)

Antes de dividirem as branches, façam juntos o *scaffold* inicial na `main`:

- [ ] Adicionar a especificação oficial do protocolo em `docs/rfc-42tap.*`.
- [ ] Inicializar o **Cargo Workspace** (`Cargo.toml` na raiz + as 4 pastas em `crates/`).
- [ ] Criar o `Makefile` com os targets obrigatórios: `install` (ou `deps`), `compile` (`all`), `run-server`, `run-client`, `run-client-gui`, `lint`, `clean`.
- [ ] Definir os tipos base em `crates/tap-protocol` (comandos `ClientCommand`, respostas `ServerResponse`, eventos `ServerEvent` e structs JSON de `LOOK`, `WHO`, `TALK`, `INVENTORY`).
- [ ] Acordar o formato do ficheiro de mundo em `world/world.json` (ou `.yaml`).

---

## Pessoa 1 — Servidor TCP, Motor de Jogo & Logging (`tap-server`)

Foco em concorrência, regras do mundo, mecânicas de RPG, segurança contra abuso e observabilidade.

### 1. Core TCP & Gestão de Sessões
- [ ] Servidor TCP assíncrono (`tokio::net::TcpListener`), UTF-8, framing por linha (`\n`).
- [ ] Handshake inicial (`OK hello proto=1`) e autenticação simples (`CONNECT <name>`, `QUIT`).
- [ ] Gestão rigorosa de desconexões abruptas: **remover o estado do jogador antes** de enviar o broadcast `EVT ROOM PRESENCE LEAVE`.
- [ ] Garantir que falhas de envio a meio de um broadcast (cliente caiu) não interrompem o envio para os restantes clientes.
- [ ] Proteção contra abuso / *rate limiting* (deteção de *command flooding* e conexões rápidas por IP).

### 2. World Loader & Validação
- [ ] Carregar `world/world.json` (ou `.yaml`) no arranque do servidor.
- [ ] Validar integridade do grafo: exits válidos, IDs existentes, pelo menos 8 salas interligadas com loops, >= 1 branch opcional e circuito completo possível.

### 3. Sistemas de Jogo (Comandos do Servidor)
- [ ] **Exploração & Social:** `LOOK`, `MOVE` (com eventos `ENTER`/`LEAVE`), `WHO` (jogadores na sala e total no servidor), `CHAT` (Global, Room, Group) e `GROUP`.
- [ ] **Itens & Inventário:** Instâncias únicas de itens; `TAKE` remove da sala, `DROP` devolve à sala, `INVENTORY` lista itens; suporte a referência por **ID** (`item.herbs`) ou **display name** multi-palavra (`Herbs`).
- [ ] **NPCs & Diálogo:** `TALK` com suporte aos >= 3 papéis distintos (diálogo, quest-giver, inimigo).
- [ ] **Sistema de Combate:** `ATTACK` e `STATUS` (jogadores começam com 100 HP, inimigos com HP variável, fórmula de dano/iniciativa por turnos, contra-ataques, respawn em local seguro com HP reduzido aos 0 HP, broadcast dos resultados).
- [ ] **Sistema de Quests:** `QUEST` e `QUESTS` (progressão, validação de objetivos e entrega de recompensas para >= 2 quests).

### 4. Logging Estruturado & Documentação
- [ ] Configurar `tracing` em JSON (`INFO`, `WARN`, `ERROR`) sem degradar performance:
  - Conexões/desconexões com IP.
  - Todos os comandos recebidos (jogador + parâmetros) e respostas/erros enviados.
  - Mudanças de estado do mundo (itens, NPCs, combate) e progresso de quests.
  - Padrões de abuso detetados.
- [ ] Documentar no `README.md`: *Combat System*, *Quest System*, *Server Logging*, *Testing (Server)*.

---

## Pessoa 2 — Protocolo, Cliente CLI, Cliente GUI & World Design (`tap-protocol`, `tap-cli`, `tap-gui`, `world/`)

Foco no parser estrito do RFC 42TAP, camada de rede partilhada dos clientes, UX em tempo real (CLI + GUI) e criação do conteúdo do mundo.

### 1. Crate Partilhada do Protocolo (`tap-protocol`)
- [ ] Implementar o parser e formatter estrito segundo a gramática ABNF do **RFC 42TAP**.
- [ ] Mapear todos os códigos de erro do protocolo e respostas malformadas (usado também pelo servidor da Pessoa 1).
- [ ] Testes unitários de parsing/serialização para todos os 15 comandos e eventos `EVT`.

### 2. Core de Rede do Cliente & Cliente CLI (`tap-cli`)
- [ ] Criar módulo/task de ligação TCP assíncrona reutilizável (canal `mpsc` para enviar comandos e receber respostas/`EVT` sem bloquear a thread principal).
- [ ] **Cliente CLI:**
  - Mostrar mensagens/eventos recebidos em tempo real sem corromper a linha que o utilizador está a escrever.
  - Suportar sintaxe raw do RFC ou comandos amigáveis traduzidos para pacotes RFC (e documentar a escolha).

### 3. Cliente Gráfico (`tap-gui` com `egui` / `iced`)
- [ ] **Painel da Sala:** Nome, descrição, saídas clicáveis (`MOVE`), lista de jogadores, NPCs e itens com atualização em tempo real.
- [ ] **Inventário Interativo:** Lista do inventário e itens da sala com botões `TAKE` e `DROP` (aceitando IDs ou display names) + auto-update da vista da sala após `TAKE`/`DROP`.
- [ ] **Painel de Chat vs. Logs:** Vista de Chat separada (tabs ou filtro para *Global*, *Room*, *Group*) distinta da vista de Logs de sistema/eventos.
- [ ] **Ações & Diálogos:**
  - Botões dedicados para: `LOOK`, `MOVE`, `TAKE`, `DROP`, `TALK`, `ATTACK`, `STATUS`, `QUEST`, `QUESTS`, `WHO`, `GROUP`, `QUIT`.
  - Janela/painel que exibe o diálogo dos NPCs ao usar `TALK`.
  - Contadores visíveis em tempo real: jogadores na sala atual e total no servidor.

### 4. Design do Mundo (`world/`) & Documentação
- [ ] Escrever o ficheiro estático do mundo (`world/world.json` ou `.yaml`) cumprindo todos os mínimos:
  - `>= 8` salas interligadas com loops + `>= 1` ramo opcional (permitindo circuito completo).
  - `>= 3` NPCs com papéis distintos (dialogue, quest-giver, enemy).
  - `>= 4` itens distintos (`>= 2` obtíveis no mundo).
  - `>= 2` quests completas (ex.: fetch + defeat/deliver).
- [ ] *(Dica de paralelismo)* Criar um mini mock-server ou script de teste para testar a GUI e a CLI enquanto o `tap-server` está em desenvolvimento.
- [ ] Documentar no `README.md`: *Description*, *Architecture*, *Protocol Implementation*, *World Design*, *Instructions / Building and Running*.

---

## Fase Final — Integração & Defesa (Ambos)

- [ ] Testes end-to-end com 2+ clientes ligados em simultâneo (1 GUI + 1 CLI + desconexões forçadas com `Ctrl+C` / `kill -9`).
- [ ] Correr `make lint` (`cargo clippy` + `cargo fmt`) sem qualquer warning.
- [ ] Preencher juntos as secções *Resources (incluindo uso de IA)* e *Group Contributions* no [README.md](README.md).
- [ ] **Revisão cruzada para a avaliação:**
  - Pessoa 1 explica à Pessoa 2 como adicionar um comando ou alterar a fórmula de dano no `tap-server`.
  - Pessoa 2 explica à Pessoa 1 como adicionar um botão/painel no `tap-gui` e uma nova regra no `tap-protocol`.
