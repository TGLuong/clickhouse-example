use std::{net::SocketAddr, pin::Pin, task::Poll};

use axum::{Router, serve::Serve};
use futures::{Stream, StreamExt};
use tokio::net::TcpListener;

use crate::http::{api::router, context::HttpContext};

pub mod api;
pub mod context;

#[derive(Debug)]
pub enum HttpEvent {}

pub struct HttpServer {
    server: Pin<Box<dyn Future<Output = std::io::Result<()>> + Send + 'static>>,
}

impl HttpServer {
    pub async fn new(http_addr: SocketAddr, context: HttpContext) -> anyhow::Result<Self> {
        let router = router(context);
        let listener = TcpListener::bind(http_addr).await?;
        let server = Box::pin(async move { axum::serve(listener, router).await });
        Ok(Self { server })
    }
}

impl Stream for HttpServer {
    type Item = ();

    fn poll_next(self: std::pin::Pin<&mut Self>, cx: &mut std::task::Context<'_>) -> std::task::Poll<Option<Self::Item>> {
        let this = self.get_mut();
        this.server.as_mut().poll(cx).map(|e| e.ok())
    }
}
