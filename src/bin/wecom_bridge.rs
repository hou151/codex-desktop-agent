#[path = "../wecom_bridge/mod.rs"]
mod wecom_bridge;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    wecom_bridge::run().await
}
