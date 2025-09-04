srf\_version: "1.1"
title: "Lens Agent CLI Suite"
artifacts:

* name: "lens-cli-sdk"
  profile: library
  languages: \[rust]
* name: "sripgrep"
  profile: cli
  languages: \[rust]
* name: "scontext"
  profile: cli
  languages: \[rust]
* name: "spatch"
  profile: cli
  languages: \[rust]
* name: "simpact"
  profile: cli
  languages: \[rust]
* name: "sgraph"
  profile: cli
  languages: \[rust]
* name: "sdiffx"
  profile: cli
  languages: \[rust]
* name: "srefactor"
  profile: cli
  languages: \[rust]
* name: "sdoc"
  profile: cli
  languages: \[rust]
* name: "sqa"
  profile: cli
  languages: \[rust]
* name: "shealth"
  profile: cli
  languages: \[rust]
  owners: \["Nathan [nathan@example.com](mailto:nathan@example.com)"]
  stakeholders: \["DevX [devx@example.com](mailto:devx@example.com)", "Search Infra [search@example.com](mailto:search@example.com)", "Release Eng [releng@example.com](mailto:releng@example.com)"]
  status: proposed
  semverPolicy: strict
  budgets: { cpu\_ms: 200, mem\_mb: 256, wall\_ms: 1000 }
  artifact\_metadata:
  repository: "github.com/nathan/lens-agent-cli"
  ci\_cd: "github-actions"
  deployment: "kubernetes"
  reporting:
  sprint: "2025-09-01..2025-09-14"
  artifact\_version: "0.1.0"
  provenance:
  sources: \["SRF-H\_v1.1.md", "Lens SPI plan", "Agent tool plans"]
  generated\_by: "SRF-H v1.1 template"

---

# Overview (narrative)

A compact, unixy suite of “agent-grade” CLIs on top of Lens’s SPI. Tools default to JSONL, deterministic ordering, stable `ref`s, strict budgets, and `--strict` for write ops. The suite accelerates agent workflows: retrieve → build context → safe patch → analyze impact → verify.

## Goals

* Deliver a shared CLI contract (JSONL, exit codes, budgets, tracing) and `lens-cli-sdk` for SPI access.
* Ship `sripgrep`, `scontext`, `spatch`, `simpact`, `sgraph`, `sdiffx`, `srefactor`, `sdoc`, `sqa`, `shealth` with measurable SLOs.

## Non-goals

* General-purpose generative code edits beyond constrained, verifiable codemods.
* Remote/cloud indexing; Lens remains the indexing source of truth.

## Domain Notes (narrative)

Relies on Lens `/v1/spi/{search,resolve,context,xref}`. Structural accuracy via tree-sitter; verification via formatters/build/test hooks. Streaming supported via SSE for low-latency pipelines. Determinism (ordering, seeds) is mandatory for agent reproducibility.

---

# Decisions (ADR summary)

* **ADR-001**: Default output is JSONL with deterministic key order. *Status:* accepted. *Rationale:* machine-first, agent-replayable.
* **ADR-002**: All write operations require `--strict` unless explicitly `--force`. *Status:* accepted. *Rationale:* safety.
* **ADR-003**: `ref` is `lens://{repo_sha}/{path}@{source_hash}#B{start}:{end}|AST:{path}`. *Status:* accepted. *Rationale:* re-addressability across tools.
* **ADR-004**: Use tree-sitter + fuzzy + semantic tri-anchoring for patch alignment. *Status:* accepted. *Rationale:* robust to drift.

```srf.decisions
adrs:
  - id: ADR-001
    title: "Deterministic JSONL default"
    status: "accepted"
    rationale: "Agents need stable parse + replay"
  - id: ADR-002
    title: "Strict-by-default writes"
    status: "accepted"
    rationale: "Prevent ambiguous edits"
  - id: ADR-003
    title: "Stable ref URI"
    status: "accepted"
    rationale: "Round-trip slices across tools"
  - id: ADR-004
    title: "Structure-aware patching"
    status: "accepted"
    rationale: "AST+fuzzy+semantic increases alignment success"
```

