FROM rust:1.85-alpine AS builder
WORKDIR /backend
COPY Cargo.toml Cargo.lock ./
COPY src ./src
RUN cargo build --release --locked && \
    mkdir -p /backend/out && \
    cp /backend/target/release/steam-diet /backend/out/steam-diet
