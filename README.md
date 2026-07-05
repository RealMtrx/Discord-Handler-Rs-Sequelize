<div align="center">
  <h1>Discord Handler — Rust (SQL Edition)</h1>
  <p><strong>A production-ready Discord bot framework built with Serenity and Diesel — supports SQLite, PostgreSQL, and MySQL with a modular src/ architecture.</strong></p>

  <p>
    <a href="https://github.com/RealMtrx/Discord-Handler-Rs-Sequelize/blob/main/LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue.svg" alt="License"></a>
    <a href="https://github.com/RealMtrx/Discord-Handler-Rs-Sequelize/releases"><img src="https://img.shields.io/badge/version-0.9.0--beta-yellow" alt="Version 0.9.0 Beta"></a>
    <a href="https://github.com/RealMtrx/Discord-Handler-Rs-Sequelize/stargazers"><img src="https://img.shields.io/github/stars/RealMtrx/Discord-Handler-Rs-Sequelize" alt="Stars"></a>
    <a href="https://github.com/RealMtrx/Discord-Handler-Rs-Sequelize/issues"><img src="https://img.shields.io/github/issues/RealMtrx/Discord-Handler-Rs-Sequelize" alt="Issues"></a>
    <a href="https://github.com/RealMtrx/Discord-Handler-Rs-Sequelize/network"><img src="https://img.shields.io/github/forks/RealMtrx/Discord-Handler-Rs-Sequelize" alt="Forks"></a>
    <a href="https://github.com/RealMtrx/Discord-Handler/graphs/contributors"><img src="https://img.shields.io/badge/ecosystem-26%20repos-brightgreen" alt="26 Repos"></a>
    <a href="https://discord.gg/0hu2"><img src="https://img.shields.io/badge/discord-0hu2-5865F2" alt="Discord"></a>
  </p>

  <br>

  <p>
    <a href="#-features">Features</a> •
    <a href="#-quick-start">Quick Start</a> •
    <a href="#-project-structure">Structure</a> •
    <a href="#-database-configuration">Database Config</a> •
    <a href="#-api-reference">API</a> •
    <a href="#-mongodb-edition">MongoDB Edition</a> •
    <a href="#-related-repositories">Ecosystem</a>
  </p>
</div>

---

## Overview

Discord Handler Rust (SQL Edition) is a **Diesel-powered Discord bot framework** built with `Serenity` (0.12) and `Tokio`. It provides an async, event-driven foundation for Discord bots with dual command support (slash + prefix), SQL persistence via Diesel (2), webhook-based logging, and panic-safe error handling. Instead of MongoDB, this edition uses Diesel with connection pooling (r2d2) to support SQLite, PostgreSQL, and MySQL.

The entry point (`src/main.rs`) boots in a predictable async sequence: load configuration via dotenvy, establish a Diesel-backed connection pool, set up the Serenity gateway handler, register commands and event handlers, and connect to Discord. A graceful shutdown handler for `SIGINT`/`SIGTERM` is also registered.

## Features

- **Dual Command System** — Slash commands and prefix commands with modular registration
- **Modular Architecture** — Separated concerns across `Core/`, `Database/`, `Events/`, `Handlers/`, `Models/`, and `Commands/`
- **Anti-Crash** — Panic hooks and comprehensive error handling via `AntiCrash.rs`
- **Webhook Logging** — Webhook utilities for errors, guild events, and command usage via `reqwest`
- **Diesel ORM** — Persistent storage via Diesel (2) with SQLite, PostgreSQL, and MySQL
- **Connection Pooling** — Robust database connection management via `r2d2`
- **Cooldown System** — Per-command cooldown management in `Core/commandUtils.rs`
- **Async Runtime** — Full async/await with Tokio
- **Environment Configuration** — All secrets managed via `dotenvy`

## Quick Start

```bash
git clone https://github.com/RealMtrx/Discord-Handler-Rs-Sequelize.git
cd Discord-Handler-Rs-Sequelize
```

Copy `.env.example` to `.env` and configure:

```env
TOKEN=your_bot_token
CLIENT_ID=your_client_id
BOT_NAME=Discord Handler
OWNER_IDS=owner_id_1,owner_id_2
PREFIX=$

DB_DIALECT=sqlite
DB_STORAGE=discord_bot.db
DB_URL=discord_bot.db

DB_HOST=localhost
DB_PORT=5432
DB_USERNAME=postgres
DB_PASSWORD=postgres
DB_DATABASE=discord_bot
```

