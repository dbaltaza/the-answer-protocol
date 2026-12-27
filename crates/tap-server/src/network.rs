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
    drop(tx);
    let _ = writer_task.await;
    Ok(())
}
