use std::io::prelude::*;
use std::net::TcpStream;

use P2P_Chat_Program::message::Message;

fn main() -> std::io::Result<()>{
    let mut stream = TcpStream::connect("127.0.0.1:7878")?;
    println!("Connected to server");

    // client side writing
    loop{

    }
    stream.write()
    Ok(())
}