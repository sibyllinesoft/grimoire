//! # Research Dataset Export Manager
//!
//! This module provides comprehensive dataset export capabilities for researchers working on
//! semantic search, AST analysis, and code understanding algorithms. It exports failure cases
//! in multiple formats optimized for different research tools and analysis frameworks.

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::SystemTime;
use tokio::fs;
use tokio::io::{AsyncWriteExt, BufWriter};
use tracing::{info, debug};

use crate::failure_analysis::*;

/// Extended dataset export manager with research-focused features
impl DatasetExportManager {
    /// Export comprehensive research dataset in multiple formats
    pub async fn export_research_dataset(
        &self,
        dataset_name: &str,
        failure_store: &FailureDataStore,
        filters: Option<DatasetFilters>,
    ) -> Result<ResearchDatasetExport> {
        info!("Exporting research dataset: {}", dataset_name);

        let failure_cases = failure_store.query_failure_cases(filters.as_ref()).await?;
        let export_timestamp = SystemTime::now();
        
        let mut export_paths = Vec::new();
        let mut metadata = HashMap::new();

        // Export in multiple formats for different research tools
        
        // 1. JSON Lines format for streaming analysis
        let jsonl_path = self.export_jsonl_format(dataset_name, &failure_cases, &export_timestamp).await?;
        export_paths.push(jsonl_path);

        // 2. Structured JSON with full metadata
        let json_path = self.export_structured_json(dataset_name, &failure_cases, &export_timestamp).await?;
        export_paths.push(json_path);

        // 3. CSV format for statistical analysis tools (R, pandas)
        let csv_path = self.export_csv_format(dataset_name, &failure_cases, &export_timestamp).await?;
        export_paths.push(csv_path);

        // 4. Parquet format for big data analysis
        #[cfg(feature = "parquet")]
        let parquet_path = self.export_parquet_format(dataset_name, &failure_cases, &export_timestamp).await?;
        #[cfg(feature = "parquet")]
        export_paths.push(parquet_path);

        // 5. Research-specific schema with ML-friendly features
        let ml_schema_path = self.export_ml_schema(dataset_name, &failure_cases, &export_timestamp).await?;
        export_paths.push(ml_schema_path);

        // Generate comprehensive metadata
        self.generate_export_metadata(&failure_cases, &mut metadata).await?;

        // Create documentation and examples
        let docs_path = self.create_dataset_documentation(dataset_name, &failure_cases, &metadata).await?;
        export_paths.push(docs_path);

        Ok(ResearchDatasetExport {
            dataset_name: dataset_name.to_string(),
            export_timestamp,
            total_failure_cases: failure_cases.len(),
            export_format: ExportFormat::JsonLines, // Primary format
            file_paths: export_paths,
            schema_version: "1.0.0".to_string(),
            metadata,
        })
    }

    /// Export failure cases in JSON Lines format for streaming analysis
    async fn export_jsonl_format(
        &self,
        dataset_name: &str,
        failure_cases: &[FailureCase],
        timestamp: &SystemTime,
    ) -> Result<PathBuf> {
        let filename = format!("{}_failure_cases_{}.jsonl", 
            dataset_name, 
            timestamp.duration_since(SystemTime::UNIX_EPOCH)?.as_secs());
        let path = self.export_path.join(&filename);

        let file = fs::File::create(&path).await?;
        let mut writer = BufWriter::new(file);

        for failure_case in failure_cases {
            let json_line = serde_json::to_string(failure_case)?;
            writer.write_all(json_line.as_bytes()).await?;
            writer.write_all(b"\n").await?;
        }

        writer.flush().await?;
        info!("Exported {} failure cases to JSONL: {:?}", failure_cases.len(), path);

        Ok(path)
    }

