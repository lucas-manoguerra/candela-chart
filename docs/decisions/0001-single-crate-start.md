# ADR-0001: Start with a single library crate

- Status: Accepted
- Date: 2026-12-07

## Context

The charting library is expected to grow across data, time and price scales, layout, rendering, interaction, indicators, and drawing tools. Creating a crate for every anticipated subsystem before its contracts are understood would increase dependency and release-management overhead.

## Decision

Start with one public Rust library crate and establish internal module boundaries as behavior is implemented. Split into workspace crates only when there is a demonstrated need for independent compilation, dependency isolation, ownership, or release cadence.

Keep UI-framework integration outside the chart core. Candela Desktop will consume the library through its public API and, once published, a versioned Cargo dependency.

## Consequences

- The library has a simple build and release surface.
- Internal APIs can evolve while public contracts remain small.
- Future crate boundaries will be evidence-driven rather than speculative.
