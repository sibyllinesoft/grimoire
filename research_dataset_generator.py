#!/usr/bin/env python3
"""
Research Dataset Generator for Grimoire Tools Analysis
Creates ML-ready datasets and statistical analysis
"""

import json
import pandas as pd
import numpy as np
from pathlib import Path
from sklearn.preprocessing import LabelEncoder
from sklearn.feature_extraction.text import TfidfVectorizer
import matplotlib.pyplot as plt
import seaborn as sns
from datetime import datetime
import scipy.stats as stats

class ResearchDatasetGenerator:
    def __init__(self, results_dir="validation_results"):
        self.results_dir = Path(results_dir)
        self.output_dir = self.results_dir / "research_datasets"
        self.output_dir.mkdir(exist_ok=True)
    
    def load_data(self):
        """Load all validation and analysis data"""
        # Load main validation data
        json_files = list(self.results_dir.glob("*_comprehensive.json"))
        latest_file = max(json_files, key=lambda f: f.stat().st_mtime)
        
        with open(latest_file) as f:
            validation_data = json.load(f)
        
        # Load failure analysis CSV
        csv_file = self.results_dir / "failure_analysis_dataset.csv"
        if csv_file.exists():
            failure_df = pd.read_csv(csv_file)
        else:
            failure_df = pd.DataFrame()
        
        return validation_data, failure_df
    
    def create_performance_dataset(self, validation_data):
        """Create a performance-focused dataset for statistical analysis"""
        print("📊 Creating performance analysis dataset...")
        
        results_df = pd.DataFrame(validation_data["results"])
        queries_df = pd.DataFrame(validation_data["queries"])
        datasets_df = pd.DataFrame(validation_data["datasets"])
        
        # Merge dataframes
        performance_df = results_df.merge(
            queries_df, left_on="query_id", right_on="id", how="left", suffixes=("", "_query")
        ).merge(
            datasets_df, left_on="dataset_name", right_on="name", how="left", suffixes=("", "_dataset")
        )
        
        # Feature engineering
        performance_df["is_grimoire_tool"] = performance_df["tool_name"].str.startswith("s")
        performance_df["query_complexity_category"] = pd.cut(
            performance_df["complexity"], 
            bins=[0, 2, 4, 6], 
            labels=["low", "medium", "high"]
        )
        performance_df["dataset_size_category"] = pd.cut(
            performance_df["size_bytes"], 
            bins=[0, 1000, 10000, np.inf], 
            labels=["small", "medium", "large"]
        )
        performance_df["execution_success"] = (performance_df["exit_code"] == 0).astype(int)
        
        # Performance metrics
        performance_df["log_execution_time"] = np.log1p(performance_df["execution_time_ms"])
        performance_df["matches_per_ms"] = performance_df["matches_found"] / (performance_df["execution_time_ms"] + 1)
        
        # Select relevant columns for research
        research_columns = [
            "tool_name", "query_id", "dataset_name", "type", "language",
            "execution_time_ms", "log_execution_time", "matches_found", "accuracy_score",
            "exit_code", "execution_success", "complexity", "size_bytes", "line_count",
            "is_grimoire_tool", "query_complexity_category", "dataset_size_category",
            "matches_per_ms"
        ]
        
        research_df = performance_df[research_columns].copy()
        
        # Save datasets
        research_df.to_csv(self.output_dir / "performance_research_dataset.csv", index=False)
        research_df.to_parquet(self.output_dir / "performance_research_dataset.parquet")
        
        return research_df
    
    def create_failure_patterns_dataset(self, failure_df, validation_data):
        """Create ML-ready failure pattern recognition dataset"""
        print("🔬 Creating failure pattern recognition dataset...")
        
        if failure_df.empty:
            print("⚠️  No failure data available")
            return pd.DataFrame()
        
        # Text feature extraction from error messages
        vectorizer = TfidfVectorizer(max_features=100, stop_words='english')
        
        # Handle NaN values in error messages
        error_messages = failure_df['error_message'].fillna('')
        tfidf_matrix = vectorizer.fit_transform(error_messages)
        
        # Create feature names
        feature_names = [f"error_tfidf_{i}" for i in range(tfidf_matrix.shape[1])]
        
        # Convert to DataFrame
        tfidf_df = pd.DataFrame(tfidf_matrix.toarray(), columns=feature_names)
        
        # Combine with original features
        ml_df = pd.concat([failure_df, tfidf_df], axis=1)
        
        # Encode categorical variables
        label_encoders = {}
        categorical_columns = ['tool_name', 'failure_category', 'tool_interface_type']
        
        for col in categorical_columns:
            if col in ml_df.columns:
                le = LabelEncoder()
                ml_df[f'{col}_encoded'] = le.fit_transform(ml_df[col].fillna('unknown'))
                label_encoders[col] = le
        
        # Create target variables for different ML tasks
        ml_df['is_interface_error'] = (ml_df['failure_category'] == 'interface_mismatch').astype(int)
        ml_df['is_spi_tool'] = ml_df['tool_requires_spi'].astype(int)
        
        # Save ML dataset and encoders
        ml_df.to_csv(self.output_dir / "failure_patterns_ml_dataset.csv", index=False)
        
        # Save label encoders for reproducibility
        encoders_info = {col: list(le.classes_) for col, le in label_encoders.items()}
        with open(self.output_dir / "label_encoders.json", "w") as f:
            json.dump(encoders_info, f, indent=2)
        
        return ml_df
    
    def perform_statistical_analysis(self, performance_df):
        """Perform comprehensive statistical analysis"""
        print("📈 Performing statistical analysis...")
        
        stats_results = {}
        
        # 1. Performance comparison between Grimoire and baseline tools
        grimoire_times = performance_df[performance_df["is_grimoire_tool"]]["execution_time_ms"]
        baseline_times = performance_df[~performance_df["is_grimoire_tool"]]["execution_time_ms"]
        
        # Mann-Whitney U test (non-parametric)
        statistic, p_value = stats.mannwhitneyu(grimoire_times, baseline_times, alternative='two-sided')
        
        stats_results["performance_comparison"] = {
            "grimoire_median_ms": float(grimoire_times.median()),
            "baseline_median_ms": float(baseline_times.median()),
            "mannwhitney_statistic": float(statistic),
            "p_value": float(p_value),
            "significant_difference": p_value < 0.05
        }
        
        # 2. Success rate analysis by tool type
        success_by_tool = performance_df.groupby("tool_name")["execution_success"].agg(['mean', 'count'])
        
        stats_results["success_rates"] = {
            "by_tool": success_by_tool.to_dict(),
            "grimoire_avg_success": float(performance_df[performance_df["is_grimoire_tool"]]["execution_success"].mean()),
            "baseline_avg_success": float(performance_df[~performance_df["is_grimoire_tool"]]["execution_success"].mean())
        }
        
        # 3. Query complexity impact
        complexity_analysis = performance_df.groupby("query_complexity_category").agg({
            "execution_time_ms": ["mean", "median", "std"],
            "execution_success": "mean",
            "accuracy_score": "mean"
        })
        
        stats_results["complexity_impact"] = {
            str(k): v for k, v in complexity_analysis.to_dict().items()
        }
        
        # 4. Dataset size impact
        size_analysis = performance_df.groupby("dataset_size_category").agg({
            "execution_time_ms": ["mean", "median", "std"],
            "execution_success": "mean",
            "matches_found": "mean"
        })
        
        stats_results["dataset_size_impact"] = {
            str(k): v for k, v in size_analysis.to_dict().items()
        }
        
        # 5. Correlation analysis
        numeric_columns = ["execution_time_ms", "complexity", "size_bytes", "line_count", 
                          "matches_found", "accuracy_score"]
        correlation_matrix = performance_df[numeric_columns].corr()
        
        stats_results["correlations"] = correlation_matrix.to_dict()
        
        # Save statistical analysis
        with open(self.output_dir / "statistical_analysis.json", "w") as f:
            json.dump(stats_results, f, indent=2, default=str)
        
        return stats_results
    
    def create_visualization_data(self, performance_df, stats_results):
        """Create data files for visualization"""
        print("📊 Creating visualization datasets...")
        
        viz_data = {}
        
        # 1. Tool performance comparison data
        tool_performance = performance_df.groupby("tool_name").agg({
            "execution_time_ms": ["mean", "median", "std"],
            "execution_success": "mean",
            "accuracy_score": "mean"
        }).round(3)
        
        viz_data["tool_performance"] = {
            str(k): v for k, v in tool_performance.to_dict().items()
        }
        
        # 2. Query type performance
        query_performance = performance_df.groupby("type").agg({
            "execution_time_ms": ["mean", "median"],
            "execution_success": "mean",
            "matches_found": "mean"
        }).round(3)
        
        viz_data["query_type_performance"] = {
            str(k): v for k, v in query_performance.to_dict().items()
        }
        
        # 3. Time series data (if available)
        if "timestamp" in performance_df.columns:
            time_series = performance_df.groupby("timestamp").agg({
                "execution_success": "mean",
                "execution_time_ms": "mean"
            })
            viz_data["time_series"] = time_series.to_dict()
        
        # 4. Distribution data
        viz_data["execution_time_distribution"] = {
            "grimoire": performance_df[performance_df["is_grimoire_tool"]]["execution_time_ms"].tolist(),
            "baseline": performance_df[~performance_df["is_grimoire_tool"]]["execution_time_ms"].tolist()
        }
        
        # Save visualization data
        with open(self.output_dir / "visualization_data.json", "w") as f:
            json.dump(viz_data, f, indent=2, default=str)
        
        return viz_data
    
    def generate_research_metadata(self, validation_data, performance_df, failure_df, stats_results):
        """Generate comprehensive metadata for researchers"""
        print("📝 Generating research metadata...")
        
        metadata = {
            "dataset_info": {
                "title": "Grimoire Tools Comprehensive Validation Dataset",
                "description": "Performance, failure analysis, and interface compatibility data for Grimoire semantic code search tools",
                "version": "1.0",
                "created_date": datetime.now().isoformat(),
                "total_test_executions": len(validation_data["results"]),
                "unique_tools_tested": len(set(r["tool_name"] for r in validation_data["results"])),
                "test_datasets": len(validation_data["datasets"]),
                "query_patterns": len(validation_data["queries"])
            },
            "data_schema": {
                "performance_dataset": {
                    "file": "performance_research_dataset.csv",
                    "rows": len(performance_df),
                    "columns": list(performance_df.columns),
                    "primary_key": ["tool_name", "query_id", "dataset_name"],
                    "target_variables": ["execution_success", "execution_time_ms", "accuracy_score"]
                },
                "failure_dataset": {
                    "file": "failure_patterns_ml_dataset.csv", 
                    "rows": len(failure_df) if not failure_df.empty else 0,
                    "description": "Machine learning ready failure pattern recognition dataset"
                }
            },
            "statistical_summary": {
                "key_findings": [
                    f"Total test executions: {len(validation_data['results'])}",
                    f"Overall success rate: {performance_df['execution_success'].mean():.1%}",
                    f"Grimoire tools success rate: {performance_df[performance_df['is_grimoire_tool']]['execution_success'].mean():.1%}",
                    f"Baseline tools success rate: {performance_df[~performance_df['is_grimoire_tool']]['execution_success'].mean():.1%}",
                    f"Median execution time: {performance_df['execution_time_ms'].median():.2f}ms"
                ],
                "statistical_tests": stats_results.get("performance_comparison", {}),
                "confidence_level": 0.95
            },
            "experimental_setup": {
                "test_queries": len(validation_data["queries"]),
                "query_types": list(set(q["type"] for q in validation_data["queries"])),
                "programming_languages": list(set(d["language"] for d in validation_data["datasets"])),
                "baseline_tools": ["ripgrep", "ag", "grep", "find"],
                "grimoire_tools": [t for t in set(r["tool_name"] for r in validation_data["results"]) if t.startswith("s")]
            },
            "reproducibility": {
                "environment": "Ubuntu Linux x86_64",
                "validation_framework": "Python-based comprehensive testing suite",
                "random_seed": "Fixed seeds used where applicable",
                "data_collection_date": validation_data.get("timestamp", "unknown")
            },
            "usage_notes": {
                "ml_applications": [
                    "Tool performance prediction",
                    "Failure pattern classification", 
                    "Interface compatibility analysis",
                    "Query complexity impact modeling"
                ],
                "research_applications": [
                    "Code search tool evaluation",
                    "Software engineering tool analysis",
                    "Performance benchmarking research",
                    "Human-AI interaction studies"
                ]
            }
        }
        
        # Save metadata
        with open(self.output_dir / "research_metadata.json", "w") as f:
            json.dump(metadata, f, indent=2, default=str)
        
        return metadata
    
    def create_data_quality_report(self, performance_df, failure_df):
        """Generate data quality assessment"""
        print("🔍 Creating data quality report...")
        
        quality_report = {
            "performance_data_quality": {
                "total_records": len(performance_df),
                "missing_values": performance_df.isnull().sum().to_dict(),
                "duplicate_records": performance_df.duplicated().sum(),
                "outliers": {
                    "execution_time_outliers": len(performance_df[performance_df["execution_time_ms"] > performance_df["execution_time_ms"].quantile(0.99)]),
                    "accuracy_outliers": len(performance_df[performance_df["accuracy_score"] > 1.0])
                },
                "data_completeness": (1 - performance_df.isnull().sum().sum() / (len(performance_df) * len(performance_df.columns))),
                "value_distributions": {
                    "execution_time_stats": performance_df["execution_time_ms"].describe().to_dict(),
                    "accuracy_stats": performance_df["accuracy_score"].describe().to_dict()
                }
            }
        }
        
        if not failure_df.empty:
            quality_report["failure_data_quality"] = {
                "total_records": len(failure_df),
                "missing_values": failure_df.isnull().sum().to_dict(),
                "category_distribution": failure_df["failure_category"].value_counts().to_dict()
            }
        
        # Save quality report
        with open(self.output_dir / "data_quality_report.json", "w") as f:
            json.dump(quality_report, f, indent=2, default=str)
        
        return quality_report

