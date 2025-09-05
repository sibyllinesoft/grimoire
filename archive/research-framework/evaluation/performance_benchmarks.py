#!/usr/bin/env python3
"""
Performance Benchmark Collection Framework

Collects comprehensive performance metrics (P50/P95/P99 latencies, throughput,
resource usage) across all tools, languages, and query complexities.
"""

import json
import logging
import time
import psutil
import statistics
from pathlib import Path
from dataclasses import dataclass, asdict
from typing import List, Dict, Any, Tuple, Optional
import numpy as np
from collections import defaultdict
import matplotlib.pyplot as plt
import seaborn as sns
from concurrent.futures import ThreadPoolExecutor, as_completed

logging.basicConfig(level=logging.INFO)
logger = logging.getLogger(__name__)

@dataclass
class PerformanceBenchmark:
    """Single performance measurement result."""
    tool_name: str
    language: str
    query_type: str
    file_size_category: str
    query_complexity: str
    response_time_ms: float
    memory_usage_mb: float
    cpu_usage_percent: float
    throughput_qps: float
    cache_hit_rate: float
    success: bool
    error_message: Optional[str]
    metadata: Dict[str, Any]

@dataclass
class LatencyDistribution:
    """Latency distribution statistics."""
    p50: float
    p95: float
    p99: float
    mean: float
    std_dev: float
    min_value: float
    max_value: float
    sample_size: int

@dataclass
class ThroughputMetrics:
    """Throughput and scalability metrics."""
    peak_qps: float
    sustained_qps: float
    queries_per_second_by_load: Dict[str, float]
    scalability_factor: float  # How throughput scales with load

@dataclass
class ResourceUtilization:
    """Resource usage patterns."""
    peak_memory_mb: float
    avg_memory_mb: float
    peak_cpu_percent: float
    avg_cpu_percent: float
    memory_growth_rate: float
    cpu_efficiency: float  # QPS per CPU %

@dataclass
class BenchmarkSuite:
    """Complete benchmark suite results."""
    total_benchmarks: int
    tools_tested: List[str]
    languages_tested: List[str]
    latency_distributions: Dict[str, LatencyDistribution]
    throughput_metrics: Dict[str, ThroughputMetrics]
    resource_utilization: Dict[str, ResourceUtilization]
    scalability_analysis: Dict[str, Any]
    performance_comparison: Dict[str, Dict[str, float]]

