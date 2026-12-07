# ADR-0002: Use Lightweight Charts as a behavior reference, not an implementation dependency

- Status: Accepted
- Date: 2026-12-07

## Context

Candela Chart targets a native Rust implementation. TradingView Lightweight Charts v5.3.0 provides a useful public reference for financial chart behavior, public concepts, and extension categories. Its implementation is TypeScript/JavaScript and HTML Canvas, and its repository carries Apache-2.0 licensing plus a TradingView attribution notice.

Lightweight Charts is not the complete TradingView Supercharts product, so it cannot alone define the full product scope.

## Decision

Use the tagged v5.3.0 documentation, examples, release notes, and observable behavior as a functional research baseline. Implement Candela Chart independently in Rust.

Do not add Lightweight Charts as a runtime or build dependency. Do not copy or port upstream source code, tests, fixtures, visual assets, logos, fonts, or branded text. Write independent specifications and tests in Candela's own terminology and architecture.

Maintain a separate Supercharts capability inventory for requirements that are outside Lightweight Charts.

If any upstream code, assets, or other licensed material is proposed for reuse, stop and perform a separate license, attribution, provenance, and compatibility review before merging it.

## Consequences

- Candela Chart remains native Rust and does not require a JavaScript/TypeScript runtime.
- The research baseline is reproducible because it identifies a release tag and commit.
- Similar behavior does not imply copied implementation; each behavior must be specified and tested independently.
- Full Supercharts parity remains a product-level requirements effort, not an assumption derived from this reference.