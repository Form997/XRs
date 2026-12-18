# XRs — System Architecture

- Status: G1 architecture baseline
- Architecture style: Modular Monolith

## 1. System shape

XRs is one application/system with one shared domain core and explicit internal modules. Android and Desktop are platform shells around shared behavior. The initial architecture is not a set of independently deployed services.

## 2. Logical layers

1. Platform shell: UI, lifecycle, permissions, device integration.
2. Application boundary: use cases, command handling, session orchestration.
3. Domain core: clock, timeline, synchronization, media policy, cache policy, recovery.
4. Infrastructure adapters: persistence, filesystem, logging, telemetry, event delivery.
5. External adapters: authorized source-specific capability integration.

## 3. Target directory tree

```text
XRs/
├── README.md
├── CHANGELOG.md
├── LICENSE
├── CONTRIBUTING.md
├── SECURITY.md
├── CODE_OF_CONDUCT.md
├── .gitignore
├── .editorconfig
├── rust-toolchain.toml
├── Cargo.toml
├── Cargo.lock
├── .github/
│   ├── workflows/
│   ├── ISSUE_TEMPLATE/
│   ├── PULL_REQUEST_TEMPLATE.md
│   └── dependabot.yml
├── docs/
│   ├── 00-project-charter.md
│   ├── 01-system-requirements.md
│   ├── 02-system-architecture.md
│   ├── 03-synchronization-model.md
│   ├── 04-offline-media-model.md
│   ├── 05-platform-integration.md
│   ├── 06-security-and-rights.md
│   ├── 07-testing-strategy.md
│   ├── 08-performance-requirements.md
│   ├── 09-deployment-strategy.md
│   ├── 10-compatibility-matrix.md
│   ├── decisions/
│   ├── architecture/
│   ├── operations/
│   └── glossary/
├── architecture/
│   ├── system-context/
│   ├── system-components/
│   ├── module-dependencies/
│   ├── data-flow/
│   ├── synchronization/
│   ├── media-pipeline/
│   ├── offline-mode/
│   ├── recovery/
│   ├── security/
│   └── diagrams/
├── specifications/
│   ├── clock/
│   ├── timeline/
│   ├── synchronization/
│   ├── media/
│   ├── storage/
│   ├── network/
│   ├── recovery/
│   └── platform-adapters/
├── crates/
│   ├── sync-core/
│   ├── clock-engine/
│   ├── timeline-engine/
│   ├── media-engine/
│   ├── cache-engine/
│   ├── recovery-engine/
│   ├── platform-adapter/
│   ├── diagnostics/
│   └── shared-types/
├── platforms/
│   ├── android/
│   │   ├── app/
│   │   ├── ui/
│   │   ├── native-bridge/
│   │   ├── playback/
│   │   └── tests/
│   └── desktop/
│       ├── app/
│       ├── ui/
│       ├── native-core/
│       ├── playback/
│       └── tests/
├── infrastructure/
│   ├── storage/
│   ├── event-bus/
│   ├── configuration/
│   ├── logging/
│   └── telemetry/
├── tests/
│   ├── unit/
│   ├── integration/
│   ├── architecture/
│   ├── synchronization/
│   ├── offline/
│   ├── recovery/
│   ├── performance/
│   ├── compatibility/
│   ├── security/
│   └── fixtures/
├── benchmarks/
│   ├── clock-drift/
│   ├── media-playback/
│   ├── cache-io/
│   └── recovery-latency/
├── research/
│   ├── streaming-protocols/
│   ├── social-platforms/
│   ├── drm-and-rights/
│   ├── time-synchronization/
│   ├── related-products/
│   └── feasibility/
├── tools/
│   ├── dev-scripts/
│   ├── test-data/
│   ├── diagnostics/
│   └── release/
└── examples/
    ├── local-media/
    ├── simulated-live/
    └── synchronization-demo/
```

This is the complete target tree. Directories and crates are created when their first real artifact is ready; empty folders are not represented as completed implementation.

## 4. Module responsibilities

| Module | Owns | Must not own |
|---|---|---|
| sync-core | Session orchestration and sync policy | Codec implementation |
| clock-engine | Clock observations, monotonic progression, uncertainty | UI lifecycle |
| timeline-engine | Mapping between media time and program time | Network acquisition |
| media-engine | Demux/decode/playback integration boundary | Platform authorization policy |
| cache-engine | Segment metadata, persistence, integrity, eviction | Timeline correction decisions |
| recovery-engine | Reconnection and reconciliation workflow | Fabricating a reference |
| platform-adapter | Source-specific authorized capabilities | Cross-platform sync policy |
| diagnostics | Structured operational events and metrics | Mutating business state |
| shared-types | Stable shared value types/contracts | Arbitrary business logic |

## 5. Dependency rules

- Platform shells depend inward on application interfaces.
- Application orchestration depends on domain contracts.
- Domain modules do not import UI frameworks.
- Domain modules must not depend on concrete platform implementations.
- Infrastructure implementations satisfy interfaces defined at appropriate boundaries.
- Cross-module calls use public APIs; private storage is not accessed directly.
- Cyclic crate dependencies are prohibited.
- Shared types remain small and stable; they must not become a dumping ground.

## 6. Runtime and persistence

Rust is the accepted language for the shared domain core and synchronization engines. Kotlin is the accepted language for the Android application shell and device integration. The Desktop UI language/framework remains open and requires a later evidence-based ADR. Platform shells must call the Rust core through explicit interfaces; they must not duplicate synchronization policy. The bridge technology for Android and the media backend remain subject to implementation validation and separate decisions. SQLite is a candidate for cache metadata; media bytes remain in managed files or platform-approved storage. No database or media backend is claimed implemented in G1. See [ADR-007 — Programming Language Strategy](decisions/ADR-007-programming-language-strategy.md).

## 7. Failure boundaries

The system must treat reference loss, stale references, missing segments, cache corruption, storage exhaustion, decoder failure, permission denial, and unsupported platform capability as distinct states with explicit recovery behavior.
