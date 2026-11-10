use std::io::{BufRead, BufReader, Write};
use std::net::TcpStream;

use crate::command::parse_command;
use crate::response::Response;
use crate::store::{Store, execute_command};

pub fn handle_client(mut stream: TcpStream, store: Store) {
    let mut reader = BufReader::new(stream.try_clone().expect("Clone Failed"));
    let mut line = String::new();

    loop {
        line.clear();

        let bytes_read = match reader.read_line(&mut line) {
            Ok(bytes) => bytes,
            Err(e) => {
                println!("Read Failed: {}", e);
                break;
            }
        };

        if bytes_read == 0 {
            break;
        }

        let input = line.trim();

        if input.eq_ignore_ascii_case("QUIT") {
            break;
        }

        let response = match parse_command(input) {
            Ok(command) => execute_command(command, &store),
            Err(error) => Response::Error {
                message: error.message(),
            },
        };

        let message = match response {
            Response::Success { message } => format!("+{}\r\n", message),
            Response::Error { message } => format!("-{}\r\n", message),
        };

        if stream.write_all(message.as_bytes()).is_err() {
            break;
        }
    }
}
