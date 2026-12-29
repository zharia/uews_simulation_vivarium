# Vivarium implementation roadmap

**Status:** Binding implementation order  
**Authority:** This document is the single source of truth for implementation sequence and milestone status.  
**Product boundary:** [Project Mandate](../PROJECT_MANDATE.md)  
**Agent execution rules:** [Agent Execution Protocol](development/agent-execution-protocol.md)

## M2 evidence update — 29 December 2026

The current cloud-morphology source candidate is [dc9bf7d](https://github.com/zharia/uews_simulation_vivarium/commit/dc9bf7d1ddb15da376ab832e2347cc02470fc33c). Its exact-head Windows quality job passed compilation, Clippy and all tests (37 application tests and 43 core tests), including the previously failing initial cloud-texture density-headroom assertion. Rust 1.97.1 MSRV and dependency-policy jobs passed. Exact-head CodeQL [52557152036](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52557152036) completed both Actions and Rust analyses successfully.

Exact-head Linux CI [52557152152](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52557152152) has passed formatting, action-pin and smoke-script validation, compilation and Clippy. Its Bevy scene smoke/render capture remains active; four-state captures, Linux tests and the benchmark have not yet run. No fresh image artifact is available, so the cloud-morphology correction is **not visually accepted**. The previous four-state candidate remains rejected for its broad, smooth, two-lobed shelf silhouette.

The deterministic production-seed 24-hour weather-cycle regression is already implemented and passed on the earlier exact-head Windows run (37 application tests, 43 core tests); it is not the current blocker. Remaining M2 work, in order after cloud morphology, is: (1) complete remaining spatial wind consumers and exact-head regression verification, including local ocean/surface response; (2) complete/verify cloud-shadow projection and coherent illumination response; (3) verify audible distance-delayed one-shot thunder on a real audio-capable device; (4) complete integrated normal-speed unattended and accelerated deterministic application sequences with state traces and visual evidence; and (5) record actual target-hardware GPU frame pacing, GPU cost, memory and idle/active power. Hosted llvmpipe and CPU benchmarks are not substitutes for target-hardware evidence.

**M2 remains ACTIVE / NOT ACCEPTED. M3 remains PENDING.** Keep the reduced warm-cloud model limitations explicit; do not relax morphology or causal-test thresholds to obtain acceptance. See the [M2 execution record](reviews/m2-execution-status-2026-12-28.md).

