use std::io::prelude::*;
use std::net::{TcpStream, TcpListener};
use std::thread;

fn handle_client(stream: TcpStream){

}

fn main() -> std::io::Result<()>{
    let listener = TcpListener::bind("127.0.0.1:7878")?;
    println!("Server listening on 127.0.0.1:7878");

    for stream in listener.incoming(){
        handle_client(stream?);
    }


    Ok(());
}