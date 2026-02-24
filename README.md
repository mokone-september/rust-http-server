# Rust HTTP Server

A high-performance, async HTTP server built with Rust, featuring the Axum web framework and Tokio runtime.

## Features

- 🚀 **Blazing Fast**: Built with Rust's zero-cost abstractions
- 🔒 **Type Safe**: Compile-time guarantees for correctness
- ⚡ **Async/Await**: Non-blocking I/O with Tokio
- 🛡️ **Memory Safe**: No null pointers, no data races
- 🎯 **Clean Architecture**: Modular design with separation of concerns
- 📊 **Request Tracing**: Built-in logging and tracing
- 🌐 **CORS Support**: Cross-origin resource sharing enabled
- 🛑 **Graceful Shutdown**: Handles SIGINT/SIGTERM properly

## Requirements

- Rust 1.70 or later

## Installation

```bash
# Install Rust (if not already installed)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Create project
cargo new rust-http-server
cd rust-http-server

# Replace Cargo.toml and create source files as shown above
```

## Running

```bash
# Development mode with hot reload (install cargo-watch)
cargo install cargo-watch
cargo watch -x run

# Development mode
cargo run

# Production mode (optimized)
cargo run --release

# Build binary
cargo build --release
./target/release/rust-http-server
```

The server will start on `http://localhost:3000`

## Available Endpoints

### GET /

Welcome page with documentation

```bash
curl http://localhost:3000/
```

### GET /health

Health check endpoint

```bash
curl http://localhost:3000/health
```

### GET /api/hello

Returns a JSON greeting

```bash
curl http://localhost:3000/api/hello
```

Response:

```json
{
  "success": true,
  "message": "Hello from Rust",
  "data": {
    "version": "1.0.0",
    "timestamp": 1702857600,
    "language": "Rust",
    "framework": "Axum"
  }
}
```

### GET /api/time

Returns current server time

```bash
curl http://localhost:3000/api/time
```

Response:

```json
{
  "success": true,
  "data": {
    "timestamp": 1702857600,
    "iso8601": "2023-12-18T00:00:00+00:00",
    "formatted": "2023-12-18 00:00:00 UTC",
    "timezone": "UTC"
  }
}
```

### POST /api/echo

Echoes back the JSON payload

```bash
curl -X POST http://localhost:3000/api/echo \
  -H "Content-Type: application/json" \
  -d '{"message":"Hello Rust","value":42}'
```

Response:

```json
{
  "success": true,
  "message": "Echo successful",
  "data": {
    "received": {
      "message": "Hello Rust",
      "value": 42
    },
    "length": 34
  }
}
```

## Project Structure

```
src/
├── main.rs         # Application entry point
├── server.rs       # Server configuration and startup
├── router.rs       # Route definitions
├── handlers.rs     # Request handlers
└── middleware.rs   # Middleware functions
```

## Development

### Run tests

```bash
cargo test
```

### Format code

```bash
cargo fmt
```

### Lint code

```bash
cargo clippy
```

### Check code without building

```bash
cargo check
```

### Build for production

```bash
cargo build --release
```

The optimized binary will be in `target/release/rust-http-server`

## Performance Optimization

The `Cargo.toml` includes release optimizations:

- `opt-level = 3` - Maximum optimization
- `lto = true` - Link-time optimization
- `codegen-units = 1` - Better optimization at cost of compile time

## Docker Deployment

Create a `Dockerfile`:

```dockerfile
FROM rust:1.75 as builder
WORKDIR /app
COPY . .
RUN cargo build --release

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y libssl3 ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=builder /app/target/release/rust-http-server /usr/local/bin/
EXPOSE 3000
CMD ["rust-http-server"]
```

Build and run:

```bash
docker build -t rust-http-server .
docker run -p 3000:3000 rust-http-server
```

## Dependencies

- **axum**: Web framework built on Tokio
- **tokio**: Async runtime
- **tower**: Middleware and service abstractions
- **tower-http**: HTTP-specific middleware
- **serde**: Serialization/deserialization
- **tracing**: Application-level tracing
- **chrono**: Date and time handling

## Benchmarking

```bash
# Install wrk
# Ubuntu/Debian: sudo apt install wrk
# macOS: brew install wrk

# Run benchmark
wrk -t12 -c400 -d30s http://localhost:3000/api/hello
```

## License

MIT

```

---

## Quick Start

```bash
# Create new Rust project
cargo new rust-http-server
cd rust-http-server

# Replace Cargo.toml content with the version above

# Create source files
# Copy all src/*.rs files into src/ directory

# Run the server
cargo run

# For production build
cargo build --release
./target/release/rust-http-server
```

## Testing the Server

```bash
# Health check
curl http://localhost:3000/health

# JSON API
curl http://localhost:3000/api/hello

# Time endpoint
curl http://localhost:3000/api/time

# Echo endpoint
curl -X POST http://localhost:3000/api/echo \
  -H "Content-Type: application/json" \
  -d '{"test":"data","number":123}'

# Home page
curl http://localhost:3000/
# or open in browser: http://localhost:3000
```

## Why Rustlang?

- **Performance**: Comparable to C/C++ with memory safety
- **Concurrency**: Fearless concurrency with no data races
- **Reliability**: Catch bugs at compile time
- **Productivity**: Great tooling and package ecosystem
