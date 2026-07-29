use axum::{
    Json, Router,
    extract::{Query, State},
    routing::get,
};

use crate::{
    database::DatabaseTrait,
    entities::device_status::{DeviceQuery, DeviceStatus, InsertDeviceStatusRequest},
    http::context::HttpContext,
};

pub fn router(context: HttpContext) -> Router {
    Router::new().route("/api/status", get(get_status).post(set_status)).with_state(context)
}

async fn get_status(State(context): State<HttpContext>, Query(query): Query<DeviceQuery>) -> Json<Vec<DeviceStatus>> {
    let mut res = vec![];
    if let Ok(data) = context.database.get(query).await {
        res = data;
    }
    Json(res)
}

async fn set_status(State(context): State<HttpContext>, Json(body): Json<Vec<InsertDeviceStatusRequest>>) {
    if let Err(e) = context.database.on_status(body).await {
        log::error!("[HttpServer] on status error: {e:?}");
    }
}
