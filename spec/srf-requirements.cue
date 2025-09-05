// Generated requirements from SRF analysis
// Timestamp: 2025-09-04T14:32:13.470Z
// API Version: arbiter.dev/v2
// SRF Version: 1.1
// Primary Language: unknown

package requirements

apiVersion: "arbiter.dev/v2"
kind: "Requirements"
metadata: {
    name: "parsed-requirements"
    generated: "2025-09-04T14:32:13.470Z"
    source: "srf-analysis"
    srf_version: "1.1"
    primary_language: "unknown"
}

// SRF Technical Specifications
technical_specs: {
    languages: []
    primary_language: "unknown"
}

requirements: {
    "GROUP-overview-narrative": {
        title: "Overview (narrative)"
        description: ""
        requirements: {
        }
    }
    "GROUP-design-pillars": {
        title: "Design pillars"
        description: ""
        requirements: {
            "REQ-fairness-preregister-01": {
                title: "**Fairness:** preregistered metrics; time-based splits; random sampling; no cherry-picking; license-clean"
                description: "**Fairness:** preregistered metrics; time-based splits; random sampling; no cherry-picking; license-clean."
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-reproducibility-fixe-02": {
                title: "**Reproducibility:** fixed seeds; pinned SHAs; Docker images; deterministic JSONL outputs"
                description: "**Reproducibility:** fixed seeds; pinned SHAs; Docker images; deterministic JSONL outputs."
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-comprehensiveness-mu-03": {
                title: "**Comprehensiveness:** multiple languages (py, js/ts, go, rust, java), repo sizes, and task families"
                description: "**Comprehensiveness:** multiple languages (py, js/ts, go, rust, java), repo sizes, and task families."
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-automation-one-comma-04": {
                title: "**Automation:** one command to run all tasks, sweep params, and emit a signed report"
                description: "**Automation:** one command to run all tasks, sweep params, and emit a signed report."
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
        }
    }
    "GROUP-decisions-adr-summary": {
        title: "Decisions (ADR summary)"
        description: ""
        requirements: {
            "REQ-adr-b001-use-commit--05": {
                title: "**ADR-B001:** Use commit-pair mining from OSS PRs for ground-truth patches"
                description: "**ADR-B001:** Use commit-pair mining from OSS PRs for ground-truth patches. *Accepted.*"
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-adr-b002-time-split--06": {
                title: "**ADR-B002:** Time split: train/dev before T, eval after T; no repos overlapping by author/time leakage"
                description: "**ADR-B002:** Time split: train/dev before T, eval after T; no repos overlapping by author/time leakage. *Accepted.*"
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-adr-b003-stress-test-07": {
                title: "**ADR-B003:** Stress tests by controlled perturbations (formatting, whitespace, reorder, tiny context drift)"
                description: "**ADR-B003:** Stress tests by controlled perturbations (formatting, whitespace, reorder, tiny context drift). *Accepted.*"
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-adr-b004-baselines-i-08": {
                title: "**ADR-B004:** Baselines include ripgrep, GNU patch (-p\*, fuzz), git apply, and trivial AST-less strategies"
                description: "**ADR-B004:** Baselines include ripgrep, GNU patch (-p\*, fuzz), git apply, and trivial AST-less strategies. *Accepted.*"
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-id-adr-b001-09": {
                title: "id: ADR-B001"
                description: "id: ADR-B001"
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-id-adr-b002-10": {
                title: "id: ADR-B002"
                description: "id: ADR-B002"
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-id-adr-b003-11": {
                title: "id: ADR-B003"
                description: "id: ADR-B003"
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-id-adr-b004-12": {
                title: "id: ADR-B004"
                description: "id: ADR-B004"
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
        }
    }
    "GROUP-risks-mitigations-narrative": {
        title: "Risks & Mitigations (narrative)"
        description: ""
        requirements: {
            "REQ-id-risk-bias-13": {
                title: "id: RISK-bias"
                description: "id: RISK-bias"
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-id-risk-leak-14": {
                title: "id: RISK-leak"
                description: "id: RISK-leak"
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-id-risk-flaky-15": {
                title: "id: RISK-flaky"
                description: "id: RISK-flaky"
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
        }
    }
    "GROUP-benchmark-taxonomy-narrative": {
        title: "Benchmark taxonomy (narrative)"
        description: ""
        requirements: {
            "REQ-id-req-bench-retriev-16": {
                title: "id: REQ-bench-retrieval"
                description: "id: REQ-bench-retrieval"
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-1k-tasks-across-5-la-17": {
                title: "\"≥1k tasks across 5 langs\""
                description: "\"≥1k tasks across 5 langs\""
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-gold-spans-from-symb-18": {
                title: "\"Gold spans from symbol defs/PR hunks\""
                description: "\"Gold spans from symbol defs/PR hunks\""
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-id-req-bench-context-19": {
                title: "id: REQ-bench-context"
                description: "id: REQ-bench-context"
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-95-gold-span-coverag-20": {
                title: "\">=95% gold-span coverage within budget\""
                description: "\">=95% gold-span coverage within budget\""
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-no-duplicate-lines-i-21": {
                title: "\"No duplicate lines in packs\""
                description: "\"No duplicate lines in packs\""
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-id-req-bench-spatch-22": {
                title: "id: REQ-bench-spatch"
                description: "id: REQ-bench-spatch"
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-2k-patch-cases-5-dri-23": {
                title: "\">=2k patch cases; ≥5 drift types\""
                description: "\">=2k patch cases; ≥5 drift types\""
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-report-reliability-s-24": {
                title: "\"Report reliability-score calibration (AUC ≥ 0"
                description: "\"Report reliability-score calibration (AUC ≥ 0.8)\""
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-id-req-bench-impact-25": {
                title: "id: REQ-bench-impact"
                description: "id: REQ-bench-impact"
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-p-10-0-75-on-gold-26": {
                title: "\"P@10 ≥ 0"
                description: "\"P@10 ≥ 0.75 on gold\""
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-id-req-bench-graph-27": {
                title: "id: REQ-bench-graph"
                description: "id: REQ-bench-graph"
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-answer-correctness-0-28": {
                title: "\"Answer correctness ≥ 0"
                description: "\"Answer correctness ≥ 0.9\""
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-id-req-bench-diff-29": {
                title: "id: REQ-bench-diff"
                description: "id: REQ-bench-diff"
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-f1-0-9-on-rename-mov-30": {
                title: "\"F1 ≥ 0"
                description: "\"F1 ≥ 0.9 on rename/move\""
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-id-req-bench-refacto-31": {
                title: "id: REQ-bench-refactor"
                description: "id: REQ-bench-refactor"
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-zero-missed-refs-bui-32": {
                title: "\"Zero missed refs; build passes\""
                description: "\"Zero missed refs; build passes\""
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-id-req-bench-docs-33": {
                title: "id: REQ-bench-docs"
                description: "id: REQ-bench-docs"
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-0-8-agreement-with-e-34": {
                title: "\">=0"
                description: "\">=0.8 agreement with expert ratings\""
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-id-req-bench-qa-35": {
                title: "id: REQ-bench-qa"
                description: "id: REQ-bench-qa"
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-precision-0-99-under-36": {
                title: "\"Precision ≥ 0"
                description: "\"Precision ≥ 0.99 under --strict\""
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
        }
    }
    "GROUP-data-specification-structured": {
        title: "Data specification (structured)"
        description: ""
        requirements: {
            "REQ-id-c-py-37": {
                title: "id: C-py"
                description: "id: C-py"
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-id-c-js-38": {
                title: "id: C-js"
                description: "id: C-js"
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-id-c-go-39": {
                title: "id: C-go"
                description: "id: C-go"
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-id-c-rs-40": {
                title: "id: C-rs"
                description: "id: C-rs"
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-id-c-java-41": {
                title: "id: C-java"
                description: "id: C-java"
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-name-time-split-42": {
                title: "name: time_split"
                description: "name: time_split"
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-name-fmt-43": {
                title: "name: fmt"
                description: "name: fmt"
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-name-ws-44": {
                title: "name: ws"
                description: "name: ws"
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-name-reorder-45": {
                title: "name: reorder"
                description: "name: reorder"
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-name-rename-46": {
                title: "name: rename"
                description: "name: rename"
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-name-context-shift-47": {
                title: "name: context_shift"
                description: "name: context_shift"
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-name-move-48": {
                title: "name: move"
                description: "name: move"
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
        }
    }
    "GROUP-ground-truth-mining-algorithm": {
        title: "Ground-truth mining (algorithm)"
        description: ""
        requirements: {
            "REQ-enumerate-merged-prs-49": {
                title: "\"Enumerate merged PRs within window; filter to single-language changes per task\""
                description: "\"Enumerate merged PRs within window; filter to single-language changes per task\""
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-for-each-file-level--50": {
                title: "\"For each file-level hunk: record preimage (base commit), postimage (merge commit)\""
                description: "\"For each file-level hunk: record preimage (base commit), postimage (merge commit)\""
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-generate-unified-dif-51": {
                title: "\"Generate unified diff (gold patch) and invariants (parse-ok, formatter-stable)\""
                description: "\"Generate unified diff (gold patch) and invariants (parse-ok, formatter-stable)\""
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-create-drift-variant-52": {
                title: "\"Create drift variants by applying perturbations to preimage before patch\""
                description: "\"Create drift variants by applying perturbations to preimage before patch\""
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-record-verify-cmd-if-53": {
                title: "\"Record verify_cmd if repo has deterministic build/tests; else parse-only\""
                description: "\"Record verify_cmd if repo has deterministic build/tests; else parse-only\""
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
        }
    }
    "GROUP-metrics-scoring-structured": {
        title: "Metrics & scoring (structured)"
        description: ""
        requirements: {
            "REQ-name-bootstrap-ci-54": {
                title: "name: \"bootstrap_CI\""
                description: "name: \"bootstrap_CI\""
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-name-randomization-t-55": {
                title: "name: \"randomization_test\""
                description: "name: \"randomization_test\""
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
        }
    }
    "GROUP-harness-cli-automation": {
        title: "Harness (CLI + automation)"
        description: ""
        requirements: {
            "REQ-name-lens-bench-run-56": {
                title: "name: \"lens-bench run\""
                description: "name: \"lens-bench run\""
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-name-suite-type-enum-57": {
                title: "{ name: \"--suite\", type: \"enum\", values: [all, retrieval, context, spatch, impact, graph, diff, refactor, qa], default: all }"
                description: "{ name: \"--suite\", type: \"enum\", values: [all, retrieval, context, spatch, impact, graph, diff, refactor, qa], default: all }"
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-name-split-type-enum-58": {
                title: "{ name: \"--split\", type: \"enum\", values: [dev, eval], default: dev }"
                description: "{ name: \"--split\", type: \"enum\", values: [dev, eval], default: dev }"
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-name-seed-type-int-d-59": {
                title: "{ name: \"--seed\", type: \"int\", default: 42 }"
                description: "{ name: \"--seed\", type: \"int\", default: 42 }"
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-name-budget-ms-type--60": {
                title: "{ name: \"--budget-ms\", type: \"int\", default: 200 }"
                description: "{ name: \"--budget-ms\", type: \"int\", default: 200 }"
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-name-jobs-type-int-d-61": {
                title: "{ name: \"--jobs\", type: \"int\", default: 8 }"
                description: "{ name: \"--jobs\", type: \"int\", default: 8 }"
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-name-lens-bench-swee-62": {
                title: "name: \"lens-bench sweep\""
                description: "name: \"lens-bench sweep\""
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-name-suite-type-enum-63": {
                title: "{ name: \"--suite\", type: \"enum\", values: [retrieval, context, spatch], default: retrieval }"
                description: "{ name: \"--suite\", type: \"enum\", values: [retrieval, context, spatch], default: retrieval }"
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-name-strategy-type-e-64": {
                title: "{ name: \"--strategy\", type: \"enum\", values: [grid, random, bayes], default: bayes }"
                description: "{ name: \"--strategy\", type: \"enum\", values: [grid, random, bayes], default: bayes }"
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-name-trials-type-int-65": {
                title: "{ name: \"--trials\", type: \"int\", default: 50 }"
                description: "{ name: \"--trials\", type: \"int\", default: 50 }"
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-name-params-type-fil-66": {
                title: "{ name: \"--params\", type: \"file\", required: true }"
                description: "{ name: \"--params\", type: \"file\", required: true }"
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-name-objective-type--67": {
                title: "{ name: \"--objective\", type: \"string\", default: \"maximize Recall@10\" }"
                description: "{ name: \"--objective\", type: \"string\", default: \"maximize Recall@10\" }"
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-name-lens-bench-repo-68": {
                title: "name: \"lens-bench report\""
                description: "name: \"lens-bench report\""
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-name-from-type-path--69": {
                title: "{ name: \"--from\", type: \"path\", required: true }"
                description: "{ name: \"--from\", type: \"path\", required: true }"
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-name-out-type-path-r-70": {
                title: "{ name: \"--out\", type: \"path\", required: true }"
                description: "{ name: \"--out\", type: \"path\", required: true }"
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-id-rg-71": {
                title: "id: rg"
                description: "id: rg"
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-id-gnu-patch-72": {
                title: "id: gnu-patch"
                description: "id: gnu-patch"
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-id-git-apply-73": {
                title: "id: git-apply"
                description: "id: git-apply"
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-id-comby-74": {
                title: "id: comby"
                description: "id: comby"
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
        }
    }
    "GROUP-task-schemas-golden-formats": {
        title: "Task schemas (golden formats)"
        description: ""
        requirements: {
        }
    }
    "GROUP-contracts-scenarios-fairness-determinism": {
        title: "Contracts & Scenarios (fairness + determinism)"
        description: ""
        requirements: {
            "REQ-name-license-clean-c-75": {
                title: "{ name: \"license-clean\", cue: \"repos are OSI-approved and attribution preserved\" }"
                description: "{ name: \"license-clean\", cue: \"repos are OSI-approved and attribution preserved\" }"
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-name-pinned-shas-cue-76": {
                title: "{ name: \"pinned-shas\", cue: \"all tasks cite immutable SHAs\" }"
                description: "{ name: \"pinned-shas\", cue: \"all tasks cite immutable SHAs\" }"
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-name-deterministic-j-77": {
                title: "{ name: \"deterministic-jsonl\", cue: \"key order and ties fixed\" }"
                description: "{ name: \"deterministic-jsonl\", cue: \"key order and ties fixed\" }"
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-name-seeded-runs-cue-78": {
                title: "{ name: \"seeded-runs\", cue: \"identical results for same seed\" }"
                description: "{ name: \"seeded-runs\", cue: \"identical results for same seed\" }"
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-name-no-cherry-pick--79": {
                title: "{ name: \"no-cherry-pick\", relation: \"sampled by public rule with fixed seed and quota\" }"
                description: "{ name: \"no-cherry-pick\", relation: \"sampled by public rule with fixed seed and quota\" }"
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-id-scn-spatch-drift-80": {
                title: "id: SCN-spatch-drift"
                description: "id: SCN-spatch-drift"
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-id-scn-retrieval-lat-81": {
                title: "id: SCN-retrieval-latency"
                description: "id: SCN-retrieval-latency"
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-id-scn-context-budge-82": {
                title: "id: SCN-context-budget"
                description: "id: SCN-context-budget"
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
        }
    }
    "GROUP-showcase-scripts-deterministic-demos": {
        title: "Showcase scripts (deterministic demos)"
        description: ""
        requirements: {
            "REQ-id-show-spatch-renam-83": {
                title: "id: SHOW-spatch-rename-move"
                description: "id: SHOW-spatch-rename-move"
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-id-show-impact-test--84": {
                title: "id: SHOW-impact-test-surfacing"
                description: "id: SHOW-impact-test-surfacing"
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-id-show-qa-with-cita-85": {
                title: "id: SHOW-qa-with-citations"
                description: "id: SHOW-qa-with-citations"
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-asciinema-true-86": {
                title: "asciinema: true"
                description: "asciinema: true"
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-html-report-true-87": {
                title: "html-report: true"
                description: "html-report: true"
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
        }
    }
    "GROUP-testing-strategy-narrative": {
        title: "Testing Strategy (narrative)"
        description: ""
        requirements: {
        }
    }
    "GROUP-tickets-lanes-dag-seeds": {
        title: "Tickets & Lanes (DAG seeds)"
        description: ""
        requirements: {
            "REQ-id-tkt-data-mine-88": {
                title: "id: TKT-data-mine"
                description: "id: TKT-data-mine"
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-id-tkt-data-queries-89": {
                title: "id: TKT-data-queries"
                description: "id: TKT-data-queries"
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-id-tkt-harness-core-90": {
                title: "id: TKT-harness-core"
                description: "id: TKT-harness-core"
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-id-tkt-baselines-91": {
                title: "id: TKT-baselines"
                description: "id: TKT-baselines"
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-id-tkt-showcase-92": {
                title: "id: TKT-showcase"
                description: "id: TKT-showcase"
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-id-tkt-analytics-93": {
                title: "id: TKT-analytics"
                description: "id: TKT-analytics"
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-id-tkt-ops-94": {
                title: "id: TKT-ops"
                description: "id: TKT-ops"
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
        }
    }
    "GROUP-whitepaper-prep-outline-claims": {
        title: "Whitepaper prep (outline + claims)"
        description: ""
        requirements: {
            "REQ-intro-agents-need-de-95": {
                title: "intro: \"Agents need deterministic, unixy tools; Lens SPI + suite overview\""
                description: "intro: \"Agents need deterministic, unixy tools; Lens SPI + suite overview\""
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-methods-benchmark-ta-96": {
                title: "methods: \"Benchmark taxonomy, data mining, fairness protocols\""
                description: "methods: \"Benchmark taxonomy, data mining, fairness protocols\""
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-results-retrieval-sp-97": {
                title: "results: \"Retrieval, spatch, impact, diff/refactor, QA\""
                description: "results: \"Retrieval, spatch, impact, diff/refactor, QA\""
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-ablations-ast-vs-ast-98": {
                title: "ablations: \"AST vs AST+fuzzy+semantic; budgets; modes\""
                description: "ablations: \"AST vs AST+fuzzy+semantic; budgets; modes\""
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-threats-bias-leakage-99": {
                title: "threats: \"Bias, leakage, flakiness; mitigations\""
                description: "threats: \"Bias, leakage, flakiness; mitigations\""
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-reproducibility-dock-100": {
                title: "reproducibility: \"Docker, SHAs, seeds, scripts\""
                description: "reproducibility: \"Docker, SHAs, seeds, scripts\""
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-structure-aware-patc-101": {
                title: "\"Structure-aware patch reduces damage rate by ≥10× vs GNU patch under drift\""
                description: "\"Structure-aware patch reduces damage rate by ≥10× vs GNU patch under drift\""
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-hybrid-retrieval-imp-102": {
                title: "\"Hybrid retrieval improves Recall@10 by ≥20% over lexical baselines at equal latency\""
                description: "\"Hybrid retrieval improves Recall@10 by ≥20% over lexical baselines at equal latency\""
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
            "REQ-token-bounded-contex-103": {
                title: "\"Token-bounded context packs achieve ≥95% gold coverage with ≤2k tokens\""
                description: "\"Token-bounded context packs achieve ≥95% gold coverage with ≤2k tokens\""
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
        }
    }
    "GROUP-change-log-narrative": {
        title: "Change Log (narrative)"
        description: ""
        requirements: {
            "REQ-2025-09-04-initial-s-104": {
                title: "2025-09-04 — Initial SRF for benchmark suite; fairness rules and task schemas defined"
                description: "2025-09-04 — Initial SRF for benchmark suite; fairness rules and task schemas defined."
                milestone: "M1"
                deliverable: false
                gate: false
                risk: false
                acceptance: [
                ]
            }
        }
    }
}

// Summary statistics
stats: {
    total_groups: 16
    total_requirements: 104
    by_milestone: {
        M1: 104
        M2: 0
        M3: 0
        M4: 0
        M5: 0
    }
    srf_detected: false
    languages_detected: 0
    artifacts_specified: 0
}
