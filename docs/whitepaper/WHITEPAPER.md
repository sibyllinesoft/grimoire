srf\_version: "1.1"
title: "Lens Agent Benchmark Suite"
artifacts:

* name: "lens-bench"
  profile: cli
  languages: \[rust]
* name: "lens-bench-data"
  profile: dataset
  languages: \[]
* name: "lens-bench-baselines"
  profile: suite
  languages: \[bash]
* name: "lens-bench-reports"
  profile: library
  languages: \[python]
* name: "lens-bench-showcase"
  profile: scripts
  languages: \[bash]
  owners: \["Nathan [nathan@example.com](mailto:nathan@example.com)"]
  stakeholders: \["DevX", "Search Infra", "RelEng", "Docs/Comms"]
  status: proposed
  semverPolicy: strict
  budgets: { cpu\_ms: 2000, mem\_mb: 1024, wall\_ms: 300000 }
  artifact\_metadata:
  repository: "github.com/nathan/lens-agent-bench"
  ci\_cd: "github-actions"
  deployment: "docker"
  provenance:
  sources: \["SRF-H\_v1.1.md", "Lens Agent CLI Suite SRF"]
  generated\_by: "SRF-H v1.1 template"

---

# Overview (narrative)

A fair, reproducible benchmark+showcase suite to evaluate the Lens Agent CLI tools across retrieval, context-building, structure-aware patching, change-impact, graph queries, semantic diff, constrained refactors, docs surfacing, and extractive QA. Data derives from public OSS commit history (time-split), plus controlled perturbations to stress patch alignment. Harness automates runs, scoring, hyperparameter sweeps, and report generation suitable for a whitepaper.

## Design pillars

* **Fairness:** preregistered metrics; time-based splits; random sampling; no cherry-picking; license-clean.
* **Reproducibility:** fixed seeds; pinned SHAs; Docker images; deterministic JSONL outputs.
* **Comprehensiveness:** multiple languages (py, js/ts, go, rust, java), repo sizes, and task families.
* **Automation:** one command to run all tasks, sweep params, and emit a signed report.

---

# Decisions (ADR summary)

* **ADR-B001:** Use commit-pair mining from OSS PRs for ground-truth patches. *Accepted.*
* **ADR-B002:** Time split: train/dev before T, eval after T; no repos overlapping by author/time leakage. *Accepted.*
* **ADR-B003:** Stress tests by controlled perturbations (formatting, whitespace, reorder, tiny context drift). *Accepted.*
* **ADR-B004:** Baselines include ripgrep, GNU patch (-p\*, fuzz), git apply, and trivial AST-less strategies. *Accepted.*

```srf.decisions
adrs:
  - id: ADR-B001
    title: "Patch ground truth from OSS PRs"
    status: accepted
  - id: ADR-B002
    title: "Time-based splits"
    status: accepted
  - id: ADR-B003
    title: "Controlled perturbations for stress"
    status: accepted
  - id: ADR-B004
    title: "Include classic baselines"
    status: accepted
```

---

# Risks & Mitigations (narrative)

Sampling bias (popular repos, clean histories) → stratify by size, domain, churn. Leakage (tools tuned on same repos) → holdout orgs; publish SHAs. Flaky builds/tests → cache build artifacts or use parse-only verification fallback; mark unstable tasks.

```srf.risks
risks:
  - id: RISK-bias
    title: "Sampling bias"
    probability: 0.3
    impact: medium
    mitigation: "Stratified sampling and quotas per language/size"
  - id: RISK-leak
    title: "Data leakage from prior tuning"
    probability: 0.25
    impact: high
    mitigation: "Time-split, org holdouts, public SHA list"
  - id: RISK-flaky
    title: "Flaky verification (build/tests)"
    probability: 0.35
    impact: medium
    mitigation: "Deterministic docker env; parse-only fallback; task quarantine"
```

---

# Benchmark taxonomy (narrative)

Families and example tasks with measurable outcomes.

