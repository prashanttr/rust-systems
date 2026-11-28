use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
    net::{TcpListener, TcpStream},
};

use crate::{protocol::Command, store::Store};

pub async fn run(server_port: &str) {
    let kv_store = Store::new();

    let listener = TcpListener::bind(server_port)
        .await
        .expect("Failed to bind on TCP port");
    while let Ok((socket, _)) = listener.accept().await {
        tokio::spawn(kv_server(socket, kv_store.clone()));
    }
}

async fn kv_server(socket: TcpStream, kv_store: Store) {
    let (reader, mut writer) = socket.into_split();
    let reader = BufReader::new(reader);
    let mut lines = reader.lines();
    while let Ok(Some(line)) = lines.next_line().await {
        match Command::parse(&line) {
            Ok(cmd) => {
                let response = execute(&cmd, &kv_store) + "\n";
                match writer.write_all(response.as_bytes()).await {
                    Ok(_) => {}
                    Err(e) => {
                        eprintln!("Failed to write: {}", e);
                        break;
                    }
                }
                print!("Response: {}", response);
                if response == "BYE\n" {
                    break;
                }
            }
            Err(e) => {
                eprintln!("Error: {}", e);
                match writer.write_all(format!("ERR {}\n", e).as_bytes()).await {
                    Ok(_) => {}
                    Err(e) => {
                        eprintln!("ERR {}", e);
                    }
                }
            }
        }
    }
}

fn execute(cmd: &Command, store: &Store) -> String {
    //println!("Executing command: {:?}", cmd);
    match cmd {
        Command::Get { key } => match store.get(key) {
            None => String::from("NOT_FOUND"),
            Some(value) => format!("VALUE {}", value),
        },
        Command::Set { key, value } => {
            store.set(key, value);
            String::from("OK")
        }
        Command::Del { key } => {
            if store.delete(key) {
                String::from("DELETED")
            } else {
                String::from("NOT_FOUND")
            }
        }
        Command::Ping => String::from("PONG"),
        Command::Quit => String::from("BYE"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(cmd: &str, store: &Store) -> String {
        let cmd = Command::parse(cmd).expect("test command should parse");
        execute(&cmd, store)
    }

    #[test]
    fn ping_returns_pong() {
        let store = Store::new();
        assert_eq!(run("PING", &store), "PONG");
    }

    #[test]
    fn quit_returns_bye() {
        let store = Store::new();
        assert_eq!(run("QUIT", &store), "BYE");
    }

    #[test]
    fn set_then_get_returns_value() {
        let store = Store::new();
        assert_eq!(run("SET name prashant", &store), "OK");
        assert_eq!(run("GET name", &store), "VALUE prashant");
    }

    #[test]
    fn get_missing_key_returns_not_found() {
        let store = Store::new();
        assert_eq!(run("GET missing", &store), "NOT_FOUND");
    }

    #[test]
    fn set_overwrites_existing_value() {
        let store = Store::new();
        run("SET k v1", &store);
        assert_eq!(run("SET k v2", &store), "OK");
        assert_eq!(run("GET k", &store), "VALUE v2");
    }

    #[test]
    fn del_present_then_missing() {
        let store = Store::new();
        run("SET k v", &store);
        assert_eq!(run("DEL k", &store), "DELETED");
        assert_eq!(run("DEL k", &store), "NOT_FOUND");
        assert_eq!(run("GET k", &store), "NOT_FOUND");
    }

    #[test]
    fn keys_are_case_sensitive() {
        let store = Store::new();
        run("SET Name a", &store);
        assert_eq!(run("GET name", &store), "NOT_FOUND");
        assert_eq!(run("GET Name", &store), "VALUE a");
    }

    #[test]
    fn clones_share_the_same_data() {
        let store = Store::new();
        let other = store.clone();
        run("SET k v", &store);
        assert_eq!(run("GET k", &other), "VALUE v");
    }
}
