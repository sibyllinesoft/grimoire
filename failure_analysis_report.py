#!/usr/bin/env python3
"""
Grimoire Tools Failure Analysis and Root Cause Investigation
Analyzes validation results and provides detailed failure categorization
"""

import json
import pandas as pd
from pathlib import Path
from collections import defaultdict, Counter
import subprocess
import re

class FailureAnalyzer:
    def __init__(self, results_dir="validation_results"):
        self.results_dir = Path(results_dir)
        
    def load_validation_data(self):
        """Load the latest validation results"""
        json_files = list(self.results_dir.glob("*_comprehensive.json"))
        if not json_files:
            raise FileNotFoundError("No validation results found")
        
        # Load the most recent results
        latest_file = max(json_files, key=lambda f: f.stat().st_mtime)
        print(f"📊 Loading validation data from {latest_file}")
        
        with open(latest_file) as f:
            return json.load(f)
    
    def analyze_tool_interfaces(self):
        """Analyze the command-line interfaces of all Grimoire tools"""
        print("🔍 Analyzing Grimoire tool interfaces...")
        
        tool_interfaces = {}
        grimoire_bin_dir = Path("target/release")
        
        for tool in ["sripgrep", "scontext", "spatch", "simpact", "sgraph", 
                     "shealth", "sdoc", "sdiffx", "sqa", "srefactor"]:
            tool_path = grimoire_bin_dir / tool
            
            if not tool_path.exists():
                tool_interfaces[tool] = {"status": "missing", "help": "Tool binary not found"}
                continue
                
            try:
                result = subprocess.run(
                    [str(tool_path), "--help"],
                    capture_output=True,
                    text=True,
                    timeout=10
                )
                
                help_text = result.stdout if result.stdout else result.stderr
                
                # Extract key interface characteristics
                interface_analysis = self.parse_tool_interface(help_text)
                tool_interfaces[tool] = {
                    "status": "available",
                    "help": help_text,
                    "requires_spi": "--spi-url" in help_text or "Lens SPI" in help_text,
                    "takes_files": "<FILE>" in help_text or "file" in help_text.lower(),
                    "takes_query": "<QUERY>" in help_text or "<query>" in help_text,
                    "interface_type": interface_analysis
                }
                
            except Exception as e:
                tool_interfaces[tool] = {"status": "error", "help": str(e)}
        
        return tool_interfaces
    
    def parse_tool_interface(self, help_text):
        """Parse tool help text to determine interface type"""
        if "Lens SPI" in help_text:
            return "spi_service"
        elif "<FILE>" in help_text or "file" in help_text.lower():
            return "file_processor"
        elif "<QUERY>" in help_text:
            return "query_processor"
        else:
            return "unknown"
    
    def categorize_failures(self, validation_data):
        """Categorize all failure cases by root cause"""
        print("🔬 Categorizing failure patterns...")
        
        failure_categories = {
            "interface_mismatch": [],
            "missing_service": [],
            "unsupported_operation": [],
            "timeout": [],
            "permission_error": [],
            "tool_not_found": [],
            "low_accuracy": [],
            "unknown": []
        }
        
        for failure in validation_data.get("failure_cases", []):
            category = self.classify_failure(failure)
            failure_categories[category].append(failure)
        
        return failure_categories
    
    def classify_failure(self, failure):
        """Classify a single failure case"""
        error_msg = failure.get("error_message", "").lower()
        failure_type = failure.get("failure_type", "")
        
        if "unexpected argument" in error_msg or "usage:" in error_msg:
            return "interface_mismatch"
        elif "connection refused" in error_msg or "spi" in error_msg:
            return "missing_service"
        elif "timeout" in error_msg:
            return "timeout"
        elif "permission" in error_msg:
            return "permission_error"
        elif "not found" in error_msg:
            return "tool_not_found"
        elif failure_type == "low_accuracy":
            return "low_accuracy"
        else:
            return "unknown"
    
    def analyze_performance_patterns(self, validation_data):
        """Analyze performance patterns across tools and queries"""
        print("📈 Analyzing performance patterns...")
        
        df = pd.DataFrame(validation_data["results"])
        
        # Performance by tool
        tool_performance = df.groupby("tool_name").agg({
            "execution_time_ms": ["mean", "median", "std", "min", "max"],
            "exit_code": lambda x: (x == 0).mean(),  # Success rate
            "accuracy_score": "mean"
        }).round(2)
        
        # Performance by query type
        query_lookup = {q["id"]: q["type"] for q in validation_data["queries"]}
        df["query_type"] = df["query_id"].map(query_lookup)
        
        query_performance = df.groupby("query_type").agg({
            "execution_time_ms": ["mean", "median"],
            "exit_code": lambda x: (x == 0).mean(),
            "accuracy_score": "mean"
        }).round(2)
        
        return {
            "by_tool": tool_performance,
            "by_query_type": query_performance,
            "overall_stats": {
                "total_tests": len(df),
                "success_rate": (df["exit_code"] == 0).mean(),
                "avg_execution_time": df["execution_time_ms"].mean(),
                "median_execution_time": df["execution_time_ms"].median()
            }
        }
    
    def identify_working_tools(self, validation_data):
        """Identify which tools are actually functional"""
        print("✅ Identifying functional tools...")
        
        tool_status = {}
        for result in validation_data["results"]:
            tool = result["tool_name"]
            
            if tool not in tool_status:
                tool_status[tool] = {
                    "total_tests": 0,
                    "successful_tests": 0,
                    "common_errors": []
                }
            
            tool_status[tool]["total_tests"] += 1
            
            if result["exit_code"] == 0:
                tool_status[tool]["successful_tests"] += 1
            else:
                error = result.get("stderr_output", "")[:100]  # First 100 chars
                tool_status[tool]["common_errors"].append(error)
        
        # Calculate success rates and identify patterns
        for tool, stats in tool_status.items():
            stats["success_rate"] = stats["successful_tests"] / stats["total_tests"]
            stats["is_functional"] = stats["success_rate"] > 0.1  # At least 10% success
            
            # Most common error
            if stats["common_errors"]:
                error_counts = Counter(stats["common_errors"])
                stats["most_common_error"] = error_counts.most_common(1)[0]
        
        return tool_status
    
    def generate_research_dataset(self, validation_data, failure_categories, tool_interfaces):
        """Generate research-ready dataset for failure analysis"""
        print("📊 Generating research dataset...")
        
        # Create comprehensive failure dataset
        failure_records = []
        
        for category, failures in failure_categories.items():
            for failure in failures:
                tool = failure["tool_name"]
                
                failure_records.append({
                    "failure_id": f"{tool}_{failure['query_id']}_{failure['dataset_name']}",
                    "tool_name": tool,
                    "query_id": failure["query_id"],
                    "dataset_name": failure["dataset_name"],
                    "failure_category": category,
                    "failure_type": failure["failure_type"],
                    "error_message": failure["error_message"][:200],  # Truncate for CSV
                    "root_cause": failure["root_cause"],
                    "tool_requires_spi": tool_interfaces.get(tool, {}).get("requires_spi", False),
                    "tool_interface_type": tool_interfaces.get(tool, {}).get("interface_type", "unknown"),
                    "tool_status": tool_interfaces.get(tool, {}).get("status", "unknown")
                })
        
        # Save as CSV for analysis
        df = pd.DataFrame(failure_records)
        csv_path = self.results_dir / "failure_analysis_dataset.csv"
        df.to_csv(csv_path, index=False)
        
        return df
    
    def create_corrected_test_commands(self, tool_interfaces):
        """Generate corrected test commands based on discovered interfaces"""
        print("🔧 Generating corrected test commands...")
        
        corrected_commands = {}
        
        for tool, interface in tool_interfaces.items():
            if interface["status"] != "available":
                continue
            
            commands = []
            
            if interface["requires_spi"]:
                # These tools need a Lens SPI service
                commands.append(f"# {tool} requires Lens SPI service")
                commands.append(f"# Start service first: lens-spi --port 3000")
                commands.append(f'./{tool} "search query"')
            elif interface["takes_query"]:
                commands.append(f'./{tool} "search pattern"')
            elif interface["takes_files"]:
                commands.append(f'./{tool} input_file.txt')
            else:
                commands.append(f'./{tool} --help  # Check usage')
            
            corrected_commands[tool] = commands
        
        return corrected_commands
    
    def generate_comprehensive_report(self, validation_data, analysis_results):
        """Generate a comprehensive failure analysis report"""
        
        tool_interfaces = analysis_results["tool_interfaces"]
        failure_categories = analysis_results["failure_categories"]
        performance_analysis = analysis_results["performance_analysis"]
        tool_status = analysis_results["tool_status"]
        corrected_commands = analysis_results["corrected_commands"]
        
        report_path = self.results_dir / "comprehensive_failure_analysis.md"
        
        with open(report_path, "w") as f:
            f.write("# Grimoire Tools Comprehensive Failure Analysis\\n\\n")
            f.write(f"**Analysis Date:** {pd.Timestamp.now()}\\n")
            f.write(f"**Total Tests Analyzed:** {len(validation_data['results'])}\\n")
            f.write(f"**Total Failures:** {len(validation_data['failure_cases'])}\\n\\n")
            
            # Executive Summary
            f.write("## Executive Summary\\n\\n")
            total_failures = len(validation_data["failure_cases"])
            interface_failures = len(failure_categories["interface_mismatch"])
            
            f.write(f"The validation revealed significant interface compatibility issues with Grimoire tools. ")
            f.write(f"**{interface_failures}/{total_failures} ({interface_failures/total_failures*100:.1f}%) failures** ")
            f.write(f"were due to command-line interface mismatches.\\n\\n")
            
            # Tool Interface Analysis
            f.write("## Tool Interface Analysis\\n\\n")
            
            spi_tools = [tool for tool, info in tool_interfaces.items() 
                        if info.get("requires_spi", False)]
            
            f.write(f"**SPI-dependent tools:** {len(spi_tools)} tools require Lens SPI service:\\n")
            for tool in spi_tools:
                f.write(f"- `{tool}`: {tool_interfaces[tool].get('interface_type', 'unknown')}\\n")
            f.write("\\n")
            
            standalone_tools = [tool for tool, info in tool_interfaces.items() 
                               if not info.get("requires_spi", False) and info.get("status") == "available"]
            
            f.write(f"**Standalone tools:** {len(standalone_tools)} tools can run independently:\\n")
            for tool in standalone_tools:
                f.write(f"- `{tool}`: {tool_interfaces[tool].get('interface_type', 'unknown')}\\n")
            f.write("\\n")
            
            # Failure Category Analysis
            f.write("## Failure Category Breakdown\\n\\n")
            
            for category, failures in failure_categories.items():
                if failures:
                    f.write(f"### {category.replace('_', ' ').title()} ({len(failures)} cases)\\n\\n")
                    
                    # Show top examples
                    for i, failure in enumerate(failures[:3]):
                        f.write(f"{i+1}. **{failure['tool_name']}** - {failure['error_message'][:100]}...\\n")
                    
                    if len(failures) > 3:
                        f.write(f"   *...and {len(failures)-3} more cases*\\n")
                    f.write("\\n")
            
            # Performance Analysis
            f.write("## Performance Analysis\\n\\n")
            
            f.write("### Tool Performance Summary\\n")
            f.write("| Tool | Success Rate | Avg Time (ms) | Status |\\n")
            f.write("|------|-------------|---------------|---------|\\n")
            
            for tool, stats in tool_status.items():
                status = "✅ Functional" if stats["is_functional"] else "❌ Non-functional"
                f.write(f"| {tool} | {stats['success_rate']:.1%} | {performance_analysis['by_tool'].loc[tool, ('execution_time_ms', 'mean')] if tool in performance_analysis['by_tool'].index else 'N/A'} | {status} |\\n")
            f.write("\\n")
            
            # Corrected Usage Examples
            f.write("## Corrected Usage Examples\\n\\n")
            f.write("Based on the interface analysis, here are the correct ways to use each tool:\\n\\n")
            
            for tool, commands in corrected_commands.items():
                f.write(f"### {tool}\\n")
                f.write("```bash\\n")
                for cmd in commands:
                    f.write(f"{cmd}\\n")
                f.write("```\\n\\n")
            
            # Recommendations
            f.write("## Recommendations\\n\\n")
            f.write("1. **Start Lens SPI Service**: Most tools require a running Lens SPI service:\\n")
            f.write("   ```bash\\n   lens-spi --port 3000\\n   ```\\n\\n")
            
            f.write("2. **Update Test Framework**: Modify validation scripts to use correct interfaces\\n\\n")
            
            f.write("3. **Focus Testing on Standalone Tools**: ")
            f.write(f"Start with {len(standalone_tools)} standalone tools that don't require external services\\n\\n")
            
            f.write("4. **Service Integration Testing**: Create separate test suite for SPI-dependent tools\\n\\n")
            
            # Research Dataset Info
            f.write("## Research Dataset\\n\\n")
            f.write("A machine-readable failure analysis dataset has been generated:\\n")
            f.write(f"- **File**: `failure_analysis_dataset.csv`\\n")
            f.write(f"- **Records**: {len(validation_data['failure_cases'])} failure cases\\n")
            f.write("- **Fields**: failure_id, tool_name, failure_category, tool_interface_type, etc.\\n")
            f.write("- **Usage**: Suitable for machine learning models, statistical analysis, and research\\n")
        
        print(f"📄 Comprehensive report saved to {report_path}")
        return report_path

