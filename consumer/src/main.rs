use std::env;

use rdkafka::config::ClientConfig;
use rdkafka::consumer::{Consumer, StreamConsumer};
use rdkafka::error::KafkaError;
use rdkafka::message::Message;

#[tokio::main]
async fn main() -> Result<(), KafkaError> {
    let consumer: StreamConsumer = ClientConfig::new()
        .set(
            "bootstrap.servers",
            env::var("KAFKA_BOOTSTRAPSERVER").unwrap(),
        )
        .set("auto.offset.reset", "earliest")
        .set("enable.auto.commit", "true")
        .set("group.id", "temperature_sensor_consumer_group")
        .create()?;
    consumer.subscribe(&["temperature_sensor_topic"])?;

    loop {
        match consumer.recv().await {
            Err(error) => eprintln!("Kafka error: {}", error),
            Ok(message) => println!(
                "Received: {}",
                match message.payload_view::<str>() {
                    Some(Ok(str)) => str,
                    Some(Err(_)) => "<invalid utf-8>",
                    None => "<empty>",
                }
            ),
        }
    }
}
