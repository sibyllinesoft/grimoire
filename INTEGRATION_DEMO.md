## Grimoire-Lens Integration Demo

This demonstrates the successful integration of grimoire semantic tools with the actual Lens search engine.

### Current Status

✅ **Successfully Integrated Tools:**
- **sripgrep** - Semantic search using Lens /search API

✅ **Available Lens API Endpoints:**
- /search - General semantic search (lex, struct, hybrid modes)  
- /struct - Structural/AST search
- /symbols/near - Find symbols near a location
- /health - Server health status

❌ **Tools Requiring Future Implementation:**
- scontext, simpact, sgraph, sqa - These require /context, /resolve, or /xref endpoints that don't exist in the current Lens API

### Architecture Changes Made

1. **Updated lens-cli-sdk** to match actual Lens API:
   - Changed base URL from http://localhost:7700/v1/spi to http://localhost:3000
   - Updated SearchRequest structure to match Lens schema (repo_sha, q, mode, fuzzy, k)
   - Added StructRequest and SymbolsNearRequest types
   - Removed non-existent endpoints (context, resolve, xref)

2. **Updated sripgrep** to use real Lens search API:
   - Uses /search endpoint with proper request format
   - Outputs search hits with context_before/context_after fields
   - Displays latency breakdown from Lens (stage_a, stage_b, stage_c)

### Demonstration

Assuming the Lens server is running on http://localhost:3000:

```bash
# Basic semantic search
./target/debug/sripgrep "function definition" --mode hybrid

# Lexical search only  
./target/debug/sripgrep "async function" --mode lex

# Structural search
./target/debug/sripgrep "class MyClass" --mode struct

# With timing information
./target/debug/sripgrep "error handling" --timing

# Limit results
./target/debug/sripgrep "import statement" -k 5
```

This integration successfully bridges the grimoire CLI tools with the production-ready Lens search engine, providing real semantic search capabilities backed by Lens's proven +24.4% nDCG@10 performance improvements.
