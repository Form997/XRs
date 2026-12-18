# ADR-005: Offline Cache and Storage Model

- Status: **Accepted — policy baseline; backend TBD**
- Date: 2026-12-18
- Scope: Local media availability and metadata

## Context

Offline playback requires verified local media, recoverable writes, clear retention behavior, and traceable acquisition rights. A file's mere presence does not prove completeness, integrity, or permission to play it.

## Decision

Separate media bytes from cache metadata. Store media in application-managed, platform-approved storage and maintain metadata through a transactional persistence layer. **SQLite is a candidate, not yet an adopted backend.** The concrete database, file layout, encryption strategy, quota, and retention values require later implementation decisions.

Each cache record should include opaque identifiers, byte length, integrity metadata, media-time range where known, timeline mapping reference where available, acquisition provenance/authorization record, storage location, verification timestamps, and retention state. Do not store credentials or protected media keys in ordinary metadata.

## Lifecycle

The conceptual lifecycle is:

`PROPOSED → ACQUIRING → VERIFIED → AVAILABLE → IN_USE → RETAINED/EVICTED`

Failure states include `INCOMPLETE`, `CORRUPT`, `EXPIRED`, `REVOKED`, and `ACCESS_DENIED`. Only verified, permitted entries may be marked available for offline playback.

Writes must be atomic or recoverable. Interrupted writes and partially downloaded files must never be treated as verified entries. Integrity verification must be repeatable.

## Rights and deletion

Caching is permitted only when the user, rights holder, and applicable platform terms authorize acquisition and retention. DRM or access controls must not be bypassed. User deletion and retention/eviction behavior must be explicit and auditable.

## Consequences

Separating metadata from media bytes permits independent integrity checks and storage management, but requires consistency handling between the database and filesystem. Recovery procedures must handle orphaned files and stale metadata.

## Verification

Test interrupted writes, corruption, duplicate acquisition, quota exhaustion, low storage, process termination, permission revocation, eviction, and metadata/filesystem reconciliation.

## Related decisions

- ADR-004: Media Timeline
- ADR-006: Platform Adapters
- ADR-007: Programming Language Strategy
