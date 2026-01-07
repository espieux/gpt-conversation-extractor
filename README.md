# GPT Conversation Extractor

A Rust command-line tool to filter and extract specific conversations from your ChatGPT export data based on keywords. Perfect for organizing your past discussions, writing reports, documenting work, and highlighting specific points of interest.

## Overview

When you export your ChatGPT conversations, you receive a large `conversations.json` file containing all your discussions. This tool allows you to filter and extract only the conversations that contain a specific keyword, making it easy to:

- **Write reports**: Extract all conversations related to a specific topic or project
- **Document your work**: Gather discussions about particular technologies, projects, or research areas
- **Highlight points of interest**: Find and organize conversations about specific subjects
- **Create focused datasets**: Build curated conversation sets for analysis or reference

## Features

- 🔍 **Keyword-based filtering**: Extract conversations containing specific keywords
- 🔤 **Case-insensitive search**: Matches keywords regardless of case (e.g., "rust" matches "RUST", "Rust", etc.)
- 📊 **Progress tracking**: Real-time progress bar with percentage completion and time estimation
- 🚀 **Fast processing**: Efficient Rust implementation for handling large conversation files
- 📝 **Preserves structure**: Maintains the original JSON structure of filtered conversations

## Prerequisites

- [Rust](https://www.rust-lang.org/tools/install) (latest stable version recommended)
- A ChatGPT export file (`conversations.json`)

## Installation

### Clone the repository

```bash
git clone <repository-url>
cd gpt-conversation-extractor
```

### Build the project

```bash
cargo build --release
```

The compiled binary will be available at `target/release/gpt-conversation-extractor`.

## Usage

### Step 1: Prepare your input file

1. Export your ChatGPT conversations:

   - Go to **ChatGPT → Settings → Data Controls → Export Data**
   - You'll receive a `.zip` file by email containing `conversations.json`

2. Extract the `conversations.json` file and place it in the `input/` directory:
   ```bash
   mkdir -p input
   # Copy your conversations.json to input/conversations.json
   ```

### Step 2: Run the extractor

```bash
cargo run --release -- <keyword>
```

Or if you've built the release binary:

```bash
./target/release/gpt-conversation-extractor <keyword>
```

### Examples

Extract all conversations mentioning "rust":

```bash
cargo run --release -- rust
```

Extract conversations about "machine learning":

```bash
cargo run --release -- "machine learning"
```

Extract conversations containing "blockchain":

```bash
cargo run --release -- blockchain
```

### Output

The filtered conversations will be saved to `output/conversations.json`. The file maintains the same structure as the original, containing only conversations that include the specified keyword in:

- Conversation titles
- Message content (user and assistant messages)

## How It Works

1. **Reads** the `input/conversations.json` file
2. **Parses** the JSON structure
3. **Filters** conversations by searching for the keyword in:
   - Conversation titles
   - All message content parts within the conversation mapping
4. **Saves** the filtered results to `output/conversations.json`

The search is case-insensitive, so searching for "rust" will match conversations containing "RUST", "Rust", "RuSt", etc.

## Project Structure

```
gpt-conversation-extractor/
├── Cargo.toml          # Rust project configuration
├── src/
│   └── main.rs         # Main application code
├── input/              # Place your conversations.json here
│   └── conversations.json
└── output/             # Filtered conversations are saved here
    └── conversations.json
```

## Use Cases

### Writing Reports

Extract all conversations related to a specific project or topic to build comprehensive reports:

```bash
cargo run --release -- "internship project"
```

### Documenting Work

Gather discussions about specific technologies or research areas:

```bash
cargo run --release -- "LLM"
cargo run --release -- "blockchain"
```

### Finding Specific Topics

Quickly locate conversations about particular subjects:

```bash
cargo run --release -- "tokenomics"
cargo run --release -- "ICP"
```

## Performance

The tool processes conversations efficiently and provides real-time feedback:

- Progress bar showing completion percentage
- Estimated time remaining (ETA)
- Total processing time

## License

MIT

## Contributing

Contributions are welcome! Feel free to open issues or submit pull requests.
