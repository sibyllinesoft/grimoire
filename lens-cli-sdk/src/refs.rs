//! Lens reference handling and validation

use crate::LensError;
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::fmt;

/// A stable Lens reference to a code slice
/// Format: lens://{repo_sha}/{path}@{source_hash}#B{start}:{end}
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct LensRef {
    /// Repository SHA hash
    pub repo_sha: String,
    /// File path within the repository
    pub path: String,
    /// Source hash of the specific file version
    pub source_hash: String,
    /// Start line number (1-based)
    pub line_start: u32,
    /// End line number (1-based, inclusive)
    pub line_end: u32,
    /// Optional AST path for structural references
    pub ast_path: Option<String>,
}

impl LensRef {
    /// Create a new Lens reference
    pub fn new(
        repo_sha: String,
        path: String,
        source_hash: String,
        line_start: u32,
        line_end: u32,
    ) -> Self {
        Self {
            repo_sha,
            path,
            source_hash,
            line_start,
            line_end,
            ast_path: None,
        }
    }

    /// Create a reference with AST path
    pub fn with_ast_path(mut self, ast_path: String) -> Self {
        self.ast_path = Some(ast_path);
        self
    }

    /// Parse a Lens reference from string format
    pub fn parse(s: &str) -> Result<Self, LensError> {
        lazy_static::lazy_static! {
            static ref REF_REGEX: Regex = Regex::new(
                r"^lens://([a-f0-9]+)/([^@]+)@([a-f0-9]+)#B(\d+):(\d+)(?:\|AST:(.+))?$"
            ).unwrap();
        }

        let captures = REF_REGEX.captures(s).ok_or_else(|| LensError::InvalidRef {
            r#ref: s.to_string(),
        })?;

        let repo_sha = captures.get(1).unwrap().as_str().to_string();
        let path = captures.get(2).unwrap().as_str().to_string();
        let source_hash = captures.get(3).unwrap().as_str().to_string();
        let line_start: u32 =
            captures
                .get(4)
                .unwrap()
                .as_str()
                .parse()
                .map_err(|_| LensError::InvalidRef {
                    r#ref: s.to_string(),
                })?;
        let line_end: u32 =
            captures
                .get(5)
                .unwrap()
                .as_str()
                .parse()
                .map_err(|_| LensError::InvalidRef {
                    r#ref: s.to_string(),
                })?;
        let ast_path = captures.get(6).map(|m| m.as_str().to_string());

        if line_start == 0 || line_end == 0 || line_start > line_end {
            return Err(LensError::InvalidRef {
                r#ref: s.to_string(),
            });
        }

        Ok(LensRef {
            repo_sha,
            path,
            source_hash,
            line_start,
            line_end,
            ast_path,
        })
    }

    /// Check if this reference is valid (basic validation)
    pub fn is_valid(&self) -> bool {
        !self.repo_sha.is_empty()
            && !self.path.is_empty()
            && !self.source_hash.is_empty()
            && self.line_start > 0
            && self.line_end >= self.line_start
    }

    /// Get the line count for this reference
    pub fn line_count(&self) -> u32 {
        self.line_end - self.line_start + 1
    }

    /// Check if this reference overlaps with another
    pub fn overlaps_with(&self, other: &LensRef) -> bool {
        self.repo_sha == other.repo_sha
            && self.path == other.path
            && self.source_hash == other.source_hash
            && !(self.line_end < other.line_start || other.line_end < self.line_start)
    }

    /// Create a reference that spans both this and another reference
    pub fn union_with(&self, other: &LensRef) -> Result<LensRef, LensError> {
        if self.repo_sha != other.repo_sha
            || self.path != other.path
            || self.source_hash != other.source_hash
        {
            return Err(LensError::InvalidRef {
                r#ref: "Cannot union refs from different files".to_string(),
            });
        }

        Ok(LensRef {
            repo_sha: self.repo_sha.clone(),
            path: self.path.clone(),
            source_hash: self.source_hash.clone(),
            line_start: self.line_start.min(other.line_start),
            line_end: self.line_end.max(other.line_end),
            ast_path: None, // AST path is lost in union
        })
    }
}

impl fmt::Display for LensRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "lens://{}/{}@{}#B{}:{}",
            self.repo_sha, self.path, self.source_hash, self.line_start, self.line_end
        )?;

        if let Some(ast_path) = &self.ast_path {
            write!(f, "|AST:{}", ast_path)?;
        }

        Ok(())
    }
}

impl std::str::FromStr for LensRef {
    type Err = LensError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse(s)
    }
}

/// Reference resolver for working with collections of refs
pub struct RefResolver;

