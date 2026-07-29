use tokio::sync::mpsc;

use crate::{database::instance::Database, http::HttpEvent};

#[derive(Debug, Clone)]
pub struct HttpContext {
    pub tx: mpsc::Sender<HttpEvent>,
    pub database: Database,
}

impl HttpContext {
    pub fn new(database: Database) -> (Self, mpsc::Receiver<HttpEvent>) {
        let (tx, rx) = mpsc::channel(10);
        (Self { tx, database }, rx)
    }
}
