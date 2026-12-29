# M2 integrated weather sequence — 29 December 2026

## Defect and evidence

The integrated production-seed Bevy application completed its 1,440 logical-minute run, but the first evidence recorder attempt rejected the trace because it contained 1,443 observations. Artifact [18185800774](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52611619264/artifacts/18185800774) contains the application log and initial rendered frame. Inspection confirmed the observations were consecutive minutes 0 through 1442; there were no duplicate minute keys. The application emitted its completion marker at minute 1440 and continued advancing the accelerated clock before the host process terminated it.

The validator's exact 1,441-sample requirement was correct and has not been weakened.

## Correction

- Added `completed_weather_minutes` in `apps/vivarium/src/main.rs` to cap only integrated evidence mode at minute 1440.
- Ordinary application progression remains uncapped.
- Added `integrated_weather_sequence_stops_at_exactly_one_day` to verify the 1,440-minute boundary and ordinary progression beyond it.
- Source commits: [0918563](https://github.com/zharia/uews_simulation_vivarium/commit/0918563642457c56fa268ceb21345e70504b8600) and [f00cb5f](https://github.com/zharia/uews_simulation_vivarium/commit/f00cb5f46bb0485def2c830438039961c12b7452).

## Verification status

- The preceding exact-head run passed Windows tests, Rust 1.97.1 MSRV, dependency policy, CodeQL, Linux formatting, script validation, application startup, four-state weather captures and the complete Linux test suite (38 application tests and 43 core tests).
- Its integrated sequence completed but evidence validation failed solely on the 1,443-versus-1,441 sample count.
- The first run after the correction exposed only rustfmt differences; these were corrected in `f00cb5f`.
- Exact-head CI run [52617558518](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52617558518) and CodeQL [52617558549](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52617558549) are the verification targets for the corrected source. At the time of this record, Linux compilation and Rust CodeQL were still running; Windows and MSRV had passed. No pass is claimed for the corrected integrated sequence until its new evidence artifact is validated.

## Remaining M2 acceptance gate

1. Obtain a passing exact-head integrated 24-hour Bevy evidence trace containing exactly minutes 0 through 1440 and all required weather phases. This is an automated CI responsibility; it is not a maintainer-operated test.

The physical-device portion of RB-09 (actual audible thunder) and target-hardware GPU frame pacing, GPU cost, memory and idle/active power are product-hardening checks transferred to M7. They remain mandatory for M7 acceptance; they are not prerequisites for accepting the software environmental-systems milestone. Automated tests already cover deterministic thunder synthesis, distance-derived delay, the audible interval and one-shot triggering.

M2 remains ACTIVE / NOT ACCEPTED pending the integrated trace. M3 remains PENDING.
