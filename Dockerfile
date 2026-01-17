# ---- build stage ----
FROM rust:1.91-bookworm AS builder

WORKDIR /app

# cache deps
COPY Cargo.toml ./
RUN mkdir src && echo "fn main() {}" > src/main.rs
RUN cargo build --release
RUN rm -rf src

# build actual app
COPY . .
RUN cargo build --release

# ---- runtime stage ----
FROM debian:bookworm-slim

WORKDIR /app

# required for TLS / DNS
RUN apt-get update && apt-get install -y ca-certificates && rm -rf /var/lib/apt/lists/*

COPY --from=builder /app/target/release/cfilesdemo /app/cfilesdemo

EXPOSE 3000
CMD ["./cfilesdemo"]
