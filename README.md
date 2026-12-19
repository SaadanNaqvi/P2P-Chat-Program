# P2P Chat Program

A lightweight, terminal based, peer-to-peer chat application written in Rust.

Users can create and join decentralised chat rooms through direct TCP connections without requiring a central server. Each participant acts as both a client and a listener, forming a full mesh peer-to-peer network.

## Features

- Create and join independent chat rooms.
- Decentralised full-mesh P2P architecture.
- Automatic port allocation and peer discovery through handshake and peer-list exchange.
- Direct communication between connected peers.
- Concurrent message transmission and reception.
- JSON-based message serialisation using Serde.
- Thread-safe connection management using `Arc` and `Mutex`.
- Peer disconnection handling.
- Continued communication after the original room creator disconnects.

## Getting Started

Ensure Rust and Cargo are installed, then run:

```bash
cargo run --bin p2p_chat_program
```

Enter your username and select one of the following options:

- **New Chat:** Create a room and receive its port number.
- **Join Chat:** Connect to an existing peer using its port number.

Open multiple terminals to test communication between peers.

### Commands

| Command | Description |
|---|---|
| `/peers` | List connected peers |
| `/quit` | Disconnect and exit the application |

## Current Limitations

The application currently supports local TCP connections. Messages are unencrypted, peer identities are unauthenticated, and the full-mesh architecture is intended for small chat rooms.

## Purpose

Built as a personal systems programming project to develop practical experience with Rust, TCP networking, multithreading, ownership, thread synchronisation, protocol design and decentralised network architectures.

The project evolved from a centralised client-server chat application into a decentralised peer-to-peer network without relying on external networking frameworks.