```srf.requirements
requirements:
  - id: REQ-bench-retrieval
    title: "Retrieval tasks"
    desc: "Query → target span(s) via sripgrep; score Recall@K, MRR, nDCG, latency."
    tags: [search]
    priority: P0
    acceptance:
      - "≥1k tasks across 5 langs"
      - "Gold spans from symbol defs/PR hunks"

  - id: REQ-bench-context
    title: "Context packing"
    desc: "scontext dedup + token cap; measure coverage, redundancy, size."
    tags: [context]
    priority: P0
    acceptance:
      - ">=95% gold-span coverage within budget"
      - "No duplicate lines in packs"

  - id: REQ-bench-spatch
    title: "Structure-aware patching"
    desc: "Apply PR-like changes under drift; score exact-apply, invariant pass, verify pass, damage rate."
    tags: [patch]
    priority: P0
    acceptance:
      - ">=2k patch cases; ≥5 drift types"
      - "Report reliability-score calibration (AUC ≥ 0.8)"

  - id: REQ-bench-impact
    title: "Change impact"
    desc: "Given patch/ref, rank files/symbols to inspect next; evaluate against downstream PR touches/tests."
    tags: [graph]
    priority: P1
    acceptance:
      - "P@10 ≥ 0.75 on gold"

  - id: REQ-bench-graph
    title: "Code graph queries"
    desc: "deps/rdeps/who-calls correctness via xref-derived gold."
    tags: [graph]
    priority: P1
    acceptance:
      - "Answer correctness ≥ 0.9"

  - id: REQ-bench-diff
    title: "Semantic diff"
    desc: "Detect rename/move/format-noise; F1 on annotated pairs."
    tags: [diff]
    priority: P1
    acceptance:
      - "F1 ≥ 0.9 on rename/move"

  - id: REQ-bench-refactor
    title: "Constrained codemods"
    desc: "Rename/extract/reorder with verify."
    tags: [refactor]
    priority: P1
    acceptance:
      - "Zero missed refs; build passes"

  - id: REQ-bench-docs
    title: "Doc surfacing"
    desc: "Assemble symbol docs and examples with citations; human eval subset."
    tags: [docs]
    priority: P2
    acceptance:
      - ">=0.8 agreement with expert ratings"

  - id: REQ-bench-qa
    title: "Extractive QA"
    desc: "Answer factual Qs over packs with immutable citations; precision/recall and latency."
    tags: [qa]
    priority: P2
    acceptance:
      - "Precision ≥ 0.99 under --strict"
```

---

# Data specification (structured)

Corpus sources, splits, and perturbations.

```srf.data
corpora:
  - id: C-py
    langs: [python]
    sources: ["pandas", "django", "requests"]
  - id: C-js
    langs: [javascript, typescript]
    sources: ["react", "vue", "eslint"]
  - id: C-go
    langs: [go]
    sources: ["kubernetes/kubernetes", "prometheus/prometheus"]
  - id: C-rs
    langs: [rust]
    sources: ["rust-lang/rust", "tokio-rs/tokio"]
  - id: C-java
    langs: [java]
    sources: ["spring-projects/spring-framework", "guava"]
licenses: [apache-2.0, mit, bsd-3-clause]
splits:
  - name: time_split
    rule: "train/dev commits before T; eval after T; no file overlaps across splits"
    T: "2024-01-01"
selection:
  sampling: "stratified by repo size (S/M/L), churn, domain"
  size_targets: { retrieval: 5k, spatch: 2k, graph: 1k, diff: 1k, qa: 1k }
perturbations:
  - name: fmt
    desc: "formatting-only (black, prettier, gofmt, rustfmt) applied before/after patch"
  - name: ws
    desc: "whitespace insert/delete around anchors"
  - name: reorder
    desc: "stmt/block reorder within function"
  - name: rename
    desc: "symbol rename unrelated to patch anchors"
  - name: context_shift
    desc: "insert unrelated lines between anchors"
  - name: move
    desc: "file moves; function relocated"
```

---

# Ground-truth mining (algorithm)

Build patch tasks from PRs and commit pairs.

```srf.algorithm
name: "commit_pair_mining"
inputs: { repo, pr_range, time_cutoff }
steps:
  - "Enumerate merged PRs within window; filter to single-language changes per task"
  - "For each file-level hunk: record preimage (base commit), postimage (merge commit)"
  - "Generate unified diff (gold patch) and invariants (parse-ok, formatter-stable)"
  - "Create drift variants by applying perturbations to preimage before patch"
  - "Record verify_cmd if repo has deterministic build/tests; else parse-only"
outputs: { tasks: PatchTask[], metadata: JSON }
```

