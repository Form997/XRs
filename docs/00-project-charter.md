# XRs — Project Charter

- Status: Baseline proposal for G1 review
- Project: XRs
- Created: 2026-12-18
- Architecture: Modular Monolith

## 1. Purpose

XRs investigates and builds a lawful, offline-capable synchronized live-media playback system. It aims to keep locally available media playable during network interruptions and to restore alignment with an authorized live timeline reference when connectivity returns.

## 2. Problem statement

A device that has lost all network connectivity cannot observe live events such as a broadcaster pause, seek, interruption, or timeline correction. It can only continue from its last trusted observation using a local clock and a prediction model. When a trusted reference becomes available again, the system can measure divergence and reconcile playback.

Accordingly, XRs must distinguish:
- observed synchronization: a current trusted reference is available;
- predictive synchronization: no current reference is available and the timeline is extrapolated;
- reconciliation: a trusted reference has returned and divergence is being measured and corrected.

XRs must never promise exact live alignment during a complete disconnection.

## 3. Product scope

Initial target environments:
- Android;
- Desktop.

Potential source ecosystems for capability research:
- YouTube;
- Facebook;
- TikTok;
- Instagram.

Naming a platform in the research scope does not imply that its APIs, media manifests, or playback controls are available to XRs. Each integration requires a documented lawful access path and technical verification.

## 4. Goals

1. Define a reliable media timeline and clock model.
2. Support playback from media legitimately available in local storage.
3. Preserve a bounded prediction of the timeline while disconnected.
4. Reconcile against an authorized reference after reconnection.
5. Expose synchronization confidence, uncertainty, and failure states.
6. Share core behavior across supported platforms.
7. Verify behavior through deterministic tests and measurable acceptance criteria.

## 5. Non-goals

- Bypassing DRM, authentication, paywalls, platform restrictions, or access controls.
- Capturing or downloading media without authorization.
- Guaranteeing exact synchronization while no live reference signal exists.
- Claiming universal support for all social platforms.
- Building a distributed microservice system in the initial architecture.
- Replacing the official playback experience where platform terms prohibit integration.

## 6. Architectural decisions

- Modular Monolith.
- Rust is accepted for the shared domain and synchronization core.
- Kotlin is accepted for the Android application layer and device integration.
- Desktop UI language/framework remains open pending a later ADR.
- Platform-specific UI and device integration remain at the edges.
- Modules communicate through explicit contracts.
- Storage and media access must be permission-aware and auditable.

## 7. Accepted architecture decisions

- ADR-001: Modular Monolith.
- ADR-002: Rust Shared Core.
- ADR-003: Clock and Time-Domain Model.
- ADR-004: Media and Program Timeline Mapping.
- ADR-005: Offline Cache and Storage Model (backend still TBD).
- ADR-006: Capability-Based Platform Adapters.
- ADR-007: Programming Language Strategy (Rust core, Kotlin Android, Desktop UI/framework deferred).

## 8. Success criteria for G1

G1 succeeds when requirements, module boundaries, timeline and clock concepts, offline behavior, platform feasibility rules, security constraints, and verification strategy are documented consistently. G1 is documentation and architecture work; it does not constitute a working playback implementation.

## 9. Governance

Any change to project scope, module ownership, security posture, or core architecture must be reviewed and recorded as an Architecture Decision Record (ADR). Claims of implementation or platform compatibility require reproducible evidence.
