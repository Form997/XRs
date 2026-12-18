# ADR-007: Programming Language Strategy

- Status: **Accepted**
- Date: 2026-12-18
- Scope: XRs shared core and platform applications
- Decision owners: XRs project maintainers

## Context

XRs requires consistent synchronization behavior across supported platforms. Clock estimation, timeline mapping, drift handling, cache policy, and recovery decisions must not be reimplemented independently in each platform UI. The project also needs native integration with Android and a future desktop application.

## Decision

### 1. Rust — shared system core

Rust is the primary language for the shared XRs core and domain engines, including:

- synchronization policy and session orchestration;
- clock observations, monotonic-time handling, and uncertainty estimation;
- media/program timeline mapping;
- cache metadata, integrity, and eviction policy;
- recovery and post-reconnection reconciliation;
- shared domain types, diagnostics, and stable application interfaces.

The core is organized as Rust crates within the agreed Modular Monolith. Crate boundaries are logical module boundaries, not separately deployed services.

### 2. Kotlin — Android application layer

Kotlin is the primary language for the Android application shell, including:

- Android UI and application lifecycle;
- permissions, notifications, background-work integration, and device-specific behavior;
- Android playback-surface and platform API integration;
- the bridge to the Rust core.

The exact Rust-to-Kotlin bridge technology (for example, JNI or UniFFI) remains a separate implementation decision and must be validated with a working Android build.

### 3. Desktop — language and UI framework deferred

The Desktop application must consume the same Rust core. Its UI language and framework are intentionally **not selected by this ADR**. TypeScript/Tauri is a candidate, not an accepted requirement. The choice will be made in a later ADR after evaluating target operating systems, packaging, media integration, accessibility, performance, and maintenance cost.

### 4. Native media dependencies

C or C++ may be used only where required to integrate a proven native media library or platform API. Such code is an implementation dependency behind a narrow, documented boundary; it does not replace Rust as the owner of XRs synchronization and domain policy.

FFmpeg and GStreamer are media technologies/libraries, not programming-language choices. Their use, licensing implications, build strategy, and platform compatibility require separate evaluation before adoption.

## Architectural invariants

1. There is one authoritative implementation of synchronization policy in the Rust core.
2. Kotlin and any future Desktop UI must not independently reimplement clock-drift or timeline-reconciliation rules.
3. Platform-specific behavior is exposed to the core through explicit adapter contracts.
4. Platform shells communicate with the core through versioned, testable interfaces.
5. No language or framework is considered implemented merely because it is named in this ADR.
6. The core must remain testable without Android or Desktop UI frameworks.

## Consequences

### Positive

- Shared synchronization behavior across Android and Desktop.
- Rust provides explicit ownership and memory-safety guarantees for core components.
- Kotlin gives the Android shell direct access to Android application and lifecycle APIs.
- Desktop framework selection remains evidence-driven instead of being prematurely fixed.

### Trade-offs and risks

- Cross-language boundaries require interface design, build integration, and debugging discipline.
- Android packaging and Rust native-library delivery need dedicated CI validation.
- Media libraries may introduce native dependencies, platform-specific builds, and licensing obligations.
- Desktop framework selection remains an open decision and may affect packaging and media integration.

## Acceptance and verification criteria

This decision is considered technically validated only after:

- Rust core crates compile and pass unit tests independently;
- an Android application can call a Rust-core function through the selected bridge on a real or emulated device;
- the same deterministic synchronization test vectors produce equivalent results through every platform binding;
- CI builds and tests the supported target triples;
- dependency licenses and platform distribution constraints are reviewed.

## Related decisions

- ADR-001: Modular Monolith
- ADR-002: Rust Core
- ADR-003: Clock Model
- ADR-004: Media Timeline
- ADR-005: Cache Storage
- ADR-006: Platform Adapters
