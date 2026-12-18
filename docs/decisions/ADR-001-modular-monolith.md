# ADR-001: Modular Monolith

- Status: **Accepted**
- Date: 2026-12-18
- Scope: Initial system architecture

## Context

XRs is an early-stage product with tightly related clock, timeline, synchronization, media, cache, recovery, and platform-integration behavior. These concerns need clear ownership and testable boundaries, but there is not yet evidence that independently deployed services would provide value.

## Decision

Build XRs as a **Modular Monolith**. The initial product is one deployable application per target platform, backed by a shared domain core. Internal modules have explicit responsibilities and public contracts. A Rust crate boundary may represent a module boundary, but does not imply a separately deployed service.

## Module boundaries

- `sync-core`: session orchestration and synchronization policy.
- `clock-engine`: clock observations, progression, epochs, and uncertainty.
- `timeline-engine`: media-to-program timeline mapping.
- `media-engine`: media pipeline integration boundary.
- `cache-engine`: local media metadata, integrity, retention, and storage policy.
- `recovery-engine`: reconnection and reconciliation workflow.
- `platform-adapter`: authorized source-specific capabilities.
- `diagnostics`: redacted events and metrics.
- `shared-types`: small, stable cross-module contracts.

## Dependency rules

1. Dependencies point toward stable domain contracts, not UI implementations.
2. Platform shells do not own synchronization policy.
3. Domain modules do not depend on platform UI frameworks.
4. Cross-module access uses public APIs; private module state is not reached directly.
5. Cyclic dependencies are prohibited.
6. Infrastructure details are introduced behind narrow interfaces where substitution or testing requires them.

## Consequences

Benefits include simpler local development and deployment, lower operational overhead, and easier deterministic integration testing. The trade-off is that module boundaries must be actively enforced to prevent a tightly coupled monolith.

A move to services is not authorized by this ADR. Any future extraction requires measured scaling, isolation, deployment, or reliability needs and a new ADR.

## Verification

CI should check crate dependency direction and cycles. Integration tests should exercise workflows across module APIs without bypassing those APIs.

## Related decisions

- ADR-002: Rust Core
- ADR-007: Programming Language Strategy
