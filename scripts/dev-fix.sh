#!/usr/bin/env bash
set -euo pipefail

echo "🛠️  Applying automatic fixes..."

echo "📝 1. Auto-format code"
cargo fmt

echo "🔧 2. Auto-fix lints"
cargo clippy --workspace --all-targets --fix --allow-dirty --allow-staged

echo "📦 3. Update dependencies"
cargo update

echo "✅ Automatic fixes applied! Run './scripts/presubmit.sh' to verify."
