use std::{env, io, net::SocketAddr};
use tap_server::network::run;
use tracing::{error, info};

#[tokio::main]
async fn main() -> io::Result<()> {
    tracing_subscriber::fmt()
        .json()
        .with_current_span(false)
        .init();
    let mut args = env::args().skip(1);
    let addr: SocketAddr = args
        .next()
        .unwrap_or_else(|| {
            return "127.0.0.1:4242".into();
        })
        .parse()
        .map_err(|err| {
            return io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("invalid listen address: {err}"),
            );
        })?;
    let world_path = args.next().unwrap_or_else(|| {
        return "world/world.json".into();
    });
    info!(%addr, %world_path, "starting TAP server");
    if let Err(err) = run(addr, world_path).await {
        error!(error = %err, "server stopped");
        return Err(err);
    }
    Ok(())
}
