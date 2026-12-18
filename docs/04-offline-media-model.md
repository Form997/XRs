# XRs — Offline Media Model

- Status: Conceptual specification baseline
- Milestone: G1

## 1. Purpose

The offline path plays media that is already available to the user and permitted for local playback. It does not imply that XRs can download or cache arbitrary content from social platforms.

## 2. Cache entry model

A cache entry should track:
- opaque media/session identifier;
- segment or file identity;
- byte length;
- content hash or integrity metadata;
- media time range and PTS range where known;
- program-time mapping and provenance where available;
- acquisition authorization/provenance record;
- storage location managed by the application;
- creation and last-verification timestamps;
- retention and eviction state.

Sensitive credentials and protected media keys must not be stored in ordinary metadata.

## 3. Segment lifecycle

PROPOSED → ACQUIRING → VERIFIED → AVAILABLE → IN_USE → RETAINED or EVICTED.

Failure states include INCOMPLETE, CORRUPT, EXPIRED, REVOKED, and ACCESS_DENIED. State transitions must be auditable.

## 4. Playback behavior

When connectivity is lost:
1. Continue only from verified, locally available, permitted media.
2. Keep media playback time separate from estimated live program time.
3. Mark synchronization as predictive or degraded.
4. Expose the age and uncertainty of the last trusted reference.
5. Stop or report a gap when required media is unavailable; do not silently substitute unrelated content.

## 5. Storage policy

Cache quotas, retention periods, eviction priorities, and user controls are TBD. The implementation must handle low storage, interrupted writes, process termination, file corruption, and OS-managed storage eviction.

## 6. Integrity

A segment is not considered available merely because a file exists. Its metadata and integrity checks must pass. Writes should be atomic or recoverable; partial files must not be treated as verified media.

## 7. Rights and source constraints

Only content obtained through user-authorized and platform-permitted mechanisms may enter the cache. DRM-protected content remains subject to the applicable DRM and platform rules. No circumvention is permitted.
