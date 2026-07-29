use std::fmt::Debug;

use clickhouse::Client;

use crate::{
    database::DatabaseTrait,
    entities::device_status::{DeviceQuery, DeviceStatus, InsertDeviceStatusRequest},
};

#[derive(Clone)]
pub struct Database {
    client: Client,
}

impl Debug for Database {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Database").field("client", &"clickhouse_client").finish()
    }
}

impl Database {
    pub fn new(endpoint: String, user: String, pass: String, database: String) -> anyhow::Result<Self> {
        let client = Client::default().with_url(endpoint).with_user(user).with_password(pass).with_database(database);
        Ok(Self { client })
    }
}

#[async_trait::async_trait]
impl DatabaseTrait for Database {
    async fn get(&self, query: DeviceQuery) -> anyhow::Result<Vec<DeviceStatus>> {
        let data = self
            .client
            .query("SELECT * from device_history WHERE hc_id = ? AND device_id = ? AND event_ts >= fromUnixTimestamp64Milli(?) AND event_ts < fromUnixTimestamp64Milli(?);")
            .bind(query.hc_id)
            .bind(query.device_id)
            .bind(query.start_time.timestamp_millis())
            .bind(query.end_time.timestamp_millis())
            .fetch_all::<DeviceStatus>()
            .await?;
        Ok(data)
    }

    async fn on_status(&self, reqs: Vec<InsertDeviceStatusRequest>) -> anyhow::Result<()> {
        let mut insert = self.client.insert::<DeviceStatus>("device_history").await?;
        for req in reqs.into_iter() {
            insert.write(&req.try_into()?).await?;
        }
        insert.end().await?;
        Ok(())
    }
}

#[cfg(test)]
mod test {
    use chrono::{Duration, Utc};

    use crate::{
        database::{DatabaseTrait, instance::Database},
        entities::device_status::{DeviceQuery, InsertDeviceStatusRequest},
    };

    #[test_log::test(tokio::test)]
    async fn test_get() {
        let db = Database::new("http://localhost:8123".into(), "tutorial".into(), "tutorial".into(), "tutorial".into()).unwrap();
        let a = db
            .get(DeviceQuery {
                hc_id: 1,
                device_id: 1,
                start_time: Utc::now() - Duration::days(1),
                end_time: Utc::now() + Duration::days(1),
            })
            .await;
        log::info!("{a:?}");
    }

    #[test_log::test(tokio::test)]
    async fn test_set() {
        let db = Database::new("http://localhost:8123".into(), "tutorial".into(), "tutorial".into(), "tutorial".into()).unwrap();
        db.on_status(vec![InsertDeviceStatusRequest {
            hc_id: 1,
            device_id: 1,
            timestamp_ms: Utc::now().timestamp_millis(),
            device_status: true,
        }])
        .await
        .unwrap();
    }
}
