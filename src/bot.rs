use anyhow::Result;

/// Start an Azalea client for the given `account` and `address`.
///
/// This uses `azalea::ClientBuilder::new()` and sets a minimal handler that
/// prints events. See `ClientBuilder::start` in the Azalea docs:
/// https://docs.rs/azalea/latest/azalea/struct.ClientBuilder.html#method.start
pub async fn start_bot(mut account: azalea::Account, address: &str) -> Result<()> {
    // Simple handler that prints events to stdout. Replace with your own logic.
    async fn handle(mut _bot: azalea::Client, event: azalea::Event, _state: ()) -> anyhow::Result<()> {
        println!("Event: {:?}", event);
        Ok(())
    }

    let builder = azalea::ClientBuilder::new().set_handler(handle);

    // Start will block (and auto-retry according to the builder's settings).
    builder.start(account, address).await.map(|_exit| ())?;

    Ok(())
}
