//! Sample Rust project for testing lens tools
//! 
//! This project contains various Rust patterns and structures that
//! can be used to test the lens toolkit's language support.

use std::collections::HashMap;
use std::error::Error;
use std::fmt;

/// Custom error type for demonstration
#[derive(Debug, Clone)]
pub struct SampleError {
    message: String,
}

impl fmt::Display for SampleError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "SampleError: {}", self.message)
    }
}

impl Error for SampleError {}

impl SampleError {
    pub fn new(msg: &str) -> Self {
        Self {
            message: msg.to_string(),
        }
    }
}

/// Configuration struct with various field types
#[derive(Debug, Clone, serde::Deserialize)]
pub struct Config {
    pub name: String,
    pub port: u16,
    pub enabled: bool,
    pub timeout_ms: Option<u64>,
    pub features: Vec<String>,
    pub metadata: HashMap<String, String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            name: "default".to_string(),
            port: 8080,
            enabled: true,
            timeout_ms: Some(5000),
            features: vec!["logging".to_string(), "metrics".to_string()],
            metadata: HashMap::new(),
        }
    }
}

/// Trait demonstrating various method types
pub trait Processor {
    fn process(&self, input: &str) -> Result<String, SampleError>;
    fn process_async(&self, input: &str) -> impl std::future::Future<Output = Result<String, SampleError>>;
    fn validate(&self, input: &str) -> bool {
        !input.is_empty()
    }
}

/// Sample processor implementation
pub struct TextProcessor {
    config: Config,
    state: std::sync::Mutex<HashMap<String, u32>>,
}

impl TextProcessor {
    /// Create a new text processor with given configuration
    pub fn new(config: Config) -> Self {
        Self {
            config,
            state: std::sync::Mutex::new(HashMap::new()),
        }
    }

    /// Process text with word counting
    pub fn process_with_counts(&self, input: &str) -> Result<(String, HashMap<String, u32>), SampleError> {
        if input.is_empty() {
            return Err(SampleError::new("Input cannot be empty"));
        }

        let words: Vec<&str> = input.split_whitespace().collect();
        let mut word_counts = HashMap::new();
        
        for word in &words {
            *word_counts.entry(word.to_lowercase()).or_insert(0) += 1;
        }

        // Update internal state
        if let Ok(mut state) = self.state.lock() {
            for (word, count) in &word_counts {
                *state.entry(word.clone()).or_insert(0) += count;
            }
        }

        let processed = words.join(" ").to_uppercase();
        Ok((processed, word_counts))
    }

    /// Get current state (word counts across all processing calls)
    pub fn get_state(&self) -> Result<HashMap<String, u32>, SampleError> {
        self.state
            .lock()
            .map_err(|_| SampleError::new("Failed to acquire state lock"))
            .map(|state| state.clone())
    }

    /// Reset internal state
    pub fn reset_state(&self) -> Result<(), SampleError> {
        self.state
            .lock()
            .map_err(|_| SampleError::new("Failed to acquire state lock"))
            .map(|mut state| state.clear())
    }
}

impl Processor for TextProcessor {
    fn process(&self, input: &str) -> Result<String, SampleError> {
        self.process_with_counts(input).map(|(result, _)| result)
    }

    async fn process_async(&self, input: &str) -> Result<String, SampleError> {
        // Simulate async work
        tokio::time::sleep(tokio::time::Duration::from_millis(1)).await;
        self.process(input)
    }

    fn validate(&self, input: &str) -> bool {
        !input.is_empty() && input.len() <= 1000
    }
}

/// Generic utility functions
pub mod utils {
    use super::*;

    /// Filter a vector by a predicate
    pub fn filter_vec<T, F>(vec: Vec<T>, predicate: F) -> Vec<T> 
    where
        F: Fn(&T) -> bool,
    {
        vec.into_iter().filter(predicate).collect()
    }

    /// Map over a vector with error handling
    pub fn try_map_vec<T, U, E, F>(vec: Vec<T>, mapper: F) -> Result<Vec<U>, E>
    where
        F: Fn(T) -> Result<U, E>,
    {
        vec.into_iter().map(mapper).collect()
    }

    /// Retry a function up to max_attempts times
    pub async fn retry_async<F, T, E>(
        mut operation: F,
        max_attempts: u32,
    ) -> Result<T, E>
    where
        F: FnMut() -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<T, E>>>>,
    {
        let mut last_error = None;
        
        for attempt in 1..=max_attempts {
            match operation().await {
                Ok(result) => return Ok(result),
                Err(e) => {
                    last_error = Some(e);
                    if attempt < max_attempts {
                        tokio::time::sleep(tokio::time::Duration::from_millis(100 * attempt as u64)).await;
                    }
                }
            }
        }
        
        Err(last_error.unwrap())
    }
}

