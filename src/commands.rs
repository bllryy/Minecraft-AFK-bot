use anyhow::Result;
use futures::future::BoxFuture;
use std::collections::HashMap;
use std::sync::Arc;

/// Trait for async commands. Implementations should return a boxed future.
pub trait Command: Send + Sync {
    fn name(&self) -> &'static str;
    fn description(&self) -> &'static str;
    fn run(&self, args: Vec<String>) -> BoxFuture<'static, Result<()>>;
}

pub type CommandPtr = Arc<dyn Command>;

pub struct CommandManager {
    commands: HashMap<String, CommandPtr>,
}

impl CommandManager {
    pub fn new() -> Self {
        Self { commands: HashMap::new() }
    }

    pub fn register(&mut self, cmd: CommandPtr) {
        self.commands.insert(cmd.name().to_string(), cmd);
    }

    pub async fn run(&self, name: &str, args: Vec<String>) -> Result<()> {
        if let Some(cmd) = self.commands.get(name) {
            (cmd.run(args)).await
        } else {
            Err(anyhow::anyhow!("Unknown command: {}", name))
        }
    }
}

// Sample command: say — prints the joined args to stdout. Replace with real behavior
pub struct SayCommand;
impl Command for SayCommand {
    fn name(&self) -> &'static str { "say" }
    fn description(&self) -> &'static str { "Print a message to chat (placeholder)" }
    fn run(&self, args: Vec<String>) -> BoxFuture<'static, Result<()>> {
        Box::pin(async move {
            println!("[say] {}", args.join(" "));
            Ok(())
        })
    }
}
