use anyhow::Result;
use azalea::prelude::*;

/// Empty state struct for the bot. Azalea requires state to implement Component.
#[derive(Component, Default, Clone)]
struct BotState;

/// Start an Azalea client for the given `account` and `address`.
///
/// This uses `azalea::ClientBuilder::new()` and sets a minimal handler that
/// prints events. See `ClientBuilder::start` in the Azalea docs:
/// https://docs.rs/azalea/latest/azalea/struct.ClientBuilder.html#method.start
pub async fn start_bot(account: azalea::Account, address: &str) -> Result<()> {
    // Simple handler that prints events to stdout. Replace with your own logic.
    async fn handle(_bot: azalea::Client, event: azalea::Event, _state: BotState) -> anyhow::Result<()> {
        println!("Event: {:?}", event);
        Ok(())
    }

    let builder = azalea::ClientBuilder::new().set_handler(handle);

    // Start will block (and auto-retry according to the builder's settings).
    // Returns AppExit when the client stops.
    let _exit = builder.start(account, address).await;

    Ok(())
}
