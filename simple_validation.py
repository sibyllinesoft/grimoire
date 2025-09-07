#!/usr/bin/env python3
"""
Grimoire Tools Comprehensive Validation Framework
Executes real-world benchmarks and failure analysis on all Grimoire tools
"""

import os
import subprocess
import time
import json
import csv
import statistics
from datetime import datetime
from pathlib import Path
from typing import Dict, List, Optional, Tuple
import tempfile
import shutil

class GrimoireValidator:
    def __init__(self):
        self.grimoire_tools = [
            'sripgrep', 'scontext', 'spatch', 'simpact', 'sgraph',
            'shealth', 'sdoc', 'sdiffx', 'sqa', 'srefactor'
        ]
        
        self.baseline_tools = ['rg', 'ag', 'grep', 'find']
        
        # Create test directories
        self.test_data_dir = Path('validation_test_data')
        self.results_dir = Path('validation_results') 
        self.test_data_dir.mkdir(exist_ok=True)
        self.results_dir.mkdir(exist_ok=True)
        
        self.grimoire_bin_dir = Path('target/release')
        
    def generate_test_datasets(self) -> List[Dict]:
        """Generate realistic code samples from different languages"""
        print("📊 Generating realistic test datasets...")
        
        datasets = []
        
        # Rust web service
        rust_code = '''
use actix_web::{web, App, HttpResponse, HttpServer, Result, middleware::Logger};
use serde::{Deserialize, Serialize};
use sqlx::{Pool, Postgres};
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize)]
pub struct User {
    pub id: Uuid,
    pub name: String,
    pub email: String,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

pub async fn create_user(
    pool: web::Data<Pool<Postgres>>,
    req: web::Json<CreateUserRequest>,
) -> Result<HttpResponse> {
    let user_id = Uuid::new_v4();
    
    let result = sqlx::query!(
        r#"INSERT INTO users (id, name, email, created_at) VALUES ($1, $2, $3, $4)"#,
        user_id, req.name, req.email, chrono::Utc::now()
    ).execute(pool.get_ref()).await;
    
    match result {
        Ok(_) => {
            let user = User {
                id: user_id,
                name: req.name.clone(),
                email: req.email.clone(),
                created_at: chrono::Utc::now(),
            };
            Ok(HttpResponse::Created().json(user))
        }
        Err(e) => {
            eprintln!("Database error: {}", e);
            Ok(HttpResponse::InternalServerError().json("Failed to create user"))
        }
    }
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    env_logger::init();
    
    let database_url = std::env::var("DATABASE_URL")
        .expect("DATABASE_URL must be set");
    
    let pool = sqlx::postgres::PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .expect("Failed to connect to database");
    
    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(pool.clone()))
            .wrap(Logger::default())
            .route("/users", web::post().to(create_user))
            .route("/health", web::get().to(|| async { HttpResponse::Ok().json("healthy") }))
    })
    .bind("127.0.0.1:8080")?
    .run()
    .await
}
'''
        
        # Python ML service
        python_code = '''
import numpy as np
import pandas as pd
from sklearn.ensemble import RandomForestClassifier
from sklearn.model_selection import train_test_split
from sklearn.metrics import accuracy_score
import asyncio
import aiohttp
from typing import List, Dict, Optional
import logging
from dataclasses import dataclass
from datetime import datetime

@dataclass
class ModelConfig:
    n_estimators: int = 100
    max_depth: Optional[int] = None
    random_state: int = 42
    test_size: float = 0.2

@dataclass  
class PredictionRequest:
    features: List[float]
    model_version: str
    request_id: str
    timestamp: datetime

class MLModelService:
    def __init__(self, config: ModelConfig):
        self.config = config
        self.model = None
        self.feature_columns = None
        self.is_trained = False
        self.logger = self._setup_logging()
    
    def _setup_logging(self) -> logging.Logger:
        logging.basicConfig(level=logging.INFO)
        return logging.getLogger(__name__)
    
    async def train_model(self, data_path: str) -> Dict[str, float]:
        """Train the model with async data loading"""
        self.logger.info(f"Loading training data from {data_path}")
        
        df = await self._load_data_async(data_path)
        X = df.drop(['target'], axis=1)
        y = df['target']
        
        self.feature_columns = X.columns.tolist()
        
        X_train, X_test, y_train, y_test = train_test_split(
            X, y, test_size=self.config.test_size, 
            random_state=self.config.random_state
        )
        
        self.model = RandomForestClassifier(
            n_estimators=self.config.n_estimators,
            max_depth=self.config.max_depth,
            random_state=self.config.random_state
        )
        
        self.logger.info("Training model...")
        self.model.fit(X_train, y_train)
        
        y_pred = self.model.predict(X_test)
        accuracy = accuracy_score(y_test, y_pred)
        
        self.is_trained = True
        self.logger.info(f"Model trained with accuracy: {accuracy:.4f}")
        
        return {"accuracy": accuracy, "n_features": len(self.feature_columns)}

if __name__ == "__main__":
    asyncio.run(main())
'''
        
        # JavaScript React component
        js_code = '''
import React, { useState, useEffect, useCallback, useMemo } from 'react';
import { LineChart, Line, XAxis, YAxis, CartesianGrid, Tooltip } from 'recharts';
import { format, subDays } from 'date-fns';
import debounce from 'lodash.debounce';

interface MetricData {
  timestamp: string;
  value: number;
  category: string;
}

const Dashboard: React.FC = ({ apiEndpoint, refreshInterval = 30000 }) => {
  const [metrics, setMetrics] = useState<MetricData[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const debouncedFetchMetrics = useCallback(
    debounce(async () => {
      try {
        setLoading(true);
        setError(null);

        const response = await fetch(`${apiEndpoint}/metrics`, {
          headers: {
            'Authorization': `Bearer ${localStorage.getItem('authToken')}`,
            'Content-Type': 'application/json'
          }
        });

        if (!response.ok) {
          throw new Error(`HTTP error! status: ${response.status}`);
        }

        const data = await response.json();
        setMetrics(data.metrics || []);
      } catch (err) {
        console.error('Failed to fetch metrics:', err);
        setError(err instanceof Error ? err.message : 'Unknown error');
      } finally {
        setLoading(false);
      }
    }, 300),
    [apiEndpoint]
  );

  useEffect(() => {
    debouncedFetchMetrics();
    const interval = setInterval(debouncedFetchMetrics, refreshInterval);
    return () => clearInterval(interval);
  }, [debouncedFetchMetrics, refreshInterval]);

  if (loading && !metrics.length) {
    return <div className="loading">Loading dashboard...</div>;
  }

  if (error) {
    return <div className="error">Error: {error}</div>;
  }

  return (
    <div className="dashboard">
      <h1>Analytics Dashboard</h1>
      <LineChart width={800} height={400} data={metrics}>
        <CartesianGrid strokeDasharray="3 3" />
        <XAxis dataKey="timestamp" />
        <YAxis />
        <Tooltip />
        <Line type="monotone" dataKey="value" stroke="#8884d8" />
      </LineChart>
    </div>
  );
};

export default Dashboard;
'''
        
        # Go microservice
        go_code = '''
package main

import (
    "encoding/json"
    "net/http"
    "time"
    "github.com/gorilla/mux"
    "go.uber.org/zap"
)

type User struct {
    ID        uint      `json:"id"`
    Name      string    `json:"name"`
    Email     string    `json:"email"`
    CreatedAt time.Time `json:"created_at"`
}

type UserService struct {
    logger *zap.Logger
}

func (s *UserService) CreateUser(w http.ResponseWriter, r *http.Request) {
    var user User
    if err := json.NewDecoder(r.Body).Decode(&user); err != nil {
        s.logger.Error("Failed to decode request", zap.Error(err))
        http.Error(w, "Invalid request", http.StatusBadRequest)
        return
    }

    user.CreatedAt = time.Now()
    w.Header().Set("Content-Type", "application/json")
    w.WriteHeader(http.StatusCreated)
    json.NewEncoder(w).Encode(user)
}

func main() {
    logger, _ := zap.NewProduction()
    service := &UserService{logger: logger}
    
    r := mux.NewRouter()
    r.HandleFunc("/users", service.CreateUser).Methods("POST")
    
    http.ListenAndServe(":8080", r)
}
'''
        
        # Create test files
        test_files = [
            {'name': 'rust_web_service.rs', 'content': rust_code, 'language': 'rust'},
            {'name': 'ml_service.py', 'content': python_code, 'language': 'python'},
            {'name': 'dashboard.tsx', 'content': js_code, 'language': 'typescript'},
            {'name': 'user_service.go', 'content': go_code, 'language': 'go'},
        ]
        
        # Generate large log file
        log_content = ""
        for i in range(5000):
            level = "ERROR" if i % 20 == 0 else ("WARN" if i % 5 == 0 else "INFO")
            log_content += f"{datetime.now().isoformat()} [{level}] user_service - Processing request {i} status={'failed' if i % 15 == 0 else 'success'} duration={50 + i % 200}ms\\n"
        
        test_files.append({
            'name': 'application.log',
            'content': log_content,
            'language': 'log'
        })
        
        # Write all test files
        for file_info in test_files:
            file_path = self.test_data_dir / file_info['name']
            with open(file_path, 'w') as f:
                f.write(file_info['content'])
            
            datasets.append({
                'name': file_info['name'].split('.')[0],
                'language': file_info['language'],
                'file_path': str(file_path),
                'size_bytes': len(file_info['content']),
                'line_count': file_info['content'].count('\\n') + 1
            })
        
        print(f"✅ Generated {len(datasets)} test datasets")
        return datasets
    
    def create_search_queries(self) -> List[Dict]:
        """Create diverse search patterns for testing"""
        return [
            # Literal searches
            {'id': 'literal_async', 'type': 'literal', 'pattern': 'async', 'complexity': 1.0},
            {'id': 'literal_error', 'type': 'literal', 'pattern': 'Error', 'complexity': 1.0},
            {'id': 'literal_import', 'type': 'literal', 'pattern': 'import', 'complexity': 1.0},
            
            # Regex searches
            {'id': 'regex_function', 'type': 'regex', 'pattern': 'fn\\s+\\w+', 'complexity': 3.0},
            {'id': 'regex_sql_query', 'type': 'regex', 'pattern': '(SELECT|INSERT|UPDATE|DELETE)', 'complexity': 3.5},
            {'id': 'regex_error_handling', 'type': 'regex', 'pattern': '(Error|Exception).*\\(', 'complexity': 4.0},
            
            # Semantic searches (Grimoire-specific)
            {'id': 'semantic_auth', 'type': 'semantic', 'pattern': 'user authentication authorization', 'complexity': 5.0},
            {'id': 'semantic_database', 'type': 'semantic', 'pattern': 'database connection pooling', 'complexity': 5.0},
            {'id': 'semantic_async_processing', 'type': 'semantic', 'pattern': 'asynchronous request processing', 'complexity': 5.0},
            
            # Performance-critical patterns
            {'id': 'perf_loops', 'type': 'regex', 'pattern': 'for.*in.*{', 'complexity': 2.5},
            {'id': 'perf_memory', 'type': 'literal', 'pattern': 'malloc', 'complexity': 2.0},
        ]
    
    def run_tool_benchmark(self, tool_name: str, query: Dict, dataset: Dict) -> Dict:
        """Run a single tool benchmark and collect metrics"""
        start_time = time.time()
        
        if tool_name in self.grimoire_tools:
            result = self.run_grimoire_tool(tool_name, query, dataset)
        elif tool_name in self.baseline_tools:
            result = self.run_baseline_tool(tool_name, query, dataset)
        else:
            return self.create_error_result(tool_name, query, dataset, "Unknown tool")
        
        execution_time = (time.time() - start_time) * 1000  # Convert to ms
        result['execution_time_ms'] = execution_time
        
        return result
    
    def run_grimoire_tool(self, tool_name: str, query: Dict, dataset: Dict) -> Dict:
        """Execute a Grimoire tool with the given query on dataset"""
        tool_path = self.grimoire_bin_dir / tool_name
        
        if not tool_path.exists():
            return self.create_error_result(tool_name, query, dataset, f"Tool {tool_name} not found")
        
        try:
            cmd = [str(tool_path)]
            
            # Configure command based on tool type and query
            if tool_name == 'sripgrep':
                cmd.extend([query['pattern'], dataset['file_path']])
                if query['type'] == 'semantic':
                    cmd.append('--semantic')
            elif tool_name == 'scontext':
                cmd.extend([dataset['file_path'], '--query', query['pattern']])
            else:
                # Default: try with pattern and file
                cmd.extend([query['pattern'], dataset['file_path']])
            
            process = subprocess.run(
                cmd,
                capture_output=True,
                text=True,
                timeout=30  # 30 second timeout
            )
            
            matches_found = len(process.stdout.strip().split('\\n')) if process.stdout.strip() else 0
            
            return {
                'tool_name': tool_name,
                'query_id': query['id'],
                'dataset_name': dataset['name'],
                'matches_found': matches_found,
                'exit_code': process.returncode,
                'stdout_lines': matches_found,
                'stderr_output': process.stderr,
                'accuracy_score': self.calculate_accuracy_score(query, matches_found),
            }
            
        except subprocess.TimeoutExpired:
            return self.create_error_result(tool_name, query, dataset, "Timeout")
        except Exception as e:
            return self.create_error_result(tool_name, query, dataset, str(e))
    
    def run_baseline_tool(self, tool_name: str, query: Dict, dataset: Dict) -> Dict:
        """Execute a baseline tool for comparison"""
        
        # Skip semantic queries for baseline tools
        if query['type'] == 'semantic':
            return self.create_error_result(tool_name, query, dataset, "Semantic search not supported")
        
        try:
            if tool_name == 'rg':
                cmd = ['rg', query['pattern'], dataset['file_path']]
            elif tool_name == 'ag':
                cmd = ['ag', query['pattern'], dataset['file_path']]
            elif tool_name == 'grep':
                cmd = ['grep']
                if query['type'] == 'regex':
                    cmd.append('-E')
                cmd.extend([query['pattern'], dataset['file_path']])
            elif tool_name == 'find':
                cmd = ['find', str(Path(dataset['file_path']).parent), '-name', f"*{query['pattern']}*"]
            else:
                return self.create_error_result(tool_name, query, dataset, "Unknown baseline tool")
            
            process = subprocess.run(
                cmd,
                capture_output=True,
                text=True,
                timeout=30
            )
            
            matches_found = len(process.stdout.strip().split('\\n')) if process.stdout.strip() else 0
            
            return {
                'tool_name': tool_name,
                'query_id': query['id'],
                'dataset_name': dataset['name'],
                'matches_found': matches_found,
                'exit_code': process.returncode,
                'stdout_lines': matches_found,
                'stderr_output': process.stderr,
                'accuracy_score': self.calculate_accuracy_score(query, matches_found),
            }
            
        except subprocess.TimeoutExpired:
            return self.create_error_result(tool_name, query, dataset, "Timeout")
        except Exception as e:
            return self.create_error_result(tool_name, query, dataset, str(e))
    
    def calculate_accuracy_score(self, query: Dict, matches_found: int) -> float:
        """Calculate accuracy score based on expected results"""
        # Simplified heuristic scoring
        if query['type'] == 'literal':
            # Expect some matches for literal searches
            return 0.8 if matches_found > 0 else 0.2
        elif query['type'] == 'regex':
            # Regex should be more selective
            return 0.9 if 1 <= matches_found <= 20 else 0.3
        elif query['type'] == 'semantic':
            # Semantic should find relevant results
            return 0.9 if matches_found > 0 else 0.1
        else:
            return 0.5  # Default neutral score
    
    def create_error_result(self, tool_name: str, query: Dict, dataset: Dict, error: str) -> Dict:
        """Create a standardized error result"""
        return {
            'tool_name': tool_name,
            'query_id': query['id'],
            'dataset_name': dataset['name'],
            'matches_found': 0,
            'exit_code': -1,
            'stdout_lines': 0,
            'stderr_output': error,
            'accuracy_score': 0.0,
            'execution_time_ms': 0,
        }
    
    def run_comprehensive_validation(self) -> Dict:
        """Execute the complete validation suite"""
        print("🚀 Starting comprehensive validation...")
        
        test_run_id = f"validation_{datetime.now().strftime('%Y%m%d_%H%M%S')}"
        datasets = self.generate_test_datasets()
        queries = self.create_search_queries()
        
        results = []
        failure_cases = []
        
        # Calculate total tests
        total_tests = 0
        for tool in (self.grimoire_tools + self.baseline_tools):
            for query in queries:
                # Skip semantic for baseline tools
                if tool in self.baseline_tools and query['type'] == 'semantic':
                    continue
                total_tests += len(datasets)
        
        print(f"📊 Running {total_tests} total test combinations...")
        
        completed = 0
        
        # Test all combinations
        for tool in (self.grimoire_tools + self.baseline_tools):
            for query in queries:
                # Skip semantic queries for baseline tools
                if tool in self.baseline_tools and query['type'] == 'semantic':
                    continue
                
                for dataset in datasets:
                    result = self.run_tool_benchmark(tool, query, dataset)
                    results.append(result)
                    
                    # Track failures
                    if result['exit_code'] != 0 or result['accuracy_score'] < 0.3:
                        failure_cases.append({
                            'tool_name': tool,
                            'query_id': query['id'],
                            'dataset_name': dataset['name'],
                            'failure_type': 'execution_failure' if result['exit_code'] != 0 else 'low_accuracy',
                            'error_message': result['stderr_output'],
                            'root_cause': self.analyze_failure(result, query, dataset)
                        })
                    
                    completed += 1
                    if completed % 20 == 0:
                        print(f"📈 Progress: {completed}/{total_tests} tests completed")
        
        # Calculate performance summary
        successful_results = [r for r in results if r['exit_code'] == 0]
        execution_times = [r['execution_time_ms'] for r in results if 'execution_time_ms' in r]
        
        performance_summary = {
            'total_tests': len(results),
            'successful_tests': len(successful_results),
            'failed_tests': len(results) - len(successful_results),
            'success_rate': len(successful_results) / len(results) if results else 0,
            'avg_execution_time_ms': statistics.mean(execution_times) if execution_times else 0,
            'median_execution_time_ms': statistics.median(execution_times) if execution_times else 0,
            'p90_execution_time_ms': sorted(execution_times)[int(len(execution_times) * 0.9)] if execution_times else 0,
            'p99_execution_time_ms': sorted(execution_times)[int(len(execution_times) * 0.99)] if execution_times else 0,
        }
        
        return {
            'test_run_id': test_run_id,
            'timestamp': datetime.now().isoformat(),
            'datasets': datasets,
            'queries': queries,
            'results': results,
            'failure_cases': failure_cases,
            'performance_summary': performance_summary,
            'baseline_comparisons': self.generate_baseline_comparisons(results)
        }
    
    def analyze_failure(self, result: Dict, query: Dict, dataset: Dict) -> str:
        """Analyze failure and provide root cause hypothesis"""
        if result['exit_code'] != 0:
            if 'not found' in result['stderr_output']:
                return 'Tool executable not found'
            elif 'permission' in result['stderr_output']:
                return 'Permission denied accessing file or tool'
            elif 'timeout' in result['stderr_output'].lower():
                return 'Operation timed out - possibly inefficient algorithm'
            else:
                return f"Execution error: {result['stderr_output'][:100]}"
        else:
            return 'Low accuracy - pattern matching may be incorrect'
    
    def generate_baseline_comparisons(self, results: List[Dict]) -> Dict:
        """Compare Grimoire tools with baseline tools"""
        comparisons = {}
        
        # Group results by query and dataset
        result_groups = {}
        for result in results:
            key = f"{result['query_id']}_{result['dataset_name']}"
            if key not in result_groups:
                result_groups[key] = {'grimoire': [], 'baseline': []}
            
            if result['tool_name'] in self.grimoire_tools:
                result_groups[key]['grimoire'].append(result)
            else:
                result_groups[key]['baseline'].append(result)
        
        # Calculate comparisons
        for key, group in result_groups.items():
            for grimoire_result in group['grimoire']:
                for baseline_result in group['baseline']:
                    comp_key = f"{grimoire_result['tool_name']}_vs_{baseline_result['tool_name']}"
                    
                    perf_ratio = 1.0
                    if baseline_result.get('execution_time_ms', 0) > 0:
                        perf_ratio = grimoire_result.get('execution_time_ms', 0) / baseline_result['execution_time_ms']
                    
                    accuracy_diff = grimoire_result['accuracy_score'] - baseline_result['accuracy_score']
                    
                    comparisons[comp_key] = {
                        'grimoire_tool': grimoire_result['tool_name'],
                        'baseline_tool': baseline_result['tool_name'],
                        'performance_ratio': perf_ratio,
                        'accuracy_difference': accuracy_diff,
                        'grimoire_faster': perf_ratio < 1.0,
                        'grimoire_more_accurate': accuracy_diff > 0,
                    }
        
        return comparisons
    
    def export_results(self, validation_result: Dict):
        """Export validation results in multiple formats"""
        print("📤 Exporting validation results...")
        
        timestamp = validation_result['test_run_id']
        
        # Export comprehensive JSON
        json_path = self.results_dir / f"{timestamp}_comprehensive.json"
        with open(json_path, 'w') as f:
            json.dump(validation_result, f, indent=2)
        
        # Export results CSV for analysis
        csv_path = self.results_dir / f"{timestamp}_results.csv"
        with open(csv_path, 'w', newline='') as f:
            writer = csv.DictWriter(f, fieldnames=[
                'tool_name', 'query_id', 'query_type', 'dataset_name', 'dataset_language',
                'execution_time_ms', 'matches_found', 'accuracy_score', 'exit_code'
            ])
            writer.writeheader()
            
            for result in validation_result['results']:
                query = next(q for q in validation_result['queries'] if q['id'] == result['query_id'])
                dataset = next(d for d in validation_result['datasets'] if d['name'] == result['dataset_name'])
                
                writer.writerow({
                    'tool_name': result['tool_name'],
                    'query_id': result['query_id'],
                    'query_type': query['type'],
                    'dataset_name': result['dataset_name'],
                    'dataset_language': dataset['language'],
                    'execution_time_ms': result.get('execution_time_ms', 0),
                    'matches_found': result['matches_found'],
                    'accuracy_score': result['accuracy_score'],
                    'exit_code': result['exit_code']
                })
        
        # Export failure analysis
        failures_path = self.results_dir / f"{timestamp}_failures.json"
        with open(failures_path, 'w') as f:
            json.dump(validation_result['failure_cases'], f, indent=2)
        
        # Export baseline comparisons
        comparisons_path = self.results_dir / f"{timestamp}_comparisons.json"
        with open(comparisons_path, 'w') as f:
            json.dump(validation_result['baseline_comparisons'], f, indent=2)
        
        # Export summary report
        self.generate_summary_report(validation_result)
        
        print(f"✅ Results exported to {self.results_dir}")
    
    def generate_summary_report(self, validation_result: Dict):
        """Generate a comprehensive summary report"""
        timestamp = validation_result['test_run_id']
        report_path = self.results_dir / f"{timestamp}_summary_report.md"
        
        with open(report_path, 'w') as f:
            f.write(f"# Grimoire Tools Validation Report\\n")
            f.write(f"**Test Run ID:** {validation_result['test_run_id']}\\n")
            f.write(f"**Timestamp:** {validation_result['timestamp']}\\n\\n")
            
            # Performance Summary
            perf = validation_result['performance_summary']
            f.write(f"## Performance Summary\\n")
            f.write(f"- Total Tests: {perf['total_tests']}\\n")
            f.write(f"- Successful: {perf['successful_tests']} ({perf['success_rate']:.1%})\\n")
            f.write(f"- Failed: {perf['failed_tests']}\\n")
            f.write(f"- Average Execution Time: {perf['avg_execution_time_ms']:.2f}ms\\n")
            f.write(f"- P90 Execution Time: {perf['p90_execution_time_ms']:.2f}ms\\n")
            f.write(f"- P99 Execution Time: {perf['p99_execution_time_ms']:.2f}ms\\n\\n")
            
            # Failure Analysis
            if validation_result['failure_cases']:
                f.write(f"## Failure Analysis\\n")
                failure_types = {}
                for failure in validation_result['failure_cases']:
                    failure_type = failure['failure_type']
                    failure_types[failure_type] = failure_types.get(failure_type, 0) + 1
                
                for failure_type, count in failure_types.items():
                    f.write(f"- {failure_type}: {count} cases\\n")
                
                f.write("\\n### Top Failure Cases\\n")
                for i, failure in enumerate(validation_result['failure_cases'][:5]):
                    f.write(f"{i+1}. **{failure['tool_name']}** on {failure['dataset_name']} ({failure['query_id']}): {failure['root_cause']}\\n")
                f.write("\\n")
            
            # Baseline Comparisons
            if validation_result['baseline_comparisons']:
                f.write(f"## Baseline Comparison Summary\\n")
                comparisons = list(validation_result['baseline_comparisons'].values())
                
                faster_count = sum(1 for c in comparisons if c.get('grimoire_faster', False))
                more_accurate_count = sum(1 for c in comparisons if c.get('grimoire_more_accurate', False))
                
                f.write(f"- Grimoire tools faster in {faster_count}/{len(comparisons)} comparisons\\n")
                f.write(f"- Grimoire tools more accurate in {more_accurate_count}/{len(comparisons)} comparisons\\n")
                
                perf_ratios = [c['performance_ratio'] for c in comparisons if c['performance_ratio'] > 0]
                if perf_ratios:
                    median_ratio = statistics.median(perf_ratios)
                    f.write(f"- Median performance ratio: {median_ratio:.2f}x\\n")
                f.write("\\n")
            
            # Tool-specific Analysis
            f.write("## Tool-Specific Results\\n")
            tool_results = {}
            for result in validation_result['results']:
                tool = result['tool_name']
                if tool not in tool_results:
                    tool_results[tool] = {'total': 0, 'successful': 0, 'avg_time': []}
                
                tool_results[tool]['total'] += 1
                if result['exit_code'] == 0:
                    tool_results[tool]['successful'] += 1
                if 'execution_time_ms' in result:
                    tool_results[tool]['avg_time'].append(result['execution_time_ms'])
            
            for tool, stats in tool_results.items():
                success_rate = stats['successful'] / stats['total'] if stats['total'] > 0 else 0
                avg_time = statistics.mean(stats['avg_time']) if stats['avg_time'] else 0
                f.write(f"- **{tool}**: {success_rate:.1%} success rate, {avg_time:.2f}ms avg time\\n")
        
        print(f"📄 Summary report saved to {report_path}")

