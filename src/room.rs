// Each room has its own server, and any client can connect to that server

use crate::server;
use crate::client::Client;

use std::net::TcpListener;
use std::thread;
use std::io;

pub struct Room{
    pub port: u16,
}

impl Room{
    pub fn room(port: u16) -> Self{
        Self{port}
    }

    pub fn new_room() -> io::Result<Self>{
        let address = "127.0.0.1:0";
        let listener = TcpListener::bind(&address)?;
        let port = listener.local_addr()?.port();

        thread::spawn(move || {
            let _ = server::start_server(&listener);
        });
        
        Ok(Self { port })

    }

    pub fn join_room(self, cur_client: &Client) -> io::Result<()>{
        cur_client.connect(self.port)
    }
}