    /// Export structured JSON with comprehensive metadata
    async fn export_structured_json(
        &self,
        dataset_name: &str,
        failure_cases: &[FailureCase],
        timestamp: &SystemTime,
    ) -> Result<PathBuf> {
        let filename = format!("{}_structured_{}.json", 
            dataset_name, 
            timestamp.duration_since(SystemTime::UNIX_EPOCH)?.as_secs());
        let path = self.export_path.join(&filename);

        let export_data = ResearchDatasetStructured {
            metadata: DatasetMetadata {
                dataset_name: dataset_name.to_string(),
                export_timestamp: *timestamp,
                schema_version: "1.0.0".to_string(),
                total_cases: failure_cases.len(),
                data_sources: self.extract_data_sources(failure_cases).await?,
                failure_type_distribution: self.calculate_failure_type_distribution(failure_cases),
                tool_coverage: self.calculate_tool_coverage(failure_cases),
                temporal_coverage: self.calculate_temporal_coverage(failure_cases),
            },
            failure_cases: failure_cases.to_vec(),
            schema_documentation: self.generate_schema_documentation().await?,
        };

        let json = serde_json::to_string_pretty(&export_data)?;
        fs::write(&path, json).await?;
        
        info!("Exported structured dataset to: {:?}", path);
        Ok(path)
    }

    /// Export CSV format optimized for statistical analysis
    async fn export_csv_format(
        &self,
        dataset_name: &str,
        failure_cases: &[FailureCase],
        timestamp: &SystemTime,
    ) -> Result<PathBuf> {
        let filename = format!("{}_analysis_{}.csv", 
            dataset_name, 
            timestamp.duration_since(SystemTime::UNIX_EPOCH)?.as_secs());
        let path = self.export_path.join(&filename);

        let mut csv_writer = csv::AsyncWriter::from_path(&path).await?;

        // Write header
        csv_writer.write_record(&[
            "failure_id",
            "tool_name",
            "failure_type",
            "dataset_name",
            "baseline_tool",
            "performance_ratio",
            "quality_score",
            "execution_time_ms",
            "baseline_time_ms",
            "memory_usage",
            "query_complexity_score",
            "file_type",
            "repository_size_loc",
            "ast_node_count",
            "ast_depth",
            "cyclomatic_complexity",
            "timestamp_unix",
            "has_profiling_data",
            "root_cause_count",
            "research_tags",
        ]).await?;

        // Write data rows
        for case in failure_cases {
            let research_tags = case.annotations.research_tags.join(";");
            
            csv_writer.write_record(&[
                &case.id,
                &case.tool_name,
                &format!("{:?}", case.failure_type),
                &case.dataset_name,
                case.baseline_tool.as_ref().unwrap_or(&"none".to_string()),
                &case.performance_metrics.performance_ratio.to_string(),
                &case.performance_metrics.quality_score.to_string(),
                &case.performance_metrics.grimoire_execution_time.as_millis().to_string(),
                &case.performance_metrics.baseline_execution_time.as_millis().to_string(),
                &case.performance_metrics.memory_usage.to_string(),
                &case.contextual_info.query_complexity.complexity_score.to_string(),
                &case.contextual_info.file_type,
                &case.contextual_info.repository_characteristics.size_loc.to_string(),
                &case.contextual_info.ast_complexity.node_count.to_string(),
                &case.contextual_info.ast_complexity.max_depth.to_string(),
                &case.contextual_info.ast_complexity.cyclomatic_complexity.to_string(),
                &case.timestamp.duration_since(SystemTime::UNIX_EPOCH)?.as_secs().to_string(),
                &case.annotations.profiling_data.is_some().to_string(),
                &case.annotations.root_cause_hypotheses.len().to_string(),
                &research_tags,
            ]).await?;
        }

        csv_writer.flush().await?;
        info!("Exported CSV analysis file to: {:?}", path);

        Ok(path)
    }

    /// Export ML-friendly schema with feature vectors
    async fn export_ml_schema(
        &self,
        dataset_name: &str,
        failure_cases: &[FailureCase],
        timestamp: &SystemTime,
    ) -> Result<PathBuf> {
        let filename = format!("{}_ml_features_{}.json", 
            dataset_name, 
            timestamp.duration_since(SystemTime::UNIX_EPOCH)?.as_secs());
        let path = self.export_path.join(&filename);

        let ml_dataset = MLFriendlyDataset {
            metadata: MLDatasetMetadata {
                feature_count: 25, // Number of numeric features
                categorical_features: vec![
                    "tool_name".to_string(),
                    "failure_type".to_string(),
                    "file_type".to_string(),
                    "baseline_tool".to_string(),
                ],
                numeric_features: vec![
                    "performance_ratio".to_string(),
                    "quality_score".to_string(),
                    "execution_time_ms".to_string(),
                    "memory_usage".to_string(),
                    "query_complexity_score".to_string(),
                    "repository_size_loc".to_string(),
                    "ast_node_count".to_string(),
                    "ast_depth".to_string(),
                    "cyclomatic_complexity".to_string(),
                ],
                target_variables: vec![
                    "performance_ratio".to_string(),
                    "quality_score".to_string(),
                ],
                sample_count: failure_cases.len(),
            },
            samples: failure_cases.iter().map(|case| self.convert_to_ml_sample(case)).collect::<Result<Vec<_>>>()?,
        };

        let json = serde_json::to_string_pretty(&ml_dataset)?;
        fs::write(&path, json).await?;
        
        info!("Exported ML-friendly dataset to: {:?}", path);
        Ok(path)
    }

