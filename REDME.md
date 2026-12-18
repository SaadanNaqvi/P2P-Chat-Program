# P2P Chat Program

A lightweight, terminal based chat application written in Rust. 

Users can create and host their own chat rooms or join existing rooms through TCP connections without requiring a dedicated central server.

## Features

- Create and join independent chat rooms.
- Host-managed servers with automatic port allocation.
- Real-time messaging between multiple clients.
- Concurrent message transmission and reception.
- JSON-based message serialisation using Serde.
- Thread-safe connection management.
- Client disconnection handling.

## Getting Started

Ensure Rust and Cargo are installed, then run:

```bash
cargo run --bin p2p_chat_program
```

Enter your username and select one of the following options:

- **New Chat:** Create a room and receive its port number.
- **Join Chat:** Connect to an existing room using its port number.

Open multiple terminals to test communication between clients.


## Current Limitations

The application currently uses a host based relay architecture rather than fully decentralised peer to peer communication. Connections are local, messages are unencrypted, and rooms terminate when their host exits.

NEED TO MAKE IT PEER TO PEER

## Purpose

Built as a personal systems programming project to develop practical experience with Rust, concurrent programming and networked software.