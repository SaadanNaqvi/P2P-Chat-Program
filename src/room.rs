// Each room has its own server, and any client can connect to that server

use p2p_chat_program::server;
use p2p_chat_program::client;

pub struct Room{
    pub port: u16,
}

impl Room{
    fn new_room(port: u16) -> Self{
        std::thread::spawn(move || {server::start_server(port);});
        Room{port}
    }

    fn join_room(&self){
        client::connect(self.port);
    }
}