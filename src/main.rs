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
    let cleanup_store = Arc::clone(&store);
    let listener = TcpListener::bind("127.0.0.1:8080").expect("Failed to bind");

    println!("Listening on 127.0.0.1:8080");

    thread::spawn(move || {
        loop {
            {
                let mut store = cleanup_store.write().unwrap();

                let now = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_secs();

                store.retain(|_, data| {
                    if let Some(expire_at) = data.expire_at {
                        expire_at > now
                    } else {
                        true
                    }
                });
            }

            thread::sleep(std::time::Duration::from_secs(1));
        }
    });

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
