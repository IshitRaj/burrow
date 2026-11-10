# Burrow

A small, experimental in-memory key-value store written in Rust.

I'm building Burrow to learn more about TCP networking, concurrency, memory management, and how databases work internally.

## Features

- In-memory key-value storage using `HashMap`
- Multiple concurrent TCP clients
- Thread-safe access with `Arc` and `RwLock`
- Simple text-based command protocol

## Getting Started

Requires Rust and Cargo.

```bash
cargo run
```

The server listens on `127.0.0.1:8080`.

Connect using netcat:

```bash
nc 127.0.0.1 8080
```

## Commands

```text
SET name Burrow
GET name
DELETE name
QUIT
```

`SET` supports values containing spaces.

## Current Limitations

Burrow is an educational project, not a production-ready database.

- Data is lost when the server stops.
- Uses a custom text protocol, not Redis RESP.
- No persistence, TTL, or memory limits yet.

## License

MIT License.