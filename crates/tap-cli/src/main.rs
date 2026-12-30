//! TAP CLI client entry point (Person 2).

use std::env;
use std::io;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpStream;

#[tokio::main]
async fn main() -> io::Result<()> {
    let addr = env::args().nth(1).unwrap_or_else(|| {
        return "127.0.0.1:4242".to_owned();
    });

    println!("Connecting to TAP server at {addr}...");
    let stream = TcpStream::connect(&addr).await?;
    let (reader, mut writer) = stream.into_split();

    let mut server_lines = BufReader::new(reader).lines();
    let mut stdin_lines = BufReader::new(tokio::io::stdin()).lines();

    loop {
        tokio::select! {
            server_msg = server_lines.next_line() => {
                match server_msg? {
                    Some(line) => println!("{line}"),
                    None => {
                        println!("Server closed connection.");
                        break;
                    }
                }
            }
            user_input = stdin_lines.next_line() => {
                match user_input? {
                    Some(line) => {
                        let trimmed = line.trim();
                        if trimmed.is_empty() {
                            continue;
                        }
                        writer.write_all(format!("{trimmed}\n").as_bytes()).await?;
                        if trimmed.eq_ignore_ascii_case("QUIT") {
                            break;
                        }
                    }
                    None => break,
                }
            }
        }
    }

    return Ok(());
}
