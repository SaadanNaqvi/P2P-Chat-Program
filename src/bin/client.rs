use std::io::prelude::*;
use std::net::TcpStream;

use P2P_Chat_Program::message::Message;

fn main() -> std::io::Result<()>{
    let mut stream = TcpStream::connect("127.0.0.1:7878")?;
    println!("Connected to server");

    // client side writing
    loop{
        let mut input = String::new();
        io:stdin().read_line($mut input).expect("Failed to read line");
        let new_message = Message{input, now.as_millis()};

        stream.write_all(new_message)?;
        stream.read(&mut [0; 128])?;
    }
    stream.write()
    Ok(())
}