# CI/CD Recommendations

This document provides recommendations for setting up continuous integration and deployment for the Lens Agent CLI Suite.

## Local Development

### Presubmit Checks
Run before every commit:
```bash
./scripts/presubmit.sh
```

### Auto-fix Issues
Fix common formatting and lint issues automatically:
```bash
./scripts/dev-fix.sh
```

## CI/CD Pipeline Setup

### Required Checks

1. **Code Quality**
   - Format check: `cargo fmt -- --check`
   - Lint check: `cargo clippy --workspace --all-targets -- -D warnings`
   - Test suite: `cargo test --workspace`

2. **Security**
   - Dependency audit: `cargo audit`
   - Vulnerability scanning

3. **Build Verification**
   - Debug build: `cargo build --workspace`
   - Release build: `cargo build --workspace --release`

### Recommended CI Systems

#### GitHub Actions
```yaml
name: CI
on: [push, pull_request]
jobs:
  test:
    runs-on: ubuntu-latest
    steps:
    - uses: actions/checkout@v4
    - uses: dtolnay/rust-toolchain@stable
    - run: ./scripts/presubmit.sh
```

#### GitLab CI
```yaml
stages:
  - test
test:
  image: rust:latest
  script:
    - ./scripts/presubmit.sh
```

### Branch Protection

Recommended branch protection rules:
- Require pull request reviews
- Require status checks to pass
- Require presubmit script to pass
- Dismiss stale reviews when new commits are pushed

## Quality Gates

### Must Pass Before Merge
- All tests passing
- No clippy warnings
- Code formatted correctly
- No new security vulnerabilities
- Documentation updated for public API changes

### Optional (Warning Only)
- Security audit issues (see SECURITY.md for known acceptable issues)
- Performance regression tests
- Documentation coverage checks

## Performance Monitoring

Consider adding performance regression detection:
- Benchmark critical operations
- Compare against baseline performance
- Fail if performance degrades > 20%

## Deployment Pipeline

For releases:
1. Tag version in git
2. Build release binaries for multiple platforms
3. Run full test suite including integration tests
4. Generate release notes
5. Publish to package registries if applicable

## Maintenance

- Review and update CI configuration monthly
- Update Rust toolchain quarterly
- Run security audits weekly
- Monitor for dependency updates
