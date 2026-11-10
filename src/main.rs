mod command;
mod response;
mod server;
mod store;

use std::net::TcpListener;
use std::sync::{Arc, RwLock};
use std::thread;

use server::handle_client;
use store::Store;

fn main() {
    let store: Store = Arc::new(RwLock::new(std::collections::HashMap::new()));
    let listener = TcpListener::bind("127.0.0.1:8080").expect("Failed to bind");

    println!("Listening on 127.0.0.1:8080");

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                let store = Arc::clone(&store);

                thread::spawn(move || {
                    handle_client(stream, store);
                });
            }
            Err(e) => println!("Error: {}", e),
        }
    }
}
