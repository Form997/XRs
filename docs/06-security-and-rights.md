# XRs — Security, Privacy, and Media Rights

- Status: G1 security baseline

## 1. Security principles

- Least privilege for platform and device permissions.
- Store secrets only in platform-approved secure storage.
- Never commit credentials, access tokens, private keys, or user media.
- Do not log tokens, cookies, signed URLs, protected content, or personal data unnecessarily.
- Validate all external manifests, timestamps, segment metadata, and file paths.
- Treat network responses and media metadata as untrusted input.
- Use safe filesystem operations and prevent path traversal.
- Provide user-visible cache controls and deletion behavior.

## 2. Media rights and access

XRs must not bypass DRM, authentication, paywalls, access controls, or platform restrictions. Media acquisition and caching must be authorized by the rights holder, user entitlement, and platform terms. Local playback does not itself establish permission to copy or retain content.

## 3. Threat areas

- malicious or malformed manifests;
- poisoned or inconsistent timeline metadata;
- corrupted cache files;
- path traversal and unsafe file names;
- credential leakage in logs;
- unauthorized access to local cached media;
- dependency and supply-chain compromise;
- abuse of platform permissions.

## 4. Required controls

- dependency auditing and update review;
- input validation and bounded resource use;
- integrity verification for cached media;
- secure secret handling;
- structured redacted logging;
- permission checks at acquisition and playback boundaries;
- security tests for malformed inputs and storage boundaries.

## 5. Incident handling

Security issues should be reported privately through the repository's configured security contact. Do not publish exploit details before triage and remediation. The contact mechanism must be configured before public release.
