# XRs — Deployment Strategy

- Status: Initial plan

## 1. Deployment shape

The Modular Monolith is packaged as platform applications. Shared Rust components are built for each target architecture and integrated through a narrow platform boundary.

## 2. Environments

- Development: local builds, synthetic media, simulated live references.
- Test: deterministic fixtures and controlled device/network profiles.
- Release: signed artifacts, reviewed dependencies, reproducible build records where practical.

## 3. Release gates

- Required tests pass.
- Security and dependency review completed.
- Rights and platform capability claims reviewed.
- Version and changelog updated.
- Supported device/OS matrix documented.
- Rollback and diagnostic guidance prepared.

## 4. Unresolved decisions

Desktop UI framework, Android UI toolkit, media backend, signing/distribution channels, and release cadence remain TBD until their ADRs are approved.
