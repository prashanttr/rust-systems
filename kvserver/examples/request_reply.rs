use std::time::Duration;
use std::time::Instant;

use tokio::sync::mpsc;
use tokio::sync::oneshot;

/// One request: the data, plus where to send the answer.
struct Request {
    n: u32,
    reply: oneshot::Sender<u32>, // ← the "self-addressed envelope"
}

#[tokio::main]
async fn main() {
    // 1. ONE long-lived mpsc channel carrying Requests to the server.
    let (req_tx, req_rx) = mpsc::channel::<Request>(16);

    // 2. The server task owns the receiving end.
    let server = tokio::spawn(server(req_rx));

    // 3. For each request: a NEW oneshot pair.
    let start = Instant::now();
    for n in 1..=3 {
        let (reply_tx, reply_rx) = oneshot::channel();
        req_tx.send(Request { n, reply: reply_tx }).await.unwrap(); // the envelope goes in the request
        let answer = reply_rx.await.unwrap(); // we keep the other half and wait
        println!("{n} doubled is {answer}");
    }
    let duration = start.elapsed();
    println!("Duration = {:?}", duration);

    // Pipelined.
    let start = Instant::now();
    let mut replies = Vec::new();
    for n in 4..=6 {
        let (reply_tx, reply_rx) = oneshot::channel();
        req_tx.send(Request { n, reply: reply_tx }).await.unwrap();
        replies.push((n, reply_rx)); // keep the receiver, don't wait yet
    }
    for (n, reply_rx) in replies {
        println!("{n} doubled is {}", reply_rx.await.unwrap());
    }
    println!("Pipelined: {:?}", start.elapsed());

    drop(req_tx); // no more requests, so the server's loop ends
    server.await.unwrap();
}

async fn server(mut req_rx: mpsc::Receiver<Request>) {
    while let Some(Request { n, reply }) = req_rx.recv().await {
        tokio::spawn(async move {
            tokio::time::sleep(Duration::from_millis(20)).await;
            let _ = reply.send(n * 2);
        });
    }
}