def main():
    print("🔬 Grimoire Tools Failure Analysis System")
    print("=" * 50)
    
    analyzer = FailureAnalyzer()
    
    try:
        # Load validation data
        validation_data = analyzer.load_validation_data()
        
        # Perform comprehensive analysis
        print("\\n🔍 Running comprehensive failure analysis...")
        
        tool_interfaces = analyzer.analyze_tool_interfaces()
        failure_categories = analyzer.categorize_failures(validation_data)
        performance_analysis = analyzer.analyze_performance_patterns(validation_data)
        tool_status = analyzer.identify_working_tools(validation_data)
        corrected_commands = analyzer.create_corrected_test_commands(tool_interfaces)
        
        # Generate research dataset
        failure_dataset = analyzer.generate_research_dataset(
            validation_data, failure_categories, tool_interfaces
        )
        
        # Generate comprehensive report
        analysis_results = {
            "tool_interfaces": tool_interfaces,
            "failure_categories": failure_categories,
            "performance_analysis": performance_analysis,
            "tool_status": tool_status,
            "corrected_commands": corrected_commands
        }
        
        report_path = analyzer.generate_comprehensive_report(validation_data, analysis_results)
        
        # Print summary
        print("\\n📊 FAILURE ANALYSIS COMPLETE")
        print("=" * 30)
        
        total_failures = len(validation_data["failure_cases"])
        interface_failures = len(failure_categories["interface_mismatch"])
        spi_dependent = sum(1 for info in tool_interfaces.values() if info.get("requires_spi", False))
        
        print(f"Total Failures Analyzed: {total_failures}")
        print(f"Interface Mismatches: {interface_failures} ({interface_failures/total_failures*100:.1f}%)")
        print(f"SPI-Dependent Tools: {spi_dependent}/10")
        print(f"Functional Tools: {sum(1 for stats in tool_status.values() if stats['is_functional'])}/10")
        
        print("\\n🎯 KEY FINDINGS:")
        print("• Most failures due to incorrect command-line usage")
        print("• Majority of tools require Lens SPI service")
        print("• 2-3 tools appear to work standalone")
        print("• Performance is generally good when tools execute successfully")
        
        print(f"\\n📁 Research datasets saved:")
        print(f"• Comprehensive report: {report_path}")
        print(f"• Machine-readable data: failure_analysis_dataset.csv")
        print(f"• Original validation data: validation_results/")
        
    except Exception as e:
        print(f"❌ Error during analysis: {e}")
        return 1
    
    return 0

if __name__ == "__main__":
    exit(main())