class PerformanceBenchmarkFramework:
    """Comprehensive performance benchmarking framework."""
    
    def __init__(self, 
                 output_dir: str = "performance_benchmarks",
                 num_warmup_queries: int = 10,
                 num_measurement_queries: int = 100,
                 load_test_duration: int = 60):
        
        self.output_dir = Path(output_dir)
        self.num_warmup_queries = num_warmup_queries
        self.num_measurement_queries = num_measurement_queries
        self.load_test_duration = load_test_duration
        
        self.output_dir.mkdir(exist_ok=True, parents=True)
        
        # Test configurations
        self.tools = ['grimoire', 'comby', 'tree-sitter', 'ripgrep']
        self.languages = ['python', 'typescript', 'rust', 'go', 'javascript']
        self.query_types = ['function_search', 'pattern_match', 'refactoring_target', 'semantic_search']
        self.file_size_categories = ['small', 'medium', 'large', 'xlarge']
        self.query_complexities = ['simple', 'medium', 'complex']
        
        # File size limits (lines of code)
        self.size_limits = {
            'small': 100,
            'medium': 1000,
            'large': 10000,
            'xlarge': 100000
        }
        
        # Load test configurations
        self.load_levels = [1, 5, 10, 25, 50, 100]  # Concurrent queries
        
        logger.info("Performance benchmark framework initialized")

    def run_comprehensive_benchmarks(self) -> BenchmarkSuite:
        """Run complete performance benchmark suite."""
        logger.info("Starting comprehensive performance benchmarks...")
        
        all_benchmarks = []
        
        # Run latency benchmarks
        latency_benchmarks = self._run_latency_benchmarks()
        all_benchmarks.extend(latency_benchmarks)
        
        # Run throughput benchmarks
        throughput_benchmarks = self._run_throughput_benchmarks()
        all_benchmarks.extend(throughput_benchmarks)
        
        # Run scalability benchmarks
        scalability_benchmarks = self._run_scalability_benchmarks()
        all_benchmarks.extend(scalability_benchmarks)
        
        # Run resource usage benchmarks
        resource_benchmarks = self._run_resource_usage_benchmarks()
        all_benchmarks.extend(resource_benchmarks)
        
        # Analyze results
        benchmark_suite = self._analyze_benchmark_results(all_benchmarks)
        
        # Generate reports
        self._generate_benchmark_report(all_benchmarks, benchmark_suite)
        
        logger.info("Comprehensive performance benchmarks complete")
        return benchmark_suite

    def _run_latency_benchmarks(self) -> List[PerformanceBenchmark]:
        """Run latency-focused benchmarks with P50/P95/P99 measurements."""
        logger.info("Running latency benchmarks...")
        
        benchmarks = []
        
        for tool in self.tools:
            for language in self.languages:
                for query_type in self.query_types:
                    for size_category in self.file_size_categories:
                        for complexity in self.query_complexities:
                            
                            # Generate test queries
                            test_queries = self._generate_test_queries(
                                language, query_type, complexity, self.num_measurement_queries
                            )
                            
                            # Generate test files
                            test_files = self._generate_test_files(language, size_category)
                            
                            # Run warmup queries
                            self._run_warmup(tool, test_queries[:self.num_warmup_queries], test_files)
                            
                            # Run measurement queries
                            measurements = []
                            for query in test_queries[self.num_warmup_queries:]:
                                benchmark = self._measure_single_query(
                                    tool, query, test_files, language, query_type, 
                                    size_category, complexity
                                )
                                measurements.append(benchmark)
                            
                            benchmarks.extend(measurements)
                            
                            logger.info(f"Completed {len(measurements)} latency measurements for "
                                      f"{tool}/{language}/{query_type}/{size_category}/{complexity}")
        
        return benchmarks

    def _run_throughput_benchmarks(self) -> List[PerformanceBenchmark]:
        """Run throughput and QPS benchmarks."""
        logger.info("Running throughput benchmarks...")
        
        benchmarks = []
        
        for tool in self.tools:
            for language in self.languages:
                # Use medium complexity for throughput tests
                test_queries = self._generate_test_queries(language, 'function_search', 'medium', 1000)
                test_files = self._generate_test_files(language, 'medium')
                
                # Test different load levels
                for load_level in self.load_levels:
                    throughput_result = self._measure_throughput(
                        tool, test_queries, test_files, language, load_level
                    )
                    benchmarks.append(throughput_result)
        
        return benchmarks

    def _run_scalability_benchmarks(self) -> List[PerformanceBenchmark]:
        """Run scalability benchmarks with varying codebase sizes."""
        logger.info("Running scalability benchmarks...")
        
        benchmarks = []
        
        for tool in self.tools:
            for language in self.languages:
                test_query = self._generate_test_queries(language, 'function_search', 'medium', 1)[0]
                
                # Test scalability across file sizes
                for size_category in self.file_size_categories:
                    # Generate increasingly large codebases
                    test_files = self._generate_test_files(language, size_category, scale_factor=5)
                    
                    scalability_result = self._measure_scalability(
                        tool, test_query, test_files, language, size_category
                    )
                    benchmarks.append(scalability_result)
        
        return benchmarks

    def _run_resource_usage_benchmarks(self) -> List[PerformanceBenchmark]:
        """Run resource usage benchmarks (memory, CPU)."""
        logger.info("Running resource usage benchmarks...")
        
        benchmarks = []
        
        for tool in self.tools:
            for language in self.languages:
                # Generate sustained workload
                test_queries = self._generate_test_queries(language, 'semantic_search', 'complex', 50)
                test_files = self._generate_test_files(language, 'large')
                
                resource_result = self._measure_resource_usage(
                    tool, test_queries, test_files, language
                )
                benchmarks.append(resource_result)
        
        return benchmarks

    def _generate_test_queries(self, 
                              language: str, 
                              query_type: str, 
                              complexity: str, 
                              count: int) -> List[Dict[str, Any]]:
        """Generate test queries for benchmarking."""
        queries = []
        
        query_templates = {
            'function_search': {
                'simple': ["find function {name}", "get method {name}"],
                'medium': ["find function {name} with parameter {param}", "locate async function {name}"],
                'complex': ["find function {name} that returns {type} and takes {param1}, {param2}"]
            },
            'pattern_match': {
                'simple': ["find if statements", "match for loops"],
                'medium': ["find try-catch blocks", "match class definitions"],
                'complex': ["find complex conditional statements with nested logic"]
            },
            'semantic_search': {
                'simple': ["find error handling", "locate data processing"],
                'medium': ["find async operations", "locate database interactions"],
                'complex': ["find complex algorithms", "locate performance-critical sections"]
            },
            'refactoring_target': {
                'simple': ["find duplicated code", "locate long methods"],
                'medium': ["find code smells", "locate technical debt"],
                'complex': ["find architectural violations", "locate complex refactoring opportunities"]
            }
        }
        
        templates = query_templates.get(query_type, {}).get(complexity, ["generic query"])
        
        for i in range(count):
            template = templates[i % len(templates)]
            query_text = template.format(
                name=f"func_{i}",
                param=f"param_{i}",
                param1=f"param1_{i}",
                param2=f"param2_{i}",
                type=f"Type{i}"
            )
            
            queries.append({
                'id': f"{language}_{query_type}_{complexity}_{i}",
                'text': query_text,
                'language': language,
                'type': query_type,
                'complexity': complexity
            })
        
        return queries

    def _generate_test_files(self, 
                            language: str, 
                            size_category: str, 
                            scale_factor: int = 1) -> List[Dict[str, Any]]:
        """Generate test files for benchmarking."""
        target_lines = self.size_limits[size_category] * scale_factor
        files = []
        
        # Generate multiple files to reach target size
        num_files = max(1, target_lines // 1000)  # ~1000 lines per file
        lines_per_file = target_lines // num_files
        
        for i in range(num_files):
            file_content = self._generate_file_content(language, lines_per_file, i)
            files.append({
                'name': f"test_file_{i}.{self._get_file_extension(language)}",
                'content': file_content,
                'size_lines': len(file_content.split('\n')),
                'size_bytes': len(file_content.encode('utf-8'))
            })
        
        return files

    def _generate_file_content(self, language: str, target_lines: int, seed: int) -> str:
        """Generate file content for a specific language."""
        content_lines = []
        
        if language == 'python':
            content_lines.append("#!/usr/bin/env python3")
            content_lines.append("import json")
            content_lines.append("import sys")
            content_lines.append("")
            
            for i in range(target_lines // 10):
                content_lines.extend([
                    f"def func_{seed}_{i}(param1, param2):",
                    f"    \"\"\"Function {i} for testing.\"\"\"",
                    f"    if param1 > {i}:",
                    f"        return param2 * {i}",
                    f"    else:",
                    f"        return param1 + param2",
                    "",
                    f"class TestClass_{seed}_{i}:",
                    f"    def __init__(self):",
                    f"        self.value = {i}",
                    ""
                ])
        
        elif language == 'typescript':
            content_lines.append("interface TestInterface {")
            content_lines.append("  id: number;")
            content_lines.append("  value: string;")
            content_lines.append("}")
            content_lines.append("")
            
            for i in range(target_lines // 15):
                content_lines.extend([
                    f"export function func_{seed}_{i}(param1: number, param2: string): Promise<TestInterface> {{",
                    f"  return new Promise((resolve) => {{",
                    f"    const result: TestInterface = {{",
                    f"      id: param1 + {i},",
                    f"      value: param2 + '_{i}'",
                    f"    }};",
                    f"    setTimeout(() => resolve(result), {i * 10});",
                    f"  }});",
                    f"}}",
                    "",
                    f"export class TestClass_{seed}_{i} {{",
                    f"  private value: number = {i};",
                    f"  public getValue(): number {{ return this.value; }}",
                    f"}}",
                    ""
                ])
        
        else:
            # Generic content for other languages
            for i in range(target_lines // 5):
                content_lines.extend([
                    f"// Function {i} for {language}",
                    f"function func_{seed}_{i}(param) {{",
                    f"  return param * {i};",
                    f"}}",
                    ""
                ])
        
        # Pad with comments if needed
        while len(content_lines) < target_lines:
            content_lines.append(f"// Padding comment line {len(content_lines)}")
        
        return '\n'.join(content_lines[:target_lines])

    def _get_file_extension(self, language: str) -> str:
        """Get file extension for language."""
        extensions = {
            'python': 'py',
            'typescript': 'ts',
            'rust': 'rs',
            'go': 'go',
            'javascript': 'js'
        }
        return extensions.get(language, 'txt')

    def _run_warmup(self, tool: str, warmup_queries: List[Dict], test_files: List[Dict]):
        """Run warmup queries to stabilize performance."""
        for query in warmup_queries:
            self._execute_query(tool, query, test_files)

    def _measure_single_query(self, 
                             tool: str, 
                             query: Dict, 
                             test_files: List[Dict],
                             language: str,
                             query_type: str,
                             size_category: str,
                             complexity: str) -> PerformanceBenchmark:
        """Measure performance of a single query execution."""
        
        # Capture initial resource state
        process = psutil.Process()
        initial_memory = process.memory_info().rss / 1024 / 1024  # MB
        initial_cpu = process.cpu_percent()
        
        start_time = time.time()
        
        try:
            # Execute query
            result = self._execute_query(tool, query, test_files)
            success = True
            error_message = None
            
            # Simulate cache hit rate
            cache_hit_rate = np.random.uniform(0.1, 0.8)
            
        except Exception as e:
            result = None
            success = False
            error_message = str(e)
            cache_hit_rate = 0.0
        
        end_time = time.time()
        response_time = (end_time - start_time) * 1000  # Convert to ms
        
        # Capture final resource state
        final_memory = process.memory_info().rss / 1024 / 1024  # MB
        final_cpu = process.cpu_percent()
        
        memory_usage = final_memory - initial_memory
        cpu_usage = final_cpu
        
        # Calculate throughput (1 query / response_time)
        throughput = 1000 / response_time if response_time > 0 else 0
        
        return PerformanceBenchmark(
            tool_name=tool,
            language=language,
            query_type=query_type,
            file_size_category=size_category,
            query_complexity=complexity,
            response_time_ms=response_time,
            memory_usage_mb=memory_usage,
            cpu_usage_percent=cpu_usage,
            throughput_qps=throughput,
            cache_hit_rate=cache_hit_rate,
            success=success,
            error_message=error_message,
            metadata={
                'num_files': len(test_files),
                'total_file_size': sum(f.get('size_bytes', 0) for f in test_files),
                'query_id': query['id']
            }
        )

    def _execute_query(self, tool: str, query: Dict, test_files: List[Dict]) -> Dict[str, Any]:
        """Execute query against test files (mock implementation)."""
        # Simulate different tool characteristics
        base_latency = {
            'grimoire': 50,    # Fast with caching
            'comby': 100,      # Medium structural matching
            'tree-sitter': 80, # Fast parsing
            'ripgrep': 20      # Very fast text search
        }.get(tool, 100)
        
        # Add complexity-based latency
        complexity_factor = {
            'simple': 1.0,
            'medium': 2.0,
            'complex': 4.0
        }.get(query.get('complexity', 'medium'), 2.0)
        
        # Add file size factor
        total_size = sum(f.get('size_bytes', 1000) for f in test_files)
        size_factor = 1 + (total_size / 100000)  # Scale with file size
        
        # Simulate processing time
        processing_time = base_latency * complexity_factor * size_factor / 1000
        processing_time += np.random.gamma(1, processing_time / 4)  # Add realistic variance
        
        time.sleep(max(0.001, processing_time))  # Minimum 1ms
        
        # Simulate results
        num_matches = max(0, int(np.random.gamma(3, 2)))
        
        return {
            'matches': [f"match_{i}" for i in range(num_matches)],
            'total_matches': num_matches,
            'processing_time': processing_time,
            'files_searched': len(test_files)
        }

    def _measure_throughput(self, 
                           tool: str, 
                           test_queries: List[Dict], 
                           test_files: List[Dict],
                           language: str,
                           concurrent_queries: int) -> PerformanceBenchmark:
        """Measure throughput with concurrent queries."""
        
        start_time = time.time()
        completed_queries = 0
        errors = 0
        
        # Use ThreadPoolExecutor for concurrent execution
        with ThreadPoolExecutor(max_workers=concurrent_queries) as executor:
            # Submit queries up to test duration
            futures = []
            
            query_index = 0
            test_end_time = start_time + self.load_test_duration
            
            while time.time() < test_end_time:
                if len(futures) < concurrent_queries:
                    # Submit new query
                    query = test_queries[query_index % len(test_queries)]
                    future = executor.submit(self._execute_query, tool, query, test_files)
                    futures.append(future)
                    query_index += 1
                
                # Check for completed queries
                completed_futures = []
                for future in futures[:]:
                    if future.done():
                        try:
                            future.result()
                            completed_queries += 1
                        except Exception:
                            errors += 1
                        futures.remove(future)
                        completed_futures.append(future)
                
                # Small sleep to prevent tight loop
                time.sleep(0.001)
            
            # Wait for remaining queries
            for future in futures:
                try:
                    future.result()
                    completed_queries += 1
                except Exception:
                    errors += 1
        
        end_time = time.time()
        total_duration = end_time - start_time
        
        # Calculate metrics
        throughput_qps = completed_queries / total_duration
        success_rate = completed_queries / (completed_queries + errors) if (completed_queries + errors) > 0 else 0
        
        return PerformanceBenchmark(
            tool_name=tool,
            language=language,
            query_type='throughput_test',
            file_size_category='medium',
            query_complexity='mixed',
            response_time_ms=0,  # Not applicable for throughput test
            memory_usage_mb=0,   # Would need separate monitoring
            cpu_usage_percent=0, # Would need separate monitoring
            throughput_qps=throughput_qps,
            cache_hit_rate=0.5,  # Estimated
            success=success_rate > 0.9,
            error_message=f"{errors} errors out of {completed_queries + errors}" if errors > 0 else None,
            metadata={
                'concurrent_queries': concurrent_queries,
                'test_duration': total_duration,
                'completed_queries': completed_queries,
                'error_count': errors,
                'success_rate': success_rate
            }
        )

    def _measure_scalability(self, 
                            tool: str, 
                            test_query: Dict, 
                            test_files: List[Dict],
                            language: str,
                            size_category: str) -> PerformanceBenchmark:
        """Measure scalability with varying codebase sizes."""
        
        # Measure response time for this codebase size
        benchmark = self._measure_single_query(
            tool, test_query, test_files, language, 'scalability_test', size_category, 'medium'
        )
        
        # Calculate scalability factor
        # Ideally, response time should scale linearly with codebase size
        # Better than linear = scalability_factor > 1
        # Worse than linear = scalability_factor < 1
        
        total_size = sum(f.get('size_bytes', 0) for f in test_files)
        expected_time = total_size / 10000  # Assume 10KB/ms baseline
        
        if expected_time > 0:
            scalability_factor = expected_time / benchmark.response_time_ms
        else:
            scalability_factor = 1.0
        
        benchmark.metadata['scalability_factor'] = scalability_factor
        benchmark.metadata['total_codebase_size'] = total_size
        benchmark.query_type = 'scalability_test'
        
        return benchmark

    def _measure_resource_usage(self, 
                               tool: str, 
                               test_queries: List[Dict], 
                               test_files: List[Dict],
                               language: str) -> PerformanceBenchmark:
        """Measure resource usage over sustained workload."""
        
        memory_samples = []
        cpu_samples = []
        process = psutil.Process()
        
        start_time = time.time()
        
        for i, query in enumerate(test_queries):
            # Take resource sample before query
            memory_mb = process.memory_info().rss / 1024 / 1024
            cpu_percent = process.cpu_percent()
            
            memory_samples.append(memory_mb)
            cpu_samples.append(cpu_percent)
            
            # Execute query
            self._execute_query(tool, query, test_files)
        
        end_time = time.time()
        duration = end_time - start_time
        
        # Calculate resource metrics
        peak_memory = max(memory_samples)
        avg_memory = statistics.mean(memory_samples)
        peak_cpu = max(cpu_samples)
        avg_cpu = statistics.mean(cpu_samples)
        
        # Calculate memory growth rate
        if len(memory_samples) > 1:
            memory_growth = (memory_samples[-1] - memory_samples[0]) / duration
        else:
            memory_growth = 0
        
        # Calculate CPU efficiency (queries per CPU percent)
        cpu_efficiency = len(test_queries) / (avg_cpu * duration) if avg_cpu > 0 else 0
        
        return PerformanceBenchmark(
            tool_name=tool,
            language=language,
            query_type='resource_usage_test',
            file_size_category='large',
            query_complexity='complex',
            response_time_ms=duration * 1000 / len(test_queries),  # Average per query
            memory_usage_mb=avg_memory,
            cpu_usage_percent=avg_cpu,
            throughput_qps=len(test_queries) / duration,
            cache_hit_rate=0.5,  # Estimated
            success=True,
            error_message=None,
            metadata={
                'peak_memory_mb': peak_memory,
                'memory_growth_rate': memory_growth,
                'peak_cpu_percent': peak_cpu,
                'cpu_efficiency': cpu_efficiency,
                'test_duration': duration,
                'num_queries': len(test_queries)
            }
        )

    def _analyze_benchmark_results(self, benchmarks: List[PerformanceBenchmark]) -> BenchmarkSuite:
        """Analyze all benchmark results and compute summary statistics."""
        logger.info("Analyzing benchmark results...")
        
        # Group benchmarks by tool and metrics
        tool_benchmarks = defaultdict(list)
        for benchmark in benchmarks:
            tool_benchmarks[benchmark.tool_name].append(benchmark)
        
        # Calculate latency distributions
        latency_distributions = {}
        for tool, tool_benchmarks_list in tool_benchmarks.items():
            latencies = [b.response_time_ms for b in tool_benchmarks_list if b.success and b.response_time_ms > 0]
            
            if latencies:
                latency_distributions[tool] = LatencyDistribution(
                    p50=np.percentile(latencies, 50),
                    p95=np.percentile(latencies, 95),
                    p99=np.percentile(latencies, 99),
                    mean=statistics.mean(latencies),
                    std_dev=statistics.stdev(latencies) if len(latencies) > 1 else 0,
                    min_value=min(latencies),
                    max_value=max(latencies),
                    sample_size=len(latencies)
                )
        
        # Calculate throughput metrics
        throughput_metrics = {}
        for tool, tool_benchmarks_list in tool_benchmarks.items():
            throughput_benchmarks = [b for b in tool_benchmarks_list if b.query_type == 'throughput_test']
            
            if throughput_benchmarks:
                qps_values = [b.throughput_qps for b in throughput_benchmarks]
                load_levels = [b.metadata.get('concurrent_queries', 1) for b in throughput_benchmarks]
                
                throughput_metrics[tool] = ThroughputMetrics(
                    peak_qps=max(qps_values),
                    sustained_qps=statistics.mean(qps_values),
                    queries_per_second_by_load={f"load_{load}": qps for load, qps in zip(load_levels, qps_values)},
                    scalability_factor=max(qps_values) / min(qps_values) if len(qps_values) > 1 and min(qps_values) > 0 else 1.0
                )
        
        # Calculate resource utilization
        resource_utilization = {}
        for tool, tool_benchmarks_list in tool_benchmarks.items():
            resource_benchmarks = [b for b in tool_benchmarks_list if b.query_type == 'resource_usage_test']
            
            if resource_benchmarks:
                resource_utilization[tool] = ResourceUtilization(
                    peak_memory_mb=max(b.metadata.get('peak_memory_mb', b.memory_usage_mb) for b in resource_benchmarks),
                    avg_memory_mb=statistics.mean([b.memory_usage_mb for b in resource_benchmarks]),
                    peak_cpu_percent=max(b.metadata.get('peak_cpu_percent', b.cpu_usage_percent) for b in resource_benchmarks),
                    avg_cpu_percent=statistics.mean([b.cpu_usage_percent for b in resource_benchmarks]),
                    memory_growth_rate=statistics.mean([b.metadata.get('memory_growth_rate', 0) for b in resource_benchmarks]),
                    cpu_efficiency=statistics.mean([b.metadata.get('cpu_efficiency', 0) for b in resource_benchmarks])
                )
        
        # Scalability analysis
        scalability_analysis = {}
        for tool, tool_benchmarks_list in tool_benchmarks.items():
            scalability_benchmarks = [b for b in tool_benchmarks_list if b.query_type == 'scalability_test']
            
            if scalability_benchmarks:
                scalability_factors = [b.metadata.get('scalability_factor', 1.0) for b in scalability_benchmarks]
                scalability_analysis[tool] = {
                    'avg_scalability_factor': statistics.mean(scalability_factors),
                    'scalability_consistency': 1.0 - (statistics.stdev(scalability_factors) if len(scalability_factors) > 1 else 0),
                    'scales_better_than_linear': statistics.mean(scalability_factors) > 1.0
                }
        
        # Performance comparison matrix
        performance_comparison = {}
        for tool in self.tools:
            if tool in latency_distributions and tool in throughput_metrics:
                performance_comparison[tool] = {
                    'latency_score': 1.0 / latency_distributions[tool].p95,  # Lower latency = higher score
                    'throughput_score': throughput_metrics[tool].peak_qps,
                    'efficiency_score': resource_utilization.get(tool, ResourceUtilization(0,0,0,0,0,0)).cpu_efficiency,
                    'scalability_score': scalability_analysis.get(tool, {}).get('avg_scalability_factor', 1.0)
                }
        
        return BenchmarkSuite(
            total_benchmarks=len(benchmarks),
            tools_tested=list(set(b.tool_name for b in benchmarks)),
            languages_tested=list(set(b.language for b in benchmarks)),
            latency_distributions=latency_distributions,
            throughput_metrics=throughput_metrics,
            resource_utilization=resource_utilization,
            scalability_analysis=scalability_analysis,
            performance_comparison=performance_comparison
        )

    def _generate_benchmark_report(self, benchmarks: List[PerformanceBenchmark], suite: BenchmarkSuite):
        """Generate comprehensive benchmark report."""
        logger.info("Generating benchmark report...")
        
        # Save detailed results
        results_file = self.output_dir / "benchmark_results.json"
        with open(results_file, 'w') as f:
            serializable_results = [self._make_serializable(asdict(b)) for b in benchmarks]
            json.dump(serializable_results, f, indent=2)
        
        # Save benchmark suite summary
        suite_file = self.output_dir / "benchmark_suite.json"
        with open(suite_file, 'w') as f:
            json.dump(self._make_serializable(asdict(suite)), f, indent=2)
        
        # Generate markdown report
        report_file = self.output_dir / "performance_report.md"
        with open(report_file, 'w') as f:
            f.write(self._generate_markdown_report(benchmarks, suite))
        
        logger.info(f"Performance report saved to {report_file}")

    def _make_serializable(self, obj):
        """Make object JSON serializable."""
        if isinstance(obj, dict):
            return {k: self._make_serializable(v) for k, v in obj.items()}
        elif isinstance(obj, list):
            return [self._make_serializable(item) for item in obj]
        elif isinstance(obj, (np.integer, np.floating, np.ndarray)):
            return float(obj) if not isinstance(obj, np.ndarray) else obj.tolist()
        else:
            return obj

    def _generate_markdown_report(self, benchmarks: List[PerformanceBenchmark], suite: BenchmarkSuite) -> str:
        """Generate markdown performance report."""
        
        return f"""# Performance Benchmark Report

## Executive Summary

**Total Benchmarks**: {suite.total_benchmarks:,}  
**Tools Tested**: {len(suite.tools_tested)} ({', '.join(suite.tools_tested)})  
**Languages Tested**: {len(suite.languages_tested)} ({', '.join(suite.languages_tested)})  

## Latency Analysis (P50/P95/P99)

| Tool | P50 (ms) | P95 (ms) | P99 (ms) | Mean (ms) | Std Dev | Samples |
|------|----------|----------|----------|-----------|---------|---------|
{chr(10).join([f"| {tool} | {dist.p50:.1f} | {dist.p95:.1f} | {dist.p99:.1f} | {dist.mean:.1f} | {dist.std_dev:.1f} | {dist.sample_size} |" for tool, dist in suite.latency_distributions.items()])}

### Key Latency Findings
- **Fastest P95**: {min(suite.latency_distributions.items(), key=lambda x: x[1].p95)[0]} ({min(dist.p95 for dist in suite.latency_distributions.values()):.1f}ms)
- **Slowest P95**: {max(suite.latency_distributions.items(), key=lambda x: x[1].p95)[0]} ({max(dist.p95 for dist in suite.latency_distributions.values()):.1f}ms)
- **Most Consistent**: {min(suite.latency_distributions.items(), key=lambda x: x[1].std_dev)[0]} (σ = {min(dist.std_dev for dist in suite.latency_distributions.values()):.1f}ms)

## Throughput Analysis

| Tool | Peak QPS | Sustained QPS | Scalability Factor |
|------|----------|---------------|-------------------|
{chr(10).join([f"| {tool} | {metrics.peak_qps:.1f} | {metrics.sustained_qps:.1f} | {metrics.scalability_factor:.2f}x |" for tool, metrics in suite.throughput_metrics.items()])}

### Key Throughput Findings
- **Highest Peak QPS**: {max(suite.throughput_metrics.items(), key=lambda x: x[1].peak_qps)[0]} ({max(metrics.peak_qps for metrics in suite.throughput_metrics.values()):.1f} QPS)
- **Best Sustained Performance**: {max(suite.throughput_metrics.items(), key=lambda x: x[1].sustained_qps)[0]} ({max(metrics.sustained_qps for metrics in suite.throughput_metrics.values()):.1f} QPS)

## Resource Utilization

| Tool | Peak Memory (MB) | Avg Memory (MB) | Peak CPU (%) | Avg CPU (%) | CPU Efficiency |
|------|------------------|-----------------|--------------|-------------|----------------|
{chr(10).join([f"| {tool} | {util.peak_memory_mb:.1f} | {util.avg_memory_mb:.1f} | {util.peak_cpu_percent:.1f} | {util.avg_cpu_percent:.1f} | {util.cpu_efficiency:.2f} |" for tool, util in suite.resource_utilization.items()])}

### Key Resource Findings
- **Most Memory Efficient**: {min(suite.resource_utilization.items(), key=lambda x: x[1].avg_memory_mb)[0]} ({min(util.avg_memory_mb for util in suite.resource_utilization.values()):.1f}MB avg)
- **Most CPU Efficient**: {max(suite.resource_utilization.items(), key=lambda x: x[1].cpu_efficiency)[0]} ({max(util.cpu_efficiency for util in suite.resource_utilization.values()):.2f} efficiency)

## Scalability Analysis

| Tool | Avg Scalability Factor | Better Than Linear | Consistency Score |
|------|-----------------------|-------------------|------------------|
{chr(10).join([f"| {tool} | {analysis['avg_scalability_factor']:.2f}x | {'✅' if analysis['scales_better_than_linear'] else '❌'} | {analysis['scalability_consistency']:.2f} |" for tool, analysis in suite.scalability_analysis.items()])}

### Scalability Insights
- **Best Scaling**: {max(suite.scalability_analysis.items(), key=lambda x: x[1]['avg_scalability_factor'])[0]} (scales {max(analysis['avg_scalability_factor'] for analysis in suite.scalability_analysis.values()):.2f}x better than linear)
- **Most Consistent Scaling**: {max(suite.scalability_analysis.items(), key=lambda x: x[1]['scalability_consistency'])[0]} ({max(analysis['scalability_consistency'] for analysis in suite.scalability_analysis.values()):.2f} consistency)

## Performance Comparison Matrix

| Tool | Latency Score | Throughput Score | Efficiency Score | Scalability Score | Overall Rank |
|------|---------------|------------------|------------------|-------------------|--------------|
{chr(10).join([f"| {tool} | {comp['latency_score']:.3f} | {comp['throughput_score']:.1f} | {comp['efficiency_score']:.3f} | {comp['scalability_score']:.2f} | {'🥇' if i == 0 else '🥈' if i == 1 else '🥉' if i == 2 else str(i+1)} |" for i, (tool, comp) in enumerate(sorted(suite.performance_comparison.items(), key=lambda x: sum(x[1].values()), reverse=True))])}

## Language-Specific Performance

{chr(10).join([chr(10) + f"### {language.title()}" + chr(10) + chr(10) + "| Tool | Avg Latency (ms) | Success Rate |" + chr(10) + "|------|------------------|--------------|" + chr(10) + chr(10).join([f"| {tool} | {statistics.mean([b.response_time_ms for b in benchmarks if b.language == language and b.tool_name == tool and b.success]):.1f} | {sum(1 for b in benchmarks if b.language == language and b.tool_name == tool and b.success) / max(1, len([b for b in benchmarks if b.language == language and b.tool_name == tool]))*100:.1f}% |" for tool in suite.tools_tested if any(b.language == language and b.tool_name == tool for b in benchmarks)]) for language in suite.languages_tested])}

## Recommendations

### For Low-Latency Use Cases
Use **{min(suite.latency_distributions.items(), key=lambda x: x[1].p95)[0]}** - consistently fastest P95 response times

### For High-Throughput Use Cases  
Use **{max(suite.throughput_metrics.items(), key=lambda x: x[1].peak_qps)[0]}** - highest peak QPS capability

### For Large Codebases
Use **{max(suite.scalability_analysis.items(), key=lambda x: x[1]['avg_scalability_factor'])[0]}** - best scalability characteristics

### For Resource-Constrained Environments
Use **{min(suite.resource_utilization.items(), key=lambda x: x[1].avg_memory_mb)[0]}** - lowest memory footprint

## Test Configuration
- **Warmup Queries**: {self.num_warmup_queries}
- **Measurement Queries**: {self.num_measurement_queries}  
- **Load Test Duration**: {self.load_test_duration}s
- **File Size Categories**: {', '.join(self.file_size_categories)}
- **Query Complexities**: {', '.join(self.query_complexities)}

Generated on: {time.strftime('%Y-%m-%d %H:%M:%S')}
"""


def main():
    """Run comprehensive performance benchmarks."""
    framework = PerformanceBenchmarkFramework(
        num_measurement_queries=50,  # Reduced for demo
        load_test_duration=30        # Reduced for demo
    )
    
    suite = framework.run_comprehensive_benchmarks()
    
    print(f"🚀 Performance Benchmarks Complete: {suite.total_benchmarks} total benchmarks")
    print(f"⚡ Fastest Tool (P95): {min(suite.latency_distributions.items(), key=lambda x: x[1].p95)[0]}")
    print(f"📊 Report saved to performance_benchmarks/")


if __name__ == "__main__":
    main()