    /// Create comprehensive dataset documentation for researchers
    async fn create_dataset_documentation(
        &self,
        dataset_name: &str,
        failure_cases: &[FailureCase],
        metadata: &HashMap<String, serde_json::Value>,
    ) -> Result<PathBuf> {
        let filename = format!("{}_documentation.md", dataset_name);
        let path = self.export_path.join(&filename);

        let doc_content = self.generate_documentation_content(dataset_name, failure_cases, metadata).await?;
        fs::write(&path, doc_content).await?;

        info!("Created dataset documentation at: {:?}", path);
        Ok(path)
    }

    /// Generate comprehensive documentation content
    async fn generate_documentation_content(
        &self,
        dataset_name: &str,
        failure_cases: &[FailureCase],
        metadata: &HashMap<String, serde_json::Value>,
    ) -> Result<String> {
        let total_cases = failure_cases.len();
        let failure_type_dist = self.calculate_failure_type_distribution(failure_cases);
        let tool_coverage = self.calculate_tool_coverage(failure_cases);

        let content = format!(r#"# Grimoire Failure Analysis Dataset: {dataset_name}

## Overview

This dataset contains comprehensive failure case analysis for Grimoire tools, designed to support research in semantic search, AST analysis, and code understanding algorithms.

## Dataset Statistics

- **Total Failure Cases**: {total_cases}
- **Export Date**: {export_date}
- **Schema Version**: 1.0.0
- **Data Format**: Multiple formats (JSONL, JSON, CSV, ML-friendly)

## Failure Type Distribution

{failure_type_table}

## Tool Coverage

{tool_coverage_table}

## Data Schema

### Core FailureCase Structure

```json
{{
  "id": "unique-failure-identifier",
  "tool_name": "sripgrep | scontext | spatch | simpact | sgraph",
  "failure_type": "PerformanceGap | AccuracyGap | MemoryInefficiency | ...",
  "timestamp": "system_time",
  "dataset_name": "source_dataset",
  "test_case_id": "specific_test_case",
  "baseline_tool": "ripgrep | ag | tree-sitter | grep",
  "performance_metrics": {{
    "grimoire_execution_time": "duration_ms",
    "baseline_execution_time": "duration_ms", 
    "performance_ratio": "float_ratio",
    "memory_usage": "bytes",
    "quality_score": "0.0_to_1.0"
  }},
  "contextual_info": {{
    "query_complexity": {{
      "tokens": "count",
      "operators": "count",
      "nesting_depth": "int",
      "complexity_score": "0.0_to_1.0"
    }},
    "file_type": "programming_language",
    "repository_characteristics": {{
      "size_loc": "lines_of_code",
      "language_distribution": "map",
      "complexity_metrics": "map"
    }},
    "ast_complexity": {{
      "node_count": "int",
      "max_depth": "int", 
      "cyclomatic_complexity": "float"
    }}
  }},
  "failure_symptoms": ["observable_issues"],
  "reproduction_info": {{
    "command_line": "exact_command",
    "working_directory": "path",
    "environment_variables": "map",
    "input_files": ["paths"],
    "expected_output": "expected_result",
    "actual_output": "actual_result"
  }},
  "annotations": {{
    "root_cause_hypotheses": [{{
      "hypothesis": "description",
      "confidence": "0.0_to_1.0",
      "supporting_evidence": ["evidence"],
      "suggested_investigation": ["actions"],
      "category": "AlgorithmicInefficiency | DataStructureChoice | ..."
    }}],
    "profiling_data": {{
      "cpu_profile": "path_to_profile",
      "memory_profile": "path_to_profile", 
      "flame_graph": "path_to_svg",
      "hot_spots": [{{
        "function_name": "name",
        "file_path": "path",
        "line_number": "int",
        "cpu_percentage": "float",
        "call_count": "int",
        "average_duration": "duration"
      }}]
    }},
    "algorithmic_insights": [{{
      "insight_type": "ComplexityAnalysis | DataStructureOptimization | ...",
      "description": "insight_description",
      "potential_improvement": "suggested_improvement",
      "research_relevance": "why_relevant_to_research",
      "related_algorithms": ["algorithm_names"]
    }}],
    "research_tags": ["semantic_search", "ast_analysis", "performance_optimization"],
    "manual_annotations": [{{
      "annotator": "person_or_system",
      "timestamp": "when_annotated",
      "category": "annotation_category",
      "content": "annotation_content",
      "priority": "Critical | High | Medium | Low | Informational"
    }}]
  }}
}}
```

## File Formats

### 1. JSON Lines (.jsonl)
- **Use case**: Streaming analysis, big data processing
- **Format**: One JSON object per line
- **Best for**: Python pandas, command-line tools, streaming processors

### 2. Structured JSON (.json) 
- **Use case**: Complete dataset with metadata
- **Format**: Single JSON object with metadata and all cases
- **Best for**: Exploratory data analysis, comprehensive review

### 3. CSV (.csv)
- **Use case**: Statistical analysis 
- **Format**: Flattened tabular data
- **Best for**: R, Excel, statistical software, quick analysis

### 4. ML-Friendly JSON (.json)
- **Use case**: Machine learning research
- **Format**: Feature vectors with categorical and numeric features
- **Best for**: scikit-learn, TensorFlow, PyTorch, research experiments

## Research Applications

### 1. Performance Analysis
```python
import pandas as pd

# Load failure cases
df = pd.read_csv('{dataset_name}_analysis.csv')

# Analyze performance patterns
performance_by_tool = df.groupby('tool_name')['performance_ratio'].describe()
print(performance_by_tool)

# Identify hotspots
high_impact_failures = df[df['performance_ratio'] > 3.0]
```

### 2. Root Cause Analysis
```python
import json

# Load structured dataset
with open('{dataset_name}_structured.json', 'r') as f:
    data = json.load(f)

# Extract root cause patterns
root_causes = []
for case in data['failure_cases']:
    for hypothesis in case['annotations']['root_cause_hypotheses']:
        root_causes.append({{
            'category': hypothesis['category'],
            'confidence': hypothesis['confidence'],
            'tool': case['tool_name']
        }})

root_cause_df = pd.DataFrame(root_causes)
```

### 3. Machine Learning Features
```python
# Load ML-friendly format
with open('{dataset_name}_ml_features.json', 'r') as f:
    ml_data = json.load(f)

# Extract feature matrix
X = [sample['numeric_features'] for sample in ml_data['samples']]
y = [sample['target_performance_ratio'] for sample in ml_data['samples']]

# Train predictive model
from sklearn.ensemble import RandomForestRegressor
model = RandomForestRegressor()
model.fit(X, y)
```

## Citation

If you use this dataset in academic work, please cite:

```bibtex
@dataset{{grimoire_failure_dataset_{dataset_name},
  title={{Grimoire Failure Analysis Dataset: {dataset_name}}},
  author={{Grimoire Development Team}},
  year={{2024}},
  note={{Comprehensive failure case analysis for semantic code search tools}},
  url={{https://github.com/your-org/grimoire}}
}}
```

## Contributing

To contribute additional annotations or improvements:

1. Fork the repository
2. Add annotations using the provided schema
3. Run validation tests
4. Submit pull request with description

## License

This dataset is released under the MIT License, consistent with the Grimoire project.

## Support

For questions or issues with this dataset:
- Create issue on GitHub: https://github.com/your-org/grimoire/issues
- Email: grimoire-research@your-org.com

---

*Generated automatically by Grimoire Failure Analysis System*
*Dataset exported: {export_date}*
"#,
            dataset_name = dataset_name,
            total_cases = total_cases,
            export_date = chrono::Utc::now().format("%Y-%m-%d %H:%M:%S UTC"),
            failure_type_table = self.format_failure_type_table(&failure_type_dist),
            tool_coverage_table = self.format_tool_coverage_table(&tool_coverage),
        );

        Ok(content)
    }

