# XRs — Platform Integration

- Status: Capability assessment plan
- Milestone: G1

## 1. Adapter model

Each external platform integration is an adapter behind a stable capability contract. Adapters report what is actually available; they must not pretend unsupported operations succeeded.

Potential capabilities:
- discover an authorized live session;
- obtain an authorized timeline reference;
- obtain permitted media for playback/cache;
- observe live pause, seek, discontinuity, or program changes;
- report source freshness and errors.

Each capability is independently optional and evidence-backed.

## 2. Platform assessment matrix

| Platform | Research target | Current verified status |
|---|---|---|
| YouTube | Official APIs, authorized player capabilities, available timing metadata | Not assessed |
| Facebook | Official APIs and authorized live-video capabilities | Not assessed |
| TikTok | Official APIs and authorized live-video capabilities | Not assessed |
| Instagram | Official APIs and authorized live-video capabilities | Not assessed |

No platform integration is currently claimed.

## 3. Adapter contract requirements

An adapter must expose:
- declared capability set and version;
- authorization state without exposing secrets;
- source identity;
- reference provenance and freshness;
- explicit unsupported, denied, expired, and transient-failure outcomes;
- cancellation and timeout behavior;
- diagnostics safe for user support.

## 4. Compliance gate

Before implementation, document official documentation, terms, required permissions, data access scope, media rights, rate limits, and restrictions. If a lawful supported path does not exist, mark the capability unsupported.

## 5. Platform independence

The synchronization core consumes normalized reference observations and media descriptors. It must not contain platform-specific assumptions or scrape private endpoints.
