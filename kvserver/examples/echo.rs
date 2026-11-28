use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

#[tokio::main]
async fn main() {
    let listener = TcpListener::bind("127.0.0.1:7878")
        .await
        .expect("Failed to bind on 127.0.0.1:7878");
    while let Ok((socket, _)) = listener.accept().await {
        tokio::spawn(process_message(socket));
    }
}

async fn process_message(mut socket: TcpStream) {
    let mut buf: [u8; 1024] = [0; 1024];
    while let Ok(n) = socket.read(&mut buf).await {
        if n == 0 {
            break;
        }
        let text = String::from_utf8_lossy(&buf[..n]);
        println!("Received: {}", text.trim_end());
        if socket.write_all(&buf[..n]).await.is_err() {
            break;
        }
    }
}
