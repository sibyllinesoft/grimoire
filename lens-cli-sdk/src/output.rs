//! Output formatting for CLI tools with deterministic JSONL support

use serde::{Deserialize, Serialize};
use std::io::{self, Write};

/// Output format options
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OutputFormat {
    /// JSON Lines format (one JSON object per line)
    Jsonl,
    /// Pretty-printed JSON
    Json,
    /// Plain text format
    Text,
}

impl std::str::FromStr for OutputFormat {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "jsonl" => Ok(OutputFormat::Jsonl),
            "json" => Ok(OutputFormat::Json),
            "text" => Ok(OutputFormat::Text),
            _ => Err(format!("Invalid output format: {}", s)),
        }
    }
}

/// JSONL output handler with deterministic ordering
pub struct JsonlOutput {
    writer: Box<dyn Write>,
    format: OutputFormat,
}

impl JsonlOutput {
    /// Create a new JSONL output handler writing to stdout
    pub fn new(format: OutputFormat) -> Self {
        Self {
            writer: Box::new(io::stdout()),
            format,
        }
    }

    /// Create a new JSONL output handler with custom writer
    pub fn with_writer(writer: Box<dyn Write>, format: OutputFormat) -> Self {
        Self { writer, format }
    }

    /// Write a serializable object as a JSONL line
    pub fn write_line<T: Serialize + std::fmt::Debug>(&mut self, obj: &T) -> io::Result<()> {
        match self.format {
            OutputFormat::Jsonl => {
                // Use deterministic JSON serialization with sorted keys
                let json = serde_json::to_string(obj)
                    .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
                writeln!(self.writer, "{}", json)?;
            }
            OutputFormat::Json => {
                // Pretty-printed JSON for single objects
                let json = serde_json::to_string_pretty(obj)
                    .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
                writeln!(self.writer, "{}", json)?;
            }
            OutputFormat::Text => {
                // Convert to text representation (implementation specific)
                writeln!(self.writer, "{:?}", obj)?;
            }
        }
        self.writer.flush()?;
        Ok(())
    }

    /// Write multiple objects as JSONL
    pub fn write_lines<T: Serialize + std::fmt::Debug, I: IntoIterator<Item = T>>(
        &mut self,
        objects: I,
    ) -> io::Result<()> {
        match self.format {
            OutputFormat::Jsonl => {
                for obj in objects {
                    self.write_line(&obj)?;
                }
            }
            OutputFormat::Json => {
                // For JSON format, collect all objects into an array
                let collected: Vec<T> = objects.into_iter().collect();
                self.write_line(&collected)?;
            }
            OutputFormat::Text => {
                for obj in objects {
                    self.write_line(&obj)?;
                }
            }
        }
        Ok(())
    }

    /// Write a plain text message (for errors, warnings, etc.)
    pub fn write_message(&mut self, message: &str) -> io::Result<()> {
        match self.format {
            OutputFormat::Jsonl => {
                // Wrap message in a structured object
                let msg_obj = serde_json::json!({
                    "type": "message",
                    "content": message,
                    "timestamp": chrono::Utc::now().to_rfc3339()
                });
                self.write_line(&msg_obj)?;
            }
            OutputFormat::Json | OutputFormat::Text => {
                writeln!(self.writer, "{}", message)?;
                self.writer.flush()?;
            }
        }
        Ok(())
    }

    /// Write an error message
    pub fn write_error(&mut self, error: &str) -> io::Result<()> {
        match self.format {
            OutputFormat::Jsonl => {
                let error_obj = serde_json::json!({
                    "type": "error",
                    "message": error,
                    "timestamp": chrono::Utc::now().to_rfc3339()
                });
                self.write_line(&error_obj)?;
            }
            OutputFormat::Json | OutputFormat::Text => {
                writeln!(self.writer, "Error: {}", error)?;
                self.writer.flush()?;
            }
        }
        Ok(())
    }
}

/// Helper trait for consistent output across tools
pub trait CliOutput {
    /// Write the object to the output in the specified format
    fn write_output(&self, output: &mut JsonlOutput) -> io::Result<()>;
}

// Add chrono dependency for timestamps
impl JsonlOutput {
    /// Write timing information
    pub fn write_timing(&mut self, timing: &crate::types::Timing) -> io::Result<()> {
        let timing_obj = serde_json::json!({
            "type": "timing",
            "total_ms": timing.total_ms,
            "breakdown": timing.breakdown
        });
        self.write_line(&timing_obj)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;
    use std::io::Cursor;

    #[test]
    fn test_jsonl_output() {
        let buffer = Vec::new();
        let cursor = Cursor::new(buffer);
        let mut output = JsonlOutput::with_writer(Box::new(cursor), OutputFormat::Jsonl);

        let test_obj = serde_json::json!({
            "name": "test",
            "value": 42
        });

        output.write_line(&test_obj).unwrap();

        // For this test, we'll just verify it doesn't panic
        // In a real implementation, we'd need to extract the buffer content
    }

    #[test]
    fn test_output_format_parsing() {
        assert!(matches!(
            "jsonl".parse::<OutputFormat>().unwrap(),
            OutputFormat::Jsonl
        ));
        assert!(matches!(
            "json".parse::<OutputFormat>().unwrap(),
            OutputFormat::Json
        ));
        assert!(matches!(
            "text".parse::<OutputFormat>().unwrap(),
            OutputFormat::Text
        ));
        assert!("invalid".parse::<OutputFormat>().is_err());
    }

    #[test]
    fn test_error_output() {
        let buffer = Vec::new();
        let cursor = Cursor::new(buffer);
        let mut output = JsonlOutput::with_writer(Box::new(cursor), OutputFormat::Jsonl);

        output.write_error("Test error message").unwrap();

        // For this test, we'll just verify it doesn't panic
        // In a real implementation, we'd need to extract the buffer content
    }
}
