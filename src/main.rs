use comments::config::Config;

#[tokio::main]
async fn main() {
    let conf = Config::build("config/config.local.yaml").expect("failed to read config");

    comments::run(conf)
        .await
        .expect("failed when running comments service");
}
