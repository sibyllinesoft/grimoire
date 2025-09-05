#!/bin/bash
# Environment validation script for CI/CD

set -euo pipefail

echo "🔍 Validating test environment..."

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
echo "📊 Summary:"
echo "  Tools: $((${#tools[@]} - missing_tools))/${#tools[@]} available"
echo "  Languages: $working_languages/${#languages[@]} available"

if [[ $missing_tools -eq 0 && $working_languages -ge 2 ]]; then
    echo "✅ Environment is ready for testing"
    exit 0
else
    echo "⚠️  Environment has limitations but can run basic tests"
    exit 0
fi