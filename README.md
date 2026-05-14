# RustgramRAT

> **Note**: This is a converted version (C# to Rust) of my "TelegramRAT" repo, available at [https://github.com/XeinTDM/TelegramRAT](https://github.com/XeinTDM/TelegramRAT).

RustgramRAT is a modular, secure, and robust remote administration tool that uses a messaging platform (such as Telegram) as its command and control (C2) interface. Built in Rust for maximum performance and memory safety, it operates as a background service providing remote system management capabilities.

## Monorepo Structure

This project is organized as a Cargo workspace with the following crates:

- **`cli`**: The main executable entry point that bootstraps the application and loads configurations.
- **`crates/bot`**: Contains the bot implementation (e.g., polling Telegram, parsing updates).
- **`crates/commands`**: Implements the command dispatcher and individual command handlers (e.g., File System operations, System tasks).
- **`crates/core`**: Defines the shared models, traits, and common interfaces used across all crates.
- **`crates/features`**: Houses specific operational features like logging, system monitoring, and hardware interrogation.
- **`crates/services`**: Abstraction layers for interacting with the operating system, file system, network, and potentially foreign function interfaces (FFI / WinAPI).

## Getting Started

Refer to the documentation in the `docs/` directory:
- [Architecture](docs/architecture.md)
- [Features](docs/features.md)
- [Commands](docs/commands.md)

## Building

```bash
cargo build --release
```
