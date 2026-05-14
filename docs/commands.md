# Commands Reference

Commands are categorized logically to maintain a clean namespace and prevent accidental execution.

## Core Commands
- `/start` - Initializes the session and verifies authorization.
- `/help` - Displays the list of available commands and their usage.
- `/ping` - Checks the responsiveness of the service.

## File System Commands
- `/cd <path>` - Changes the current working directory.
- `/dir` or `/ls` - Lists the contents of the current directory.
- `/download <file>` - Retrieves a file from the host machine.
- `/upload` - (Used with file attachments) Saves a file to the host machine.
- `/delete <path>` - Removes a file or directory.
- `/mkdir <name>` - Creates a new directory.

## System Commands
- `/info` - Displays system specifications and network information.
- `/ps` - Lists running processes.
- `/kill <pid>` - Terminates a specific process.
