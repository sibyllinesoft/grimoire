# Architecture Overview

This document describes the technical architecture of the Lens Agent CLI Suite, covering design decisions, component interactions, and implementation details.

## 🏗️ System Architecture

### High-Level Design

```
┌─────────────────────────────────────────────────────────────────┐
│                    Lens Agent CLI Suite                        │
├─────────────────────────────────────────────────────────────────┤
│  sripgrep │ scontext │ spatch │ simpact │ sgraph │ ... │ shealth │
├─────────────────────────────────────────────────────────────────┤
│                    lens-cli-sdk (Shared Library)               │
│  ┌─────────────┬─────────────┬──────────────┬─────────────────┐  │
│  │ SPI Client  │ Budget Mgmt │ JSONL Output │ Reference Utils │  │
│  └─────────────┴─────────────┴──────────────┴─────────────────┘  │
├─────────────────────────────────────────────────────────────────┤
│                       Network Layer                            │
└─────────────────────────────────────────────────────────────────┘
                                │
                                ▼
                    ┌─────────────────────────┐
                    │      Lens SPI Service   │
                    │  http://localhost:7700  │
                    └─────────────────────────┘
```

## 📚 Core Components

### 1. lens-cli-sdk (Shared Library)

The foundation library providing common functionality across all tools.

#### Key Modules:

**Client (`client.rs`)**
- Async HTTP client for Lens SPI communication
- Request/response handling with structured error reporting
- Timeout and retry logic with budget awareness
- Health check and service discovery capabilities

**Budget (`budget.rs`)**
- Resource constraint enforcement (CPU, memory, wall-time)
- Real-time usage monitoring and limit checking
- Graceful degradation when approaching limits
- Cross-platform resource measurement

**Output (`output.rs`)**
- Deterministic JSONL formatting with sorted keys
- Multiple output formats (JSONL, JSON, text)
- Structured logging and error reporting
- Streaming output for large datasets

**References (`refs.rs`)**
- Lens URI parsing and validation (`lens://repo_sha/path@source_hash#B1:10`)
- Reference deduplication and merging
- AST path handling for structural references
- Reference sorting for deterministic output

**Types (`types.rs`)**
- Shared data structures for SPI communication
- Request/response type definitions
- Timing and metrics collection structures
- Error type hierarchy

### 2. CLI Tool Architecture Pattern

Each CLI tool follows a consistent architecture:

```rust
// 1. Argument Parsing & Validation
#[derive(Parser)]
struct Args {
    #[command(flatten)]
    common: CommonArgs,  // Shared options
    // Tool-specific options
}

// 2. Main Execution Flow  
async fn main() {
    let args = Args::parse();
    init_tracing(args.common.debug);
    
    match run_tool(args).await {
        Ok(()) => exit(SUCCESS),
        Err(e) => {
            error!("Tool failed: {}", e);
            exit(GENERAL_ERROR);
        }
    }
}

// 3. Core Logic with Budget Enforcement
async fn run_tool(args: Args) -> Result<()> {
    let budget = Budget::new(args.common.budget_ms, ...);
    let enforcer = BudgetEnforcer::new(budget);
    let client = LensClient::new(args.common.spi_url, ...);
    
    // Tool-specific processing
    let result = process_request(&client, &args).await?;
    
    // Budget checking
    enforcer.check_all()?;
    
    // Output generation
    let mut output = JsonlOutput::new(args.common.format);
    output.write_line(&result)?;
    
    Ok(())
}
```

## 🔧 Tool-Specific Architectures

### sripgrep (Semantic Search)
- **Pattern**: Query transformation and result ranking
- **Key Components**: Search request builder, result processor, timing tracker
- **SPI Integration**: `/search` endpoint with hybrid mode support
- **Special Features**: Deterministic tie-breaking, budget-aware result limiting

### scontext (Context Pack Builder)  
- **Pattern**: Reference resolution and content assembly
- **Key Components**: Reference validator, content deduplicator, token counter
- **SPI Integration**: `/resolve` and `/context` endpoints
- **Special Features**: Smart deduplication, token-bounded packing

### spatch (Structure-Aware Patching)
- **Pattern**: Multi-phase patch application with verification
- **Key Components**: AST parser, patch engine, verification gate
- **SPI Integration**: Reference resolution for patch targets
- **Special Features**: Drift handling, idempotence checking, verification hooks

### simpact (Impact Analysis)
- **Pattern**: Graph traversal with evidence collection
- **Key Components**: Impact analyzer, evidence collector, confidence scorer  
- **SPI Integration**: `/xref` endpoint for cross-reference analysis
- **Special Features**: Transitive impact detection, evidence-based ranking

### sgraph (Graph Queries)
- **Pattern**: Graph construction and traversal algorithms
- **Key Components**: Graph builder, path finder, output formatter
- **SPI Integration**: Cross-reference data for graph construction
- **Special Features**: DOT output, multiple query types, scope filtering

