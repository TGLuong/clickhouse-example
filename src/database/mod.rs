use crate::entities::device_status::{DeviceQuery, DeviceStatus, InsertDeviceStatusRequest};

pub mod instance;

#[async_trait::async_trait]
pub trait DatabaseTrait {
    async fn get(&self, query: DeviceQuery) -> anyhow::Result<Vec<DeviceStatus>>;
    async fn on_status(&self, reqs: Vec<InsertDeviceStatusRequest>) -> anyhow::Result<()>;
}
