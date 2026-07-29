pub mod database;
pub mod entities;
pub mod http;

use std::{net::SocketAddr, task::Poll};

use clap::Parser;
use futures::{Stream, StreamExt};
use tokio::sync::mpsc;

use crate::{
    database::instance::Database,
    http::{HttpEvent, HttpServer, context::HttpContext},
};

#[derive(Debug, Parser)]
struct Args {
    #[arg(long, env, default_value = "127.0.0.1:8080")]
    http_addr: SocketAddr,
    #[arg(long, env, default_value = "http://127.0.0.1:8123")]
    database_endpoint: String,
    #[arg(long, env, default_value = "tutorial")]
    username: String,
    #[arg(long, env, default_value = "tutorial")]
    password: String,
    #[arg(long, env, default_value = "tutorial")]
    database: String,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt().init();
    let args = Args::parse();
    log::info!("Main: {args:?}");
    let database = Database::new(args.database_endpoint, args.username, args.password, args.database)?;
    let (http_context, http_rx) = HttpContext::new(database);
    let http_server = HttpServer::new(args.http_addr, http_context).await?;
    let mut runner = Runner { http_rx, http_server };
    while let Some(()) = runner.next().await {}
    Ok(())
}

struct Runner {
    http_rx: mpsc::Receiver<HttpEvent>,
    http_server: HttpServer,
}

impl Stream for Runner {
    type Item = ();

    fn poll_next(self: std::pin::Pin<&mut Self>, cx: &mut std::task::Context<'_>) -> std::task::Poll<Option<Self::Item>> {
        let this = self.get_mut();
        while let Poll::Ready(event) = this.http_rx.poll_recv(cx) {
            match event {
                Some(event) => match event {},
                None => return Poll::Ready(None),
            }
        }
        while let Poll::Ready(event) = this.http_server.poll_next_unpin(cx) {
            match event {
                Some(()) => {}
                None => return Poll::Ready(None),
            }
        }
        Poll::Pending
    }
}
