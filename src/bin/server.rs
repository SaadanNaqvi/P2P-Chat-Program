use std::io::prelude::*;
use std::net::{TcpStream, TcpListener, SocketAddr};
use std::thread;
use std::sync::{Arc, Mutex};
use std::collections::HashMap;
use std::io::BufReader;

use p2p_chat_program::message::Message;

type Clients = Arc<Mutex<HashMap<SocketAddr, TcpStream>>>;

fn handle_client(stream: TcpStream, clients: Clients) -> std::io::Result<()>{
    let sender = stream.peer_addr()?;
    let mut reader = BufReader::new(stream);

    loop {
        let mut received = String::new();
    
        let bytes_read = reader.read_line(&mut received)?;
    
        if bytes_read == 0 {
            break;
        }
    
        let decoded: Message = serde_json::from_str(&received)?;
    
        println!("{:?}", decoded);

        let mut connected = clients.lock().unwrap();

        for (addr, client) in connected.iter_mut(){
            if *addr != sender {
                if let Err(e) = client.write_all(received.as_bytes()){
                    eprintln!("Failed to send to {}: {}", addr, e);
                }
            }
        }
    }

    

    Ok(())
}

pub fn start_server(port: u16) -> std::io::Result<()>{
    let address = format!("127.0.0.1:{}", port);
    let listener = TcpListener::bind(address)?;
    let clients: Clients = Arc::new(Mutex::new(HashMap::new())); // Arc shared ownership, threads for hashmaps contents :D

    println!("Server listening on {}", address);

    for stream in listener.incoming(){
        let stream = stream?;
        let addr = stream.peer_addr()?;

        clients.lock().unwrap().insert(
            addr,
            stream.try_clone()?
        );

        println!("Client connected: {}", addr);

        let clients = Arc::clone(&clients);
        thread::spawn(move || {
            let _ = handle_client(stream, Arc::clone(&clients));
            clients.lock().unwrap().remove(&addr);
            println!("Client disconnected: {}", addr);
        });
    }


    Ok(())
}

#[allow(dead_code)]
fn main() {
    start_server(8080);
}