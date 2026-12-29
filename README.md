# XRs

**XRs** is a project for investigating and building synchronized live-media playback with an offline-capable playback path.

The initial engineering direction is a **Modular Monolith**: one application/system with explicit internal module boundaries. The first milestone, **G1 — Foundation & Architecture**, establishes the system charter, requirements, architecture, module contracts, security constraints, and verification strategy before implementation of the playback engines.

> Project identity: XRs. The repository name and primary project name are intentionally kept as `XRs`.

## Project status

| Area | Status |
|---|---|
| Project identity | Established |
| Architecture style | Modular Monolith |
| Directory architecture | Specified |
| Git branch model | Specified |
| G1 documents | 11 baseline documents + 7 ADRs drafted; review pending |
| Runtime implementation | G2 experimental Rust program clock, no playback engine yet |
| Platform integrations | Not verified |

This repository distinguishes **planned**, **specified**, **implemented**, and **verified** work. A platform or feature must not be described as supported until its lawful access path and behavior have been tested with evidence.

## Core objective

Investigate whether locally cached media can continue playing during network loss while maintaining the best achievable alignment with a live program timeline, then reconcile against an authorized live reference after connectivity returns.

A fully disconnected device cannot observe live changes occurring elsewhere. During an outage, synchronization is therefore predictive and bounded by the last trusted timeline observation and clock uncertainty. Exact live alignment cannot be guaranteed without a continuing reference signal.

## Architecture principles

- Modular Monolith; no premature microservices.
- Rust is the accepted language for the shared synchronization and media-domain core; Kotlin is the accepted language for the Android application layer. Desktop UI language/framework remains open.
- Platform UI and device integration must not duplicate synchronization policy.
- Explicit contracts between clock, timeline, media, cache, recovery, and platform-adapter modules.
- Testable state machines, deterministic fixtures, observability, and documented failure behavior.
- Respect platform terms, copyright, DRM, authentication, and access controls. No bypassing protected streams or access restrictions.

## Planned top-level structure

- `docs/`: normative project and engineering documentation.
- `architecture/`: architecture views, boundaries, and diagrams.
- `specifications/`: detailed behavioral and data specifications.
- `crates/`: Rust modules.
- `platforms/`: Android and desktop applications.
- `infrastructure/`: shared infrastructure abstractions.
- `tests/` and `benchmarks/`: verification and performance measurement.
- `research/`: protocol and platform capability evidence.
- `tools/` and `examples/`: development utilities and controlled examples.

The complete target tree is documented in `docs/02-system-architecture.md`. Empty scaffolding is not treated as implementation.

## Milestones

| Milestone | Focus |
|---|---|
| G1 | Foundation and architecture |
| G2 | Clock, timeline, synchronization core |
| G3 | Media pipeline and cache |
| G4 | Offline playback |
| G5 | Network recovery and reconciliation |
| G6 | Authorized platform adapters |
| G7 | Android application |
| G8 | Desktop application |
| G9 | Hardening, compatibility, and release |

## Development workflow

- `main`: reviewed, stable project baseline.
- `develop`: integration branch.
- `feature/*`: scoped work branches.
- `fix/*`: defect corrections.
- `release/*`: release stabilization.
- `hotfix/*`: urgent fixes to a released baseline.

Changes are integrated through review and appropriate tests. Branches are created when work begins; the roadmap does not require creating every future branch in advance.

## G1 acceptance principle

G1 is complete only when its required documents agree with one another, module ownership and dependency rules are explicit, platform feasibility claims are evidence-based, and the verification plan defines measurable tests. G1 does not claim that playback or synchronization engines already exist.

## Changelog

- 2026-12-18 — Initialized the XRs repository and established the project identity and initial engineering direction.
- 2026-12-18 — Accepted ADR-007: Rust shared core, Kotlin Android application, Desktop UI/framework deferred.
- 2026-12-18 — Added ADR-001 through ADR-006 and completed the initial 18-document G1 documentation set; G1 review and acceptance remain pending.

## G2 lab · Follow a live timeline through a simulated outage

Run `cargo test --locked` and `cargo run --locked --example outage` with Rust 1.70 or later and a Cargo version supporting lockfile v4. No media, network service or API key is required.

The injected clock starts at program second 5 with 100 µs of uncertainty. In the example only, drift is bounded by 50 ppm and the horizon is three seconds. At three seconds the position is 8,000,000 µs with uncertainty 250 µs. The next observation at four seconds has status Stale with no usable position. These values are lab settings.

To practice, change the rate to 500,000 ppm, predict the position at three seconds and compare it with the output. Repeat with a paused program. Set max uncertainty to 120 µs and check that the first silent second is Degraded. Reset the epoch after a simulated reboot and check that an observation is required before prediction can resume.

Only pass trusted, current observations of the same program to the clock. The adapter must verify identity, authorization, freshness, provenance and epoch. Explicitly reset on discontinuity. Drift is a measurement for a future correction policy. This crate does not fetch media, change playback speed or guarantee synchronization offline.
