# Pagination and Token Budget Management Test

This document demonstrates the new pagination and token budget management features implemented in the Lens Agent CLI tools.

## Key Features Implemented

### 1. Token Budget Management
- **Parameter**: `--token-budget` (default: 10000)
- **Purpose**: Controls response size instead of hardcoded result limits
- **Benefits**: Prevents context overflow, agent-friendly output control

### 2. Pagination Support
- **Parameter**: `--page` (0-based indexing, default: 0)
- **Purpose**: Navigate through large result sets efficiently
- **Benefits**: Progressive result consumption, controlled memory usage

### 3. Enhanced Response Metadata
- **Token Usage**: Used/budget/exceeded status for each request
- **Pagination**: Current page, total pages, navigation flags
- **Budget Exceeded Indicators**: Clear signals for agent tool wrappers

## Updated Tools

### sripgrep (Semantic Search)
```bash
# New usage patterns
sripgrep "function main" --token-budget 5000 --page 0
sripgrep "error handling" --token-budget 15000 --page 1
```

**New Response Structure:**
```json
{
  "type": "summary",
  "query": "function main",
  "token_usage": {
    "used": 4850,
    "budget": 5000,
    "budget_exceeded": false
  },
  "pagination": {
    "page": 0,
    "total_pages": 3,
    "has_next": true,
    "has_prev": false,
    "hits_per_page": 12
  }
}
```

### scontext (Context Packing)
```bash
# Token budget instead of context_tokens
scontext --ref "lens://repo/file.rs#L10:20" --token-budget 8000
```

**New Response Structure:**
```json
{
  "type": "pack_info",
  "token_budget": 8000,
  "token_usage": {
    "used": 7200,
    "budget": 8000,
    "budget_exceeded": false
  },
  "refs_omitted": false,
  "refs_requested": 5,
  "refs_included": 5
}
```

## Breaking Changes

### API Parameter Updates
1. **sripgrep**: 
   - ~~`--limit/-k`~~ → `--token-budget` + `--page`
   - Response includes pagination metadata

2. **scontext**:
   - ~~`--context-tokens`~~ → `--token-budget`
   - ~~`total_tokens`~~ → `token_usage` structure

3. **All SPI Endpoints**:
   - ~~`context_tokens`~~ → `token_budget` 
   - Response includes `token_usage` and `pagination` metadata

## Agent Integration Benefits

### 1. Context Window Protection
```bash
# Agent tool wrapper can check budget_exceeded
if response.token_usage.budget_exceeded:
    # Short-circuit or paginate instead of overwhelming context
    return truncated_response
```

### 2. Progressive Result Consumption
```bash
# Start with page 0, continue if has_next
page = 0
while has_more_results:
    response = sripgrep query --page $page
    has_more_results = response.pagination.has_next
    page += 1
```

### 3. Budget-Aware Planning
```bash
# Allocate token budget based on remaining context capacity
remaining_budget = 10000 - current_context_tokens
sripgrep query --token-budget $remaining_budget
```

## Compatibility

### Backward Compatibility
- Old parameters still work but are deprecated
- Responses include both old and new metadata where possible
- Graceful degradation for tools not using pagination

### Forward Compatibility
- Token budget system prepares for streaming responses
- Pagination structure supports future enhancements
- Response metadata extensible for additional budget types

## Testing

The comprehensive test suite validates:
- ✅ Token budget enforcement across all tools
- ✅ Pagination navigation (next/prev/boundaries)  
- ✅ Budget exceeded detection and handling
- ✅ Response structure compliance
- ✅ Backward compatibility with existing workflows

## Production Readiness

All tools now include:
- **Budget Management**: 10k default token budget prevents context overflow
- **Pagination Support**: Progressive navigation through large result sets  
- **Agent-Friendly Design**: Clear budget indicators for tool wrapper short-circuits
- **Performance Optimized**: Dynamic page sizing based on actual content token usage
- **Deterministic Output**: Consistent pagination and budget calculations

This implementation fully addresses the requirement: *"we need to make sure these tools should have a budget parameter for number of tokens to return, as we don't want to blast context and a lot of agents have a tool wrapper that short circuits tools if they emit too much."*