def main():
    print("🧬 Research Dataset Generator for Grimoire Tools")
    print("=" * 55)
    
    generator = ResearchDatasetGenerator()
    
    try:
        # Load data
        print("📂 Loading validation and failure analysis data...")
        validation_data, failure_df = generator.load_data()
        
        # Create performance research dataset
        performance_df = generator.create_performance_dataset(validation_data)
        
        # Create ML-ready failure patterns dataset
        ml_df = generator.create_failure_patterns_dataset(failure_df, validation_data)
        
        # Perform statistical analysis
        stats_results = generator.perform_statistical_analysis(performance_df)
        
        # Create visualization data
        viz_data = generator.create_visualization_data(performance_df, stats_results)
        
        # Generate comprehensive metadata
        metadata = generator.generate_research_metadata(
            validation_data, performance_df, failure_df, stats_results
        )
        
        # Create data quality report
        quality_report = generator.create_data_quality_report(performance_df, failure_df)
        
        print("\\n✅ RESEARCH DATASET GENERATION COMPLETE")
        print("=" * 45)
        
        print(f"📊 Generated Datasets:")
        print(f"  • Performance Dataset: {len(performance_df)} records")
        print(f"  • Failure Patterns Dataset: {len(ml_df)} records")
        print(f"  • Statistical Analysis: {len(stats_results)} test results")
        
        print(f"\\n🎯 Key Research Findings:")
        if stats_results:
            perf_comp = stats_results.get("performance_comparison", {})
            print(f"  • Grimoire median time: {perf_comp.get('grimoire_median_ms', 'N/A'):.2f}ms")
            print(f"  • Baseline median time: {perf_comp.get('baseline_median_ms', 'N/A'):.2f}ms")
            print(f"  • Statistical significance: {perf_comp.get('significant_difference', False)}")
        
        success_rates = stats_results.get("success_rates", {})
        print(f"  • Grimoire success rate: {success_rates.get('grimoire_avg_success', 0):.1%}")
        print(f"  • Baseline success rate: {success_rates.get('baseline_avg_success', 0):.1%}")
        
        print(f"\\n📁 Files Created:")
        output_files = list(generator.output_dir.glob("*"))
        for file_path in sorted(output_files):
            print(f"  • {file_path.name}")
        
        print(f"\\n💡 Research Applications:")
        print("  • Machine Learning: Tool performance prediction, failure classification")
        print("  • Statistical Analysis: Performance comparison, complexity impact studies")
        print("  • Software Engineering: Code search tool evaluation, interface design")
        print("  • Reproducibility: Complete metadata and experimental setup documentation")
        
        return 0
        
    except Exception as e:
        print(f"❌ Error generating research datasets: {e}")
        return 1

if __name__ == "__main__":
    exit(main())