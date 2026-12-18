# ADR-006: Capability-Based Platform Adapters

- Status: **Accepted**
- Date: 2026-12-18
- Scope: External platform and source integrations

## Context

Potential source platforms expose different APIs, player capabilities, timing metadata, permissions, and media rights. Their interfaces and terms may change. Treating all sources as if they provide the same capabilities would create false support claims and unsafe assumptions.

## Decision

Use capability-based adapters behind a stable internal contract. Each adapter declares the capabilities it actually supports, along with version, authorization state, source identity, provenance/freshness metadata, and explicit failure outcomes.

Potential capabilities are independently optional:
- discover an authorized live session;
- obtain an authorized program-timeline reference;
- obtain media permitted for local playback/cache;
- observe pause, seek, discontinuity, or program changes;
- report source freshness and diagnostics.

An adapter must distinguish unsupported, permission-denied, expired, transient-failure, and successful outcomes. It must implement bounded timeouts and cancellation.

## Compliance gate

Before an adapter is implemented or advertised as supported, record official documentation, applicable terms, permission scopes, rights basis, rate limits, technical access path, and reproducible test evidence. If no lawful supported path exists, the capability remains unsupported.

No scraping of private endpoints, DRM circumvention, credential harvesting, or bypass of access controls is allowed.

## Platform neutrality

The synchronization core consumes normalized reference observations and media descriptors. Platform-specific assumptions remain inside adapters. The core must never infer that a capability exists merely because a platform is listed as a research target.

## Consequences

Capability declarations make partial support explicit and allow adapters to evolve independently. They also require contract versioning, conformance tests, and ongoing platform-policy review.

## Verification

Use adapter contract tests for declared capabilities, unsupported outcomes, authorization denial, expired access, malformed data, timeout, cancellation, and safe diagnostics.

## Related decisions

- ADR-003: Clock Model
- ADR-004: Media Timeline
- ADR-005: Cache Storage
- ADR-007: Programming Language Strategy
