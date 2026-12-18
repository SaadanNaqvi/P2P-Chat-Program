use std::io::{self, prelude::*, BufReader};
use std::net::{TcpStream, Shutdown};
use std::time::{SystemTime, UNIX_EPOCH};
use std::thread;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::message::Message;

pub static NEXT_CLIENT_ID: AtomicU64 = AtomicU64::new(1);

pub struct Client{
    name: String,
    id: u64,
}

impl Client{
    pub fn new(name: String) -> Self {
        let id = NEXT_CLIENT_ID.fetch_add(1, Ordering::Relaxed);
        Client { name, id }
    }

    pub fn connect(&self, port: u16) -> std::io::Result<()>{
        let address = format!("127.0.0.1:{}", port);
        let mut stream = TcpStream::connect(address)?;
        let read_stream = stream.try_clone()?;

        let name = self.name.clone();

        let receiver = thread::spawn(move || {
            let mut reader = BufReader::new(read_stream);

            loop{
                let mut received = String::new();
                
                match reader.read_line(&mut received) {
                    Ok(0) => break,
        
                    Ok(_) => {
                        let decoded: Message = serde_json::from_str(&received).unwrap();
                        println!("{}: {}", name, decoded.content);
                    }
        
                    Err(e) => {
                        eprintln!("Error: {}", e);
                        break;
                    }
                }
            }
        });

        println!("{} (ID: {}) connected to server", self.name, self.id);
        

        // client side writing
        loop{
            let mut input = String::new();
            io::stdin().read_line(&mut input)?;

            if input.trim() == "/quit"{
                break;
            }

            let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
            let new_message = Message{
                content: input.trim().to_string(),
                time_stamp: now.as_millis(),
            };

            let encoded = serde_json::to_string(&new_message)?;

            stream.write_all(encoded.as_bytes())?;
            stream.write_all(b"\n")?;
        }

        stream.shutdown(Shutdown::Both)?;
        receiver.join().unwrap();

        Ok(())
    }
}