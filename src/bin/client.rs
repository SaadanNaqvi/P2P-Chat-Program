use std::io::{self, prelude::*, BufReader};
use std::net::{TcpStream, Shutdown};
use std::time::{SystemTime, UNIX_EPOCH};
use std::thread;

use p2p_chat_program::message::Message;

fn main() -> std::io::Result<()>{
    let mut stream = TcpStream::connect("127.0.0.1:7878")?;
    let read_stream = stream.try_clone()?;

    let receiver = thread::spawn(move || {
        let mut reader = BufReader::new(read_stream);

        loop{
            let mut received = String::new();
            
            match reader.read_line(&mut received) {
                Ok(0) => break,
    
                Ok(_) => {
                    println!("{}", received.trim_end());
                }
    
                Err(e) => {
                    eprintln!("Error: {}", e);
                    break;
                }
            }
        }
    });

    println!("Connected to server");
    

    // client side writing
    loop{
        let mut input = String::new();
        io::stdin().read_line(&mut input)?;

        if input.trim() == "/quit"{
            break;
        }

        let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
        let new_message = Message{
            content: input, 
            time_stamp: now.as_millis(),
        };

        let encoded = serde_json::to_string(&new_message)?;

        stream.write_all(encoded.as_bytes())?;
        stream.write_all(b"\n")?;

        let mut buffer = [0u8; 128];
        let n = stream.read(&mut buffer)?;

        println!("{}", String::from_utf8_lossy(&buffer[..n]));
    }

    stream.shutdown(Shutdown::Both)?;
    receiver.join().unwrap();

    Ok(())
}