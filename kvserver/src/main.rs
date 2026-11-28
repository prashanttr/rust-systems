const SERVER_PORT: &str = "127.0.0.1:7878";

#[tokio::main]
async fn main() {
    //kvserver::server::run(SERVER_PORT).await;
    kvserver::actor_server::ActorServer::run(SERVER_PORT).await;
}
