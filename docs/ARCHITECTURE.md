# Architecture

## Boundary

The Rust workspace owns the product's canonical behavior. External EDA tools
are optional adapters invoked only when explicitly requested.

## Pipeline

`RTL source -> parser -> source-located RTL IR -> static analysis -> findings`

The same IR will later feed:

- SVA property generation;
- optional Yosys/SymbiYosys/Verilator verification adapters;
- register-map extraction and Rust `no_std` driver generation.

## Contracts

- Parsing and static analysis must work offline and without external executables.
- Findings carry file, line/column (when available), rule identifier, severity,
  explanation, and evidence.
- Tool absence is reported as "not run", never as a successful verification.
- LLM output is advisory and must not be represented as formal proof.
- Generated drivers must be deterministic for identical RTL and configuration.

## Deliberately deferred

No custom HDL compiler, full SystemVerilog elaborator, mandatory LLM, or
mandatory EDA dependency will be built in the bootstrap phase.
