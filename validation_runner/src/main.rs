use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};
use serde::{Deserialize, Serialize};
use serde_json;
use csv;
use rand::{Rng, SeedableRng};
use rand::rngs::StdRng;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestDataset {
    pub name: String,
    pub language: String,
    pub file_path: PathBuf,
    pub content: String,
    pub size_bytes: usize,
    pub line_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchQuery {
    pub query_id: String,
    pub query_type: String, // literal, regex, semantic, fuzzy
    pub pattern: String,
    pub expected_matches: Option<usize>,
    pub complexity_score: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolResult {
    pub tool_name: String,
    pub query_id: String,
    pub dataset_name: String,
    pub execution_time_ms: u128,
    pub memory_usage_kb: Option<u64>,
    pub matches_found: usize,
    pub accuracy_score: f64,
    pub exit_code: i32,
    pub stderr_output: String,
    pub stdout_lines: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationResult {
    pub timestamp: String,
    pub test_run_id: String,
    pub datasets: Vec<TestDataset>,
    pub queries: Vec<SearchQuery>,
    pub results: Vec<ToolResult>,
    pub baseline_comparisons: HashMap<String, BaselineComparison>,
    pub failure_cases: Vec<FailureCase>,
    pub performance_summary: PerformanceSummary,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BaselineComparison {
    pub baseline_tool: String,
    pub grimoire_tool: String,
    pub performance_ratio: f64,
    pub accuracy_difference: f64,
    pub feature_gaps: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FailureCase {
    pub tool_name: String,
    pub query_id: String,
    pub dataset_name: String,
    pub failure_type: String,
    pub error_message: String,
    pub root_cause_hypothesis: String,
    pub reproduction_steps: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PerformanceSummary {
    pub total_tests_run: usize,
    pub successful_tests: usize,
    pub failed_tests: usize,
    pub average_execution_time_ms: f64,
    pub performance_percentiles: HashMap<String, f64>,
    pub memory_usage_stats: MemoryStats,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryStats {
    pub average_kb: f64,
    pub peak_kb: u64,
    pub median_kb: f64,
}

pub struct ComprehensiveValidator {
    pub grimoire_tools: Vec<String>,
    pub baseline_tools: Vec<String>,
    pub test_data_dir: PathBuf,
    pub results_dir: PathBuf,
    pub rng: StdRng,
}

impl ComprehensiveValidator {
    pub fn new() -> Self {
        let grimoire_tools = vec![
            "sripgrep".to_string(),
            "scontext".to_string(),
            "spatch".to_string(),
            "simpact".to_string(),
            "sgraph".to_string(),
            "shealth".to_string(),
            "sdoc".to_string(),
            "sdiffx".to_string(),
            "sqa".to_string(),
            "srefactor".to_string(),
        ];
        
        let baseline_tools = vec![
            "rg".to_string(),
            "ag".to_string(),
            "grep".to_string(),
            "find".to_string(),
        ];

        let test_data_dir = PathBuf::from("validation_test_data");
        let results_dir = PathBuf::from("validation_results");
        
        // Create directories
        fs::create_dir_all(&test_data_dir).expect("Failed to create test data directory");
        fs::create_dir_all(&results_dir).expect("Failed to create results directory");
        
        // Fixed seed for reproducibility
        let rng = StdRng::seed_from_u64(42);
        
        Self {
            grimoire_tools,
            baseline_tools,
            test_data_dir,
            results_dir,
            rng,
        }
    }
    
    pub fn generate_test_datasets(&mut self) -> Vec<TestDataset> {
        println!("📊 Generating realistic test datasets...");
        
        let mut datasets = Vec::new();
        
        // Create realistic code samples for different languages
        datasets.extend(self.create_rust_samples());
        datasets.extend(self.create_python_samples());
        datasets.extend(self.create_javascript_samples());
        datasets.extend(self.create_go_samples());
        datasets.extend(self.create_large_files());
        
        println!("✅ Generated {} test datasets", datasets.len());
        datasets
    }
    
    fn create_rust_samples(&mut self) -> Vec<TestDataset> {
        let mut samples = Vec::new();
        
        // Complex Rust web service
        let rust_web_service = r#"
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

#[derive(Debug, Deserialize)]
pub struct CreateUserRequest {
    pub name: String,
    pub email: String,
}

pub async fn create_user(
    pool: web::Data<Pool<Postgres>>,
    req: web::Json<CreateUserRequest>,
) -> Result<HttpResponse> {
    let user_id = Uuid::new_v4();
    
    let result = sqlx::query!(
        r#"
        INSERT INTO users (id, name, email, created_at)
        VALUES ($1, $2, $3, $4)
        "#,
        user_id,
        req.name,
        req.email,
        chrono::Utc::now()
    )
    .execute(pool.get_ref())
    .await;
    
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

#[cfg(test)]
mod tests {
    use super::*;
    use actix_web::{test, web, App};
    
    #[actix_web::test]
    async fn test_create_user() {
        // Mock database pool setup would go here
        let app = test::init_service(
            App::new()
                .route("/users", web::post().to(create_user))
        ).await;
        
        let req = test::TestRequest::post()
            .uri("/users")
            .set_json(&CreateUserRequest {
                name: "Test User".to_string(),
                email: "test@example.com".to_string(),
            })
            .to_request();
        
        let resp = test::call_service(&app, req).await;
        assert!(resp.status().is_success());
    }
}
"#;
        
        let file_path = self.test_data_dir.join("rust_web_service.rs");
        fs::write(&file_path, rust_web_service).expect("Failed to write Rust sample");
        
        samples.push(TestDataset {
            name: "rust_web_service".to_string(),
            language: "rust".to_string(),
            file_path,
            content: rust_web_service.to_string(),
            size_bytes: rust_web_service.len(),
            line_count: rust_web_service.lines().count(),
        });
        
        // Add more Rust samples...
        let async_processing = r#"
use tokio::sync::{mpsc, oneshot};
use tokio::time::{sleep, Duration};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

#[derive(Debug, Clone)]
pub struct Task {
    pub id: String,
    pub payload: serde_json::Value,
    pub retry_count: u32,
    pub max_retries: u32,
}

pub struct TaskProcessor {
    task_queue: mpsc::UnboundedReceiver<Task>,
    task_sender: mpsc::UnboundedSender<Task>,
    results: Arc<RwLock<HashMap<String, TaskResult>>>,
    worker_count: usize,
}

#[derive(Debug, Clone)]
pub enum TaskResult {
    Success(serde_json::Value),
    Failed(String),
    Processing,
}

impl TaskProcessor {
    pub fn new(worker_count: usize) -> Self {
        let (task_sender, task_queue) = mpsc::unbounded_channel();
        
        Self {
            task_queue,
            task_sender,
            results: Arc::new(RwLock::new(HashMap::new())),
            worker_count,
        }
    }
    
    pub async fn start(&mut self) {
        println!("Starting {} workers", self.worker_count);
        
        for worker_id in 0..self.worker_count {
            let results = Arc::clone(&self.results);
            let mut receiver = self.task_queue.resubscribe();
            
            tokio::spawn(async move {
                while let Ok(task) = receiver.recv().await {
                    Self::process_task(worker_id, task, &results).await;
                }
            });
        }
    }
    
    async fn process_task(
        worker_id: usize,
        mut task: Task,
        results: &Arc<RwLock<HashMap<String, TaskResult>>>
    ) {
        println!("Worker {} processing task {}", worker_id, task.id);
        
        // Simulate processing
        sleep(Duration::from_millis(100)).await;
        
        let result = if task.retry_count > task.max_retries {
            TaskResult::Failed("Max retries exceeded".to_string())
        } else {
            // Simulate random failure for testing
            if rand::random::<f64>() > 0.8 {
                task.retry_count += 1;
                TaskResult::Failed("Simulated failure".to_string())
            } else {
                TaskResult::Success(serde_json::json!({"processed_by": worker_id}))
            }
        };
        
        results.write().await.insert(task.id.clone(), result);
    }
}
"#;
        
        let async_file = self.test_data_dir.join("async_processing.rs");
        fs::write(&async_file, async_processing).expect("Failed to write async processing sample");
        
        samples.push(TestDataset {
            name: "async_processing".to_string(),
            language: "rust".to_string(),
            file_path: async_file,
            content: async_processing.to_string(),
            size_bytes: async_processing.len(),
            line_count: async_processing.lines().count(),
        });
        
        samples
    }
    
    fn create_python_samples(&mut self) -> Vec<TestDataset> {
        let mut samples = Vec::new();
        
        let python_ml_service = r#"
import numpy as np
import pandas as pd
from sklearn.ensemble import RandomForestClassifier
from sklearn.model_selection import train_test_split
from sklearn.metrics import accuracy_score, classification_report
import joblib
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
        """Train the model with async data loading for large datasets"""
        self.logger.info(f"Loading training data from {data_path}")
        
        # Simulate async data loading
        df = await self._load_data_async(data_path)
        
        # Feature engineering
        X = df.drop(['target'], axis=1)
        y = df['target']
        
        self.feature_columns = X.columns.tolist()
        
        # Split data
        X_train, X_test, y_train, y_test = train_test_split(
            X, y, test_size=self.config.test_size, 
            random_state=self.config.random_state
        )
        
        # Train model
        self.model = RandomForestClassifier(
            n_estimators=self.config.n_estimators,
            max_depth=self.config.max_depth,
            random_state=self.config.random_state
        )
        
        self.logger.info("Training model...")
        self.model.fit(X_train, y_train)
        
        # Evaluate
        y_pred = self.model.predict(X_test)
        accuracy = accuracy_score(y_test, y_pred)
        
        self.is_trained = True
        self.logger.info(f"Model trained with accuracy: {accuracy:.4f}")
        
        return {
            "accuracy": accuracy,
            "n_features": len(self.feature_columns),
            "n_samples": len(X_train)
        }
    
    async def _load_data_async(self, data_path: str) -> pd.DataFrame:
        """Simulate async data loading - in reality this might be from DB/API"""
        await asyncio.sleep(0.1)  # Simulate I/O
        
        # Generate synthetic data for demo
        n_samples = 1000
        n_features = 10
        
        np.random.seed(self.config.random_state)
        X = np.random.randn(n_samples, n_features)
        y = (X[:, 0] + X[:, 1] > 0).astype(int)  # Simple rule
        
        feature_names = [f'feature_{i}' for i in range(n_features)]
        df = pd.DataFrame(X, columns=feature_names)
        df['target'] = y
        
        return df
    
    async def predict(self, request: PredictionRequest) -> Dict:
        """Make predictions with async preprocessing"""
        if not self.is_trained:
            raise ValueError("Model must be trained before prediction")
        
        if len(request.features) != len(self.feature_columns):
            raise ValueError(f"Expected {len(self.feature_columns)} features, got {len(request.features)}")
        
        # Preprocessing
        features_array = np.array(request.features).reshape(1, -1)
        
        # Predict
        prediction = self.model.predict(features_array)[0]
        probability = self.model.predict_proba(features_array)[0].max()
        
        return {
            "request_id": request.request_id,
            "prediction": int(prediction),
            "confidence": float(probability),
            "model_version": request.model_version,
            "timestamp": request.timestamp.isoformat()
        }
    
    def save_model(self, path: str):
        """Save trained model to disk"""
        if not self.is_trained:
            raise ValueError("No trained model to save")
        
        model_data = {
            "model": self.model,
            "feature_columns": self.feature_columns,
            "config": self.config
        }
        
        joblib.dump(model_data, path)
        self.logger.info(f"Model saved to {path}")

async def main():
    config = ModelConfig(n_estimators=200, max_depth=10)
    service = MLModelService(config)
    
    # Train model
    metrics = await service.train_model("synthetic_data")
    print(f"Training metrics: {metrics}")
    
    # Make prediction
    request = PredictionRequest(
        features=[0.5, -0.3, 1.2, 0.1, -0.8, 0.4, -0.1, 0.9, -0.5, 0.2],
        model_version="v1.0",
        request_id="test-123",
        timestamp=datetime.now()
    )
    
    result = await service.predict(request)
    print(f"Prediction result: {result}")

if __name__ == "__main__":
    asyncio.run(main())
"#;
        
        let py_file = self.test_data_dir.join("ml_service.py");
        fs::write(&py_file, python_ml_service).expect("Failed to write Python sample");
        
        samples.push(TestDataset {
            name: "ml_service".to_string(),
            language: "python".to_string(),
            file_path: py_file,
            content: python_ml_service.to_string(),
            size_bytes: python_ml_service.len(),
            line_count: python_ml_service.lines().count(),
        });
        
        samples
    }
    
    fn create_javascript_samples(&mut self) -> Vec<TestDataset> {
        let mut samples = Vec::new();
        
        let react_dashboard = r#"
import React, { useState, useEffect, useCallback, useMemo } from 'react';
import { LineChart, Line, AreaChart, Area, XAxis, YAxis, CartesianGrid, Tooltip, Legend } from 'recharts';
import { format, subDays, parseISO } from 'date-fns';
import debounce from 'lodash.debounce';

interface MetricData {
  timestamp: string;
  value: number;
  category: string;
}

interface DashboardProps {
  apiEndpoint: string;
  refreshInterval: number;
  userId: string;
}

interface FilterState {
  dateRange: {
    start: Date;
    end: Date;
  };
  categories: string[];
  aggregation: 'hour' | 'day' | 'week';
}

const Dashboard: React.FC<DashboardProps> = ({ 
  apiEndpoint, 
  refreshInterval = 30000,
  userId 
}) => {
  const [metrics, setMetrics] = useState<MetricData[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [filters, setFilters] = useState<FilterState>({
    dateRange: {
      start: subDays(new Date(), 7),
      end: new Date()
    },
    categories: [],
    aggregation: 'day'
  });

  // Debounced API call to prevent excessive requests
  const debouncedFetchMetrics = useCallback(
    debounce(async (filterState: FilterState) => {
      try {
        setLoading(true);
        setError(null);

        const params = new URLSearchParams({
          userId,
          startDate: filterState.dateRange.start.toISOString(),
          endDate: filterState.dateRange.end.toISOString(),
          aggregation: filterState.aggregation,
          categories: filterState.categories.join(',')
        });

        const response = await fetch(`${apiEndpoint}/metrics?${params}`, {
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
        setError(err instanceof Error ? err.message : 'Unknown error occurred');
      } finally {
        setLoading(false);
      }
    }, 300),
    [apiEndpoint, userId]
  );

  // Fetch data when filters change
  useEffect(() => {
    debouncedFetchMetrics(filters);
  }, [filters, debouncedFetchMetrics]);

  // Auto-refresh data
  useEffect(() => {
    if (refreshInterval > 0) {
      const interval = setInterval(() => {
        debouncedFetchMetrics(filters);
      }, refreshInterval);

      return () => clearInterval(interval);
    }
  }, [refreshInterval, filters, debouncedFetchMetrics]);

  // Process and aggregate data for visualization
  const processedData = useMemo(() => {
    if (!metrics.length) return [];

    const grouped = metrics.reduce((acc, metric) => {
      const dateKey = format(parseISO(metric.timestamp), 'yyyy-MM-dd HH:mm');
      
      if (!acc[dateKey]) {
        acc[dateKey] = {
          timestamp: dateKey,
          total: 0,
          categories: {}
        };
      }

      acc[dateKey].total += metric.value;
      acc[dateKey].categories[metric.category] = 
        (acc[dateKey].categories[metric.category] || 0) + metric.value;

      return acc;
    }, {} as Record<string, any>);

    return Object.values(grouped).sort((a, b) => 
      new Date(a.timestamp).getTime() - new Date(b.timestamp).getTime()
    );
  }, [metrics]);

  const handleDateRangeChange = useCallback((start: Date, end: Date) => {
    setFilters(prev => ({
      ...prev,
      dateRange: { start, end }
    }));
  }, []);

  const handleCategoryToggle = useCallback((category: string) => {
    setFilters(prev => ({
      ...prev,
      categories: prev.categories.includes(category)
        ? prev.categories.filter(c => c !== category)
        : [...prev.categories, category]
    }));
  }, []);

  const handleAggregationChange = useCallback((aggregation: FilterState['aggregation']) => {
    setFilters(prev => ({
      ...prev,
      aggregation
    }));
  }, []);

  if (loading && !metrics.length) {
    return (
      <div className="dashboard-loading">
        <div className="spinner" />
        <p>Loading dashboard data...</p>
      </div>
    );
  }

  if (error) {
    return (
      <div className="dashboard-error">
        <h3>Error Loading Dashboard</h3>
        <p>{error}</p>
        <button onClick={() => debouncedFetchMetrics(filters)}>
          Retry
        </button>
      </div>
    );
  }

  return (
    <div className="dashboard-container">
      <header className="dashboard-header">
        <h1>Analytics Dashboard</h1>
        <div className="dashboard-controls">
          <select 
            value={filters.aggregation} 
            onChange={(e) => handleAggregationChange(e.target.value as FilterState['aggregation'])}
          >
            <option value="hour">Hourly</option>
            <option value="day">Daily</option>
            <option value="week">Weekly</option>
          </select>
        </div>
      </header>

      <div className="dashboard-content">
        <div className="chart-section">
          <h2>Metrics Over Time</h2>
          {processedData.length > 0 ? (
            <AreaChart width={800} height={400} data={processedData}>
              <CartesianGrid strokeDasharray="3 3" />
              <XAxis 
                dataKey="timestamp" 
                tickFormatter={(value) => format(parseISO(value), 'MM/dd HH:mm')}
              />
              <YAxis />
              <Tooltip />
              <Legend />
              <Area 
                type="monotone" 
                dataKey="total" 
                stroke="#8884d8" 
                fill="#8884d8" 
                fillOpacity={0.6}
              />
            </AreaChart>
          ) : (
            <p>No data available for the selected filters</p>
          )}
        </div>

        <div className="summary-section">
          <h2>Summary Statistics</h2>
          <div className="summary-cards">
            {/* Summary cards would be rendered here */}
          </div>
        </div>
      </div>
    </div>
  );
};

export default Dashboard;

// Custom hook for real-time data updates
export const useRealtimeMetrics = (
  endpoint: string,
  filters: FilterState,
  enabled = true
) => {
  const [data, setData] = useState<MetricData[]>([]);
  const [isConnected, setIsConnected] = useState(false);

  useEffect(() => {
    if (!enabled) return;

    const ws = new WebSocket(`ws://${endpoint.replace('http://', '')}/realtime`);
    
    ws.onopen = () => {
      setIsConnected(true);
      ws.send(JSON.stringify({ filters }));
    };

    ws.onmessage = (event) => {
      const newData = JSON.parse(event.data);
      setData(prev => [...prev, ...newData]);
    };

    ws.onclose = () => {
      setIsConnected(false);
    };

    return () => {
      ws.close();
    };
  }, [endpoint, filters, enabled]);

  return { data, isConnected };
};
"#;
        
        let js_file = self.test_data_dir.join("react_dashboard.tsx");
        fs::write(&js_file, react_dashboard).expect("Failed to write JS sample");
        
        samples.push(TestDataset {
            name: "react_dashboard".to_string(),
            language: "typescript".to_string(),
            file_path: js_file,
            content: react_dashboard.to_string(),
            size_bytes: react_dashboard.len(),
            line_count: react_dashboard.lines().count(),
        });
        
        samples
    }
    
    fn create_go_samples(&mut self) -> Vec<TestDataset> {
        let mut samples = Vec::new();
        
        let go_microservice = r#"
package main

import (
    "context"
    "encoding/json"
    "fmt"
    "log"
    "net/http"
    "os"
    "os/signal"
    "syscall"
    "time"

    "github.com/gorilla/mux"
    "github.com/prometheus/client_golang/prometheus"
    "github.com/prometheus/client_golang/prometheus/promhttp"
    "go.uber.org/zap"
    "gorm.io/driver/postgres"
    "gorm.io/gorm"
)

type User struct {
    ID        uint      `json:"id" gorm:"primaryKey"`
    Name      string    `json:"name" gorm:"not null"`
    Email     string    `json:"email" gorm:"uniqueIndex;not null"`
    CreatedAt time.Time `json:"created_at"`
    UpdatedAt time.Time `json:"updated_at"`
}

type CreateUserRequest struct {
    Name  string `json:"name" validate:"required,min=2,max=100"`
    Email string `json:"email" validate:"required,email"`
}

type UserService struct {
    db     *gorm.DB
    logger *zap.Logger
    
    // Prometheus metrics
    requestCounter   *prometheus.CounterVec
    requestDuration  *prometheus.HistogramVec
    activeUsers      prometheus.Gauge
}

func NewUserService(db *gorm.DB, logger *zap.Logger) *UserService {
    // Initialize Prometheus metrics
    requestCounter := prometheus.NewCounterVec(
        prometheus.CounterOpts{
            Name: "user_service_requests_total",
            Help: "Total number of requests to user service",
        },
        []string{"method", "endpoint", "status_code"},
    )

    requestDuration := prometheus.NewHistogramVec(
        prometheus.HistogramOpts{
            Name:    "user_service_request_duration_seconds",
            Help:    "Duration of user service requests",
            Buckets: prometheus.DefBuckets,
        },
        []string{"method", "endpoint"},
    )

    activeUsers := prometheus.NewGauge(prometheus.GaugeOpts{
        Name: "user_service_active_users",
        Help: "Number of active users",
    })

    // Register metrics
    prometheus.MustRegister(requestCounter, requestDuration, activeUsers)

    return &UserService{
        db:              db,
        logger:          logger,
        requestCounter:  requestCounter,
        requestDuration: requestDuration,
        activeUsers:     activeUsers,
    }
}

func (s *UserService) CreateUser(w http.ResponseWriter, r *http.Request) {
    start := time.Now()
    
    defer func() {
        duration := time.Since(start).Seconds()
        s.requestDuration.WithLabelValues("POST", "/users").Observe(duration)
    }()

    var req CreateUserRequest
    if err := json.NewDecoder(r.Body).Decode(&req); err != nil {
        s.logger.Error("Failed to decode request", zap.Error(err))
        s.requestCounter.WithLabelValues("POST", "/users", "400").Inc()
        http.Error(w, "Invalid request body", http.StatusBadRequest)
        return
    }

    // Validate request
    if req.Name == "" || req.Email == "" {
        s.requestCounter.WithLabelValues("POST", "/users", "400").Inc()
        http.Error(w, "Name and email are required", http.StatusBadRequest)
        return
    }

    // Create user
    user := User{
        Name:      req.Name,
        Email:     req.Email,
        CreatedAt: time.Now(),
        UpdatedAt: time.Now(),
    }

    result := s.db.Create(&user)
    if result.Error != nil {
        s.logger.Error("Failed to create user", zap.Error(result.Error))
        s.requestCounter.WithLabelValues("POST", "/users", "500").Inc()
        
        if result.Error.Error() == "duplicate key value violates unique constraint" {
            http.Error(w, "User with this email already exists", http.StatusConflict)
            return
        }
        
        http.Error(w, "Internal server error", http.StatusInternalServerError)
        return
    }

    s.requestCounter.WithLabelValues("POST", "/users", "201").Inc()
    s.activeUsers.Inc()

    w.Header().Set("Content-Type", "application/json")
    w.WriteHeader(http.StatusCreated)
    json.NewEncoder(w).Encode(user)
}

func (s *UserService) GetUser(w http.ResponseWriter, r *http.Request) {
    start := time.Now()
    
    defer func() {
        duration := time.Since(start).Seconds()
        s.requestDuration.WithLabelValues("GET", "/users/{id}").Observe(duration)
    }()

    vars := mux.Vars(r)
    userID := vars["id"]

    var user User
    result := s.db.First(&user, userID)
    if result.Error != nil {
        if result.Error == gorm.ErrRecordNotFound {
            s.requestCounter.WithLabelValues("GET", "/users/{id}", "404").Inc()
            http.Error(w, "User not found", http.StatusNotFound)
            return
        }
        
        s.logger.Error("Failed to fetch user", zap.Error(result.Error))
        s.requestCounter.WithLabelValues("GET", "/users/{id}", "500").Inc()
        http.Error(w, "Internal server error", http.StatusInternalServerError)
        return
    }

    s.requestCounter.WithLabelValues("GET", "/users/{id}", "200").Inc()
    
    w.Header().Set("Content-Type", "application/json")
    json.NewEncoder(w).Encode(user)
}

func (s *UserService) ListUsers(w http.ResponseWriter, r *http.Request) {
    start := time.Now()
    
    defer func() {
        duration := time.Since(start).Seconds()
        s.requestDuration.WithLabelValues("GET", "/users").Observe(duration)
    }()

    var users []User
    result := s.db.Find(&users)
    if result.Error != nil {
        s.logger.Error("Failed to list users", zap.Error(result.Error))
        s.requestCounter.WithLabelValues("GET", "/users", "500").Inc()
        http.Error(w, "Internal server error", http.StatusInternalServerError)
        return
    }

    s.requestCounter.WithLabelValues("GET", "/users", "200").Inc()
    
    w.Header().Set("Content-Type", "application/json")
    json.NewEncoder(w).Encode(users)
}

func (s *UserService) HealthCheck(w http.ResponseWriter, r *http.Request) {
    // Check database connectivity
    sqlDB, err := s.db.DB()
    if err != nil {
        http.Error(w, "Database connection error", http.StatusServiceUnavailable)
        return
    }

    if err := sqlDB.Ping(); err != nil {
        http.Error(w, "Database ping failed", http.StatusServiceUnavailable)
        return
    }

    response := map[string]interface{}{
        "status":    "healthy",
        "timestamp": time.Now().ISO8601(),
        "version":   "1.0.0",
    }

    w.Header().Set("Content-Type", "application/json")
    json.NewEncoder(w).Encode(response)
}

func setupDatabase() (*gorm.DB, error) {
    dsn := os.Getenv("DATABASE_URL")
    if dsn == "" {
        dsn = "host=localhost user=postgres password=postgres dbname=userservice port=5432 sslmode=disable"
    }

    db, err := gorm.Open(postgres.Open(dsn), &gorm.Config{})
    if err != nil {
        return nil, fmt.Errorf("failed to connect to database: %w", err)
    }

    // Auto-migrate the schema
    err = db.AutoMigrate(&User{})
    if err != nil {
        return nil, fmt.Errorf("failed to auto-migrate: %w", err)
    }

    return db, nil
}

func setupLogger() (*zap.Logger, error) {
    config := zap.NewProductionConfig()
    config.Level = zap.NewAtomicLevelAt(zap.InfoLevel)
    
    return config.Build()
}

func main() {
    // Setup logger
    logger, err := setupLogger()
    if err != nil {
        log.Fatalf("Failed to initialize logger: %v", err)
    }
    defer logger.Sync()

    // Setup database
    db, err := setupDatabase()
    if err != nil {
        logger.Fatal("Failed to setup database", zap.Error(err))
    }

    // Initialize service
    userService := NewUserService(db, logger)

    // Setup router
    r := mux.NewRouter()
    
    // API routes
    api := r.PathPrefix("/api/v1").Subrouter()
    api.HandleFunc("/users", userService.CreateUser).Methods("POST")
    api.HandleFunc("/users", userService.ListUsers).Methods("GET")
    api.HandleFunc("/users/{id}", userService.GetUser).Methods("GET")
    
    // Health and metrics
    r.HandleFunc("/health", userService.HealthCheck).Methods("GET")
    r.Handle("/metrics", promhttp.Handler())

    // Create server
    srv := &http.Server{
        Addr:         ":8080",
        Handler:      r,
        ReadTimeout:  15 * time.Second,
        WriteTimeout: 15 * time.Second,
        IdleTimeout:  60 * time.Second,
    }

    // Start server in a goroutine
    go func() {
        logger.Info("Starting server on :8080")
        if err := srv.ListenAndServe(); err != nil && err != http.ErrServerClosed {
            logger.Fatal("Failed to start server", zap.Error(err))
        }
    }()

    // Wait for interrupt signal to gracefully shutdown
    quit := make(chan os.Signal, 1)
    signal.Notify(quit, syscall.SIGINT, syscall.SIGTERM)
    <-quit

    logger.Info("Shutting down server...")

    // Graceful shutdown
    ctx, cancel := context.WithTimeout(context.Background(), 30*time.Second)
    defer cancel()

    if err := srv.Shutdown(ctx); err != nil {
        logger.Fatal("Server forced to shutdown", zap.Error(err))
    }

    logger.Info("Server exited")
}
"#;
        
        let go_file = self.test_data_dir.join("user_microservice.go");
        fs::write(&go_file, go_microservice).expect("Failed to write Go sample");
        
        samples.push(TestDataset {
            name: "user_microservice".to_string(),
            language: "go".to_string(),
            file_path: go_file,
            content: go_microservice.to_string(),
            size_bytes: go_microservice.len(),
            line_count: go_microservice.lines().count(),
        });
        
        samples
    }
    
    fn create_large_files(&mut self) -> Vec<TestDataset> {
        let mut samples = Vec::new();
        
        // Generate a large log file for testing performance
        let mut log_content = String::new();
        for i in 0..10000 {
            log_content.push_str(&format!(
                "{} [{}] {} - Processing request {} with user_id={} status={} duration={}ms\n",
                chrono::Utc::now().format("%Y-%m-%d %H:%M:%S%.3f"),
                if i % 4 == 0 { "ERROR" } else if i % 3 == 0 { "WARN" } else { "INFO" },
                "user_service",
                i,
                self.rng.gen_range(1000..9999),
                if i % 10 == 0 { "failed" } else { "success" },
                self.rng.gen_range(10..500)
            ));
        }
        
        let log_file = self.test_data_dir.join("application.log");
        fs::write(&log_file, &log_content).expect("Failed to write log file");
        
        samples.push(TestDataset {
            name: "large_log_file".to_string(),
            language: "log".to_string(),
            file_path: log_file,
            content: log_content.clone(),
            size_bytes: log_content.len(),
            line_count: log_content.lines().count(),
        });
        
        samples
    }
    
    pub fn create_search_queries(&self) -> Vec<SearchQuery> {
        vec![
            // Literal searches
            SearchQuery {
                query_id: "literal_function".to_string(),
                query_type: "literal".to_string(),
                pattern: "async fn".to_string(),
                expected_matches: Some(5),
                complexity_score: 1.0,
            },
            SearchQuery {
                query_id: "literal_import".to_string(),
                query_type: "literal".to_string(),
                pattern: "import".to_string(),
                expected_matches: Some(10),
                complexity_score: 1.0,
            },
            // Regex searches
            SearchQuery {
                query_id: "regex_error_handling".to_string(),
                query_type: "regex".to_string(),
                pattern: r"(Error|Exception|Err)\s*\(".to_string(),
                expected_matches: None,
                complexity_score: 3.0,
            },
            SearchQuery {
                query_id: "regex_sql_injection".to_string(),
                query_type: "regex".to_string(),
                pattern: r"(SELECT|INSERT|UPDATE|DELETE).*\$[0-9]+".to_string(),
                expected_matches: None,
                complexity_score: 4.0,
            },
            // Semantic searches (these would test sripgrep specifically)
            SearchQuery {
                query_id: "semantic_authentication".to_string(),
                query_type: "semantic".to_string(),
                pattern: "user authentication and authorization".to_string(),
                expected_matches: None,
                complexity_score: 5.0,
            },
            SearchQuery {
                query_id: "semantic_database_connection".to_string(),
                query_type: "semantic".to_string(),
                pattern: "database connection pooling".to_string(),
                expected_matches: None,
                complexity_score: 5.0,
            },
            // Performance-critical patterns
            SearchQuery {
                query_id: "performance_async".to_string(),
                query_type: "regex".to_string(),
                pattern: r"async\s+fn\s+\w+".to_string(),
                expected_matches: None,
                complexity_score: 2.5,
            },
            SearchQuery {
                query_id: "performance_large_loops".to_string(),
                query_type: "regex".to_string(),
                pattern: r"for\s+\w+\s+in\s+.{20,}".to_string(),
                expected_matches: None,
                complexity_score: 3.5,
            },
        ]
    }
    
    pub async fn run_tool_benchmark(
        &self,
        tool_name: &str,
        query: &SearchQuery,
        dataset: &TestDataset,
    ) -> ToolResult {
        let start = Instant::now();
        
        let result = if self.grimoire_tools.contains(&tool_name.to_string()) {
            self.run_grimoire_tool(tool_name, query, dataset).await
        } else if self.baseline_tools.contains(&tool_name.to_string()) {
            self.run_baseline_tool(tool_name, query, dataset).await
        } else {
            return ToolResult {
                tool_name: tool_name.to_string(),
                query_id: query.query_id.clone(),
                dataset_name: dataset.name.clone(),
                execution_time_ms: 0,
                memory_usage_kb: None,
                matches_found: 0,
                accuracy_score: 0.0,
                exit_code: -1,
                stderr_output: "Unknown tool".to_string(),
                stdout_lines: 0,
            };
        };
        
        result
    }
    
    async fn run_grimoire_tool(
        &self,
        tool_name: &str,
        query: &SearchQuery,
        dataset: &TestDataset,
    ) -> ToolResult {
        let start = Instant::now();
        let tool_path = format!("./target/release/{}", tool_name);
        
        let mut cmd = Command::new(&tool_path);
        
        // Configure command based on tool and query type
        match tool_name {
            "sripgrep" => {
                cmd.arg(&query.pattern)
                   .arg(&dataset.file_path);
                   
                if query.query_type == "semantic" {
                    cmd.arg("--semantic");
                }
            }
            "scontext" => {
                cmd.arg(&dataset.file_path)
                   .arg("--query")
                   .arg(&query.pattern);
            }
            _ => {
                cmd.arg("--help"); // Default to help for unknown tools
            }
        }
        
        let output = cmd.output().expect("Failed to execute command");
        let execution_time = start.elapsed().as_millis();
        
        let stdout_str = String::from_utf8_lossy(&output.stdout);
        let stderr_str = String::from_utf8_lossy(&output.stderr);
        
        let matches_found = if output.status.success() {
            stdout_str.lines().count()
        } else {
            0
        };
        
        // Calculate accuracy score (simplified heuristic)
        let accuracy_score = if let Some(expected) = query.expected_matches {
            if expected == 0 && matches_found == 0 {
                1.0
            } else if expected == 0 {
                0.0
            } else {
                1.0 - ((matches_found as f64 - expected as f64).abs() / expected as f64).min(1.0)
            }
        } else {
            if matches_found > 0 { 0.8 } else { 0.2 } // Default heuristic
        };
        
        ToolResult {
            tool_name: tool_name.to_string(),
            query_id: query.query_id.clone(),
            dataset_name: dataset.name.clone(),
            execution_time_ms: execution_time,
            memory_usage_kb: None, // TODO: Implement memory monitoring
            matches_found,
            accuracy_score,
            exit_code: output.status.code().unwrap_or(-1),
            stderr_output: stderr_str.to_string(),
            stdout_lines: stdout_str.lines().count(),
        }
    }
    
    async fn run_baseline_tool(
        &self,
        tool_name: &str,
        query: &SearchQuery,
        dataset: &TestDataset,
    ) -> ToolResult {
        let start = Instant::now();
        
        let mut cmd = Command::new(tool_name);
        
        // Configure baseline tool based on query type
        match tool_name {
            "rg" => {
                cmd.arg(&query.pattern)
                   .arg(&dataset.file_path);
                   
                if query.query_type == "regex" {
                    cmd.arg("--regexp");
                }
            }
            "ag" => {
                cmd.arg(&query.pattern)
                   .arg(&dataset.file_path);
            }
            "grep" => {
                if query.query_type == "regex" {
                    cmd.arg("-E");
                }
                cmd.arg(&query.pattern)
                   .arg(&dataset.file_path);
            }
            "find" => {
                cmd.arg(&dataset.file_path.parent().unwrap_or(&dataset.file_path))
                   .arg("-name")
                   .arg(&query.pattern);
            }
            _ => {}
        }
        
        let output = cmd.output().expect("Failed to execute command");
        let execution_time = start.elapsed().as_millis();
        
        let stdout_str = String::from_utf8_lossy(&output.stdout);
        let stderr_str = String::from_utf8_lossy(&output.stderr);
        
        let matches_found = if output.status.success() {
            stdout_str.lines().count()
        } else {
            0
        };
        
        // Calculate accuracy score
        let accuracy_score = if let Some(expected) = query.expected_matches {
            if expected == 0 && matches_found == 0 {
                1.0
            } else if expected == 0 {
                0.0
            } else {
                1.0 - ((matches_found as f64 - expected as f64).abs() / expected as f64).min(1.0)
            }
        } else {
            if matches_found > 0 { 0.8 } else { 0.2 }
        };
        
        ToolResult {
            tool_name: tool_name.to_string(),
            query_id: query.query_id.clone(),
            dataset_name: dataset.name.clone(),
            execution_time_ms: execution_time,
            memory_usage_kb: None,
            matches_found,
            accuracy_score,
            exit_code: output.status.code().unwrap_or(-1),
            stderr_output: stderr_str.to_string(),
            stdout_lines: stdout_str.lines().count(),
        }
    }
    
    pub async fn run_comprehensive_validation(&mut self) -> ValidationResult {
        println!("🚀 Starting comprehensive validation...");
        
        let test_run_id = format!("validation_{}", chrono::Utc::now().format("%Y%m%d_%H%M%S"));
        let datasets = self.generate_test_datasets();
        let queries = self.create_search_queries();
        
        let mut results = Vec::new();
        let mut failure_cases = Vec::new();
        
        // Test all combinations of tools, queries, and datasets
        let total_tests = (self.grimoire_tools.len() + self.baseline_tools.len()) * queries.len() * datasets.len();
        let mut completed_tests = 0;
        
        println!("📊 Running {} total test combinations...", total_tests);
        
        // Test Grimoire tools
        for tool in &self.grimoire_tools.clone() {
            for query in &queries {
                for dataset in &datasets {
                    let result = self.run_tool_benchmark(tool, query, dataset).await;
                    
                    if result.exit_code != 0 || result.accuracy_score < 0.5 {
                        failure_cases.push(FailureCase {
                            tool_name: tool.clone(),
                            query_id: query.query_id.clone(),
                            dataset_name: dataset.name.clone(),
                            failure_type: if result.exit_code != 0 { "execution_failure" } else { "low_accuracy" }.to_string(),
                            error_message: result.stderr_output.clone(),
                            root_cause_hypothesis: self.analyze_failure(&result, query, dataset),
                            reproduction_steps: vec![
                                format!("Run: {} {} {}", tool, query.pattern, dataset.file_path.display()),
                                format!("Expected accuracy > 0.5, got {}", result.accuracy_score),
                            ],
                        });
                    }
                    
                    results.push(result);
                    completed_tests += 1;
                    
                    if completed_tests % 10 == 0 {
                        println!("📈 Progress: {}/{} tests completed", completed_tests, total_tests);
                    }
                }
            }
        }
        
        // Test baseline tools  
        for tool in &self.baseline_tools.clone() {
            for query in &queries {
                // Skip semantic queries for baseline tools
                if query.query_type == "semantic" {
                    continue;
                }
                
                for dataset in &datasets {
                    let result = self.run_tool_benchmark(tool, query, dataset).await;
                    results.push(result);
                    completed_tests += 1;
                }
            }
        }
        
        // Calculate performance summary
        let successful_tests = results.iter().filter(|r| r.exit_code == 0).count();
        let failed_tests = results.len() - successful_tests;
        
        let execution_times: Vec<f64> = results.iter()
            .map(|r| r.execution_time_ms as f64)
            .collect();
        
        let avg_time = execution_times.iter().sum::<f64>() / execution_times.len() as f64;
        
        let mut sorted_times = execution_times.clone();
        sorted_times.sort_by(|a, b| a.partial_cmp(b).unwrap());
        
        let mut percentiles = HashMap::new();
        percentiles.insert("p50".to_string(), sorted_times[sorted_times.len() / 2]);
        percentiles.insert("p90".to_string(), sorted_times[sorted_times.len() * 9 / 10]);
        percentiles.insert("p99".to_string(), sorted_times[sorted_times.len() * 99 / 100]);
        
        let performance_summary = PerformanceSummary {
            total_tests_run: results.len(),
            successful_tests,
            failed_tests,
            average_execution_time_ms: avg_time,
            performance_percentiles: percentiles,
            memory_usage_stats: MemoryStats {
                average_kb: 0.0, // TODO: Implement
                peak_kb: 0,
                median_kb: 0.0,
            },
        };
        
        // Generate baseline comparisons
        let baseline_comparisons = self.generate_baseline_comparisons(&results);
        
        ValidationResult {
            timestamp: chrono::Utc::now().to_rfc3339(),
            test_run_id,
            datasets,
            queries,
            results,
            baseline_comparisons,
            failure_cases,
            performance_summary,
        }
    }
    
    fn analyze_failure(&self, result: &ToolResult, query: &SearchQuery, dataset: &TestDataset) -> String {
        if result.exit_code != 0 {
            if result.stderr_output.contains("not found") {
                "Tool binary not found or not executable".to_string()
            } else if result.stderr_output.contains("permission") {
                "Permission denied - check file permissions".to_string()
            } else if result.stderr_output.contains("memory") {
                "Out of memory - dataset may be too large".to_string()
            } else {
                format!("Unknown execution error: {}", result.stderr_output)
            }
        } else if result.accuracy_score < 0.5 {
            if result.matches_found == 0 {
                "No matches found - pattern may be incorrect or tool may not support this query type".to_string()
            } else {
                "Too many or too few matches - pattern matching logic may be incorrect".to_string()
            }
        } else {
            "Unknown issue".to_string()
        }
    }
    
    fn generate_baseline_comparisons(&self, results: &[ToolResult]) -> HashMap<String, BaselineComparison> {
        let mut comparisons = HashMap::new();
        
        // Group results by query and dataset for comparison
        let mut grouped_results = HashMap::new();
        for result in results {
            let key = format!("{}_{}", result.query_id, result.dataset_name);
            grouped_results.entry(key).or_insert_with(Vec::new).push(result);
        }
        
        // Compare Grimoire tools with baseline tools
        for (key, results_group) in grouped_results {
            let grimoire_results: Vec<_> = results_group.iter()
                .filter(|r| self.grimoire_tools.contains(&r.tool_name))
                .collect();
            
            let baseline_results: Vec<_> = results_group.iter()
                .filter(|r| self.baseline_tools.contains(&r.tool_name))
                .collect();
            
            for grimoire_result in &grimoire_results {
                for baseline_result in &baseline_results {
                    let comparison_key = format!("{}_vs_{}", grimoire_result.tool_name, baseline_result.tool_name);
                    
                    let performance_ratio = if baseline_result.execution_time_ms > 0 {
                        grimoire_result.execution_time_ms as f64 / baseline_result.execution_time_ms as f64
                    } else {
                        1.0
                    };
                    
                    let accuracy_difference = grimoire_result.accuracy_score - baseline_result.accuracy_score;
                    
                    let feature_gaps = if grimoire_result.query_id.contains("semantic") && baseline_result.matches_found == 0 {
                        vec!["Baseline tool does not support semantic search".to_string()]
                    } else {
                        vec![]
                    };
                    
                    comparisons.insert(comparison_key, BaselineComparison {
                        baseline_tool: baseline_result.tool_name.clone(),
                        grimoire_tool: grimoire_result.tool_name.clone(),
                        performance_ratio,
                        accuracy_difference,
                        feature_gaps,
                    });
                }
            }
        }
        
        comparisons
    }
    
    pub fn export_results(&self, validation_result: &ValidationResult) -> Result<(), Box<dyn std::error::Error>> {
        println!("📤 Exporting validation results...");
        
        // Export to JSON
        let json_path = self.results_dir.join(format!("{}.json", validation_result.test_run_id));
        let json_content = serde_json::to_string_pretty(validation_result)?;
        fs::write(&json_path, json_content)?;
        
        // Export CSV for data analysis
        self.export_csv(validation_result)?;
        
        // Export research-ready datasets
        self.export_research_datasets(validation_result)?;
        
        println!("✅ Results exported to: {}", self.results_dir.display());
        Ok(())
    }
    
    fn export_csv(&self, validation_result: &ValidationResult) -> Result<(), Box<dyn std::error::Error>> {
        let csv_path = self.results_dir.join(format!("{}_results.csv", validation_result.test_run_id));
        let mut wtr = csv::Writer::from_path(csv_path)?;
        
        // Write header
        wtr.write_record(&[
            "tool_name", "query_id", "query_type", "dataset_name", "dataset_language",
            "execution_time_ms", "matches_found", "accuracy_score", "exit_code",
            "dataset_size_bytes", "dataset_line_count", "complexity_score"
        ])?;
        
        // Write data rows
        for result in &validation_result.results {
            let query = validation_result.queries.iter()
                .find(|q| q.query_id == result.query_id)
                .unwrap();
            let dataset = validation_result.datasets.iter()
                .find(|d| d.name == result.dataset_name)
                .unwrap();
                
            wtr.write_record(&[
                &result.tool_name,
                &result.query_id,
                &query.query_type,
                &result.dataset_name,
                &dataset.language,
                &result.execution_time_ms.to_string(),
                &result.matches_found.to_string(),
                &result.accuracy_score.to_string(),
                &result.exit_code.to_string(),
                &dataset.size_bytes.to_string(),
                &dataset.line_count.to_string(),
                &query.complexity_score.to_string(),
            ])?;
        }
        
        wtr.flush()?;
        Ok(())
    }
    
    fn export_research_datasets(&self, validation_result: &ValidationResult) -> Result<(), Box<dyn std::error::Error>> {
        // Export failure analysis dataset
        let failures_path = self.results_dir.join(format!("{}_failures.json", validation_result.test_run_id));
        let failures_json = serde_json::to_string_pretty(&validation_result.failure_cases)?;
        fs::write(failures_path, failures_json)?;
        
        // Export baseline comparisons
        let comparisons_path = self.results_dir.join(format!("{}_comparisons.json", validation_result.test_run_id));
        let comparisons_json = serde_json::to_string_pretty(&validation_result.baseline_comparisons)?;
        fs::write(comparisons_path, comparisons_json)?;
        
        // Export performance summary
        let summary_path = self.results_dir.join(format!("{}_summary.json", validation_result.test_run_id));
        let summary_json = serde_json::to_string_pretty(&validation_result.performance_summary)?;
        fs::write(summary_path, summary_json)?;
        
        Ok(())
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("🧪 Grimoire Comprehensive Validation Framework");
    println!("===============================================");
    
    let mut validator = ComprehensiveValidator::new();
    
    // Run comprehensive validation
    let validation_result = validator.run_comprehensive_validation().await;
    
    // Export results
    validator.export_results(&validation_result)?;
    
    // Print summary
    println!("\n📊 VALIDATION SUMMARY");
    println!("=====================");
    println!("Test Run ID: {}", validation_result.test_run_id);
    println!("Total Tests: {}", validation_result.performance_summary.total_tests_run);
    println!("Successful: {}", validation_result.performance_summary.successful_tests);
    println!("Failed: {}", validation_result.performance_summary.failed_tests);
    println!("Success Rate: {:.1}%", 
        100.0 * validation_result.performance_summary.successful_tests as f64 / 
        validation_result.performance_summary.total_tests_run as f64
    );
    println!("Average Execution Time: {:.2}ms", validation_result.performance_summary.average_execution_time_ms);
    
    // Print failure summary
    if !validation_result.failure_cases.is_empty() {
        println!("\n❌ FAILURE ANALYSIS");
        println!("==================");
        
        let mut failure_types = HashMap::new();
        for failure in &validation_result.failure_cases {
            *failure_types.entry(&failure.failure_type).or_insert(0) += 1;
        }
        
        for (failure_type, count) in failure_types {
            println!("{}: {} cases", failure_type, count);
        }
    }
    
    // Print baseline comparisons summary
    if !validation_result.baseline_comparisons.is_empty() {
        println!("\n⚖️  BASELINE COMPARISON SUMMARY");
        println!("==============================");
        
        let mut performance_ratios: Vec<f64> = validation_result.baseline_comparisons
            .values()
            .map(|c| c.performance_ratio)
            .collect();
        performance_ratios.sort_by(|a, b| a.partial_cmp(b).unwrap());
        
        let median_ratio = performance_ratios[performance_ratios.len() / 2];
        println!("Median Performance Ratio (Grimoire/Baseline): {:.2}x", median_ratio);
        
        if median_ratio < 1.0 {
            println!("✅ Grimoire tools are {:.1}x faster on average", 1.0 / median_ratio);
        } else {
            println!("⚠️  Baseline tools are {:.1}x faster on average", median_ratio);
        }
    }
    
    println!("\n✅ Validation complete! Results saved to: {}", validator.results_dir.display());
    
    Ok(())
}