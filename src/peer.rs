use std::collections::HashMap;
use std::net::{TcpStream, SocketAddr};
use std::sync::{Arc, Mutex};

pub type Peers = Arc<Mutex<HashMap<SocketAddr, TcpStream>>>;

pub struct Peer {
    pub username: String,
    pub address: SocketAddr,
    pub connections: Peers,
}

impl Peer {
    pub fn new(username: String, address: SocketAddr) -> Self{
        Self {
            username,
            address,
            connections: Arc::new(
                Mutex::new(HashMap::new())
            ),
        }
    }
}