    // Helper methods for data analysis and formatting

    fn format_failure_type_table(&self, distribution: &HashMap<FailureType, usize>) -> String {
        let mut table = String::from("| Failure Type | Count | Percentage |\n|--------------|-------|------------|\n");
        
        let total: usize = distribution.values().sum();
        for (failure_type, count) in distribution {
            let percentage = (*count as f64 / total as f64) * 100.0;
            table.push_str(&format!("| {:?} | {} | {:.1}% |\n", failure_type, count, percentage));
        }
        
        table
    }

    fn format_tool_coverage_table(&self, coverage: &HashMap<String, usize>) -> String {
        let mut table = String::from("| Tool | Failure Cases | Coverage |\n|------|---------------|----------|\n");
        
        let total: usize = coverage.values().sum();
        for (tool, count) in coverage {
            let percentage = (*count as f64 / total as f64) * 100.0;
            table.push_str(&format!("| {} | {} | {:.1}% |\n", tool, count, percentage));
        }
        
        table
    }

    async fn extract_data_sources(&self, failure_cases: &[FailureCase]) -> Result<Vec<String>> {
        let sources: std::collections::HashSet<String> = failure_cases
            .iter()
            .map(|case| case.dataset_name.clone())
            .collect();
        Ok(sources.into_iter().collect())
    }