---

# Risks & Mitigations (narrative)

AST brittleness; mitigate with language whitelist and fuzzy/semantic fallback. Index staleness; include `source_hash` checks and fail fast. Ambiguity; `--strict` default for writes and deterministic tie-breakers. Token blowups; greedy cover with hard caps.

```srf.risks
risks:
  - id: RISK-ast
    title: "AST parse failures in edge cases"
    probability: 0.3
    impact: high
    mitigation: "Whitelist grammars; fallback anchors; telemetry"
    owner: "search-infra"
  - id: RISK-stale
    title: "Index drift vs working tree"
    probability: 0.4
    impact: high
    mitigation: "Compare source_hash; block writes if dirty"
    owner: "devx"
  - id: RISK-ambig
    title: "Ambiguous match leads to wrong edit"
    probability: 0.2
    impact: high
    mitigation: "--strict default, reliability score, `--verify`"
    owner: "cli-core"
```

---

# Glossary (narrative)

* **ref**: Stable URI to a code slice.
* **budget**: CPU/wall/token caps for a call.
* **pack**: Token-bounded, deduped context bundle.
* **invariants**: Post-conditions required after an edit.

---

# Requirements (narrative overview)

Phase-labeled, measurable requirements across tools.

```srf.requirements
requirements:
  - id: REQ-sdk-contract
    title: "Shared CLI & SDK contract"
    desc: "Provide JSONL I/O, exit codes, budgets, tracing, and stable refs across tools."
    tags: [sdk, contracts]
    priority: P0
    acceptance:
      - "All tools emit JSONL with fixed key order"
      - "Exit codes {0,2,3,4} mapped consistently"
      - "ref round-trips via /spi/resolve"

  - id: REQ-sripgrep
    title: "Semantic ripgrep"
    desc: "rg-shaped search over Lens SPI (lex/struct/hybrid) with timing breakdown and budgets."
    tags: [search, perf]
    priority: P0
    acceptance:
      - "p95 local latency < 120ms for k<=50"
      - "Deterministic ordering incl. tie-breakers"
      - "Recall@10 ≥ rg+ctags baseline on corpus"

  - id: REQ-scontext
    title: "Context pack builder"
    desc: "Construct deduped, token-capped packs from refs/queries with minimal overlap."
    tags: [context]
    priority: P0
    acceptance:
      - "No duplicate lines across refs in a pack"
      - "Pack size ≤ context_tokens"
      - "Includes symbol defs for matched hits"

  - id: REQ-spatch
    title: "Structure-aware patch"
    desc: "Apply edit plans/unified diffs under drift using AST+fuzzy+semantic anchoring and verification."
    tags: [editing, safety]
    priority: P1
    acceptance:
      - ">=95% success on drifted corpus"
      - "Idempotence: re-apply ⇒ no-op"
      - "`--verify` gate passes or exit=4"

  - id: REQ-simpact
    title: "Change impact analyzer"
    desc: "Rank downstream symbols/files affected by a ref or patch via xrefs + imports graph."
    tags: [analysis]
    priority: P1
    acceptance:
      - "Top-10 includes >80% of true impacts on gold set"
      - "Outputs reasons with xref evidence"

  - id: REQ-sgraph
    title: "Code graph queries"
    desc: "Provide deps/rdeps/who-calls/path queries with scope filters."
    tags: [graph]
    priority: P1
    acceptance:
      - "Answers return in <300ms for medium repos"
      - "DOT output validates with dot(1)"

  - id: REQ-sdiffx
    title: "Semantic diff"
    desc: "AST-aware diff that detects moves/renames and normalizes formatting noise."
    tags: [diff]
    priority: P2
    acceptance:
      - "Move/rename detection F1 ≥ 0.9 on corpus"
      - "Whitespace-only changes suppressed"

  - id: REQ-srefactor
    title: "Constrained codemods"
    desc: "Rename/extract/reorder with xref-updated refs and verification."
    tags: [refactor]
    priority: P2
    acceptance:
      - "All references updated across repo"
      - "Build/test pass under `--verify`"

  - id: REQ-sdoc
    title: "Doc surfacer"
    desc: "Assemble docstrings/examples/tests for a symbol with ranked exemplars and citations."
    tags: [docs]
    priority: P2
    acceptance:
      - "Returns stitched note ≤ N tokens"
      - "Includes ≥2 cited refs for examples"

  - id: REQ-sqa
    title: "Quick answers (extractive)"
    desc: "Answer factual queries over packs with immutable citations; `--strict` enforces agreement."
    tags: [qa]
    priority: P2
    acceptance:
      - "Two agreeing spans required under --strict"
      - "Zero hallucinations in eval (precision ≥ 0.99)"

  - id: REQ-shealth
    title: "Guardrail"
    desc: "Health checks, budget enforcement, auto-downgrade of modes, and ambiguity detection."
    tags: [ops]
    priority: P0
    acceptance:
      - "Blocks writes when `/health` degraded"
      - "Enforces budget_ms with `timed_out:true`"
```

