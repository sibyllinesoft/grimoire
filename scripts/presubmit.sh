#!/usr/bin/env bash
set -euo pipefail

echo "🔍 Running presubmit checks..."

echo "📝 1. Format check"
if ! cargo fmt -- --check; then
    echo "❌ Code formatting issues found. Run 'cargo fmt' to fix."
    exit 1
fi

echo "🔧 2. Lint check"
if ! cargo clippy --workspace --all-targets -- -D warnings; then
    echo "❌ Lint issues found. Run 'cargo clippy --workspace --all-targets --fix' to fix."
    exit 1
fi

echo "🧪 3. Test suite"
if ! cargo test --workspace; then
    echo "❌ Tests failed"
    exit 1
fi

echo "🛡️  4. Security audit"
if ! cargo audit; then
    echo "⚠️  Security vulnerabilities found (see SECURITY.md for known issues)"
fi

echo "📦 5. Build verification"
if ! cargo build --workspace --release; then
    echo "❌ Release build failed"
    exit 1
fi

echo "✅ All presubmit checks passed!"
