pub enum Command {
    Set { key: String, value: String },
    Get { key: String },
    Delete { key: String },
}

pub enum ParseError {
    InvalidCommand { command: String },
    MissingKey { command: String },
    MissingValue { command: String },
}

impl ParseError {
    pub fn message(&self) -> String {
        match self {
            ParseError::InvalidCommand { command } => {
                format!("Invalid command: {}", command)
            }
            ParseError::MissingKey { command } => {
                format!("Missing key for command: {}", command)
            }
            ParseError::MissingValue { command } => {
                format!("Missing value for command: {}", command)
            }
        }
    }
}

pub fn parse_command(input: &str) -> Result<Command, ParseError> {
    let mut parts = input.split_whitespace();

    let action = parts.next().unwrap_or("").to_uppercase();

    if !matches!(action.as_str(), "SET" | "GET" | "DELETE") {
        return Err(ParseError::InvalidCommand { command: action });
    }

    let key = parts.next().ok_or(ParseError::MissingKey {
        command: action.clone(),
    })?;

    match action.as_str() {
        "SET" => {
            let value = parts.collect::<Vec<_>>().join(" ");

            if value.is_empty() {
                return Err(ParseError::MissingValue { command: action });
            }

            Ok(Command::Set {
                key: key.to_string(),
                value,
            })
        }

        "GET" | "DELETE" => {
            if parts.next().is_some() {
                return Err(ParseError::InvalidCommand {
                    command: input.to_string(),
                });
            }

            match action.as_str() {
                "GET" => Ok(Command::Get {
                    key: key.to_string(),
                }),
                _ => Ok(Command::Delete {
                    key: key.to_string(),
                }),
            }
        }

        _ => unreachable!(),
    }
}