---

# Architecture (narrative)

CLI suite + shared SDK talking to Lens SPI. Local LRU caches, batched requests, SSE consumption. Deterministic seeds; `--trace` yields replayable transcripts.

```srf.architecture
style: "modular-cli"
data_flow: "request-response"
constraints:
  - "deterministic-output-required"
  - "writes-require-verify-or-strict"
  - "no direct index mutation"
diagrams:
  - "docs/arch/cli-suite-context.png"
```

---

# Dependencies (external systems/APIs)

Lens SPI provides search, resolve, context, and xref.

```srf.dependencies
services:
  - id: "lens.spi"
    type: http
    base_url: "http://localhost:7700/v1/spi"
    sla: { availability: "99.9%" }
    auth: "none"
    schemas:
      request: "SearchReq|ResolveReq|ContextReq|XrefReq"
      response: "SearchResp|ResolveResp|ContextResp|XrefResp"
```

---

# Testing Strategy (narrative)

Agent task bench (200 tasks) for retrieval, patching, refactors, and QA. Regression gates on recall\@10, patch success, verify pass-rate, and p95 latencies. Replay logs captured from `--trace`.

```srf.testing
coverage: { minimum: 85, target: 95 }
types: ["unit", "integration", "e2e", "property", "golden", "chaos"]
environments: ["local", "staging", "canary"]
```

---

# Contracts & Scenarios (narrative)

Pre/post conditions encode determinism and safety. Scenarios reflect P0 flows.

```srf.contracts
contracts:
  pre:
    - { name: "valid-jsonl", cue: "stdout lines parse as JSON" }
    - { name: "budget-bounds", cue: "duration_ms <= budget_ms" }
  post:
    - { name: "deterministic-order", cue: "sort(keys(out)) stable && ties break by (path, byte_start)" }
    - { name: "idempotent-writes", cue: "apply(x); apply(x) == no-op" }
  meta:
    - { name: "traceable", cue: "trace contains stages+timings" }
  laws:
    - { name: "ref-stability", relation: "resolve(ref) returns same slice for same source_hash" }
  resources: { cpu_ms: 200, mem_mb: 256, wall_ms: 1000 }
  faults:
    - { name: "spi-timeout", inject: "simulate 429/504", expect: "timed_out:true; deterministic partials" }
scenarios:
  - id: SCN-sripgrep-fast
    title: "Search under 120ms"
    arrange: "index sample repo; set k=20"
    act: "sripgrep q 'read file' --mode hybrid --k 20 --budget-ms 200"
    assert: ["p95 < 120", "results >= 1", "deterministic-order"]
    priority: p0
  - id: SCN-scontext-pack
    title: "Token-bounded pack"
    arrange: "collect refs from sripgrep"
    act: "scontext --context-tokens 2000"
    assert: ["size_tokens <= 2000", "no duplicate lines"]
    priority: p0
  - id: SCN-spatch-safe
    title: "Safe patch with verify"
    arrange: "introduce small API change in sample repo"
    act: "spatch --plan plan.yaml --verify 'cargo build' --strict"
    assert: ["reliability >= 0.8", "idempotent-writes", "verify passes"]
    priority: p1
spec_validation:
  - { rule: "all_requirements_have_acceptance_criteria", severity: "error" }
  - { rule: "p0_requirements_have_tests", severity: "warn" }
```

