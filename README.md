# Burrow

A small, experimental in-memory key-value store written in Rust.

I'm building Burrow to learn more about TCP networking, concurrency, memory management, and how databases work internally.

## Features

- In-memory key-value storage using `HashMap`
- Multiple concurrent TCP clients
- Thread-safe access with `Arc` and `RwLock`
- Simple text-based command protocol
- Key expiration with `SETEX`
- Automatic cleanup of expired keys through a background thread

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
SETEX session 60 temporary value
DELETE name
QUIT
```

`SET` and `SETEX` support values containing spaces.

`SETEX <key> <seconds> <value>` stores a value that expires after the specified duration.

## Current Limitations

Burrow is an educational project, not a production-ready database.

- Data is lost when the server stops.
- Uses a custom text protocol, not Redis RESP.
- No persistence or memory limits yet.
- Expiration cleanup scans the entire store every second.

## License

MIT License.