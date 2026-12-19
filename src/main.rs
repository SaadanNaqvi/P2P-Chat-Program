use std::io::{self, Write};
use std::net::SocketAddr;

use p2p_chat_program::peer::Peer;

fn main() -> io::Result<()>{
    println!("What is your name?");
    io::stdout().flush()?;

    let mut name = String::new();
    io::stdin().read_line(&mut name)?;

    let peer = Peer::new(name.trim().to_string())?;

    println!("1: New Chat\n2: Join Chat");

    let mut choice = String::new();
    io::stdin().read_line(&mut choice)?;

    match choice.trim() {
        "1" =>{
            println!("Chat room created!");
            println!("Room port: {}", peer.address.port());
        }

        "2" =>{
            println!("What room port do you want to join?");

            let mut room_port = String::new();
            io::stdin().read_line(&mut room_port)?;

            let port: u16 = room_port.trim()
                .parse()
                .map_err(|_| io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "Invalid port",
                ))?;

            let address = SocketAddr::from(
                ([127, 0, 0, 1], port)
            );

            peer.connect_to_peer(address)?;

            println!("Joined chat room!");
        }

        _ => {
            println!("Invalid choice.");
            return Ok(());
        }
    }

    println!("Your port: {}", peer.address.port());
    println!("/peers - List peers");
    println!("/quit - Exit chat");

    loop{
        let mut input = String::new();

        if io::stdin().read_line(&mut input)? == 0 {
            break;
        }

        match input.trim(){
            "/quit" => break,
            "/peers" => peer.list_peers(),
            "" => continue,
            message => peer.broadcast(message.to_string())?,
        }
    }

    Ok(())
}