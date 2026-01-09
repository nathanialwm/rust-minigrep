use std::{env};
use rust_minigrep::{search, Config};
fn main() {
    let args: Vec<String> = env::args().collect();
    let config  = Config::new(args).unwrap_or_else(|err| {
        eprintln!("Problem parsing arguments: {err}");
        std::process::exit(1);
    });
    println!("Searching for '{}' in file '{}'", config.query, config.file_path);
    if let Err(e) = run(config) {
        eprintln!("Application error: {e}");
        std::process::exit(1);
    }
}

pub fn run(config: Config) -> Result<(), Box<dyn std::error::Error>> {
    let contents = std::fs::read_to_string(config.file_path)?;
    for line in search(&config.query, &contents, config.case_insensitive) {
        println!("word position: {}, line number: {}: {}", line.query_at, line.number, line.text);
    }
    Ok(())
}




