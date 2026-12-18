use serde::{Serialize, Deserialize};
use std::net::SocketAddr;
use crate::message::Message;

#[derive(Debug, Serialize, Deserialize)]
pub enum Packet{
    Handshake{
        username: String,
        address: SocketAddr,
    },

    PeerList{
        peers: Vec<SocketAddr>,
    },

    Chat(Message),

    Disconnect,
}