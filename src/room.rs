// Each room has its own server, and any client can connect to that server

use crate::server;
use crate::client::Client;

pub struct Room{
    pub port: u16,
}

impl Room{
    pub fn new_room() -> Self{
        std::thread::spawn(move || {server::start_server(0);});
        Room{port:0}
    }

    pub fn join_room(&self, cur_client: &Client) -> std::io::Result<()>{
        cur_client.connect(self.port)
    }
}