use std::collections::HashMap;
use std::net::{TcpStream, TcpListener, SocketAddr};
use std::sync::{Arc, Mutex};
use std::io::{self, prelude::*, BufReader};
use std::time::{SystemTime, UNIX_EPOCH};
use std::thread;

use crate::protocol::Packet;
use crate::message::Message;

pub type Peers = Arc<Mutex<HashMap<SocketAddr, TcpStream>>>;

#[derive(Clone)]
pub struct Peer{
    pub username: String,
    pub address: SocketAddr,
    pub connections: Peers,
}

impl Peer {
    pub fn new(username: String) -> io::Result<Self>{
        let listener = TcpListener::bind("127.0.0.1:0")?;
        let address = listener.local_addr()?;

        let peer = Self {
            username,
            address,
            connections: Arc::new(Mutex::new(HashMap::new())),
        };

        let cloned_peer = peer.clone();

        thread::spawn(move || {
            cloned_peer.start_listener(listener);
        });

        Ok(peer)
    }

    fn start_listener(&self, listener: TcpListener) {
        for stream in listener.incoming() {
            match stream {
                Ok(stream) => {
                    let peer = self.clone();

                    thread::spawn(move || {
                        if let Err(e) = peer.register_connection(stream, true) {
                            eprintln!("Connection error: {}", e);
                        }
                    });
                }
                Err(e) => eprintln!("Listener error: {}", e),
            }
        }
    }

    fn register_connection(&self,mut stream: TcpStream,incoming: bool) -> io::Result<Vec<SocketAddr>> {
        let handshake = Packet::Handshake {
            username: self.username.clone(),
            address: self.address,
        };

        send_packet(&mut stream, &handshake)?;

        let mut reader = BufReader::new(stream.try_clone()?);

        let (username, address) = match read_packet(&mut reader)? {
            Packet::Handshake { username, address } => {
                (username, address)
            }
            _ => return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Expected handshake",
            )),
        };

        if address == self.address {
            return Ok(Vec::new());
        }

        let discovered;

        if incoming{
            let mut peers = self.connections.lock().unwrap();

            if peers.contains_key(&address){
                return Ok(Vec::new());
            }

            let known_peers = peers.keys().copied().collect();

            send_packet(
                &mut stream,
                &Packet::PeerList { peers: known_peers },
            )?;

            peers.insert(address, stream);

            discovered = Vec::new();
        } 
        else {
            discovered = match read_packet(&mut reader)?{
                Packet::PeerList { peers } => peers,
                _ => return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "Expected peer list",
                )),
            };

            let mut peers = self.connections.lock().unwrap();

            if peers.contains_key(&address){
                return Ok(discovered);
            }

            peers.insert(address, stream);
        }

        println!("[+] {} connected", username);

        let peer = self.clone();

        thread::spawn(move ||{
            peer.receive_messages(reader, address, username);
        });

        Ok(discovered)
    }

    pub fn connect_to_peer(&self, address: SocketAddr) -> io::Result<()>{
        let mut pending = vec![address];

        while let Some(address) = pending.pop(){
            if address == self.address{
                continue;
            }

            if self.connections.lock().unwrap().contains_key(&address){
                continue;
            }

            let stream = TcpStream::connect(address)?;

            let discovered = self.register_connection(stream, false)?;

            pending.extend(discovered);
        }

        Ok(())
    }

    fn receive_messages(&self, mut reader: BufReader<TcpStream>,address: SocketAddr,username: String) {
        loop {
            match read_packet(&mut reader){
                Ok(Packet::Chat(message)) => {
                    println!("{}: {}", username, message.content);
                }

                Ok(Packet::Disconnect) => break,

                Ok(_) => continue,

                Err(_) => break,
            }
        }

        self.connections.lock().unwrap().remove(&address);

        println!("[-] {} disconnected", username);
    }

    pub fn broadcast(&self, content: String) -> io::Result<()>{
        let message = Message {
            content,
            time_stamp: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_millis(),
        };

        let packet = Packet::Chat(message);

        let mut peers = self.connections.lock().unwrap();

        for (address, stream) in peers.iter_mut() {
            if let Err(e) = send_packet(stream, &packet) {
                eprintln!("Failed to send to {}: {}", address, e);
            }
        }

        Ok(())
    }

    pub fn list_peers(&self){
        let peers = self.connections.lock().unwrap();

        println!("Connected peers: {}", peers.len());

        for address in peers.keys() {
            println!("{}", address);
        }
    }
}

fn send_packet(stream: &mut TcpStream, packet: &Packet) -> io::Result<()>{
    let encoded = serde_json::to_string(packet)?;

    stream.write_all(encoded.as_bytes())?;
    stream.write_all(b"\n")?;

    Ok(())
}

fn read_packet(reader: &mut BufReader<TcpStream>) -> io::Result<Packet>{
    let mut received = String::new();

    if reader.read_line(&mut received)? == 0 {
        return Err(io::Error::new(
            io::ErrorKind::UnexpectedEof,
            "Peer disconnected",
        ));
    }

    Ok(serde_json::from_str(&received)?)
}