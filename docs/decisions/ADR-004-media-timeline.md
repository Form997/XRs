# ADR-004: Media and Program Timeline Mapping

- Status: **Accepted — conceptual model**
- Date: 2026-12-18
- Scope: Mapping media positions to live program positions

## Context

A media stream's presentation timestamps are not inherently identical to the real-world or program timeline. Segments may be discontinuous, timestamps may reset, and a source may pause, seek, or replace a live window.

## Decision

Represent media time and program time as distinct domains connected by explicit, versioned timeline mappings. A mapping must identify its source, validity interval, media anchor, program anchor, discontinuity/epoch identity, observation provenance, and uncertainty where available.

Do not assume that PTS equals UTC, that segment sequence numbers are globally continuous, or that a mapping remains valid across a discontinuity.

## Mapping behavior

- Use source-provided timing metadata only when its meaning and provenance are understood.
- Normalize observations into the shared timeline contract.
- Preserve discontinuity boundaries and mapping revisions.
- Reject or quarantine contradictory, malformed, or insufficiently trustworthy observations.
- Calculate drift only after mapping both positions into a comparable domain.
- Reconciliation must evaluate divergence and confidence before applying a playback correction.

## Correction policy

Correction thresholds and methods are not fixed by this ADR. They require product decisions and media-backend experiments. Candidate techniques may include a bounded playback-rate adjustment or a controlled seek, but no technique is selected until audio/video continuity, keyframe behavior, and user experience are measured.

If the reference is stale or uncertainty is too high, remain degraded and request a better reference rather than inventing precision.

## Verification

Test PTS wrap/reset handling as applicable to the selected media format, segment gaps/overlaps, discontinuities, mapping revision, stale mappings, and drift calculations using deterministic fixtures.

## Related decisions

- ADR-003: Clock Model
- ADR-006: Platform Adapters
