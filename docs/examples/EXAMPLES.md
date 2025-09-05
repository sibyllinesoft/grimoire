# Lens Agent CLI Suite - Examples

This document provides practical examples of using each tool in the Lens Agent CLI Suite.

## 🔍 Search Operations with `sripgrep`

### Basic Search
```bash
# Find function definitions
sripgrep "fn main" --mode hybrid --token-budget 10000

# Search with file filtering  
sripgrep "async fn" --file-filter "*.rs" --token-budget 20000

# Search with timing breakdown
sripgrep "struct Config" --timing --mode struct
```

### Output Example
```json
{"type": "summary", "query": "fn main", "mode": "hybrid", "total_results": 15, "returned_results": 10}
{"type": "result", "rank": 1, "ref": "lens://abc123/src/main.rs@def456#B1:5", "score": 0.95, "path": "src/main.rs", "line": 1}
{"type": "timing", "total_ms": 87, "breakdown": {"search": 45, "rank": 42}}
```

## 📋 Context Building with `scontext`

### Build Context Pack
```bash
# From command line refs
scontext --ref "lens://abc123/src/main.rs@def456#B1:10" \
         --ref "lens://abc123/src/lib.rs@789abc#B5:15" \
         --token-budget 2000

# From file containing refs
echo "lens://abc123/src/main.rs@def456#B1:10" > refs.txt
echo "lens://abc123/src/lib.rs@789abc#B5:15" >> refs.txt
scontext --refs-file refs.txt --token-budget 4096 --dedupe

# With statistics
scontext --ref "lens://..." --stats --include-defs
```

### Output Example
```json
{"type": "pack_info", "requested_tokens": 2000, "actual_tokens": 1847, "refs_requested": 2, "refs_included": 2}
{"type": "context_pack", "content": "fn main() {...}", "size_tokens": 1847, "refs_included": ["lens://..."]}
{"type": "timing", "total_ms": 234, "breakdown": {"resolution": 89, "deduplication": 56, "packing": 89}}
```

## 🔧 Patching with `spatch`

### YAML Patch Plan
Create `patch-plan.yaml`:
```yaml
metadata:
  version: "1.0"
  description: "Update API endpoint names"
  target_refs: ["lens://abc123/src/api.rs@def456#B1:50"]

patches:
  - id: "rename_endpoint"
    target: "lens://abc123/src/api.rs@def456#B10:15" 
    operation:
      type: "replace"
      from: "get_user"
      to: "fetch_user"
      context: "async fn"
    expected_reliability: 0.9

verification:
  command: "cargo test"
  timeout_ms: 30000
  required_success: true
```

```bash
# Apply patch plan with verification
spatch --plan patch-plan.yaml --verify "cargo test" --strict

# Inline patching for quick fixes
spatch --patch "replace:old_function_name:new_function_name" --dry-run

# Check idempotence
spatch --plan patch-plan.yaml --idempotent --verify "cargo check"
```

### Output Example
```json
{"type": "patch_result", "patch_id": "rename_endpoint", "success": true, "reliability": 0.95, "changes_made": 3}
{"type": "verification_result", "command": "cargo test", "success": true, "exit_code": 0, "duration_ms": 2341}
{"type": "summary", "total_patches": 1, "successful_patches": 1, "success_rate": 1.0, "verification_passed": true}
```

## 📊 Impact Analysis with `simpact`

### Analyze Change Impact
```bash
# Analyze impact of a function change
simpact --target "parse_config" --depth 3 --explain

# Find callers with evidence
simpact --target "lens://abc123/src/config.rs@def456#B10:20" \
        --threshold 0.5 --limit 15

# Transitive impact analysis  
simpact --target "Database::connect" --transitive --explain
```

### Output Example
```json
{"type": "analysis_meta", "target": "parse_config", "depth": 3, "impacts_found": 8}
{"type": "impact", "rank": 1, "ref": "lens://...", "score": 0.89, "impact_type": "direct", "confidence": 0.92}
{"type": "summary", "total_impacts": 8, "high_impact_count": 3, "avg_confidence": 0.87}
```

## 🕸️ Graph Queries with `sgraph`

### Dependency Analysis
```bash
# Find dependencies
sgraph --query deps --source "main" --depth 3 --output json

# Find reverse dependencies  
sgraph --query rdeps --source "config_parser" --scope src/ --output dot

# Find call relationships
sgraph --query calls --source "database_connect" --weighted

# Find paths between symbols
sgraph --query path --source "main" --target "error_handler" --output text
```

### DOT Output for Visualization
```bash
# Generate graph visualization
sgraph --query deps --source "main" --output dot > deps.dot
dot -Tpng deps.dot -o deps.png
```

## 🔄 Semantic Diff with `sdiffx`

