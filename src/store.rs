use std::collections::HashMap;
use std::sync::{Arc, RwLock};

use crate::command::Command;
use crate::response::Response;

pub struct StoreData {
    pub value: String,
    pub expire_at: Option<u64>,
}

pub type Store = Arc<RwLock<HashMap<String, StoreData>>>;

pub fn execute_command(command: Command, store: &Store) -> Response {
    match command {
        Command::Set { key, value } => {
            let mut store = store.write().unwrap();

            store.insert(
                key,
                StoreData {
                    value,
                    expire_at: None,
                },
            );

            Response::Success {
                message: "OK".to_string(),
            }
        }

        Command::SetEx {
            key,
            value,
            expire_at,
        } => {
            let mut store = store.write().unwrap();

            store.insert(
                key,
                StoreData {
                    value,
                    expire_at: Some(expire_at),
                },
            );

            Response::Success {
                message: "OK".to_string(),
            }
        }

        Command::Get { key } => {
            let mut store = store.write().unwrap();

            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs();

            match store.get(&key) {
                Some(data) => {
                    if data.expire_at.is_some_and(|expiry| now >= expiry) {
                        store.remove(&key);

                        Response::Error {
                            message: "Key not found".to_string(),
                        }
                    } else {
                        Response::Success {
                            message: data.value.clone(),
                        }
                    }
                }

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
