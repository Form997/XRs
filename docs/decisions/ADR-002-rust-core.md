# ADR-002: Rust Shared Core

- Status: **Accepted**
- Date: 2026-12-18
- Scope: Shared domain and synchronization logic

## Context

XRs must provide the same clock, timeline, synchronization, cache-policy, and recovery behavior across Android and Desktop. Reimplementing these rules separately in platform applications would invite behavioral drift and inconsistent fixes.

## Decision

Implement the shared XRs domain core in **Rust**. Rust owns the authoritative implementations of:

- synchronization session state and policy;
- monotonic clock handling and uncertainty calculations;
- media/program timeline mapping;
- cache metadata and integrity policy;
- reconnection and timeline reconciliation;
- shared domain types and core diagnostics.

Platform applications call the core through explicit, versioned interfaces. The core must be testable without a platform UI or device runtime.

## Boundaries

Rust core modules must not import Android UI, Desktop UI, or application-framework types. Platform-specific operations are expressed through adapter contracts. The core must not assume that a source exposes a capability unless the adapter declares it.

## Interoperability

The Android bridge and Desktop integration mechanism are separate implementation choices. FFI, JNI, UniFFI, or another bridge must be selected and validated in the relevant platform milestone; none is presumed implemented by this ADR.

## Consequences

A single implementation improves consistency and supports deterministic testing. Cross-language interfaces, target-specific builds, and native debugging add complexity and require CI coverage.

C/C++ may be used behind narrow boundaries for a necessary native dependency, but it does not replace Rust as the owner of XRs domain policy.

## Verification

- Core crates compile and test independently.
- Deterministic test vectors return equivalent results through each platform binding.
- Supported target builds are exercised in CI.
- No platform UI dependency leaks into domain crates.

## Related decisions

- ADR-001: Modular Monolith
- ADR-007: Programming Language Strategy
