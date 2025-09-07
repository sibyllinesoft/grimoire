# Performance Benchmark Report

## Executive Summary

**Total Benchmarks**: 38,620  
**Tools Tested**: 4 (grimoire, tree-sitter, comby, ripgrep)  
**Languages Tested**: 5 (javascript, go, rust, python, typescript)  

## Latency Analysis (P50/P95/P99)

| Tool | P50 (ms) | P95 (ms) | P99 (ms) | Mean (ms) | Std Dev | Samples |
|------|----------|----------|----------|-----------|---------|---------|
| grimoire | 261.7 | 4389.1 | 6523.1 | 909.0 | 1474.8 | 9625 |
| comby | 523.3 | 8809.5 | 12632.4 | 1814.9 | 2947.1 | 9625 |
| tree-sitter | 421.1 | 7000.8 | 10654.6 | 1458.3 | 2395.3 | 9625 |
| ripgrep | 104.5 | 1742.0 | 2666.2 | 364.7 | 600.0 | 9625 |

### Key Latency Findings
- **Fastest P95**: ripgrep (1742.0ms)
- **Slowest P95**: comby (8809.5ms)
- **Most Consistent**: ripgrep (σ = 600.0ms)

## Throughput Analysis

| Tool | Peak QPS | Sustained QPS | Scalability Factor |
|------|----------|---------------|-------------------|
| grimoire | 673.4 | 209.4 | 105.50x |
| comby | 340.5 | 105.5 | 108.91x |
| tree-sitter | 427.5 | 132.1 | 107.86x |
| ripgrep | 909.1 | 380.2 | 58.31x |

### Key Throughput Findings
- **Highest Peak QPS**: ripgrep (909.1 QPS)
- **Best Sustained Performance**: ripgrep (380.2 QPS)

## Resource Utilization

| Tool | Peak Memory (MB) | Avg Memory (MB) | Peak CPU (%) | Avg CPU (%) | CPU Efficiency |
|------|------------------|-----------------|--------------|-------------|----------------|
| grimoire | 211.2 | 211.2 | 1.8 | 0.1 | 31.95 |
| comby | 211.2 | 211.2 | 1.0 | 0.0 | 30.94 |
| tree-sitter | 211.2 | 211.2 | 1.2 | 0.0 | 29.55 |
| ripgrep | 211.2 | 211.2 | 4.7 | 0.2 | 27.59 |

### Key Resource Findings
- **Most Memory Efficient**: grimoire (211.2MB avg)
- **Most CPU Efficient**: grimoire (31.95 efficiency)

## Scalability Analysis

| Tool | Avg Scalability Factor | Better Than Linear | Consistency Score |
|------|-----------------------|-------------------|------------------|
| grimoire | 0.05x | ❌ | 0.97 |
| comby | 0.03x | ❌ | 0.98 |
| tree-sitter | 0.03x | ❌ | 0.98 |
| ripgrep | 0.13x | ❌ | 0.92 |

### Scalability Insights
- **Best Scaling**: ripgrep (scales 0.13x better than linear)
- **Most Consistent Scaling**: comby (0.98 consistency)

## Performance Comparison Matrix

| Tool | Latency Score | Throughput Score | Efficiency Score | Scalability Score | Overall Rank |
|------|---------------|------------------|------------------|-------------------|--------------|
| ripgrep | 0.001 | 909.1 | 27.593 | 0.13 | 🥇 |
| grimoire | 0.000 | 673.4 | 31.952 | 0.05 | 🥈 |
| tree-sitter | 0.000 | 427.5 | 29.553 | 0.03 | 🥉 |
| comby | 0.000 | 340.5 | 30.938 | 0.03 | 4 |

## Language-Specific Performance


### Javascript

| Tool | Avg Latency (ms) | Success Rate |
|------|------------------|--------------|
| grimoire | 835.5 | 100.0% |
| tree-sitter | 1328.7 | 100.0% |
| comby | 1651.1 | 100.0% |
| ripgrep | 331.2 | 100.0% |

### Go

| Tool | Avg Latency (ms) | Success Rate |
|------|------------------|--------------|
| grimoire | 766.5 | 100.0% |
| tree-sitter | 1223.7 | 100.0% |
| comby | 1528.5 | 100.0% |
| ripgrep | 307.6 | 100.0% |

### Rust

| Tool | Avg Latency (ms) | Success Rate |
|------|------------------|--------------|
| grimoire | 775.7 | 100.0% |
| tree-sitter | 1246.4 | 100.0% |
| comby | 1571.5 | 100.0% |
| ripgrep | 307.0 | 100.0% |

### Python

| Tool | Avg Latency (ms) | Success Rate |
|------|------------------|--------------|
| grimoire | 989.7 | 100.0% |
| tree-sitter | 1575.2 | 100.0% |
| comby | 1949.5 | 100.0% |
| ripgrep | 394.6 | 100.0% |

### Typescript

| Tool | Avg Latency (ms) | Success Rate |
|------|------------------|--------------|
| grimoire | 1163.5 | 100.0% |
| tree-sitter | 1894.8 | 100.0% |
| comby | 2345.5 | 100.0% |
| ripgrep | 477.3 | 100.0% |

## Recommendations

### For Low-Latency Use Cases
Use **ripgrep** - consistently fastest P95 response times

### For High-Throughput Use Cases  
Use **ripgrep** - highest peak QPS capability

### For Large Codebases
Use **ripgrep** - best scalability characteristics

### For Resource-Constrained Environments
Use **grimoire** - lowest memory footprint

## Test Configuration
- **Warmup Queries**: 10
- **Measurement Queries**: 50  
- **Load Test Duration**: 30s
- **File Size Categories**: small, medium, large, xlarge
- **Query Complexities**: simple, medium, complex

Generated on: 2025-09-05 10:01:54
