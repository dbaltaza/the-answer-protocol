use crate::{state::GameState, world::WorldData};
use std::{
    collections::{HashMap, VecDeque},
    io,
    net::SocketAddr,
    sync::Arc,
    time::{Duration, Instant},
};
use tap_protocol::{ClientCommand, PROTOCOL_VERSION};
use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
    net::{TcpListener, TcpStream},
    sync::{mpsc, Mutex},
};
use tracing::{error, info, warn};

const MAX_LINE: usize = 1024;
const OUTBOX: usize = 128;
const MAX_COMMANDS_PER_WINDOW: usize = 60;
const RATE_WINDOW: Duration = Duration::from_secs(5);

async fn send_line(
    tx: &mpsc::Sender<String>,
    peer: SocketAddr,
    username: Option<&str>,
    line: String,
) -> io::Result<()> {
    info!(%peer, player = ?username, response = %line, "wire message sent");
    tx.send(format!("{line}\n"))
        .await
        .map_err(|_| io::Error::other("client output closed"))
}

pub async fn run(addr: SocketAddr, world_path: String) -> io::Result<()> {
    let data = WorldData::load(&world_path)
        .map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err))?;
    let state = Arc::new(Mutex::new(GameState::new(data)));
    let listener = TcpListener::bind(addr).await?;
    println!("\x1b[32mTAP Server listening on {addr}\x1b[0m");
    let mut connections: HashMap<std::net::IpAddr, VecDeque<Instant>> = HashMap::new();
    loop {
        let (stream, peer) = listener.accept().await?;
        let now = Instant::now();
        let attempts = connections.entry(peer.ip()).or_default();
        while attempts
            .front()
            .is_some_and(|at| now.duration_since(*at) > Duration::from_secs(10))
        {
            attempts.pop_front();
        }
        attempts.push_back(now);
        if attempts.len() > 100 {
            warn!(ip = %peer.ip(), "rapid connection burst");
            drop(stream);
            continue;
        }
        info!(%peer, "client connected");
        let state = state.clone();
        tokio::spawn(async move {
            if let Err(err) = handle_client(stream, peer, state).await {
                error!(%peer, error = %err, "session error");
            }
            info!(%peer, "client disconnected");
        });
    }
}

async fn handle_client(
    stream: TcpStream,
    peer: SocketAddr,
    state: Arc<Mutex<GameState>>,
) -> io::Result<()> {
    let (reader, mut writer) = stream.into_split();
    info!(%peer, response = "OK hello proto=1", "wire message sent");
    writer
        .write_all(format!("OK hello proto={PROTOCOL_VERSION}\n").as_bytes())
        .await?;
    let (tx, mut rx) = mpsc::channel::<String>(OUTBOX);
    let writer_task = tokio::spawn(async move {
        while let Some(line) = rx.recv().await {
            if writer.write_all(line.as_bytes()).await.is_err() {
                break;
            }
        }
    });
    let mut reader = BufReader::new(reader);
    let mut line = Vec::with_capacity(256);
    let mut username = None;
    let mut commands = VecDeque::new();
    loop {
        line.clear();
        let mut oversized = false;
        let mut terminated = false;
        loop {
            let available = reader.fill_buf().await?;
            if available.is_empty() {
                break;
            }
            let newline = available.iter().position(|byte| *byte == b'\n');
            let take = newline.map_or(available.len(), |index| index + 1);
            if !oversized && line.len().saturating_add(take) <= MAX_LINE + 1 {
                line.extend_from_slice(&available[..take]);
            } else {
                oversized = true;
            }
            reader.consume(take);
            if newline.is_some() {
                terminated = true;
                break;
            }
        }
        if !terminated {
            break;
        }
        if oversized {
            warn!(%peer, "oversized protocol line");
            send_line(
                &tx,
                peer,
                username.as_deref(),
                "ERR 413 LINE_TOO_LONG".into(),
            )
            .await?;
            continue;
        }
        if line.last() == Some(&b'\n') {
            line.pop();
        }
        if line.last() == Some(&b'\r') {
            line.pop();
        }
        let raw = match std::str::from_utf8(&line) {
            Ok(value) => value,
            Err(_) => {
                send_line(
                    &tx,
                    peer,
                    username.as_deref(),
                    "ERR 400 INVALID_UTF8".into(),
                )
                .await?;
                continue;
            }
        };
        info!(%peer, raw, "command received");
        let now = Instant::now();
        while commands
            .front()
            .is_some_and(|at| now.duration_since(*at) > RATE_WINDOW)
        {
            commands.pop_front();
        }
        if commands.len() >= MAX_COMMANDS_PER_WINDOW {
            warn!(%peer, player = ?username, "command flooding detected");
            send_line(
                &tx,
                peer,
                username.as_deref(),
                "ERR 429 RATE_LIMITED".into(),
            )
            .await?;
            continue;
        }
        commands.push_back(now);
        let command = match ClientCommand::parse(raw) {
            Ok(command) => command,
            Err(err) => {
                warn!(%peer, error = %err, "malformed command");
                send_line(&tx, peer, username.as_deref(), "ERR 400 BAD_COMMAND".into()).await?;
                continue;
            }
        };
        if let Some(name) = username.as_deref() {
            let mut state_guard = state.lock().await;
            let reply = state_guard.dispatch(name, command);
            drop(state_guard);
            send_line(&tx, peer, Some(name), reply.line).await?;
            if reply.close {
                break;
            }
        } else {
            match command {
                ClientCommand::Connect { username: name } => {
                    let result = state.lock().await.authenticate(name.clone(), tx.clone());
                    match result {
                        Ok(()) => {
                            username = Some(name.clone());
                            send_line(&tx, peer, Some(&name), "OK connected".into()).await?;
                            let count = state.lock().await.player_count();
                            send_line(&tx, peer, Some(&name), format!("EVT STATS players={count}"))
                                .await?;
                        }
                        Err(reply) => {
                            warn!(%peer, response = %reply.line, "authentication rejected");
                            send_line(&tx, peer, None, reply.line).await?;
                        }
                    }
                }
                _ => {
                    send_line(&tx, peer, None, "ERR 400 NOT_CONNECTED".into()).await?;
                }
            }
        }
    }
    if let Some(name) = username {
        let events = state.lock().await.disconnect(&name);
        state.lock().await.send_events(events);
    }
    drop(tx);
    let _ = writer_task.await;
    Ok(())
}
