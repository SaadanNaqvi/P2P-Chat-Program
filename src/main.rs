use std::io::{self, Write};

use p2p_chat_program::room::Room;
use p2p_chat_program::client::Client;

fn main() -> io::Result<()>{
    println!("What is your name?");
    io::stdout().flush()?; 
    let mut name = String::new();
    io::stdin().read_line(&mut name)?;
    let name = name.trim().to_string();

    let new_client = Client::new(name);

    println!("1: New Chat\n2: Join Chat");
    io::stdout().flush()?;
    let mut choice = String::new();
    io::stdin().read_line(&mut choice)?;
    let number: u16 = choice.trim().parse().expect("Please type a valid number!");

    match number{
        1 =>{
            let my_room = Room::new_room()?;

            println!("Chat room created!");
            println!("Room port: {}", my_room.port);

            my_room.join_room(&new_client)?;
        }
        2 => {
            println!("What room port do you want to join?");
            io::stdout().flush()?;
            let mut room_port = String::new();
            io::stdin().read_line(&mut room_port)?;
            let port: u16 = room_port.trim().parse().expect("Please type a valid number!");
            let my_room = Room::room(port);
            my_room.join_room(&new_client)?;
        }
        _ => println!("Invalid choice. Please enter 1 or 2."),
    }

    Ok(())
}
