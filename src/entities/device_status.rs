use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, clickhouse::Row, Serialize, Deserialize)]
pub struct DeviceStatus {
    hc_id: u64,
    device_id: u64,
    #[serde(with = "clickhouse::serde::chrono::datetime64::millis")]
    event_ts: DateTime<Utc>,
    device_status: bool,
}

impl TryFrom<InsertDeviceStatusRequest> for DeviceStatus {
    type Error = anyhow::Error;

    fn try_from(value: InsertDeviceStatusRequest) -> Result<Self, Self::Error> {
        Ok(Self {
            hc_id: value.hc_id,
            device_id: value.device_id,
            event_ts: DateTime::from_timestamp_millis(value.timestamp_ms).ok_or(anyhow::anyhow!("invalid timestamp_ms"))?,
            device_status: value.device_status,
        })
    }
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct DeviceQuery {
    pub hc_id: u64,
    pub device_id: u64,
    #[serde(with = "chrono::serde::ts_milliseconds")]
    pub start_time: DateTime<Utc>,
    #[serde(with = "chrono::serde::ts_milliseconds")]
    pub end_time: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct InsertDeviceStatusRequest {
    pub hc_id: u64,
    pub device_id: u64,
    pub timestamp_ms: i64,
    pub device_status: bool,
}
