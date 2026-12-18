# ADR-003: Clock and Time-Domain Model

- Status: **Accepted — conceptual model**
- Date: 2026-12-18
- Scope: Clock observations and prediction

## Context

XRs must compare local elapsed time with media and program positions without confusing wall-clock time, media timestamps, and live-program time. Wall clocks may be adjusted; a disconnected device cannot observe remote live changes.

## Decision

Maintain explicit, separate time domains:

1. **Monotonic time** — local elapsed-time source used for progression within a clock epoch.
2. **UTC/wall-clock time** — externally meaningful time, potentially adjusted and never used as the sole elapsed-time source.
3. **Media presentation time (PTS)** — position in a media stream or track.
4. **Program time** — position on the live program timeline.
5. **Observation time** — local monotonic instant when a reference was received.

Every conversion between domains requires an explicit mapping, provenance, and uncertainty. No implicit cast or assumed equivalence is permitted.

## Reference observation

A normalized reference observation should carry the source identity, authorization-context identifier (not credentials), program-time anchor, corresponding media anchor when available, local monotonic observation instant, source timestamp/provenance, uncertainty, and freshness/validity metadata. Missing source data remains missing; it must not be fabricated.

## Prediction

Given a trusted anchor `(P0, M0)`, estimate program time at monotonic instant `M` as:

`P_est(M) = P0 + r × (M - M0)`

Here `r` is a modeled progression rate, not an unconditional constant. Pauses, discontinuities, source behavior, and clock-epoch changes may invalidate or alter the prediction. Uncertainty must grow according to the selected error model while no fresh reference is available.

A prediction is not an observation of remote events. The system must expose that limitation and the age/uncertainty of the last trusted anchor.

## Clock epochs and sleep/resume

A monotonic source may reset or change behavior across reboot, process restart, device sleep, or platform-specific lifecycle events. The implementation must detect epoch discontinuity where possible, invalidate unsafe extrapolations, and reacquire a trusted anchor rather than silently joining incomparable clock values.

## Open parameters

Maximum anchor age, uncertainty growth model, prediction horizon, and acceptable drift remain TBD until product scenarios and measurements are approved.

## Verification

Use injected deterministic clocks. Test wall-clock adjustment, monotonic progression, sleep/resume, epoch reset, stale references, pause, and discontinuity without relying on real-time sleeps.

## Related decisions

- ADR-004: Media Timeline
