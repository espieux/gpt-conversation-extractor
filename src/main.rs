use indicatif::{ProgressBar, ProgressStyle};
use serde_json::Value;
use std::env;
use std::fs;
use std::path::Path;
use std::time::Instant;

fn main() {
    // Get keyword from command line arguments
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <keyword>", args[0]);
        eprintln!("Example: {} rust", args[0]);
        eprintln!(
            "Note: Keyword matching is case-insensitive (e.g., 'rust' will match 'RUST', 'Rust', etc.)"
        );
        std::process::exit(1);
    }

    let keyword = &args[1];
    println!("Filtering conversations containing keyword: '{}'", keyword);

    // Read input file
    let input_path = "input/conversations.json";
    println!("Reading from: {}", input_path);

    let content = match fs::read_to_string(input_path) {
        Ok(content) => content,
        Err(e) => {
            eprintln!("Error reading input file: {}", e);
            std::process::exit(1);
        }
    };

    // Parse JSON
    let conversations: Vec<Value> = match serde_json::from_str(&content) {
        Ok(convs) => convs,
        Err(e) => {
            eprintln!("Error parsing JSON: {}", e);
            std::process::exit(1);
        }
    };

    let total = conversations.len();
    println!("Total conversations: {}", total);

    // Create progress bar
    let pb = ProgressBar::new(total as u64);
    pb.set_style(
        ProgressStyle::default_bar()
            .template("{spinner:.green} [{elapsed_precise}] [{wide_bar:.cyan/blue}] {pos}/{len} ({percent}%) {msg}")
            .unwrap()
            .progress_chars("#>-"),
    );
    pb.set_message("Filtering conversations...");

    // Filter conversations with progress tracking
    let start_time = Instant::now();
    let mut filtered = Vec::new();

    for (index, conv) in conversations.into_iter().enumerate() {
        if contains_keyword(&conv, keyword) {
            filtered.push(conv);
        }

        // Update progress bar
        pb.set_position((index + 1) as u64);

        // Update message with time estimation
        if index > 0 {
            let elapsed = start_time.elapsed();
            let rate = (index + 1) as f64 / elapsed.as_secs_f64();
            let remaining = (total - index - 1) as f64 / rate;
            pb.set_message(format!("Filtering... ETA: {:.1}s", remaining));
        }
    }

    pb.finish_with_message("Filtering complete!");

    let elapsed = start_time.elapsed();
    println!(
        "Filtered conversations: {} (took {:.2}s)",
        filtered.len(),
        elapsed.as_secs_f64()
    );

    // Create output directory if it doesn't exist
    let output_dir = "output";
    if !Path::new(output_dir).exists() {
        fs::create_dir_all(output_dir).expect("Failed to create output directory");
    }

    // Write filtered conversations to output file
    let output_path = format!("{}/conversations.json", output_dir);
    let output_json = match serde_json::to_string_pretty(&filtered) {
        Ok(json) => json,
        Err(e) => {
            eprintln!("Error serializing JSON: {}", e);
            std::process::exit(1);
        }
    };

    match fs::write(&output_path, output_json) {
        Ok(_) => println!(
            "Successfully wrote filtered conversations to: {}",
            output_path
        ),
        Err(e) => {
            eprintln!("Error writing output file: {}", e);
            std::process::exit(1);
        }
    }
}

/// Checks if a conversation contains the keyword (case-insensitive).
/// Searches in the title and all message content parts.
fn contains_keyword(conversation: &Value, keyword: &str) -> bool {
    // Convert keyword to lowercase for case-insensitive matching
    let keyword_lower = keyword.to_lowercase();

    // Check title
    if let Some(title) = conversation.get("title").and_then(|t| t.as_str()) {
        if title.to_lowercase().contains(&keyword_lower) {
            return true;
        }
    }

    // Check all messages in the mapping
    if let Some(mapping) = conversation.get("mapping").and_then(|m| m.as_object()) {
        for (_, node) in mapping {
            if let Some(message) = node.get("message").and_then(|m| m.as_object()) {
                if let Some(content) = message.get("content").and_then(|c| c.as_object()) {
                    if let Some(parts) = content.get("parts").and_then(|p| p.as_array()) {
                        for part in parts {
                            if let Some(text) = part.as_str() {
                                if text.to_lowercase().contains(&keyword_lower) {
                                    return true;
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    false
}
