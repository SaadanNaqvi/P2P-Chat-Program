use std::io::{self, prelude::*, BufReader};
use std::net::{TcpListener, TcpStream, SocketAddr};
use std::sync::{Arc, Mutex};
use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};
use std::thread;

use crate::protocol::Packet;

type Connections =
    Arc<Mutex<HashMap<SocketAddr, TcpStream>>>;

#[derive(Clone)]
pub struct Peer {
    pub username: String,
    pub address: SocketAddr,
    connections: Connections,
}

impl Peer {
    pub fn new(username: String) -> io::Result<Self>{
        let listener = TcpListener::bind("127.0.0.1:0")?;
        let address = listener.local_addr()?;

        let peer = Self {
            username,
            address,
            connections: Arc::new(
                Mutex::new(HashMap::new())
            ),
        };

        let listening_peer = peer.clone();

        thread::spawn(move || {
            listening_peer.start_listener(listener);
        });

        Ok(peer)
    }

    fn start_listener(&self, listener: TcpListener){
        for incoming in listener.incoming() {
            match incoming {
                Ok(stream) => {
                    let peer = self.clone();
    
                    thread::spawn(move || {
                        if let Err(e) = peer.register_connection(stream) {
                            eprintln!("Connection error: {}", e);
                        }
                    });
                }
    
                Err(e) => {
                    eprintln!("Listener error: {}", e);
                }
            }
        }
    }
}