---

# Metrics & scoring (structured)

Primary and secondary metrics; statistical testing.

```srf.metrics
metrics:
  retrieval: ["Recall@{1,5,10}", "MRR@10", "nDCG@10", "latency_p95"]
  context: ["coverage", "redundancy", "tokens_used"]
  spatch: ["apply_success", "exact_apply", "invariant_pass", "verify_pass", "damage_rate", "latency_p95"]
  impact: ["P@10", "Recall@10", "MAP", "latency_p95"]
  graph: ["edge_precision", "edge_recall"]
  diff: ["rename_move_F1", "noise_suppression_rate"]
  refactor: ["all_refs_updated", "verify_pass"]
  qa: ["precision", "recall", "latency_p95"]
stat_tests:
  - name: "bootstrap_CI"
    desc: "95% CIs via bootstrap over tasks"
  - name: "randomization_test"
    desc: "Paired permutation test vs baseline"
signoff: { preregistered: true }
```

---

# Harness (CLI + automation)

Runner spec, sweeps, and reports.

```srf.cli:artifact=lens-bench
commands:
  - name: "lens-bench run"
    summary: "Run benchmarks on a dataset split"
    args: []
    flags:
      - { name: "--suite", type: "enum", values: [all, retrieval, context, spatch, impact, graph, diff, refactor, qa], default: all }
      - { name: "--split", type: "enum", values: [dev, eval], default: dev }
      - { name: "--seed", type: "int", default: 42 }
      - { name: "--budget-ms", type: "int", default: 200 }
      - { name: "--jobs", type: "int", default: 8 }
    exits: [{ code: 0, meaning: "ok" }]
    io: { in: "none", out: "stdout", schema: "RunReport" }

  - name: "lens-bench sweep"
    summary: "Hyperparameter sweep with grid/random/Bayesian strategies"
    args: []
    flags:
      - { name: "--suite", type: "enum", values: [retrieval, context, spatch], default: retrieval }
      - { name: "--strategy", type: "enum", values: [grid, random, bayes], default: bayes }
      - { name: "--trials", type: "int", default: 50 }
      - { name: "--params", type: "file", required: true }
      - { name: "--objective", type: "string", default: "maximize Recall@10" }
    exits: [{ code: 0, meaning: "ok" }]
    io: { in: "params.json", out: "stdout", schema: "SweepReport" }

  - name: "lens-bench report"
    summary: "Aggregate results to signed HTML/PDF with plots"
    args: []
    flags:
      - { name: "--from", type: "path", required: true }
      - { name: "--out", type: "path", required: true }
    exits: [{ code: 0, meaning: "ok" }]
    io: { in: "results dir", out: "stdout", schema: "Report" }
```

```srf.dependencies
baselines:
  - id: rg
    cmd: "rg"
  - id: gnu-patch
    cmd: "patch"
  - id: git-apply
    cmd: "git"
  - id: comby
    cmd: "comby"
```

---

# Task schemas (golden formats)

```srf.schemas
RetrievalTask: { id, repo, sha, query, gold_refs[], lang }
ContextTask: { id, input_refs[], budget_tokens, gold_refs[] }
PatchTask: { id, repo, sha_base, sha_post, diff_gold, invariants[], verify_cmd?, perturbation? }
ImpactTask: { id, repo, sha_patch, gold_targets[] }
GraphTask: { id, repo, query_type, ref, gold_edges[] }
DiffTask: { id, file_a, file_b, gold_events[] }
RefactorTask: { id, ref, op, to?, gold_verify }
QATask: { id, question, pack, gold_answers[], gold_refs[] }
```

---

# Contracts & Scenarios (fairness + determinism)

