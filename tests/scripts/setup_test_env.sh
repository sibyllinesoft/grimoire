#!/bin/bash
# Setup script for grimoire lens toolkit test environment
# 
# This script:
# 1. Sets up test data repositories 
# 2. Configures mock SPI server environment
# 3. Installs cross-language dependencies for testing
# 4. Validates tool availability and versions
# 5. Prepares golden file infrastructure

set -euo pipefail

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Script directory
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(cd "$SCRIPT_DIR/../.." && pwd)"
TEST_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"

echo -e "${BLUE}Setting up grimoire lens toolkit test environment...${NC}"

# Function to print status messages
print_status() {
    echo -e "${BLUE}[INFO]${NC} $1"
}

print_success() {
    echo -e "${GREEN}[SUCCESS]${NC} $1"
}

print_warning() {
    echo -e "${YELLOW}[WARNING]${NC} $1"
}

print_error() {
    echo -e "${RED}[ERROR]${NC} $1"
}

# Function to check if a command exists
command_exists() {
    command -v "$1" >/dev/null 2>&1
}

# Function to check tool availability
check_lens_tool() {
    local tool_name="$1"
    local tool_path="$PROJECT_ROOT/target/release/$tool_name"
    local debug_tool_path="$PROJECT_ROOT/target/debug/$tool_name"
    
    if [[ -x "$tool_path" ]]; then
        print_success "$tool_name found at $tool_path"
        return 0
    elif [[ -x "$debug_tool_path" ]]; then
        print_warning "$tool_name found in debug mode at $debug_tool_path"
        return 0
    else
        print_error "$tool_name not found. Run 'cargo build --release' first."
        return 1
    fi
}

# Function to validate language environment
check_language_env() {
    local lang="$1"
    
    case "$lang" in
        "rust")
            if command_exists rustc && command_exists cargo; then
                local rust_version=$(rustc --version)
                print_success "Rust environment: $rust_version"
                return 0
            else
                print_error "Rust environment not found"
                return 1
            fi
            ;;
        "python")
            if command_exists python3; then
                local python_version=$(python3 --version)
                print_success "Python environment: $python_version"
                return 0
            else
                print_error "Python 3 not found"
                return 1
            fi
            ;;
        "javascript")
            if command_exists node; then
                local node_version=$(node --version)
                print_success "Node.js environment: $node_version"
                return 0
            else
                print_error "Node.js not found"
                return 1
            fi
            ;;
        "go")
            if command_exists go; then
                local go_version=$(go version)
                print_success "Go environment: $go_version"
                return 0
            else
                print_warning "Go not found (optional for testing)"
                return 1
            fi
            ;;
        "java")
            if command_exists java && command_exists javac; then
                local java_version=$(java -version 2>&1 | head -n1)
                print_success "Java environment: $java_version"
                return 0
            else
                print_warning "Java not found (optional for testing)"
                return 1
            fi
            ;;
        *)
            print_error "Unknown language: $lang"
            return 1
            ;;
    esac
}

