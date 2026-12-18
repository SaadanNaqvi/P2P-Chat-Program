use p2p_chat_program::room;
use p2p_chat_program::client;

fn main() {
    println!("What is your name?");
    let mut name = String::new();
    io::stdin().read_line(&mut name)?;

    println!("1: New Chat\n2: Join Chat");
    let mut choice = String::new();
    io::stdin().read_line(&mut choice)?;
    let number: u16 = choice.trim().parse().expect("Please type a valid number!");



    match number{
        1 => 
    }
}