---

# Metrics & SLOs (structured)

```srf.metrics
slos:
  - id: SLO-sripgrep-latency
    description: "p95 local search under 120ms (k<=50)"
    target: { percentile: 0.95, threshold_ms: 120 }
  - id: SLO-spatch-success
    description: ">=95% apply success on drifted corpus under --strict"
    target: { rate_gte: 0.95 }
  - id: SLO-qa-precision
    description: "sqa precision ≥ 0.99 under --strict"
    target: { rate_gte: 0.99 }
  - id: SLO-diff-f1
    description: "sdiffx move/rename F1 ≥ 0.9"
    target: { rate_gte: 0.9 }
```

---

# CLI / Service / Library (artifact-scoped)

```srf.cli:artifact=sripgrep
commands:
  - name: "sripgrep q"
    summary: "Free-text search (hybrid)"
    args: [{ name: "query", type: "string", required: true }]
    flags:
      - { name: "--mode", type: "enum", values: [lex, struct, hybrid], default: hybrid }
      - { name: "--k", type: "int", default: 20 }
      - { name: "--budget-ms", type: "int", default: 200 }
      - { name: "--context-tokens", type: "int", default: 800 }
      - { name: "--trace", type: "bool", default: false }
    exits: [{ code: 0, meaning: "ok" }, { code: 2, meaning: "ambiguous" }]
    io: { in: "stdin-optional", out: "stdout", schema: "SearchResp" }
  - name: "sripgrep sym"
    summary: "Symbol search"
    args: [{ name: "symbol", type: "string", required: true }]
    flags: [{ name: "--k", type: "int", default: 50 }]
    exits: [{ code: 0, meaning: "ok" }]
    io: { in: "none", out: "stdout", schema: "SearchResp" }
  - name: "sripgrep struct"
    summary: "AST selector search"
    args: [{ name: "selector", type: "string", required: true }]
    flags: [{ name: "--lang", type: "string" }]
    exits: [{ code: 0, meaning: "ok" }]
    io: { in: "none", out: "stdout", schema: "SearchResp" }
```

```srf.cli:artifact=scontext
commands:
  - name: "scontext"
    summary: "Build token-bounded context pack"
    args: []
    flags:
      - { name: "--from-refs", type: "file-or-stdin", default: "-" }
      - { name: "--context-tokens", type: "int", default: 2000 }
      - { name: "--cluster", type: "bool", default: true }
    exits: [{ code: 0, meaning: "ok" }]
    io: { in: "stdin", out: "stdout", schema: "ContextPack" }
```

```srf.cli:artifact=spatch
commands:
  - name: "spatch"
    summary: "Apply structure-aware edit plan or diff"
    args: []
    flags:
      - { name: "--plan", type: "file", required: false }
      - { name: "--diff", type: "file", required: false }
      - { name: "--verify", type: "string", required: false }
      - { name: "--strict", type: "bool", default: true }
      - { name: "--undo", type: "bool", default: true }
    exits:
      - { code: 0, meaning: "applied" }
      - { code: 2, meaning: "ambiguous" }
      - { code: 3, meaning: "invariants_failed" }
      - { code: 4, meaning: "verify_failed" }
    io: { in: "stdin-optional", out: "stdout", schema: "PatchResult" }
```