```srf.contracts
contracts:
  pre:
    - { name: "license-clean", cue: "repos are OSI-approved and attribution preserved" }
    - { name: "pinned-shas", cue: "all tasks cite immutable SHAs" }
  post:
    - { name: "deterministic-jsonl", cue: "key order and ties fixed" }
    - { name: "seeded-runs", cue: "identical results for same seed" }
  laws:
    - { name: "no-cherry-pick", relation: "sampled by public rule with fixed seed and quota" }
  resources: { cpu_ms: 2000, mem_mb: 1024, wall_ms: 300000 }
scenarios:
  - id: SCN-spatch-drift
    title: "spatch under five drift types"
    arrange: "mine 2k PR hunks; generate fmt/ws/reorder/rename/context_shift variants"
    act: "spatch --plan from diff_gold --verify 'build'"
    assert: ["apply_success ≥ 0.9", "damage_rate ≤ 0.01", "reliability calibration AUC ≥ 0.8"]
    priority: p0
  - id: SCN-retrieval-latency
    title: "sripgrep latency and recall"
    arrange: "sample 5k queries from commit messages/tests"
    act: "sripgrep q --token-budget 10000"
    assert: ["Recall@10 ≥ baseline", "p95 < 120ms"]
    priority: p0
  - id: SCN-context-budget
    title: "scontext token budget coverage"
    arrange: "use gold spans from retrieval set"
    act: "scontext --token-budget 2000"
    assert: ["≥95% coverage", "no duplicates"]
    priority: p0
```

---

# Showcase scripts (deterministic demos)

Curated but rule-driven demonstrations that mirror benchmark tasks.

```srf.showcase
scenes:
  - id: SHOW-spatch-rename-move
    script: "check out repo@sha_base; apply spatch plan with function moved+renamed; verify build; show sdiffx move event"
  - id: SHOW-impact-test-surfacing
    script: "apply small API change; run simpact; list top-10 tests touched in gold PR"
  - id: SHOW-qa-with-citations
    script: "build pack via scontext; run sqa --strict; print answer with two agreeing refs"
assets:
  - asciinema: true
  - html-report: true
```

---

# Testing Strategy (narrative)

Golden tasks; paired-run randomization tests; bootstrap CIs; stress/regression suites; determinism checks within CI. All outputs archived with hashes.

```srf.testing
coverage: { minimum: 85, target: 95 }
types: [unit, integration, e2e, golden, stats]
```

---

# Tickets & Lanes (DAG seeds)

```srf.tickets
lanes: ["data", "harness", "baselines", "analytics", "showcase", "ops"]
nodes:
  - id: TKT-data-mine
    title: "Mine commit pairs + build PatchTask set"
    lane: "data"
    estimate_hours: 40
  - id: TKT-data-queries
    title: "Extract retrieval/QA queries from tests/commits"
    lane: "data"
    estimate_hours: 24
  - id: TKT-harness-core
    title: "Runner + sweeps + reports"
    lane: "harness"
    estimate_hours: 48
  - id: TKT-baselines
    title: "Wire ripgrep/patch/git/comby baselines"
    lane: "baselines"
    estimate_hours: 16
  - id: TKT-showcase
    title: "Deterministic demo scripts + casts"
    lane: "showcase"
    estimate_hours: 16
  - id: TKT-analytics
    title: "Stat tests + calibration plots"
    lane: "analytics"
    estimate_hours: 16
  - id: TKT-ops
    title: "Docker images + pin SHAs + CI determinism"
    lane: "ops"
    estimate_hours: 16
```

---

# Whitepaper prep (outline + claims)

Short outline and evidence plan.

```srf.docs
outline:
  - intro: "Agents need deterministic, unixy tools; Lens SPI + suite overview"
  - methods: "Benchmark taxonomy, data mining, fairness protocols"
  - results: "Retrieval, spatch, impact, diff/refactor, QA"
  - ablations: "AST vs AST+fuzzy+semantic; budgets; modes"
  - threats: "Bias, leakage, flakiness; mitigations"
  - reproducibility: "Docker, SHAs, seeds, scripts"
claims:
  - "Structure-aware patch reduces damage rate by ≥10× vs GNU patch under drift"
  - "Hybrid retrieval improves Recall@10 by ≥20% over lexical baselines at equal latency"
  - "Token-bounded context packs achieve ≥95% gold coverage with ≤2k tokens"
```

---

# Change Log (narrative)

* 2025-09-04 — Initial SRF for benchmark suite; fairness rules and task schemas defined.
