# Architecture

RustgramRAT is designed with a service-oriented, modular architecture. By splitting functionality into distinct crates, the application ensures separation of concerns, testability, and clear dependency boundaries.

## Core Flow

1. **Bot Polling (`crates/bot`)**: Continuously polls for new messages from the configured messaging platform.
2. **Command Dispatch (`crates/commands`)**: Parses incoming messages to identify commands. Routes the request to the appropriate command handler.
3. **Execution (`crates/features` / `crates/services`)**: The command handler uses abstract services to interact with the system or trigger specific features.
4. **Response (`crates/bot`)**: Results, logs, or requested files are sent back to the authorized user via the bot interface.

## Dependency Injection & Traits

The `crates/core` crate defines traits such as `IFileSystemService`, `INetworkService`, and `IBotSession`. This allows the command handlers to rely on abstractions rather than concrete implementations, making it trivial to write unit tests with mock services.