    fn calculate_failure_type_distribution(&self, failure_cases: &[FailureCase]) -> HashMap<FailureType, usize> {
        let mut distribution = HashMap::new();
        for case in failure_cases {
            *distribution.entry(case.failure_type.clone()).or_insert(0) += 1;
        }
        distribution
    }

    fn calculate_tool_coverage(&self, failure_cases: &[FailureCase]) -> HashMap<String, usize> {
        let mut coverage = HashMap::new();
        for case in failure_cases {
            *coverage.entry(case.tool_name.clone()).or_insert(0) += 1;
        }
        coverage
    }

    fn calculate_temporal_coverage(&self, failure_cases: &[FailureCase]) -> (SystemTime, SystemTime) {
        let timestamps: Vec<SystemTime> = failure_cases.iter().map(|case| case.timestamp).collect();
        let min_time = *timestamps.iter().min().unwrap_or(&SystemTime::UNIX_EPOCH);
        let max_time = *timestamps.iter().max().unwrap_or(&SystemTime::now());
        (min_time, max_time)
    }

    async fn generate_export_metadata(
        &self,
        failure_cases: &[FailureCase],
        metadata: &mut HashMap<String, serde_json::Value>,
    ) -> Result<()> {
        metadata.insert("total_cases".to_string(), serde_json::Value::Number(failure_cases.len().into()));
        metadata.insert("export_timestamp".to_string(), serde_json::Value::String(chrono::Utc::now().to_rfc3339()));
        metadata.insert("schema_version".to_string(), serde_json::Value::String("1.0.0".to_string()));
        
        let failure_types: std::collections::HashSet<String> = failure_cases
            .iter()
            .map(|case| format!("{:?}", case.failure_type))
            .collect();
        metadata.insert("failure_types".to_string(), serde_json::Value::Array(
            failure_types.into_iter().map(serde_json::Value::String).collect()
        ));

        Ok(())
    }

    fn convert_to_ml_sample(&self, case: &FailureCase) -> Result<MLSample> {
        Ok(MLSample {
            id: case.id.clone(),
            categorical_features: [
                ("tool_name".to_string(), case.tool_name.clone()),
                ("failure_type".to_string(), format!("{:?}", case.failure_type)),
                ("file_type".to_string(), case.contextual_info.file_type.clone()),
                ("baseline_tool".to_string(), case.baseline_tool.clone().unwrap_or("none".to_string())),
            ].iter().cloned().collect(),
            numeric_features: vec![
                case.performance_metrics.performance_ratio,
                case.performance_metrics.quality_score,
                case.performance_metrics.grimoire_execution_time.as_millis() as f64,
                case.performance_metrics.baseline_execution_time.as_millis() as f64,
                case.performance_metrics.memory_usage as f64,
                case.contextual_info.query_complexity.complexity_score,
                case.contextual_info.query_complexity.tokens as f64,
                case.contextual_info.query_complexity.operators as f64,
                case.contextual_info.query_complexity.nesting_depth as f64,
                case.contextual_info.repository_characteristics.size_loc as f64,
                case.contextual_info.ast_complexity.node_count as f64,
                case.contextual_info.ast_complexity.max_depth as f64,
                case.contextual_info.ast_complexity.cyclomatic_complexity,
                case.timestamp.duration_since(SystemTime::UNIX_EPOCH)?.as_secs() as f64,
                if case.annotations.profiling_data.is_some() { 1.0 } else { 0.0 },
                case.annotations.root_cause_hypotheses.len() as f64,
            ],
            target_performance_ratio: case.performance_metrics.performance_ratio,
            target_quality_score: case.performance_metrics.quality_score,
            research_tags: case.annotations.research_tags.clone(),
        })
    }