def main():
    print("🧪 Grimoire Tools Comprehensive Validation Framework")
    print("=" * 60)
    
    validator = GrimoireValidator()
    
    # Run comprehensive validation
    validation_result = validator.run_comprehensive_validation()
    
    # Export results
    validator.export_results(validation_result)
    
    # Print final summary
    perf = validation_result['performance_summary']
    print("\\n📊 VALIDATION COMPLETE")
    print("=" * 25)
    print(f"Test Run ID: {validation_result['test_run_id']}")
    print(f"Total Tests: {perf['total_tests']}")
    print(f"Success Rate: {perf['success_rate']:.1%}")
    print(f"Average Time: {perf['avg_execution_time_ms']:.2f}ms")
    print(f"Failures: {perf['failed_tests']}")
    
    if validation_result['failure_cases']:
        print(f"\\n❌ TOP FAILURE PATTERNS:")
        failure_types = {}
        for failure in validation_result['failure_cases']:
            failure_types[failure['failure_type']] = failure_types.get(failure['failure_type'], 0) + 1
        
        for failure_type, count in sorted(failure_types.items(), key=lambda x: x[1], reverse=True)[:3]:
            print(f"  • {failure_type}: {count} cases")
    
    # Baseline comparison summary
    if validation_result['baseline_comparisons']:
        comparisons = list(validation_result['baseline_comparisons'].values())
        faster_count = sum(1 for c in comparisons if c.get('grimoire_faster', False))
        print(f"\\n⚖️  BASELINE COMPARISON:")
        print(f"  • Grimoire faster: {faster_count}/{len(comparisons)} comparisons")
        
        perf_ratios = [c['performance_ratio'] for c in comparisons if c['performance_ratio'] > 0]
        if perf_ratios:
            median_ratio = statistics.median(perf_ratios)
            if median_ratio < 1.0:
                print(f"  • Grimoire is {1/median_ratio:.1f}x faster on average")
            else:
                print(f"  • Baseline tools are {median_ratio:.1f}x faster on average")
    
    print(f"\\n✅ All results saved to: validation_results/")

if __name__ == "__main__":
    main()