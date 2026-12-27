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
