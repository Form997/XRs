# XRs — System Requirements

- Status: Initial requirements baseline
- Milestone: G1

## 1. Requirement language

- MUST: mandatory for the stated scope.
- SHOULD: recommended; deviations require rationale.
- MAY: optional.
- TBD: unresolved and must not be silently assumed.

Each requirement is assigned an identifier for traceability.

## 2. Functional requirements

| ID | Requirement | Priority | Verification |
|---|---|---|---|
| FR-001 | The system MUST represent a media program timeline independently from wall-clock display time. | Must | Unit/integration |
| FR-002 | The system MUST record the provenance and observation time of each trusted timeline reference. | Must | Unit |
| FR-003 | The system MUST distinguish observed, predictive, stale, and unavailable reference states. | Must | State-machine tests |
| FR-004 | The system MUST play eligible local media without requiring an active network connection. | Must | Offline integration |
| FR-005 | The system MUST expose uncertainty when extrapolating a timeline without a live reference. | Must | Unit |
| FR-006 | The system MUST detect reconnection and request a fresh authorized reference when available. | Must | Integration |
| FR-007 | The system MUST calculate timeline divergence before applying a correction. | Must | Deterministic tests |
| FR-008 | The system MUST preserve media/cache integrity metadata. | Must | Integrity tests |
| FR-009 | Platform adapters MUST report unsupported capabilities explicitly. | Must | Contract tests |
| FR-010 | The system SHOULD support diagnostic event export without leaking credentials or protected media. | Should | Security tests |

## 3. Quality requirements

- Reliability: state transitions must be deterministic for the same inputs.
- Observability: report reference age, estimated drift, uncertainty, and recovery outcome.
- Performance: establish measurable budgets in G1 and validate them on target hardware in later milestones.
- Portability: core domain logic must not depend on Android or desktop UI frameworks.
- Maintainability: module APIs and dependency directions must be documented.
- Security: secrets and protected content must not be logged.
- Testability: time, network, and media sources must be injectable or simulated.

## 4. Constraints

- No reference signal means no observation of remote live changes.
- Platform APIs and terms vary and can change.
- Media codecs, manifests, and device capabilities vary.
- Local storage can be evicted, corrupted, or exhausted.
- Device clocks can drift, sleep, or be adjusted.

## 5. Open questions

- Which authorized media acquisition mechanisms are available per platform?
- Which manifest timing fields are exposed by each permitted source?
- What maximum offline prediction duration is acceptable?
- What correction behavior is least disruptive for audio/video?
- Which target Android and desktop versions will be supported?

These questions require evidence or product decisions; they are not assumed answered by this baseline.