```bash
cargo build --release
cargo run --release
```

The database and tables will be created automatically on first run via Diesel migrations.

### Dependencies

| Crate           | Version | Purpose                           |
|-----------------|---------|-----------------------------------|
| `serenity`      | 0.12    | Discord API wrapper               |
| `tokio`         | 1       | Async runtime                     |
| `diesel`        | 2       | ORM with SQLite/Postgres/MySQL    |
| `diesel_derives`| 2       | Derive macros for Diesel models   |
| `dotenvy`       | 0.15    | Environment variable management   |
| `reqwest`       | 0.12    | HTTP client for webhooks          |
| `serde_json`    | 1       | JSON serialization                |
| `chrono`        | 0.4     | Date/time utilities               |
| `owo-colors`    | 4       | Terminal colors                   |
| `futures`       | 0.3     | Async utilities                   |

## Project Structure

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

## Database Configuration

The handler uses Diesel with a configurable backend. Set `DB_DIALECT` in your `.env` and enable the corresponding feature in `Cargo.toml`:

| Dialect     | Diesel feature flag                  |
|-------------|--------------------------------------|
| `sqlite`    | `diesel = { features = ["sqlite"] }` |
| `postgres`  | `diesel = { features = ["postgres"] }` |
| `mysql`     | `diesel = { features = ["mysql"] }`  |

Example PostgreSQL configuration:

```env
DB_DIALECT=postgres
DB_HOST=localhost
DB_PORT=5432
DB_USERNAME=postgres
DB_PASSWORD=your_password
DB_DATABASE=discord_bot
DB_URL=postgres://postgres:your_password@localhost:5432/discord_bot
```

When switching dialects, update the `diesel` feature in `Cargo.toml` and re-run `cargo build`.

## API Reference

### Entry Point — `src/main.rs`

```rust
#[tokio::main]
async fn main()
```

Loads configuration via `dotenvy`, establishes a Diesel connection pool via `r2d2`, builds a Serenity `Client` with the configured intents, registers event handlers, and starts the gateway connection. Handles `SIGINT`/`SIGTERM` for graceful shutdown.

### Configuration — `src/config.rs`

| Key | Type | Description |
|-----|------|-------------|
| `token` | `String` | Discord bot token |
| `client_id` | `String` | Discord application client ID |
| `bot_name` | `String` | Display name |
| `prefix` | `String` | Prefix for text commands |
| `owner_ids` | `Vec<String>` | Bot owner Discord IDs |
| `db_dialect` | `String` | SQL dialect (`sqlite`, `postgres`, `mysql`) |
| `db_url` | `String` | Full database connection URL |

### Bot — `src/bot.rs`

The `Handler` struct implements `serenity::client::EventHandler` and holds the Diesel connection pool, command registries, and configuration. It dispatches incoming interactions and messages to the appropriate command handlers.

### Events

| Event | File | Trigger |
|-------|------|---------|
| `ready` | `Events/ready.rs` | Bot goes online — logs startup info |
| `guildCreate` | `Events/guildCreate.rs` | Bot joins a server — sends join webhook |
| `guildDelete` | `Events/guildDelete.rs` | Bot leaves a server — sends leave webhook |
| `interactionCreate` | `Events/interactionCreate.rs` | Slash command used — routes to handler |
| `messageCreate` | `Events/messageCreate.rs` | Message sent — checks prefix, routes command |

## Adding Commands

### Slash Command

Create `src/Commands/Slash/[Category]/[name].rs`:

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

### Prefix Command

Create `src/Commands/Prefix/[Category]/[name].rs`:

```rust
use serenity::all::*;

pub async fn run(ctx: &Context, msg: &Message, args: Vec<&str>) -> Result<(), SerenityError> {
    msg.channel_id.say(&ctx.http, "Pong! 🏓").await?;
    Ok(())
}
```

Register the new command in your Handler's command registry — new files are wired during the bot startup sequence.

## MongoDB Edition

Prefer MongoDB over SQL? The **MongoDB edition** of this handler is available:

