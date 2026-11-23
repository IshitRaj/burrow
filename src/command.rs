pub enum Command {
    Set {
        key: String,
        value: String,
    },
    SetEx {
        key: String,
        value: String,
        expire_at: u64,
    },
    Get {
        key: String,
    },
    Delete {
        key: String,
    },
}

pub enum ParseError {
    InvalidCommand { command: String },
    MissingKey { command: String },
    MissingValue { command: String },
    InvalidDuration,
}

impl ParseError {
    pub fn message(&self) -> String {
        match self {
            Self::InvalidCommand { command } => {
                format!("Invalid command: {command}")
            }
            Self::MissingKey { command } => {
                format!("Missing key for command: {command}")
            }
            Self::MissingValue { command } => {
                format!("Missing value for command: {command}")
            }
            Self::InvalidDuration => "Invalid expiration duration".to_string(),
        }
    }
}

pub fn parse_command(input: &str) -> Result<Command, ParseError> {
    let mut parts = input.split_whitespace();

    let action = parts.next().unwrap_or("").to_uppercase();

    if !matches!(action.as_str(), "SET" | "SETEX" | "GET" | "DELETE") {
        return Err(ParseError::InvalidCommand { command: action });
    }

    let key = parts
        .next()
        .ok_or_else(|| ParseError::MissingKey {
            command: action.clone(),
        })?
        .to_string();

    match action.as_str() {
        "SET" => {
            let value = parts.collect::<Vec<_>>().join(" ");

            if value.is_empty() {
                return Err(ParseError::MissingValue { command: action });
            }

            Ok(Command::Set { key, value })
        }

        "SETEX" => {
            let duration = parts
                .next()
                .ok_or(ParseError::InvalidDuration)?
                .parse::<u64>()
                .map_err(|_| ParseError::InvalidDuration)?;

            let value = parts.collect::<Vec<_>>().join(" ");

            if value.is_empty() {
                return Err(ParseError::MissingValue { command: action });
            }

            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs();

            let expire_at = now
                .checked_add(duration)
                .ok_or(ParseError::InvalidDuration)?;

            Ok(Command::SetEx {
                key,
                value,
                expire_at,
            })
        }

        "GET" | "DELETE" => {
            if parts.next().is_some() {
                return Err(ParseError::InvalidCommand {
                    command: input.to_string(),
                });
            }

            match action.as_str() {
                "GET" => Ok(Command::Get { key }),
                _ => Ok(Command::Delete { key }),
            }
        }

        _ => unreachable!(),
    }
}
