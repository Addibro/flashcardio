FROM rust:slim AS builder
WORKDIR /app

# Corporate CA cert (if present)
COPY ca-cert*.crt /usr/local/share/ca-certificates/
RUN apt-get update && apt-get install -y ca-certificates pkg-config libssl-dev && update-ca-certificates && rm -rf /var/lib/apt/lists/*

COPY Cargo.toml Cargo.lock* ./
RUN mkdir src && echo "fn main(){}" > src/main.rs && cargo build --release && rm -rf src
COPY src ./src
RUN touch src/main.rs && cargo build --release

FROM debian:bookworm-slim
COPY ca-cert*.crt /usr/local/share/ca-certificates/
RUN apt-get update && apt-get install -y ca-certificates && update-ca-certificates && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=builder /app/target/release/flashcards-backend .
EXPOSE 3000
CMD ["./flashcards-backend"]
