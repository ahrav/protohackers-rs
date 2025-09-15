# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

RFC 862 Echo Server implementation supporting both TCP and UDP on the same port. This is a Protohackers challenge solution that demonstrates concurrent network programming in Rust using Tokio.

## Build and Development Commands

```bash
# Build debug version
cargo build

# Build release version (used in Docker)
cargo build --release

# Run locally (default port 5050)
cargo run

# Run with custom port
PORT=8080 cargo run

# Quick compilation check
cargo check
```

## Architecture Overview

The server uses Tokio's multi-threaded runtime to handle TCP and UDP connections concurrently:

- **Concurrent Execution**: `tokio::try_join!` runs TCP and UDP servers simultaneously on the same port
- **TCP Implementation**: 
  - Uses `tokio::io::copy` for zero-copy streaming between read/write halves
  - Enables TCP_NODELAY for low-latency echoing
  - Spawns a new task for each connection
- **UDP Implementation**:
  - Single-threaded with 65535-byte buffer (max UDP payload + overhead)
  - Handles errors without crashing the server

## Testing the Server

```bash
# Test TCP echo
echo "Hello, TCP!" | nc localhost 5050

# Test UDP echo  
echo "Hello, UDP!" | nc -u localhost 5050

# Test with socat (TCP)
echo "test" | socat - TCP:localhost:5050

# Test with socat (UDP)
echo "test" | socat - UDP:localhost:5050
```

## Deployment

The application is deployed on Fly.io:

```bash
# Deploy to Fly.io
fly deploy

# View logs
fly logs

# Check deployment status
fly status
```

Docker build uses multi-stage build for minimal image size and runs as non-root user.