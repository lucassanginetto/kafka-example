FROM rust:slim-bookworm AS builder

# Install native dependencies required by librdkafka
RUN apt-get update && apt-get install -y \
  cmake \
  pkg-config \
  libssl-dev \
  build-essential \
  && rm -rf /var/lib/apt/lists/*

WORKDIR /app

# Cache dependencies
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo "fn main() {}" > src/main.rs
RUN cargo build --release

# Build real source
COPY src src
RUN cargo build --release

# Runtime image
FROM debian:bookworm-slim

# librdkafka uses OpenSSL at runtime
RUN apt-get update && apt-get install -y \
  libssl3 \
  ca-certificates \
  && rm -rf /var/lib/apt/lists/*

WORKDIR /app
COPY --from=builder /app/target/release/producer /app/producer

CMD [ "./producer" ]