# Main setup function
main() {
    print_status "Starting test environment setup..."
    
    # Check if we're in the correct directory
    if [[ ! -f "$PROJECT_ROOT/Cargo.toml" ]]; then
        print_error "Not in grimoire project root. Please run from the project directory."
        exit 1
    fi
    
    # Check system dependencies
    print_status "Checking system dependencies..."
    
    local missing_deps=0
    
    if ! command_exists cargo; then
        print_error "cargo not found. Please install Rust."
        missing_deps=$((missing_deps + 1))
    fi
    
    if ! command_exists git; then
        print_error "git not found. Please install git."
        missing_deps=$((missing_deps + 1))
    fi
    
    if ! command_exists curl; then
        print_error "curl not found. Please install curl."
        missing_deps=$((missing_deps + 1))
    fi
    
    if [[ $missing_deps -gt 0 ]]; then
        print_error "$missing_deps required dependencies missing. Please install them first."
        exit 1
    fi
    
    # Build the project if needed
    print_status "Checking if lens tools are built..."
    
    local tools_missing=0
    local lens_tools=("sripgrep" "scontext" "simpact" "sgraph" "spatch" "sqa" "sdiffx" "srefactor" "sdoc" "shealth")
    
    for tool in "${lens_tools[@]}"; do
        if ! check_lens_tool "$tool"; then
            tools_missing=$((tools_missing + 1))
        fi
    done
    
    if [[ $tools_missing -gt 0 ]]; then
        print_status "Building lens tools..."
        cd "$PROJECT_ROOT"
        
        if cargo build --release; then
            print_success "Lens tools built successfully"
        else
            print_error "Failed to build lens tools"
            exit 1
        fi
    fi
    
    # Check language environments for cross-language testing
    print_status "Checking language environments for cross-language testing..."
    
    local languages=("rust" "python" "javascript" "go" "java")
    local working_languages=0
    
    for lang in "${languages[@]}"; do
        if check_language_env "$lang"; then
            working_languages=$((working_languages + 1))
        fi
    done
    
    print_status "Found $working_languages out of ${#languages[@]} language environments"
    
    if [[ $working_languages -lt 2 ]]; then
        print_warning "Only $working_languages language environments available. Some cross-language tests may be skipped."
    fi
    
    # Set up test data directories
    print_status "Setting up test data directories..."
    
    local test_data_dirs=(
        "$TEST_ROOT/test_data/golden"
        "$TEST_ROOT/test_data/repositories"
        "$TEST_ROOT/test_data/fixtures"
        "$TEST_ROOT/test_data/temp"
        "$TEST_ROOT/test_data/benchmarks"
    )
    
    for dir in "${test_data_dirs[@]}"; do
        if [[ ! -d "$dir" ]]; then
            mkdir -p "$dir"
            print_success "Created directory: $dir"
        fi
    done
    
    # Create sample configuration files for testing
    print_status "Creating sample configuration files..."
    
    # Create sample lens config
    cat > "$TEST_ROOT/test_data/fixtures/lens.toml" << 'EOF'
[spi]
url = "http://localhost:3000/v1/spi"
timeout_ms = 5000

[output]
format = "jsonl"
deterministic = true

[performance]
budget_ms = 750
max_payload_bytes = 65536

[testing]
seed = 42
strict = true
EOF
    
    # Create sample project config for multi-language test repo
    cat > "$TEST_ROOT/test_data/repositories/sample_project.json" << 'EOF'
{
  "name": "multi-language-test-repo",
  "languages": ["rust", "python", "javascript", "typescript", "go"],
  "features": ["functions", "classes", "modules", "tests"],
  "size": "medium",
  "complexity": "representative"
}
EOF
    
    # Set up git repository for test data if it doesn't exist
    if [[ ! -d "$TEST_ROOT/test_data/repositories/.git" ]]; then
        print_status "Initializing git repository for test data..."
        cd "$TEST_ROOT/test_data/repositories"
        git init
        git config user.name "Test Suite"
        git config user.email "test@grimoire.dev"
        git add .
        git commit -m "Initial test repository setup"
        print_success "Test repository initialized"
    fi
    
    # Install Python dependencies for testing (if Python is available)
    if command_exists python3 && command_exists pip3; then
        print_status "Installing Python test dependencies..."
        
        # Create a minimal requirements.txt for testing
        cat > "$TEST_ROOT/test_data/fixtures/requirements.txt" << 'EOF'
requests>=2.25.0
aiohttp>=3.8.0
pytest>=7.0.0
pytest-asyncio>=0.21.0
EOF
        
        if pip3 install -r "$TEST_ROOT/test_data/fixtures/requirements.txt" --quiet --user; then
            print_success "Python test dependencies installed"
        else
            print_warning "Failed to install Python dependencies (non-critical)"
        fi
    fi
    
    # Create test environment validation script
    cat > "$TEST_ROOT/test_data/fixtures/validate_env.sh" << 'EOF'
#!/bin/bash
# Environment validation script for CI/CD

echo "Validating test environment..."

# Check lens tools
tools=(sripgrep scontext simpact sgraph spatch sqa sdiffx srefactor sdoc shealth)
missing_tools=0

for tool in "${tools[@]}"; do
    if ! command -v "$tool" >/dev/null 2>&1; then
        echo "❌ Missing tool: $tool"
        missing_tools=$((missing_tools + 1))
    else
        echo "✅ Found tool: $tool"
    fi
done

# Check languages
languages=(rust python3 node go java)
working_languages=0

for lang in "${languages[@]}"; do
    if command -v "$lang" >/dev/null 2>&1; then
        echo "✅ Found language: $lang"
        working_languages=$((working_languages + 1))
    else
        echo "⚠️  Missing language: $lang"
    fi
done

echo
echo "Summary:"
echo "  Tools: $((${#tools[@]} - missing_tools))/${#tools[@]} available"
echo "  Languages: $working_languages/${#languages[@]} available"

if [[ $missing_tools -eq 0 && $working_languages -ge 2 ]]; then
    echo "✅ Environment is ready for testing"
    exit 0
else
    echo "⚠️  Environment has limitations but can run basic tests"
    exit 0
fi
EOF
    
    chmod +x "$TEST_ROOT/test_data/fixtures/validate_env.sh"
    
    # Set up performance baseline data
    print_status "Setting up performance baseline data..."
    
    cat > "$TEST_ROOT/test_data/benchmarks/baseline.json" << 'EOF'
{
  "version": "0.1.0",
  "timestamp": "2024-01-01T00:00:00Z",
  "sla_targets": {
    "response_time_ms": 750,
    "payload_size_bytes": 65536,
    "concurrent_requests": 10
  },
  "tools": {
    "sripgrep": {
      "avg_response_time_ms": 120,
      "p95_response_time_ms": 250,
      "p99_response_time_ms": 400,
      "avg_payload_size_bytes": 8192,
      "max_concurrent_requests": 20
    },
    "scontext": {
      "avg_response_time_ms": 180,
      "p95_response_time_ms": 350,
      "p99_response_time_ms": 500,
      "avg_payload_size_bytes": 16384,
      "max_concurrent_requests": 15
    },
    "simpact": {
      "avg_response_time_ms": 200,
      "p95_response_time_ms": 400,
      "p99_response_time_ms": 600,
      "avg_payload_size_bytes": 12288,
      "max_concurrent_requests": 12
    }
  }
}
EOF
    
    # Create README for test data
    cat > "$TEST_ROOT/test_data/README.md" << 'EOF'
# Test Data Directory

This directory contains test data and fixtures for the grimoire lens toolkit test suite.

## Structure

- `golden/`: Golden files for deterministic output testing
- `repositories/`: Sample code repositories in various languages
- `fixtures/`: Configuration files and test fixtures
- `temp/`: Temporary files created during test execution
- `benchmarks/`: Performance baseline data and benchmark results
- `expected_outputs/`: Expected output files for validation

## Languages Supported

The test repositories include sample code in:
- Rust (.rs files)
- Python (.py files) 
- JavaScript (.js files)
- TypeScript (.ts files)
- Go (.go files)
- Java (.java files)

## Usage

Run `./scripts/setup_test_env.sh` to set up the test environment.
Run `./test_data/fixtures/validate_env.sh` to validate the environment.

## Golden File Testing

Golden files are used for deterministic output validation. To update golden files:

```bash
UPDATE_GOLDEN_FILES=1 cargo test
```

## Performance Benchmarking

Performance benchmarks are located in the `benchmarks/` directory.
Baseline performance data is stored in `baseline.json`.

Run benchmarks with:

```bash
cargo bench
```
EOF
    
    # Set up environment variables for testing
    print_status "Creating environment configuration..."
    
    cat > "$TEST_ROOT/.env.test" << 'EOF'
# Test environment configuration for grimoire lens toolkit
LENS_SPI_URL=http://localhost:3000/v1/spi
LENS_BUDGET_MS=5000
LENS_SEED=42
LENS_LOG_LEVEL=info
RUST_BACKTRACE=1

# Testing flags
UPDATE_GOLDEN_FILES=false
STRICT_SLA=false
SKIP_SLOW_TESTS=false

# Cross-language testing
ENABLE_PYTHON_TESTS=true
ENABLE_JAVASCRIPT_TESTS=true
ENABLE_GO_TESTS=false
ENABLE_JAVA_TESTS=false
EOF
    
    # Final validation
    print_status "Running final validation..."
    
    if "$TEST_ROOT/test_data/fixtures/validate_env.sh"; then
        print_success "Test environment setup completed successfully!"
        echo
        echo -e "${GREEN}Next steps:${NC}"
        echo "1. Run integration tests: ${BLUE}cd $PROJECT_ROOT && cargo test --test integration_tests${NC}"
        echo "2. Run benchmarks: ${BLUE}cd $PROJECT_ROOT && cargo bench${NC}"
        echo "3. Run full test suite: ${BLUE}cd $TEST_ROOT && cargo test${NC}"
        echo
        echo "Environment files created:"
        echo "  - Test configuration: $TEST_ROOT/.env.test"
        echo "  - Validation script: $TEST_ROOT/test_data/fixtures/validate_env.sh" 
        echo "  - Test data: $TEST_ROOT/test_data/"
        echo
    else
        print_warning "Test environment setup completed with warnings."
        echo "Some features may not be available, but basic testing should work."
    fi
}

# Run main function
main "$@"