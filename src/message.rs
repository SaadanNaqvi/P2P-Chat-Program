use std::time::{SystemTime, UNIX_EPOCH};
use serde::{Serialize, Deserialize};

#[derive(Debug, Serialize, Deserialize)] // generates trait impl at compile time for this specific struct below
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