### shealth (Health Monitoring)
- **Pattern**: System monitoring with policy enforcement
- **Key Components**: Health checker, metric collector, policy enforcer
- **SPI Integration**: Health endpoint monitoring
- **Special Features**: Auto-degradation, budget enforcement, alerting

## 🔄 Data Flow Architecture

### Request Processing Flow

1. **Input Validation**
   - CLI argument parsing with Clap
   - Input sanitization and validation
   - Budget parameter setup

2. **Resource Management**
   - Budget enforcer initialization
   - Resource usage tracking start
   - Timeout configuration

3. **SPI Communication**  
   - HTTP client creation with retry logic
   - Request serialization (JSON)
   - Response deserialization with error handling

4. **Processing Pipeline**
   - Tool-specific business logic
   - Intermediate result processing  
   - Error handling and recovery

5. **Output Generation**
   - Result serialization to JSONL
   - Deterministic key ordering
   - Timing information collection

6. **Resource Cleanup**
   - Budget compliance verification
   - Resource usage reporting
   - Graceful shutdown

### Error Handling Strategy

```rust
// Error hierarchy with context preservation
#[derive(Error, Debug)]
pub enum LensError {
    #[error("HTTP request failed: {0}")]
    HttpError(#[from] reqwest::Error),
    
    #[error("Budget exceeded: {resource}")]  
    BudgetExceeded { resource: String },
    
    #[error("SPI server error: {status} - {message}")]
    ServerError { status: u16, message: String },
    
    #[error("Invalid reference: {ref}")]
    InvalidRef { r#ref: String },
}

// Error propagation with context
fn operation() -> Result<T, LensError> {
    expensive_operation()
        .map_err(|e| LensError::ProcessingFailed { 
            context: "during expensive operation",
            source: e.into() 
        })
}
```

## 📊 Performance Architecture

### Budget Enforcement System

**Resource Types:**
- **CPU Time**: Process CPU consumption tracking
- **Wall Time**: Real-world elapsed time limits  
- **Memory**: Heap allocation monitoring
- **Network**: Request count and bandwidth limits

**Enforcement Points:**
- Pre-operation: Budget availability check
- Mid-operation: Periodic compliance verification
- Post-operation: Final resource accounting
- Cross-operation: Cumulative usage tracking

### Caching Strategy

**LRU Caches:**
- SPI response caching with TTL
- Reference resolution caching
- Parsed AST structure caching
- Graph traversal result caching

**Cache Invalidation:**
- Time-based expiry (1 hour default)
- Source hash change detection
- Manual cache clearing via CLI flags
- Memory pressure-based eviction

## 🔒 Security Architecture

### Input Validation
- All external input validated at boundaries
- Lens reference format verification  
- File path sanitization and validation
- Command injection prevention in verification

### Resource Protection
- Hard limits on resource consumption
- Fail-fast on constraint violations
- Sandboxed execution for verification commands
- Network request rate limiting

### Data Safety
- Immutable reference handling
- Atomic file operations where possible
- Backup creation before destructive operations
- Verification gates before permanent changes

## 🧪 Testing Architecture

### Test Organization
```
tests/
├── unit/           # Individual component tests
├── integration/    # Tool interaction tests  
├── e2e/           # End-to-end workflow tests
├── performance/   # Load and stress tests
└── fixtures/      # Test data and mock responses
```

### Test Categories

**Unit Tests:**
- Pure function testing
- Mock-based component testing
- Error condition verification
- Edge case coverage

**Integration Tests:**
- SPI client communication testing
- Tool chain integration
- Cross-component data flow
- Resource constraint verification

**End-to-End Tests:**
- Complete workflow testing
- Real SPI backend integration  
- Performance benchmark validation
- Error recovery testing

## 🚀 Deployment Architecture

### Binary Distribution
- Single static binaries per tool
- No runtime dependencies beyond OS
- Cross-platform compilation support
- Minimal memory footprint

### Configuration Management
- Environment variable configuration
- CLI flag override capabilities
- Configuration file support (future)
- Runtime configuration validation

### Monitoring Integration  
- Structured logging with tracing
- Metrics collection and export
- Health check endpoints
- Performance telemetry

## 🔮 Future Architecture Considerations

### Scalability
- Horizontal scaling via tool parallelization
- Distributed SPI backend support
- Result streaming for large datasets
- Incremental processing capabilities

### Extensibility
- Plugin architecture for custom tools
- Language-specific AST parser plugins
- Custom verification gate implementations
- External integration hooks

### Observability
- Distributed tracing integration
- Real-time metrics dashboards  
- Automated performance regression detection
- Comprehensive audit logging

This architecture provides a solid foundation for agent-grade CLI tools while maintaining flexibility for future enhancements and optimizations.