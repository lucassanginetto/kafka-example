use std::env;
use std::{thread::sleep, time::Duration};

use chrono::{DateTime, Utc};
use mockd::datetime;
use rdkafka::config::ClientConfig;
use rdkafka::error::KafkaError;
use rdkafka::producer::{FutureProducer, FutureRecord};
use serde::Serialize;

#[derive(Debug, Serialize)]
struct TemperatureData {
    sensor_id: String,
    temperature: f64,
    timestamp: DateTime<Utc>,
}

impl TemperatureData {
    fn generate() -> Self {
        Self {
            sensor_id: format!("{}", rand::random_range(1..=50)),
            temperature: math::round::half_to_even(rand::random_range(-10.0..=40.0), 2),
            timestamp: datetime::date(),
        }
    }
}

#[tokio::main]
async fn main() -> Result<(), KafkaError> {
    let producer: FutureProducer = ClientConfig::new()
        .set(
            "bootstrap.servers",
            env::var("KAFKA_BOOTSTRAPSERVER").unwrap(),
        )
        .set("message.timeout.ms", "5000")
        .create()?;

    let topic = "temperature_sensor_topic";

    loop {
        let data = TemperatureData::generate();
        match producer
            .send(
                FutureRecord::to(topic)
                    .payload(&serde_json::to_string(&data).unwrap())
                    .key(&data.sensor_id),
                Duration::from_secs(0),
            )
            .await
        {
            Ok(delivery) => {
                println!(
                    "Delivered {:?} to topic {} partition [{}] at offset {}",
                    data, topic, delivery.partition, delivery.offset
                );
            }
            Err((error, _)) => eprintln!("Delivery failed: {}", error),
        }
        sleep(Duration::from_secs(1));
    }
}