### Advanced Diffing
```bash
# Detect moves and renames
sdiffx old_version/ new_version/ --detect-moves --similarity-threshold 0.8

# Ignore formatting changes
sdiffx file1.rs file2.rs --ignore-whitespace --output json

# Summary diff
sdiffx src/ ../backup/src/ --output summary
```

### Output Example
```json
{"changes": [{"change_type": "modify", "file_path": "src/main.rs", "line_start": 10, "line_end": 15}],
 "moves": [{"from_file": "old.rs", "to_file": "new.rs", "similarity": 0.95}],
 "summary": {"files_changed": 3, "lines_added": 15, "lines_deleted": 8, "moves_detected": 2}}
```

## 🔄 Refactoring with `srefactor`

### Safe Rename Operations
```bash
# Rename a function across the codebase
srefactor rename "old_function_name" --new-name "new_function_name" \
          --verify "cargo check"

# Extract method (placeholder - full implementation would be more complex)
srefactor extract "complex_function" --new-name "extracted_helper"

# Dry run to preview changes
srefactor rename "ConfigManager" --new-name "SettingsManager" --dry-run
```

## 📚 Documentation with `sdoc`

### Assemble Documentation
```bash
# Get comprehensive docs for a symbol
sdoc "parse_json" --include-examples --include-tests --max-tokens 1500

# High-quality examples only
sdoc "DatabaseConnection::new" --min-quality 0.8 --include-examples

# Compact documentation
sdoc "Config" --max-tokens 500 --include-tests
```

### Output Example
```json
{"symbol": "parse_json", "description": "Parses JSON string into Config struct",
 "examples": [{"title": "Basic usage", "code": "let config = parse_json(json_str)?;", "quality_score": 0.9}],
 "size_tokens": 342, "citations": ["lens://abc123/src/config.rs@def456#B1:20"]}
```

## ❓ Q&A with `sqa`

### Question Answering
```bash
# Answer questions with citations
sqa "What does the parse_config function return?" \
    --ref "lens://abc123/src/config.rs@def456#B1:50" \
    --strict

# Multiple context sources with agreement checking
sqa "How is error handling implemented?" \
    --context-file docs_refs.txt \
    --require-agreement --min-confidence 0.8
```

### Output Example
```json
{"question": "What does parse_config return?", "answer": "Returns a Result<Config, ParseError>",
 "confidence": 0.92, "citations": [{"ref": "lens://...", "supporting_text": "-> Result<Config, ParseError>"}],
 "agreement_score": 0.89, "strict_mode": true}
```

## 🏥 Health Monitoring with `shealth`

### System Health Checks
```bash
# Check overall system health
shealth status --component all --detailed

# Monitor continuously  
shealth monitor --interval 30 --failure-threshold 3 --auto-downgrade

# Enforce budget policies
shealth enforce --enforce-budgets --strict

# Component-specific checks
shealth check --component spi --detailed
```

### Output Example
```json
{"status": "healthy", "timestamp": 1693823400, 
 "components": [{"name": "lens_spi", "status": "healthy", "response_time_ms": 45}],
 "metrics": {"memory_usage_mb": 128, "cpu_usage_percent": 15.2},
 "alerts": [], "recommendations": []}
```

## 🔄 Chaining Operations

### Complex Workflows
```bash
# Search -> Context -> Q&A pipeline
refs=$(sripgrep "error handling" --format json | jq -r '.ref // empty')
context=$(scontext --ref "$refs" --token-budget 4000)
sqa "How should errors be handled?" --context-file <(echo "$context")

# Impact analysis -> Targeted testing
simpact --target "critical_function" --explain | \
  jq -r '.ref // empty' | \
  xargs -I {} echo "Test impact on: {}"

# Health check -> Conditional operation
if shealth status --component spi --quiet; then
  echo "SPI healthy, proceeding with search"
  sripgrep "main function" --token-budget 10000
else  
  echo "SPI unhealthy, aborting"
  exit 1
fi
```

## 📈 Performance Examples

### Budget-Conscious Operations
```bash
# Strict resource limits
sripgrep "function" --budget-ms 100 --budget-mb 64 --strict

# Monitor resource usage
shealth monitor --enforce-budgets &
HEALTH_PID=$!

# Run operations with monitoring
scontext --ref "lens://..." --token-budget 8192

# Stop monitoring
kill $HEALTH_PID
```

### Batch Processing
```bash
# Process multiple files efficiently  
find src/ -name "*.rs" | while read file; do
  echo "Processing $file"
  sripgrep "TODO" --file-filter "$file" --quiet
done

# Parallel impact analysis
parallel -j4 simpact --target {} --threshold 0.5 ::: \
  "function_a" "function_b" "function_c" "function_d"
```

These examples demonstrate the power and flexibility of the Lens Agent CLI Suite for automated code analysis and transformation workflows.