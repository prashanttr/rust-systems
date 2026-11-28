use std::time::Duration;

use tokio::sync::mpsc;
use tokio::sync::oneshot;

/// One request: the data, plus where to send the answer.
#[derive(Debug)]
struct Request {
    n: u32,
    reply: oneshot::Sender<u32>, // ← the "self-addressed envelope"
}

#[tokio::main]
async fn main() {
    let (req_tx, req_rx) = mpsc::channel::<Request>(16);
    let (result_tx, mut result_rx) = mpsc::channel::<(u32, u32)>(16);

    let producer = tokio::spawn(producer(req_tx, result_tx));
    let consumer = tokio::spawn(consumer(req_rx));
    let mut tick = tokio::time::interval(Duration::from_secs(1));

    loop {
        tokio::select! {
            result = result_rx.recv() => match result {
                Some((n, answer)) => println!("{n} doubled is {answer}"),
                None => break, // producer finished
            },
            _ = tick.tick() => println!("tick"),
            result = tokio::signal::ctrl_c() => {
                result.expect("failed to listen for Ctrl+C");
                println!("Ctrl+C: shutting down");
                return; // runtime cancels remaining tasks
            }
        }
    }

    producer.await.unwrap();
    consumer.await.unwrap();
}

async fn producer(req_tx: mpsc::Sender<Request>, result_tx: mpsc::Sender<(u32, u32)>) {
    for n in 1..=5 {
        let (reply_tx, reply_rx) = oneshot::channel();
        req_tx.send(Request { n, reply: reply_tx }).await.unwrap();

        let answer = reply_rx.await.unwrap();
        result_tx.send((n, answer)).await.unwrap();
        tokio::time::sleep(Duration::from_millis(300)).await;
    }
}

async fn consumer(mut req_rx: mpsc::Receiver<Request>) {
    while let Some(Request { n, reply }) = req_rx.recv().await {
        tokio::spawn(async move {
            tokio::time::sleep(Duration::from_millis(20)).await;
            let _ = reply.send(n * 2);
        });
    }
}