```srf.cli:artifact=simpact
commands:
  - name: "simpact"
    summary: "Rank impacted symbols/files from a ref or patch"
    args: []
    flags:
      - { name: "--ref", type: "string", required: false }
      - { name: "--patch", type: "file", required: false }
      - { name: "--top", type: "int", default: 20 }
    exits: [{ code: 0, meaning: "ok" }]
    io: { in: "stdin-optional", out: "stdout", schema: "ImpactList" }
```

```srf.cli:artifact=sgraph
commands:
  - name: "sgraph deps"
    summary: "Dependencies of a symbol/file"
    args: [{ name: "--ref", type: "string", required: true }]
    flags: [{ name: "--dot", type: "bool", default: false }]
    exits: [{ code: 0, meaning: "ok" }]
    io: { in: "none", out: "stdout", schema: "Graph" }
  - name: "sgraph rdeps"
    summary: "Reverse dependencies"
    args: [{ name: "--ref", type: "string", required: true }]
    flags: [{ name: "--depth", type: "int", default: 3 }]
    exits: [{ code: 0, meaning: "ok" }]
    io: { in: "none", out: "stdout", schema: "Graph" }
  - name: "sgraph who-calls"
    summary: "Callers of a function"
    args: [{ name: "--ref", type: "string", required: true }]
    flags: []
    exits: [{ code: 0, meaning: "ok" }]
    io: { in: "none", out: "stdout", schema: "Graph" }
```

```srf.cli:artifact=sdiffx
commands:
  - name: "sdiffx"
    summary: "Semantic diff with move/rename detection"
    args: [{ name: "--a", type: "path", required: true }, { name: "--b", type: "path", required: true }]
    flags: [{ name: "--json", type: "bool", default: true }]
    exits: [{ code: 0, meaning: "ok" }]
    io: { in: "none", out: "stdout", schema: "SemanticDiff" }
```

```srf.cli:artifact=srefactor
commands:
  - name: "srefactor rename"
    summary: "Rename symbol across repo"
    args: [{ name: "--ref", type: "string", required: true }, { name: "--to", type: "string", required: true }]
    flags: [{ name: "--verify", type: "string", required: false }]
    exits: [{ code: 0, meaning: "ok" }, { code: 4, meaning: "verify_failed" }]
    io: { in: "none", out: "stdout", schema: "RefactorResult" }
```

```srf.cli:artifact=sdoc
commands:
  - name: "sdoc"
    summary: "Assemble docs/examples/tests for a symbol"
    args: [{ name: "--ref", type: "string", required: true }]
    flags: [{ name: "--tokens", type: "int", default: 1200 }]
    exits: [{ code: 0, meaning: "ok" }]
    io: { in: "none", out: "stdout", schema: "DocNote" }
```

```srf.cli:artifact=sqa
commands:
  - name: "sqa"
    summary: "Extractive answers over context packs"
    args: [{ name: "--question", type: "string", required: true }]
    flags:
      - { name: "--pack", type: "file", required: true }
      - { name: "--strict", type: "bool", default: true }
    exits: [{ code: 0, meaning: "ok" }, { code: 2, meaning: "ambiguous" }]
    io: { in: "stdin-optional", out: "stdout", schema: "Answer" }
```

```srf.cli:artifact=shealth
commands:
  - name: "shealth"
    summary: "Guardrail: health + budgets"
    args: []
    flags:
      - { name: "--require-healthy", type: "bool", default: true }
      - { name: "--downgrade-mode", type: "bool", default: true }
    exits: [{ code: 0, meaning: "ok" }, { code: 2, meaning: "degraded" }]
    io: { in: "none", out: "stdout", schema: "HealthReport" }
```