    async fn generate_schema_documentation(&self) -> Result<SchemaDocumentation> {
        Ok(SchemaDocumentation {
            version: "1.0.0".to_string(),
            description: "Comprehensive failure case schema for algorithm research".to_string(),
            field_descriptions: [
                ("id".to_string(), "Unique identifier for the failure case".to_string()),
                ("tool_name".to_string(), "Name of the Grimoire tool that failed".to_string()),
                ("failure_type".to_string(), "Category of failure detected".to_string()),
                ("performance_ratio".to_string(), "Ratio of Grimoire execution time to baseline time".to_string()),
                ("quality_score".to_string(), "Quality score of the tool output (0.0 to 1.0)".to_string()),
                ("query_complexity".to_string(), "Analysis of the search query complexity".to_string()),
                ("contextual_info".to_string(), "Environmental and contextual factors".to_string()),
                ("annotations".to_string(), "Rich metadata for research and optimization".to_string()),
            ].iter().cloned().collect(),
            validation_rules: vec![
                "performance_ratio must be >= 0.0".to_string(),
                "quality_score must be between 0.0 and 1.0".to_string(),
                "timestamp must be valid SystemTime".to_string(),
            ],
        })
    }
}

// Enhanced data structures for research export

#[derive(Debug, Serialize, Deserialize)]
struct ResearchDatasetStructured {
    metadata: DatasetMetadata,
    failure_cases: Vec<FailureCase>,
    schema_documentation: SchemaDocumentation,
}

#[derive(Debug, Serialize, Deserialize)]
struct DatasetMetadata {
    dataset_name: String,
    export_timestamp: SystemTime,
    schema_version: String,
    total_cases: usize,
    data_sources: Vec<String>,
    failure_type_distribution: HashMap<FailureType, usize>,
    tool_coverage: HashMap<String, usize>,
    temporal_coverage: (SystemTime, SystemTime),
}

#[derive(Debug, Serialize, Deserialize)]
struct MLFriendlyDataset {
    metadata: MLDatasetMetadata,
    samples: Vec<MLSample>,
}

#[derive(Debug, Serialize, Deserialize)]
struct MLDatasetMetadata {
    feature_count: usize,
    categorical_features: Vec<String>,
    numeric_features: Vec<String>,
    target_variables: Vec<String>,
    sample_count: usize,
}

#[derive(Debug, Serialize, Deserialize)]
struct MLSample {
    id: String,
    categorical_features: HashMap<String, String>,
    numeric_features: Vec<f64>,
    target_performance_ratio: f64,
    target_quality_score: f64,
    research_tags: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize)]
struct SchemaDocumentation {
    version: String,
    description: String,
    field_descriptions: HashMap<String, String>,
    validation_rules: Vec<String>,
}

