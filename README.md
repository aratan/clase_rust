# Open RTL Assurance & Reproducible Driver Generation

Local-first Rust toolkit for auditing Verilog/SystemVerilog RTL, producing evidence-backed findings, generating formal properties (SVA), and generating portable Rust `no_std` drivers.

## Design principles

- The Rust core works without external EDA tools or network access.
- One RTL intermediate representation (IR) feeds static analysis, SVA generation, and driver generation.
- Yosys, SymbiYosys, and Verilator are optional verification adapters, never runtime requirements.
- Local LLM assistance is optional and cannot silently convert suggestions into verified findings.
- Findings must include source locations and explainable evidence.

## Repository layout

- `crates/rtl-auditor`: library and CLI; the single owner of parsing, IR, analysis, and output contracts.
- `docs/ARCHITECTURE.md`: architecture and implementation boundaries.

## Status

- Workspace bootstrap, CLI, formatting, tests, and Clippy: implemented and CI-verified.
- SystemVerilog parser adapter: initial ANSI/non-ANSI module extraction implemented; source-located IR lowering remains pending.
- Static rules, SVA generation, and driver generation: not yet implemented.

## Development

```sh
cargo fmt --all -- --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

## Roadmap

1. Complete RTL parser adapter and source-located intermediate representation.
2. Deterministic static checks with evidence.
3. SVA generation and optional formal-tool execution.
4. Register-map extraction and Rust `no_std` driver generation.
5. Integration fixtures and reproducible end-to-end validation.
