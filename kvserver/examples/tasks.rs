use std::time::Duration;

use tokio::task::JoinSet;

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let start = std::time::Instant::now();
    let mut joinset = JoinSet::new();
    for i in 0..10 {
        joinset.spawn(work(i, 100 * (10 - i) as u64));
    }
    while let Some(res) = joinset.join_next().await {
        let id = res.unwrap();
        println!("finished: {id} at {:?}", start.elapsed());
    }
    println!("Total: {:?}", start.elapsed());
}

async fn work(id: usize, sleep_ms: u64) -> usize {
    tokio::task::spawn_blocking(move || std::thread::sleep(Duration::from_millis(sleep_ms)))
        .await
        .unwrap();
    println!("work {id} done");
    id
}