// Enhanced FailureDataStore implementation
impl FailureDataStore {
    /// Query failure cases with optional filters
    pub async fn query_failure_cases(
        &self,
        filters: Option<&DatasetFilters>,
    ) -> Result<Vec<FailureCase>> {
        // This would be implemented to query stored failure cases
        // For now, return empty vec as placeholder
        Ok(Vec::new())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[tokio::test]
    async fn test_research_dataset_export() {
        let temp_dir = TempDir::new().unwrap();
        let export_manager = DatasetExportManager::new(temp_dir.path());
        let failure_store = FailureDataStore::new(temp_dir.path()).await.unwrap();

        // Create mock failure case
        let failure_case = FailureCase {
            id: "test-case-1".to_string(),
            tool_name: "sripgrep".to_string(),
            failure_type: FailureType::PerformanceGap,
            timestamp: SystemTime::now(),
            dataset_name: "test_dataset".to_string(),
            test_case_id: "test_case_1".to_string(),
            baseline_tool: Some("ripgrep".to_string()),
            performance_metrics: PerformanceMetrics {
                grimoire_execution_time: std::time::Duration::from_millis(1000),
                baseline_execution_time: std::time::Duration::from_millis(500),
                performance_ratio: 2.0,
                memory_usage: 1024,
                quality_score: 0.8,
            },
            contextual_info: ContextualInformation {
                query_complexity: QueryComplexity {
                    tokens: 5,
                    operators: 2,
                    nesting_depth: 1,
                    complexity_score: 0.6,
                },
                file_type: "rust".to_string(),
                repository_characteristics: RepositoryCharacteristics {
                    size_loc: 10000,
                    language_distribution: HashMap::new(),
                    complexity_metrics: HashMap::new(),
                },
                ast_complexity: ASTComplexity {
                    node_count: 100,
                    max_depth: 5,
                    cyclomatic_complexity: 3.2,
                },
            },
            failure_symptoms: vec!["Slow execution".to_string()],
            reproduction_info: ReproductionInformation {
                command_line: "sripgrep test".to_string(),
                working_directory: PathBuf::from("."),
                environment_variables: HashMap::new(),
                input_files: vec![],
                expected_output: None,
                actual_output: Some("test output".to_string()),
            },
            annotations: FailureAnnotations::default(),
        };

        let failure_cases = vec![failure_case];

        // Test JSONL export
        let timestamp = SystemTime::now();
        let jsonl_path = export_manager.export_jsonl_format("test_dataset", &failure_cases, &timestamp).await.unwrap();
        assert!(jsonl_path.exists());

        // Test CSV export
        let csv_path = export_manager.export_csv_format("test_dataset", &failure_cases, &timestamp).await.unwrap();
        assert!(csv_path.exists());

        // Verify CSV content
        let csv_content = fs::read_to_string(&csv_path).await.unwrap();
        assert!(csv_content.contains("failure_id"));
        assert!(csv_content.contains("sripgrep"));
        assert!(csv_content.contains("PerformanceGap"));
    }

    #[test]
    fn test_ml_sample_conversion() {
        let export_manager = DatasetExportManager::new(&PathBuf::from("."));
        
        let failure_case = FailureCase {
            id: "ml-test-1".to_string(),
            tool_name: "sripgrep".to_string(),
            failure_type: FailureType::PerformanceGap,
            timestamp: SystemTime::now(),
            dataset_name: "ml_test".to_string(),
            test_case_id: "ml_case_1".to_string(),
            baseline_tool: Some("ripgrep".to_string()),
            performance_metrics: PerformanceMetrics {
                grimoire_execution_time: std::time::Duration::from_millis(1500),
                baseline_execution_time: std::time::Duration::from_millis(750),
                performance_ratio: 2.0,
                memory_usage: 2048,
                quality_score: 0.7,
            },
            contextual_info: ContextualInformation {
                query_complexity: QueryComplexity {
                    tokens: 8,
                    operators: 3,
                    nesting_depth: 2,
                    complexity_score: 0.8,
                },
                file_type: "python".to_string(),
                repository_characteristics: RepositoryCharacteristics {
                    size_loc: 50000,
                    language_distribution: HashMap::new(),
                    complexity_metrics: HashMap::new(),
                },
                ast_complexity: ASTComplexity {
                    node_count: 500,
                    max_depth: 8,
                    cyclomatic_complexity: 12.5,
                },
            },
            failure_symptoms: vec![],
            reproduction_info: ReproductionInformation {
                command_line: "".to_string(),
                working_directory: PathBuf::new(),
                environment_variables: HashMap::new(),
                input_files: vec![],
                expected_output: None,
                actual_output: None,
            },
            annotations: FailureAnnotations::default(),
        };

        let ml_sample = export_manager.convert_to_ml_sample(&failure_case).unwrap();
        
        assert_eq!(ml_sample.id, "ml-test-1");
        assert_eq!(ml_sample.target_performance_ratio, 2.0);
        assert_eq!(ml_sample.target_quality_score, 0.7);
        assert!(ml_sample.numeric_features.len() > 10);
        assert_eq!(ml_sample.categorical_features.get("tool_name"), Some(&"sripgrep".to_string()));
    }
}