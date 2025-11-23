use anyhow::Result;
use clap::{Parser, Subcommand};

mod auth;
mod bot;
mod commands;

#[derive(Parser)]
#[command(name = "afk-bot")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Login using Microsoft (device code flow). Cache key is typically the email.
    Login { cache_key: String },
    /// Start the bot: provide the account cache_key (email) and the server address.
    Start { cache_key: String, address: Option<String> },
    /// Run a registered command from the command manager
    Run { name: String, args: Vec<String> },
}

#[tokio::main(flavor = "multi_thread")]
async fn main() -> Result<()> {
    tracing_subscriber::fmt::init();

    let cli = Cli::parse();

    match cli.command {
        Commands::Login { cache_key } => {
            println!("Logging in as {}", cache_key);
            let result = auth::login(&cache_key).await?;
            println!("Login successful: username={} id={}", result.profile.name, result.profile.id);
        }
        Commands::Start { cache_key, address } => {
            // If address isn't provided on the command line, prompt the user.
            let address = match address {
                Some(a) => a,
                None => {
                    use std::io::{stdin, stdout, Write};
                    print!("Server: ");
                    stdout().flush()?;
                    let mut line = String::new();
                    stdin().read_line(&mut line)?;
                    let addr = line.trim().to_string();
                    if addr.is_empty() {
                        anyhow::bail!("No server address provided");
                    }
                    addr
                }
            };

            println!("Starting bot for {} to join {}", cache_key, address);
            let account = azalea::Account::microsoft(&cache_key).await?;
            bot::start_bot(account, &address).await?;
        }
        Commands::Run { name, args } => {
            let mut manager = commands::CommandManager::new();
            manager.register(std::sync::Arc::new(commands::SayCommand));
            manager.run(&name, args).await?;
        }
    }

    Ok(())
}
