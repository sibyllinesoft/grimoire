//! Utilities for handling reference files and validation
//!
//! Common patterns for reading reference files and validating references
//! used across multiple CLI tools.

use anyhow::Result;
use tokio::fs;

/// Read references from a file, ignoring empty lines and comments
/// 
/// This function reads a file and extracts non-empty lines that don't start with '#'.
/// This is a common pattern used by tools like scontext and sqa for reading reference files.
///
/// # Arguments
/// * `file_path` - Path to the reference file
///
/// # Returns
/// A vector of reference strings, with whitespace trimmed
pub async fn read_refs_from_file(file_path: &str) -> Result<Vec<String>> {
    let mut refs = Vec::new();
    let content = fs::read_to_string(file_path).await?;
    
    for line in content.lines() {
        let line = line.trim();
        if !line.is_empty() && !line.starts_with('#') {
            refs.push(line.to_string());
        }
    }
    
    Ok(refs)
}

/// Validate that a reference collection is not empty
///
/// Common validation pattern used across multiple tools to ensure
/// references have been provided via CLI args or file.
///
/// # Arguments
/// * `refs` - The reference collection to validate
/// * `context_name` - Name to use in error message (e.g., "references", "context references")
///
/// # Returns
/// Error if the collection is empty, Ok(()) otherwise
pub fn validate_refs_not_empty(refs: &[String], context_name: &str) -> Result<()> {
    if refs.is_empty() {
        return Err(anyhow::anyhow!(
            "No {} provided. Use --ref or --refs-file",
            context_name
        ));
    }
    Ok(())
}

/// Combine command-line refs with refs from file, removing duplicates
///
/// Common pattern for tools that accept both --ref arguments and --refs-file.
/// This function merges both sources and deduplicates.
///
/// # Arguments
/// * `cli_refs` - References provided via command line
/// * `file_path` - Optional path to reference file
///
/// # Returns
/// Combined and deduplicated reference list
pub async fn collect_all_refs(cli_refs: &[String], file_path: Option<&str>) -> Result<Vec<String>> {
    let mut all_refs = cli_refs.to_vec();
    
    if let Some(path) = file_path {
        let file_refs = read_refs_from_file(path).await?;
        all_refs.extend(file_refs);
    }
    
    // Remove duplicates while preserving order
    let mut seen = std::collections::HashSet::new();
    all_refs.retain(|r| seen.insert(r.clone()));
    
    Ok(all_refs)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::NamedTempFile;

    #[tokio::test]
    async fn test_read_refs_from_file() -> Result<()> {
        let mut temp_file = NamedTempFile::new()?;
        let content = "ref1\n# comment\n  ref2  \n\n  # another comment\nref3\n";
        temp_file.write_all(content.as_bytes())?;
        
        let refs = read_refs_from_file(temp_file.path().to_str().unwrap()).await?;
        
        assert_eq!(refs, vec!["ref1", "ref2", "ref3"]);
        Ok(())
    }
    
    #[test]
    fn test_validate_refs_not_empty() {
        let empty_refs: Vec<String> = vec![];
        let result = validate_refs_not_empty(&empty_refs, "test references");
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("test references"));
        
        let non_empty_refs = vec!["ref1".to_string()];
        assert!(validate_refs_not_empty(&non_empty_refs, "test references").is_ok());
    }
    
    #[tokio::test]
    async fn test_collect_all_refs() -> Result<()> {
        let mut temp_file = NamedTempFile::new()?;
        let content = "file_ref1\nfile_ref2\n";
        temp_file.write_all(content.as_bytes())?;
        
        let cli_refs = vec!["cli_ref1".to_string(), "cli_ref2".to_string()];
        let result = collect_all_refs(&cli_refs, Some(temp_file.path().to_str().unwrap())).await?;
        
        assert_eq!(result, vec!["cli_ref1", "cli_ref2", "file_ref1", "file_ref2"]);
        Ok(())
    }
    
    #[tokio::test]
    async fn test_collect_all_refs_deduplication() -> Result<()> {
        let mut temp_file = NamedTempFile::new()?;
        let content = "ref1\nref2\n";
        temp_file.write_all(content.as_bytes())?;
        
        let cli_refs = vec!["ref1".to_string(), "ref3".to_string()]; // ref1 is duplicate
        let result = collect_all_refs(&cli_refs, Some(temp_file.path().to_str().unwrap())).await?;
        
        assert_eq!(result, vec!["ref1", "ref3", "ref2"]); // ref1 only once, in original position
        Ok(())
    }
}