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

    pub fn connect_to_peer($self, address: SocketAddr) -> std::io::Result<()>{
        if address == self.address {
            return Ok(());
        }

        let mut stream = TcpStream::connect(address)?;

        let handshake = Packet::Handshake{
            username: self.username.clone(),
            address: self.address,
        };

        let encoded = serde_json::to_string(&handshake)?;

        stream.write_all(encoded.as_bytes())?;
        stream.write_all(b"\n")?;

        self.connections.lock().unwrap().insert(
            address,
            stream.try_clone()?,
        );

        Ok(())
    }
}