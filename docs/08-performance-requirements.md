# XRs — Performance Requirements

- Status: G1 measurement plan
- Numeric budgets: TBD pending target-device and product decisions

## 1. Metrics

- playback continuity: stalls, dropped frames, audio underruns;
- synchronization: estimated drift, reference age, uncertainty;
- recovery: time from valid reference reacquisition to stable reconciled state;
- cache: read/write throughput, verification time, eviction latency;
- resource use: CPU, memory, storage, battery, and thermal behavior;
- startup: cold start and session-resume latency.

## 2. Measurement rules

- Record device model, OS version, build type, media format, and network profile.
- Separate synthetic benchmark results from real-platform results.
- Run repeated trials and report distributions, not only best-case values.
- Include low-end Android hardware in the device matrix before claiming broad support.
- Avoid optimizing one metric at the cost of correctness or rights compliance.

## 3. Baselines

No performance target is declared achieved in G1. Numeric service-level objectives will be approved after the target device and media scenarios are selected and baseline measurements are available.
