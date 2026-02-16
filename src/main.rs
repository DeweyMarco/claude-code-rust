use async_openai::{Client, config::OpenAIConfig};
use clap::Parser;
use serde_json::{Value, json};
use std::{env, process};

#[derive(Parser)]
#[command(author, version, about)]
struct Args {
    #[arg(short = 'p', long)]
    prompt: String,
}

fn read(file_path: &str) -> std::io::Result<String> {
    std::fs::read_to_string(file_path)
}

fn write(file_path: &str, content: &str) -> std::io::Result<()> {
    std::fs::write(file_path, content)
}

fn bash(command: &str) -> std::io::Result<String> {
    let output = std::process::Command::new("sh")
        .arg("-c")
        .arg(command)
        .output()?;

    Ok(String::from_utf8_lossy(&output.stdout).to_string())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    let base_url = env::var("OPENROUTER_BASE_URL")
        .unwrap_or_else(|_| "https://openrouter.ai/api/v1".to_string());

    let api_key = env::var("OPENROUTER_API_KEY").unwrap_or_else(|_| {
        eprintln!("OPENROUTER_API_KEY is not set");
        process::exit(1);
    });

    let config = OpenAIConfig::new()
        .with_api_base(base_url)
        .with_api_key(api_key);

    let client = Client::with_config(config);

    #[allow(unused_variables)]
    let response: Value = client
        .chat()
        .create_byot(json!({
            "messages": [
                {
                    "role": "user",
                    "content": args.prompt,
                }
            ],
            "tools": [
                {
                    "type": "function",
                    "function": {
                        "name": "read",
                        "description": "Reads a file from the filesystem",
                        "parameters": {
                            "type": "object",
                            "properties": {
                                "file_path": {
                                    "type": "string",
                                    "description": "The path to the file to read"
                                }
                            },
                            "required": ["file_path"]
                        }
                    }
                },
                {
                    "type": "function",
                    "function": {
                        "name": "write",
                        "description": "Writes a file to the filesystem",
                        "parameters": {
                            "type": "object",
                            "properties": {
                                "file_path": {
                                    "type": "string",
                                    "description": "The path to the file to write"
                                },
                                "content": {
                                    "type": "string",
                                    "description": "The content to write to the file"
                                }
                            },
                            "required": ["file_path", "content"]
                        }
                    }
                },
                {
                    "type": "function",
                    "function": {
                        "name": "bash",
                        "description": "Execute a shell command",
                        "parameters": {
                            "type": "object",
                            "properties": {
                                "command": {
                                    "type": "string",
                                    "description": "The shell command to execute"
                                }
                            },
                            "required": ["command"]
                        }
                    }
                }
            ],
            "model": "anthropic/claude-haiku-4.5",
        }))
        .await?;

    let message = &response["choices"][0]["message"];

    while message["function_call"].is_object() {
        if let Some(tool_calls) = message["function_call"].as_object() {
            for (name, args) in tool_calls {
                match name.as_str() {
                    "read" => {
                        let file_path = args["file_path"].as_str().unwrap();
                        let content = read(file_path).unwrap();
                        println!("{}", content);
                    }
                    "write" => {
                        let file_path = args["file_path"].as_str().unwrap();
                        let content = args["content"].as_str().unwrap();
                        write(file_path, content).unwrap();
                    }
                    "bash" => {
                        let command = args["command"].as_str().unwrap();
                        let output = bash(command).unwrap();
                        println!("{}", output);
                    }
                    _ => {}
                }
            }
        }
    }

    // TODO: Uncomment the lines below to pass the first stage
    if let Some(content) = response["choices"][0]["message"]["content"].as_str() {
        println!("{}", content);
    }

    Ok(())
}
