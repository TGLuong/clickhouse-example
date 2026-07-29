CREATE TABLE device_history
(
    hc_id UInt64,
    device_id UInt64,
    event_ts DateTime64(3, 'UTC'),
    device_status Bool,
)
ENGINE = MergeTree
ORDER BY (hc_id, device_id, event_ts)