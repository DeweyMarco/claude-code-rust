# Claude Code Clone (Rust)

A minimal AI coding assistant built in Rust that uses LLMs to understand code and perform actions through tool calls.

## Features

- **Read files** - Read any file from the filesystem
- **Write files** - Create or overwrite files
- **Execute shell commands** - Run bash commands

## Prerequisites

- Rust 1.93+ (`rustup update` to get the latest)
- An [OpenRouter](https://openrouter.ai/) API key

## Setup

1. Clone the repository:
   ```sh
   git clone <repo-url>
   cd codecrafters-claude-code-rust
   ```

2. Set your OpenRouter API key:
   ```sh
   export OPENROUTER_API_KEY="your-api-key-here"
   ```

3. (Optional) Set a custom base URL:
   ```sh
   export OPENROUTER_BASE_URL="https://openrouter.ai/api/v1"
   ```

## Usage

Build and run with a prompt:

```sh
./your_program.sh -p "Your prompt here"
```

Or build manually:

```sh
cargo build --release
./target/release/codecrafters-claude-code -p "List all files in the current directory"
```

## Examples

```sh
# Read a file
./your_program.sh -p "Read the contents of Cargo.toml"

# Create a file
./your_program.sh -p "Create a file called hello.txt with the content 'Hello, World!'"

# Run a command
./your_program.sh -p "What files are in the current directory?"
```

## How It Works

The assistant uses an agent loop:
1. Sends your prompt to the LLM (Claude Haiku via OpenRouter)
2. If the LLM returns a tool call, executes it and sends the result back
3. Repeats until the LLM returns a final text response
