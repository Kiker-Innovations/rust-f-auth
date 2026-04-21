use anyhow::Result;
use mongodb::{options::ClientOptions, Client};
use std::time::Duration;

pub async fn get_mongo_client(url: &str) -> Result<Client> {
    let mut options = ClientOptions::parse(url).await?;
    options.connect_timeout = Some(Duration::from_secs(10));
    options.server_selection_timeout = Some(Duration::from_secs(10));
    let client = Client::with_options(options)?;
    Ok(client)
}
