# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Commands

### Build
```bash
cargo build          # Debug build
cargo build --release # Release build (used in Docker)
```

### Run
```bash
cargo run            # Run debug build (default port: 5050)
PORT=3000 cargo run  # Run with custom port
```

### Test
```bash
cargo test           # Run all tests
cargo test test_small_primes  # Run specific test
```

### Lint and Format
```bash
cargo fmt            # Format code
cargo clippy         # Lint code
cargo check          # Type check without building
```

### Deploy
```bash
fly deploy           # Deploy to Fly.io (app: protohackers-primetime-ahrav)
```

## Architecture

This is a TCP server implementing a prime number checking service using the JSON-RPC protocol. Key components:

- **Protocol**: JSON-RPC over TCP with newline-delimited messages
- **Request format**: `{"method": "isPrime", "number": <number>}`
- **Response format**: `{"method": "isPrime", "prime": true/false}`
- **Concurrency**: Uses Tokio for async I/O, spawning a new task per connection
- **Number handling**: Accepts integers and floats, converting to u64 when valid
- **Error handling**: Malformed requests receive `{}` response and close connection

The server listens on port 5050 by default (configurable via PORT env var) and handles each connection independently. Invalid JSON or non-isPrime methods terminate the connection gracefully.

## Deployment

The application is containerized with a multi-stage Dockerfile and deployed on Fly.io in the Seattle region. The service runs on port 5050 as a raw TCP service (not HTTP).