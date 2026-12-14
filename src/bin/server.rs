use std::io::prelude::*;
use std::net::{TcpStream, TcpListener};
use std::thread;
use std::sync::{Arc, Mutex};
use std::collections::HashMap;

use P2P_Chat_Program::message::Message;

type Clients = Arc<Mutex<HashMap<SocketAddr, TcpStream>>>;

fn handle_client(mut stream: TcpStream) -> std::io::Result<()>{
    let mut buffer = [0; 1024];
    let decoded: Message = serde_json::from_str(&received)?;

    loop {
        let bytes_read = stream.read(&mut buffer)?;
        if bytes_read == 0 {
            break; // Client disconnected
        }
        stream.write_all(&buffer[..bytes_read])?;
    }

    Ok(());
}

fn main() -> std::io::Result<()>{
    let listener = TcpListener::bind("127.0.0.1:7878")?;
    let clients: Clients = Arc::new:(Mutex::new(HashMap::new())); // Arc shared ownership, threads for hashmaps contents :D

    println!("Server listening on 127.0.0.1:7878");

    

    for stream in listener.incoming(){
        let stream = stream?;
        thread::spawn(move || {handle_client(stream);});
    }


    Ok(());
}