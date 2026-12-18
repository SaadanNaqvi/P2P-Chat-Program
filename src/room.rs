// Each room has its own server, and any client can connect to that server

use crate::server;
use crate::client::Client;

use std::net::{TcpListener, SocketAddr};

pub struct Room{
    pub port: u16,
}

impl Room{
    pub fn Room() -> Self{
        Room{port: 0}
    }

    pub fn new_room() -> Self{
        let address = "127.0.0.1:0";
        let listener = TcpListener::bind(&address);
        server::start_server(listener.as_ref().expect("Incorrect Address"));
        
        Room{port:listener.expect("Listener Failure").local_addr().expect("Uknown local address").port()}
    }

    pub fn join_room(mut self, cur_client: &Client, port_join: u16) -> std::io::Result<()>{
        self.port = port_join;
        cur_client.connect(self.port)
    }
}