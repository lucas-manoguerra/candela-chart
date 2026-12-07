# ADR-0006: Typed errors and diagnostics boundaries

- Status: Accepted
- Date: 2026-12-07

## Context

The chart library exposes domain validation errors as part of its public Rust API. Handwritten `Display` and `Error` implementations add boilerplate and create opportunities for inconsistent messages. The library currently contains deterministic data and time primitives, not an application runtime or an operational logging pipeline.

## Decision

- Use `thiserror` 2.x to derive standard error implementations for public domain errors. Keep error enums and structs owned by Candela; do not expose third-party error types in public signatures.
- Keep `anyhow` out of the library API. It is appropriate at application and executable boundaries where callers need contextual error chains rather than a stable, matchable domain error type.
- Do not install a global tracing subscriber from the library. Subscriber lifecycle and output configuration belong to the executable host.
- Adopt `tracing` in library modules only when there are meaningful operational events or spans to expose to downstream subscribers. Do not instrument per-observation hot paths or emit logs for ordinary validation failures by default.
- Keep `tracing-subscriber` in executable crates, where filters, formatting, and output destinations can be configured by the host.

## Consequences

- Public errors remain concrete, matchable, and independent of the derive crate's implementation details.
- Error display text is defined alongside each variant.
- Applications can choose their own diagnostics subscriber and filtering policy.
- The current chart data primitives do not acquire an unused logging dependency or hot-path instrumentation overhead. Revisit `tracing` when ingestion, rendering, or provider orchestration introduces operational workflows.
