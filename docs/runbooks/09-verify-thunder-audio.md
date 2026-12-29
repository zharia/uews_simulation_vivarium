# RB-09 — Verify delayed thunder audio

**Status:** Required M7 real-device product-hardening procedure (software lifecycle regressions remain part of M2 CI)  
**Scope:** Verify the existing synthesised thunder source, distance-derived delay and edge-triggered one-shot playback on a real audio output device. This procedure does not add user interaction or alter ordinary weather behaviour.

## Prerequisites

- A Linux desktop session with a working audio output device and the operating-system output unmuted.
- The repository toolchain and dependencies installed.
- No headless display, CI runner or software-only audio sink. Those environments cannot establish audibility.
- The ordinary application build must already pass CI.

## Procedure

From the repository root:

```bash
bash scripts/test-thunder-audio.sh 2>&1 | tee target/thunder-audio-test.log
```

The script builds and launches the release application with `VIVARIUM_THUNDER_AUDIO_TEST=1`. This opt-in mode changes only the test process:
- one deterministic lightning flash is shown at launch;
- the simulated observer is 2.5 km from the strike;
- the world clock runs at one logical second per wall second for this diagnostic only;
- one synthesised thunder roll should begin after approximately 7.29 seconds;
- the source is four seconds long, and the playback edge must trigger only once.

Leave the application running for at least 30 seconds after launch. Do not combine this test with a weather-capture preset.

## Acceptance

1. The application reports an available audio output device and does not emit Bevy's “No audio device found” warning.
2. The initial lightning flash is visible.
3. One thunder roll is audible approximately 7.29 seconds after launch.
4. The log contains exactly one `THUNDER_AUDIO_TEST playback started` event during the 30-second observation.
5. No repeated thunder is heard while the diagnostic application remains open.
6. The ordinary application still uses the default 60× world-time scale when the test environment variable is absent.

Record the operating system/audio backend, output device, approximate audible delay, one-shot result and the captured log. The log alone cannot prove that sound was physically audible; maintainer listening confirmation is required.

## Failure handling

- If no audio device is reported, correct the desktop audio routing/unmute the output and rerun. Do not claim the test passed.
- If the flash appears but no thunder is heard, preserve the terminal log and inspect Bevy audio-device initialisation before changing the weather model.
- If playback starts immediately or more than once, treat it as a defect in the delay or edge-trigger path; do not weaken the timing/one-shot tests.
- If ordinary launches run at the diagnostic time scale, treat it as a regression and verify that `VIVARIUM_THUNDER_AUDIO_TEST` is unset.

## Exclusions

This is a bounded verification mode, not a permanent weather preset, sound test menu, player control or general-purpose audio framework. Product-level mute/volume controls remain governed by the product roadmap.
