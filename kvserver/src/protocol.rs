#[derive(Debug, Eq, PartialEq, thiserror::Error)]
pub enum ParseError {
    #[error("unknown command")]
    InvalidRequest,
    #[error("wrong number of arguments")]
    WrongArgs,
    #[error("empty command")]
    Empty,
}

#[derive(Debug, Eq, PartialEq)]
pub enum Command {
    Ping,
    Set { key: String, value: String },
    Get { key: String },
    Del { key: String },
    Quit,
}

impl Command {
    pub fn parse(line: &str) -> Result<Self, ParseError> {
        let mut parts = line.split_whitespace();
        let Some(cmd) = parts.next() else {
            return Err(ParseError::Empty);
        };
        let args = parts.collect::<Vec<&str>>();

        match (cmd.to_ascii_uppercase().as_str(), args.as_slice()) {
            ("PING", []) => Ok(Self::Ping),
            ("QUIT", []) => Ok(Self::Quit),
            ("GET", [key]) => Ok(Self::Get {
                key: key.to_string(),
            }),
            ("SET", [key, value]) => Ok(Self::Set {
                key: key.to_string(),
                value: value.to_string(),
            }),
            ("DEL", [key]) => Ok(Self::Del {
                key: key.to_string(),
            }),
            ("PING" | "QUIT" | "SET" | "DEL" | "GET", _) => Err(ParseError::WrongArgs),
            _ => Err(ParseError::InvalidRequest),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn get(k: &str) -> Command {
        Command::Get { key: k.into() }
    }
    fn set(k: &str, v: &str) -> Command {
        Command::Set {
            key: k.into(),
            value: v.into(),
        }
    }
    fn del(k: &str) -> Command {
        Command::Del { key: k.into() }
    }

    #[test]
    fn parses_valid_commands() {
        assert_eq!(Command::parse("PING"), Ok(Command::Ping));
        assert_eq!(Command::parse("QUIT"), Ok(Command::Quit));
        assert_eq!(Command::parse("GET k"), Ok(get("k")));
        assert_eq!(Command::parse("SET k v"), Ok(set("k", "v")));
        assert_eq!(Command::parse("DEL k"), Ok(del("k")));
    }

    #[test]
    fn commands_are_case_insensitive() {
        assert_eq!(Command::parse("ping"), Ok(Command::Ping));
        assert_eq!(Command::parse("pInG"), Ok(Command::Ping));
        assert_eq!(Command::parse("Quit"), Ok(Command::Quit));
        assert_eq!(Command::parse("get k"), Ok(get("k")));
        assert_eq!(Command::parse("sEt k v"), Ok(set("k", "v")));
        assert_eq!(Command::parse("Del k"), Ok(del("k")));
    }

    #[test]
    fn keys_and_values_preserve_case() {
        assert_eq!(Command::parse("get MyKey"), Ok(get("MyKey")));
        assert_eq!(
            Command::parse("set MyKey MyValue"),
            Ok(set("MyKey", "MyValue"))
        );
        assert_ne!(Command::parse("get MyKey"), Ok(get("mykey")));
    }

    #[test]
    fn ignores_extra_whitespace() {
        assert_eq!(Command::parse("  SET   k   v  "), Ok(set("k", "v")));
        assert_eq!(Command::parse("\tGET\tk\t"), Ok(get("k")));
        assert_eq!(Command::parse("PING\r\n"), Ok(Command::Ping));
    }

    #[test]
    fn rejects_empty_input() {
        assert_eq!(Command::parse(""), Err(ParseError::Empty));
        assert_eq!(Command::parse("   "), Err(ParseError::Empty));
        assert_eq!(Command::parse("\t\r\n"), Err(ParseError::Empty));
    }

    #[test]
    fn rejects_too_few_args() {
        assert_eq!(Command::parse("GET"), Err(ParseError::WrongArgs));
        assert_eq!(Command::parse("DEL"), Err(ParseError::WrongArgs));
        assert_eq!(Command::parse("SET"), Err(ParseError::WrongArgs));
        assert_eq!(Command::parse("SET k"), Err(ParseError::WrongArgs));
    }

    #[test]
    fn rejects_too_many_args() {
        assert_eq!(Command::parse("PING x"), Err(ParseError::WrongArgs));
        assert_eq!(Command::parse("QUIT now"), Err(ParseError::WrongArgs));
        assert_eq!(Command::parse("GET a b"), Err(ParseError::WrongArgs));
        assert_eq!(Command::parse("DEL a b"), Err(ParseError::WrongArgs));
        assert_eq!(Command::parse("SET k v extra"), Err(ParseError::WrongArgs));
    }

    #[test]
    fn rejects_unknown_commands() {
        assert_eq!(Command::parse("FOO"), Err(ParseError::InvalidRequest));
        assert_eq!(Command::parse("FOO bar"), Err(ParseError::InvalidRequest));
        assert_eq!(Command::parse("GETT k"), Err(ParseError::InvalidRequest));
        assert_eq!(Command::parse("DELETE k"), Err(ParseError::InvalidRequest));
    }
}