[RealMtrx/Discord-Handler-Rs](https://github.com/RealMtrx/Discord-Handler-Rs)

It replaces `Database/diesel.rs` with a MongoDB connection via `mongodb` driver. All other modules remain structurally identical.

## Related Repositories

The Discord Handler ecosystem spans **26 repositories** across 13 languages, each available in both MongoDB and Sequelize editions.

### Base Repositories (MongoDB)

| Language   | Repository |
|------------|-----------|
| C++        | [RealMtrx/Discord-Handler-Cpp](https://github.com/RealMtrx/Discord-Handler-Cpp) |
| C#         | [RealMtrx/Discord-Handler-Cs](https://github.com/RealMtrx/Discord-Handler-Cs) |
| Dart       | [RealMtrx/Discord-Handler-Dart](https://github.com/RealMtrx/Discord-Handler-Dart) |
| Go         | [RealMtrx/Discord-Handler-Go](https://github.com/RealMtrx/Discord-Handler-Go) |
| Java       | [RealMtrx/Discord-Handler-Java](https://github.com/RealMtrx/Discord-Handler-Java) |
| JavaScript | [RealMtrx/Discord-Handler-Js](https://github.com/RealMtrx/Discord-Handler-Js) |
| Kotlin     | [RealMtrx/Discord-Handler-Kt](https://github.com/RealMtrx/Discord-Handler-Kt) |
| Lua        | [RealMtrx/Discord-Handler-Lua](https://github.com/RealMtrx/Discord-Handler-Lua) |
| PHP        | [RealMtrx/Discord-Handler-Php](https://github.com/RealMtrx/Discord-Handler-Php) |
| Python     | [RealMtrx/Discord-Handler-Py](https://github.com/RealMtrx/Discord-Handler-Py) |
| Ruby       | [RealMtrx/Discord-Handler-Rb](https://github.com/RealMtrx/Discord-Handler-Rb) |
| Rust       | [RealMtrx/Discord-Handler-Rs](https://github.com/RealMtrx/Discord-Handler-Rs) |
| TypeScript | [RealMtrx/Discord-Handler](https://github.com/RealMtrx/Discord-Handler) ← hub |

### Sequelize (SQL) Editions

| Language   | Repository |
|------------|-----------|
| C++        | [RealMtrx/Discord-Handler-Cpp-Sequelize](https://github.com/RealMtrx/Discord-Handler-Cpp-Sequelize) |
| C#         | [RealMtrx/Discord-Handler-Cs-Sequelize](https://github.com/RealMtrx/Discord-Handler-Cs-Sequelize) |
| Dart       | [RealMtrx/Discord-Handler-Dart-Sequelize](https://github.com/RealMtrx/Discord-Handler-Dart-Sequelize) |
| Go         | [RealMtrx/Discord-Handler-Go-Sequelize](https://github.com/RealMtrx/Discord-Handler-Go-Sequelize) |
| Java       | [RealMtrx/Discord-Handler-Java-Sequelize](https://github.com/RealMtrx/Discord-Handler-Java-Sequelize) |
| JavaScript | [RealMtrx/Discord-Handler-Js-Sequelize](https://github.com/RealMtrx/Discord-Handler-Js-Sequelize) |
| Kotlin     | [RealMtrx/Discord-Handler-Kt-Sequelize](https://github.com/RealMtrx/Discord-Handler-Kt-Sequelize) |
| Lua        | [RealMtrx/Discord-Handler-Lua-Sequelize](https://github.com/RealMtrx/Discord-Handler-Lua-Sequelize) |
| PHP        | [RealMtrx/Discord-Handler-Php-Sequelize](https://github.com/RealMtrx/Discord-Handler-Php-Sequelize) |
| Python     | [RealMtrx/Discord-Handler-Py-Sequelize](https://github.com/RealMtrx/Discord-Handler-Py-Sequelize) |
| Ruby       | [RealMtrx/Discord-Handler-Rb-Sequelize](https://github.com/RealMtrx/Discord-Handler-Rb-Sequelize) |
| Rust       | [RealMtrx/Discord-Handler-Rs-Sequelize](https://github.com/RealMtrx/Discord-Handler-Rs-Sequelize) |
| TypeScript | [RealMtrx/Discord-Handler-Ts-Sequelize](https://github.com/RealMtrx/Discord-Handler-Ts-Sequelize) |

> **[RealMtrx/Discord-Handler](https://github.com/RealMtrx/Discord-Handler)** — the TypeScript hub and flagship repository. Star it to support the ecosystem.

## License

Distributed under the MIT License. See `LICENSE` for more information.

---

Built by **Mtrx** — Discord: **0hu2**
