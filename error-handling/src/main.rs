use thiserror::Error;

#[derive (Error, Debug)]


enum ConfigError {
    #[error("config file not found: {0}")]
    NotFound(#[from] std::io::Error),
    #[error("failed to pass config: {0}")]
    ParseError(String),
}

fn load(path: &str) -> Result<String, ConfigError> {

    let contents =  std::fs::read_to_string(path)?;
    
    Ok(contents);
}

fn main() -> Result<(), ConfigError> {
    let contents = load("random-not-existing-file.txt")?;

    pprintln!("config file contents: {}", contents);
    Ok(())
}
