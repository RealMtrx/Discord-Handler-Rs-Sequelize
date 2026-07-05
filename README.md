# Discord Handler Rs Sequelize

A modern, feature-rich Discord bot handler built with **Serenity**, featuring both slash commands and prefix commands with a robust modular architecture designed for scalability and maintainability. Uses **Diesel ORM** with Sqlite (default) for persistent data storage.

## 🚀 Features

- **Dual Command System**: Support for both slash commands and prefix commands
- **Modular Architecture**: Clean separation of concerns with dedicated handlers
- **Anti-Crash System**: Panic hooks and comprehensive error handling
- **Event-Driven**: Fully event-driven async architecture
- **Webhook Logging**: Real-time logging for errors and guild events
- **Diesel ORM**: Persistent data storage with Diesel (Sqlite/Postgres/MySQL)
- **Connection Pooling**: Robust database connection management via r2d2
- **Cooldown System**: Per-command cooldown management
- **Environment Configuration**: Secure configuration via dotenvy

## 📁 Project Structure

```
Discord-Handler-Rs-Sequelize/
├── Cargo.toml                    # Rust project configuration and dependencies
├── src/                          # Source code
│   ├── main.rs                   # Main bot entry point
│   ├── config.rs                 # Bot configuration from .env
│   ├── bot.rs                    # Bot initialization
│   ├── Core/                     # Core utilities
│   │   ├── commandUtils.rs       # Cooldown and utilities
│   │   ├── emojis.rs             # Centralized emoji definitions
│   │   └── webhookUtil.rs        # Webhook utility
│   ├── Database/
│   │   └── diesel.rs             # Diesel connection pool setup
│   ├── Events/                   # Discord event handlers
│   │   ├── guildCreate.rs        # Handler when bot joins a server
│   │   ├── guildDelete.rs        # Handler when bot leaves a server
│   │   ├── interactionCreate.rs  # Handles slash command interactions
│   │   ├── messageCreate.rs      # Handles prefix commands
│   │   └── ready.rs              # Bot ready event
│   ├── Handlers/                 # Handlers for modularity
│   │   ├── AntiCrash.rs          # Crash prevention and error handling
│   │   └── logger.rs             # Logger for bot activity
│   ├── Models/
│   │   └── userModel.rs          # User data model (Diesel)
│   └── Commands/
│       ├── Prefix/               # Prefix commands
│       │   └── ping.rs           # Example prefix ping command
│       └── Slash/                # Slash commands
│           └── ping.rs           # Example slash ping command
```

## 🔧 Installation

1. **Clone the repository**

   ```bash
   git clone https://github.com/RealMtrx/Discord-Handler-Rs-Sequelize.git
   cd Discord-Handler-Rs-Sequelize
   ```

2. **Build dependencies**

   ```bash
   cargo build --release
   ```

3. **Environment Setup**

   Copy `.env.example` to `.env` and fill in your values:

   ```env
   TOKEN=your_bot_token_here
   PREFIX=!
   BOT_NAME=Discord Handler
   DB_DIALECT=sqlite
   DB_STORAGE=discord_bot.db
   DB_URL=discord_bot.db
   ERROR_WEBHOOK=https://discord.com/api/webhooks/your_webhook
   GUILD_LOG_WEBHOOK=https://discord.com/api/webhooks/your_webhook
   ```

4. **Run database migrations**

   ```bash
   cargo run --release
   ```

   The database and tables will be created automatically on first run.

## 📋 Dependencies

- **serenity**: v0.12 - Discord API wrapper
- **tokio**: v1 - Async runtime
- **dotenvy**: v0.15 - Environment variable management
- **diesel**: v2 - ORM with Sqlite/Postgres/MySQL support
- **diesel_derives**: v2 - Derive macros for Diesel models
- **reqwest**: v0.12 - HTTP client for webhooks
- **serde_json**: v1 - JSON serialization

## 📝 Command Development

### Creating Slash Commands

Create a new file in `src/Commands/Slash/[category]/[name].rs`:

```rust
use serenity::all::*;
use crate::Handler;

pub async fn run(ctx: &Context, interaction: &CommandInteraction) -> Result<(), SerenityError> {
    interaction
        .create_response(&ctx.http, CreateInteractionResponse::Message(
            CreateInteractionResponseMessage::new().content("Pong! 🏓"),
        ))
        .await?;
    Ok(())
}
```

### Creating Prefix Commands

Create a new file in `src/Commands/Prefix/[category]/[name].rs`:

```rust
use serenity::all::*;

pub async fn run(ctx: &Context, msg: &Message, args: Vec<&str>) -> Result<(), SerenityError> {
    msg.channel_id.say(&ctx.http, "Pong! 🏓").await?;
    Ok(())
}
```

---

**Discord Handler Rs Sequelize** — Built by **Mtrx** — Discord: **0hu2**