/// Main application entry point
#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    // Initialize logging
    env_logger::init();
    
    // Load configuration
    let config = Config::default();
    println!("Starting application with config: {:?}", config);
    
    // Create processor
    let processor = TextProcessor::new(config);
    
    // Sample processing
    let sample_text = "Hello world! This is a sample text for processing.";
    
    match processor.process_with_counts(sample_text) {
        Ok((processed, counts)) => {
            println!("Processed text: {}", processed);
            println!("Word counts: {:?}", counts);
        }
        Err(e) => {
            eprintln!("Processing failed: {}", e);
            return Err(e.into());
        }
    }

    // Async processing example
    let async_result = processor.process_async("Async processing test").await?;
    println!("Async result: {}", async_result);

    // Utility function examples
    let numbers = vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10];
    let even_numbers = utils::filter_vec(numbers, |&n| n % 2 == 0);
    println!("Even numbers: {:?}", even_numbers);

    let strings = vec!["hello", "world", "rust", "programming"];
    let lengths: Result<Vec<_>, SampleError> = utils::try_map_vec(
        strings,
        |s| {
            if s.len() > 10 {
                Err(SampleError::new("String too long"))
            } else {
                Ok(s.len())
            }
        }
    );
    
    match lengths {
        Ok(lengths) => println!("String lengths: {:?}", lengths),
        Err(e) => eprintln!("Length calculation failed: {}", e),
    }

    // Retry example
    let retry_result = utils::retry_async(
        || Box::pin(async { 
            // This would normally be a fallible operation
            Ok::<String, SampleError>("Success after retry".to_string())
        }),
        3
    ).await;

    match retry_result {
        Ok(result) => println!("Retry result: {}", result),
        Err(e) => eprintln!("All retries failed: {}", e),
    }

    println!("Application completed successfully");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_config_default() {
        let config = Config::default();
        assert_eq!(config.name, "default");
        assert_eq!(config.port, 8080);
        assert!(config.enabled);
        assert_eq!(config.timeout_ms, Some(5000));
        assert_eq!(config.features.len(), 2);
    }

    #[test]
    fn test_text_processor() {
        let config = Config::default();
        let processor = TextProcessor::new(config);
        
        let result = processor.process("hello world");
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), "HELLO WORLD");
    }

    #[test]
    fn test_text_processor_with_counts() {
        let config = Config::default();
        let processor = TextProcessor::new(config);
        
        let result = processor.process_with_counts("hello world hello");
        assert!(result.is_ok());
        
        let (processed, counts) = result.unwrap();
        assert_eq!(processed, "HELLO WORLD HELLO");
        assert_eq!(counts.get("hello"), Some(&2));
        assert_eq!(counts.get("world"), Some(&1));
    }

    #[test]
    fn test_text_processor_empty_input() {
        let config = Config::default();
        let processor = TextProcessor::new(config);
        
        let result = processor.process("");
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_async_processing() {
        let config = Config::default();
        let processor = TextProcessor::new(config);
        
        let result = processor.process_async("async test").await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), "ASYNC TEST");
    }

    #[test]
    fn test_validation() {
        let config = Config::default();
        let processor = TextProcessor::new(config);
        
        assert!(processor.validate("valid input"));
        assert!(!processor.validate(""));
        assert!(!processor.validate(&"x".repeat(1001))); // Too long
    }

    #[test]
    fn test_utils_filter_vec() {
        let numbers = vec![1, 2, 3, 4, 5, 6];
        let even = utils::filter_vec(numbers, |&n| n % 2 == 0);
        assert_eq!(even, vec![2, 4, 6]);
    }

    #[test]
    fn test_utils_try_map_vec() {
        let strings = vec!["a", "bb", "ccc"];
        let lengths: Result<Vec<_>, SampleError> = utils::try_map_vec(
            strings,
            |s| Ok::<usize, SampleError>(s.len())
        );
        
        assert!(lengths.is_ok());
        assert_eq!(lengths.unwrap(), vec![1, 2, 3]);
    }

    #[tokio::test]
    async fn test_utils_retry_success() {
        let result = utils::retry_async(
            || Box::pin(async { Ok::<&str, SampleError>("success") }),
            3
        ).await;
        
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), "success");
    }
}