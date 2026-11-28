use tokio::{sync::mpsc::Sender, task::JoinSet};

#[tokio::main]
async fn main() {
    let (tx, mut rx) = tokio::sync::mpsc::channel::<u32>(4);
    let mut p_set = JoinSet::new();
    for _ in 0..3 {
        let tx = tx.clone();
        p_set.spawn(producer(tx));
    }
    drop(tx);

    while let Some(rx) = rx.recv().await {
        println!("Thread {}", rx);
    }
    p_set.join_all().await;
}

async fn producer(tx: Sender<u32>) {
    for i in 0..20 {
        tx.send(i).await.unwrap();
    }
}