```srf.service:artifact=lens-cli-sdk
endpoints:
  - method: POST
    path: "/v1/spi/search"
    success: 200
    errors: [400, 408, 429, 500]
    schema:
      request: "SearchReq"
      response: "SearchResp"
  - method: POST
    path: "/v1/spi/context"
    success: 200
    errors: [400, 500]
    schema:
      request: "ContextReq"
      response: "ContextResp"
  - method: GET
    path: "/v1/spi/resolve"
    success: 200
    errors: [400, 404, 500]
    schema:
      request: "ResolveReq"
      response: "ResolveResp"
  - method: POST
    path: "/v1/spi/xref"
    success: 200
    errors: [400, 500]
    schema:
      request: "XrefReq"
      response: "XrefResp"
```

---

# Tickets & Lanes (DAG seeds)

Phased delivery with strict gates.

```srf.tickets
lanes: ["foundation", "search", "patching", "graph", "diff+refactor", "docs+qa", "ops"]
nodes:
  - id: TKT-sdk
    title: "lens-cli-sdk + CLI contract"
    lane: "foundation"
    allowPaths: ["sdk/**", "common/**"]
    depends: []
    artifacts: ["lens-cli-sdk"]
    estimate_hours: 24

  - id: TKT-sripgrep
    title: "sripgrep MVP"
    lane: "search"
    allowPaths: ["tools/sripgrep/**"]
    depends: ["TKT-sdk"]
    artifacts: ["sripgrep"]
    estimate_hours: 24

  - id: TKT-scontext
    title: "scontext MVP"
    lane: "search"
    allowPaths: ["tools/scontext/**"]
    depends: ["TKT-sdk","TKT-sripgrep"]
    artifacts: ["scontext"]
    estimate_hours: 24

  - id: TKT-spatch
    title: "spatch MVP (AST+fuzzy+semantic)"
    lane: "patching"
    allowPaths: ["tools/spatch/**"]
    depends: ["TKT-sdk"]
    artifacts: ["spatch"]
    estimate_hours: 56

  - id: TKT-simpact
    title: "simpact"
    lane: "graph"
    allowPaths: ["tools/simpact/**"]
    depends: ["TKT-sdk"]
    artifacts: ["simpact"]
    estimate_hours: 24

  - id: TKT-sgraph
    title: "sgraph"
    lane: "graph"
    allowPaths: ["tools/sgraph/**"]
    depends: ["TKT-sdk"]
    artifacts: ["sgraph"]
    estimate_hours: 24

  - id: TKT-sdiffx
    title: "sdiffx"
    lane: "diff+refactor"
    allowPaths: ["tools/sdiffx/**"]
    depends: ["TKT-sdk"]
    artifacts: ["sdiffx"]
    estimate_hours: 32

  - id: TKT-srefactor
    title: "srefactor"
    lane: "diff+refactor"
    allowPaths: ["tools/srefactor/**"]
    depends: ["TKT-sdiffx","TKT-sgraph"]
    artifacts: ["srefactor"]
    estimate_hours: 40

  - id: TKT-sdoc
    title: "sdoc"
    lane: "docs+qa"
    allowPaths: ["tools/sdoc/**"]
    depends: ["TKT-sdk","TKT-sripgrep"]
    artifacts: ["sdoc"]
    estimate_hours: 20

  - id: TKT-sqa
    title: "sqa"
    lane: "docs+qa"
    allowPaths: ["tools/sqa/**"]
    depends: ["TKT-scontext"]
    artifacts: ["sqa"]
    estimate_hours: 28

  - id: TKT-shealth
    title: "shealth"
    lane: "ops"
    allowPaths: ["tools/shealth/**"]
    depends: ["TKT-sdk"]
    artifacts: ["shealth"]
    estimate_hours: 12
```

---

# Reporting (work record)

Seed log for kickoff and gates.

```srf.log
entries:
  - at: "2025-09-03T13:00:00Z"
    actor: "Nathan"
    note: "Approved proposed tool list and contracts."
  - at: "2025-09-03T18:00:00Z"
    actor: "DevX"
    note: "Set P0 SLOs for sripgrep + scontext; strict budgets applied."
```

---

# Change Log (narrative)

* 2025-09-03 — Initial SRF for CLI suite; set P0/P1 scopes and SLOs.
