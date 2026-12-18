# XRs — Synchronization Model

- Status: Conceptual specification baseline
- Milestone: G1

## 1. Time domains

XRs distinguishes:
- Media presentation time (PTS): position on the media stream timeline.
- Program time: position relative to the live program timeline.
- UTC/wall-clock time: externally meaningful timestamp, subject to clock adjustment.
- Monotonic time: local elapsed-time source that should not move backward during a running session.
- Observation time: local monotonic instant at which a reference was received.

These domains must never be mixed implicitly. Conversions require an explicit mapping and uncertainty.

## 2. Reference observation

A trusted observation should contain, where available:
- source identity and authorization context identifier (never credentials);
- program-time anchor;
- corresponding media PTS or segment identity;
- local monotonic observation instant;
- source timestamp and provenance;
- uncertainty estimate;
- validity and freshness metadata.

No field may be invented when the source does not provide it.

## 3. Operating states

- NO_REFERENCE: no usable anchor has been observed.
- OBSERVED: a sufficiently fresh trusted reference is available.
- PREDICTING: no current reference; progression is extrapolated from the last valid anchor.
- STALE: an anchor exists but exceeds its freshness policy.
- RECONCILING: a new reference has arrived and divergence is being evaluated.
- DEGRADED: uncertainty or source quality exceeds configured limits.

## 4. Prediction

Given a last anchor (program time P0, monotonic time M0), an estimate at monotonic time M is:

P_est = P0 + (M - M0) × r

where r is the estimated program-time progression rate. The nominal value may be 1, but the implementation must account for pauses, playback-rate changes, source behavior, and uncertainty. Prediction does not reveal remote events that occurred while disconnected.

## 5. Drift

Drift is the difference between a newly observed trusted program position and the predicted program position at the same observation instant. The system must align the comparison domains before calculating it.

A correction policy must consider:
- magnitude and direction of drift;
- reference uncertainty and age;
- media continuity and keyframe boundaries;
- audio/video disruption;
- user-selected behavior;
- whether the source has legitimately changed its live timeline.

## 6. Correction principles

- Never correct from an untrusted or stale reference.
- Never hide uncertainty.
- Prefer bounded, observable corrections over unexplained jumps.
- Preserve monotonic progression within each clock epoch.
- Record before/after state and reason for each correction.
- If confidence is insufficient, remain degraded and request a better reference rather than fabricate precision.

## 7. Open parameters

Maximum anchor age, acceptable drift, confidence thresholds, correction slew rates, and prediction horizon are TBD. They must be selected from product requirements and measured tests, not arbitrary constants.
