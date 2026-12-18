# XRs — Testing Strategy

- Status: G1 verification plan

## 1. Test layers

1. Unit: deterministic tests for clock math, timeline mapping, state transitions, cache metadata, and correction policy.
2. Contract: module API invariants and adapter capability behavior.
3. Architecture: dependency direction, forbidden imports, and absence of cyclic dependencies.
4. Integration: clock + timeline + cache + media + recovery workflows.
5. Offline: network loss, stale anchors, cache gaps, storage exhaustion, and restart behavior.
6. Recovery: reconnection, changed timeline, discontinuity, pause/seek observations, and uncertainty.
7. Compatibility: supported OS versions, codecs, device capabilities, and adapter versions.
8. Security: malformed manifests, path traversal, corrupted files, secret redaction, and permission denial.
9. Performance: CPU, memory, I/O, startup, playback continuity, and recovery latency.

## 2. Deterministic time

Tests must inject a controllable monotonic clock and synthetic reference observations. Tests must not depend on wall-clock sleeps for core correctness.

## 3. Essential scenarios

- Fresh reference followed by normal progression.
- Network loss immediately after a trusted anchor.
- Long disconnection with uncertainty growth.
- Device sleep/resume and monotonic clock epoch changes.
- Source pause or discontinuity observed after reconnection.
- Reconnection with small, medium, and large divergence.
- Missing, duplicated, reordered, and corrupt media segments.
- Cache quota reached during acquisition.
- Unsupported or permission-denied adapter capability.
- Process termination during cache write.

## 4. Evidence requirements

Every test result must identify test suite, commit, environment, and outcome. Platform compatibility claims require reproducible tests on the named platform/version. Simulations must be labelled simulations.

## 5. G1 exit criteria

- Requirements have IDs and verification methods.
- Module boundaries and dependency direction are explicit.
- Time-domain terminology is consistent.
- Offline limitations are explicit.
- Platform support is not overstated.
- Security and rights constraints are documented.
- Later milestones have measurable verification work items.
