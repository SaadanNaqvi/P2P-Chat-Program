use std::time::{SystemTime, UNIX_EPOCH};
use serde::{Serialize, Deserialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct Message{
    content: String,
    time_stamp: u128,
}

/*
impl Message{
    fn new_message(){
        time_stamp = now.as_millis();
    }
}
*/
