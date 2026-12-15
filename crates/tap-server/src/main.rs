//! TAP TCP server entry point (Person 1).

use std::env;
use std::io;
use tap_protocol::{ClientCommand, PROTOCOL_VERSION};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};
use tracing::{error, info, warn};

#[tokio::main]
async fn main() -> io::Result<()> {
    tracing_subscriber::fmt()
        .json()
        .with_current_span(false)
        .init();

    let mut args = env::args().skip(1);
    let addr = args
        .next()
        .unwrap_or_else(|| "127.0.0.1:4242".to_owned());
    let world_path = args
        .next()
        .unwrap_or_else(|| "world/world.json".to_owned());

    info!(%addr, %world_path, "starting TAP server");
    let listener = TcpListener::bind(&addr).await?;

    loop {
        let (stream, peer) = listener.accept().await?;
        info!(%peer, "client connected");
        tokio::spawn(async move {
            if let Err(err) = handle_client(stream, peer).await {
                error!(%peer, error = %err, "session error");
            }
            info!(%peer, "client disconnected");
        });
    }
}

async fn handle_client(stream: TcpStream, peer: std::net::SocketAddr) -> io::Result<()> {
    let (reader, mut writer) = stream.into_split();
    writer
        .write_all(format!("OK hello proto={PROTOCOL_VERSION}\n").as_bytes())
        .await?;

    let mut lines = BufReader::new(reader).lines();
    while let Some(line) = lines.next_line().await? {
        info!(%peer, raw = %line, "command received");
        match ClientCommand::parse(&line) {
            Ok(ClientCommand::Connect { username }) => {
                info!(%peer, %username, "player authenticated");
                writer.write_all(b"OK connected\n").await?;
            }
            Ok(ClientCommand::Quit) => {
                writer.write_all(b"OK bye\n").await?;
                break;
            }
            Ok(cmd) => {
                // TODO(Person 1): dispatch into shared world & game engine state
                let resp = format!("ERR NOT_IMPLEMENTED {cmd:?}\n");
                writer.write_all(resp.as_bytes()).await?;
            }
            Err(err) => {
                warn!(%peer, error = %err, "malformed command");
                let resp = format!("ERR BAD_COMMAND {err}\n");
                writer.write_all(resp.as_bytes()).await?;
            }
        }
    }

    Ok(())
}
