use std::collections::HashMap;
use std::sync::{Arc, RwLock};

use crate::command::Command;
use crate::response::Response;

pub type Store = Arc<RwLock<HashMap<String, String>>>;

pub fn execute_command(command: Command, store: &Store) -> Response {
    match command {
        Command::Set { key, value } => {
            let mut store = store.write().unwrap();
            store.insert(key, value);

            Response::Success {
                message: "OK".to_string(),
            }
        }

        Command::Get { key } => {
            let store = store.read().unwrap();

            match store.get(&key) {
                Some(value) => Response::Success {
                    message: value.clone(),
                },
                None => Response::Error {
                    message: "Key not found".to_string(),
                },
            }
        }

        Command::Delete { key } => {
            let mut store = store.write().unwrap();

            match store.remove(&key) {
                Some(_) => Response::Success {
                    message: "OK".to_string(),
                },
                None => Response::Error {
                    message: "Key not found".to_string(),
                },
            }
        }
    }
}