impl RefResolver {
    /// Sort references in a deterministic order
    pub fn sort_refs(refs: &mut Vec<LensRef>) {
        refs.sort_by(|a, b| {
            a.repo_sha
                .cmp(&b.repo_sha)
                .then_with(|| a.path.cmp(&b.path))
                .then_with(|| a.source_hash.cmp(&b.source_hash))
                .then_with(|| a.line_start.cmp(&b.line_start))
                .then_with(|| a.line_end.cmp(&b.line_end))
        });
    }

    /// Deduplicate a list of references
    pub fn dedupe_refs(refs: Vec<LensRef>) -> Vec<LensRef> {
        let mut unique_refs = Vec::new();
        let mut seen = std::collections::HashSet::new();

        for r#ref in refs {
            let key = r#ref.to_string();
            if !seen.contains(&key) {
                seen.insert(key);
                unique_refs.push(r#ref);
            }
        }

        unique_refs
    }

    /// Merge overlapping references in a list
    pub fn merge_overlapping(refs: Vec<LensRef>) -> Result<Vec<LensRef>, LensError> {
        let mut sorted_refs = refs;
        Self::sort_refs(&mut sorted_refs);

        let mut merged = Vec::new();
        let mut current: Option<LensRef> = None;

        for r#ref in sorted_refs {
            match current.take() {
                None => current = Some(r#ref),
                Some(curr) => {
                    if curr.overlaps_with(&r#ref) {
                        current = Some(curr.union_with(&r#ref)?);
                    } else {
                        merged.push(curr);
                        current = Some(r#ref);
                    }
                }
            }
        }

        if let Some(curr) = current {
            merged.push(curr);
        }

        Ok(merged)
    }

    /// Validate that all references in a list are well-formed
    pub fn validate_refs(refs: &[LensRef]) -> Result<(), LensError> {
        for r#ref in refs {
            if !r#ref.is_valid() {
                return Err(LensError::InvalidRef {
                    r#ref: r#ref.to_string(),
                });
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lens_ref_creation() {
        let r#ref = LensRef::new(
            "abc123".to_string(),
            "src/main.rs".to_string(),
            "def456".to_string(),
            10,
            20,
        );

        assert_eq!(r#ref.repo_sha, "abc123");
        assert_eq!(r#ref.path, "src/main.rs");
        assert_eq!(r#ref.line_count(), 11);
        assert!(r#ref.is_valid());
    }

    #[test]
    fn test_lens_ref_parsing() {
        let ref_str = "lens://abc123/src/main.rs@def456#B10:20";
        let r#ref = LensRef::parse(ref_str).unwrap();

        assert_eq!(r#ref.repo_sha, "abc123");
        assert_eq!(r#ref.path, "src/main.rs");
        assert_eq!(r#ref.source_hash, "def456");
        assert_eq!(r#ref.line_start, 10);
        assert_eq!(r#ref.line_end, 20);
        assert_eq!(r#ref.ast_path, None);
    }

    #[test]
    fn test_lens_ref_with_ast_path() {
        let ref_str = "lens://abc123/src/main.rs@def456#B10:20|AST:function.body";
        let r#ref = LensRef::parse(ref_str).unwrap();

        assert_eq!(r#ref.ast_path, Some("function.body".to_string()));
    }

    #[test]
    fn test_lens_ref_display() {
        let r#ref = LensRef::new(
            "abc123".to_string(),
            "src/main.rs".to_string(),
            "def456".to_string(),
            10,
            20,
        );

        let display = r#ref.to_string();
        assert_eq!(display, "lens://abc123/src/main.rs@def456#B10:20");
    }

    #[test]
    fn test_ref_overlap() {
        let ref1 = LensRef::new(
            "abc123".to_string(),
            "src/main.rs".to_string(),
            "def456".to_string(),
            10,
            20,
        );
        let ref2 = LensRef::new(
            "abc123".to_string(),
            "src/main.rs".to_string(),
            "def456".to_string(),
            15,
            25,
        );

        assert!(ref1.overlaps_with(&ref2));
        assert!(ref2.overlaps_with(&ref1));
    }

    #[test]
    fn test_ref_union() {
        let ref1 = LensRef::new(
            "abc123".to_string(),
            "src/main.rs".to_string(),
            "def456".to_string(),
            10,
            20,
        );
        let ref2 = LensRef::new(
            "abc123".to_string(),
            "src/main.rs".to_string(),
            "def456".to_string(),
            15,
            25,
        );

        let union = ref1.union_with(&ref2).unwrap();
        assert_eq!(union.line_start, 10);
        assert_eq!(union.line_end, 25);
    }

    #[test]
    fn test_invalid_ref_parsing() {
        assert!(LensRef::parse("invalid-ref").is_err());
        assert!(LensRef::parse("lens://abc123/path@hash#B0:10").is_err()); // line_start cannot be 0
        assert!(LensRef::parse("lens://abc123/path@hash#B20:10").is_err()); // end < start
    }
}

// Add lazy_static dependency
// This would normally be added to Cargo.toml dependencies
// lazy_static = "1.4"
