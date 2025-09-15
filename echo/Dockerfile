# Build
FROM rust:latest AS builder
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY src ./src
RUN cargo build --release

# Run
FROM debian:bookworm-slim
RUN useradd -m app
COPY --from=builder /app/target/release/rfc862-echo /usr/local/bin/app
USER app
ENV PORT=5050
EXPOSE 5050/tcp 5050/udp
CMD ["app"]
