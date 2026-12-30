# GitHub-hosted CI images and dependency caches

**Execution location:** Every Vivarium GitHub Actions workflow runs on GitHub-hosted runners. Linux jobs use GitHub-hosted `ubuntu-24.04` runners with prebuilt job-container images pulled from GHCR. Windows jobs use GitHub-hosted `windows-2025` runners. CodeQL, lockfile maintenance, releases and image publication also execute on GitHub-hosted runners.

No workflow targets Kobus, any other self-hosted runner, or an external cluster.

## Prebuilt Linux environments

| Image | Rust | Contents |
|---|---|---|
| `ghcr.io/zharia/vivarium-ci-linux-stable:main` | Stable, rustfmt, Clippy, cargo-deny 0.22.2 | Ubuntu 24.04, compiler/build tools, Bevy audio/udev/X11/Wayland development libraries, Vulkan loader, Mesa lavapipe, Xvfb, Vulkan diagnostics, X11 window inspection and render-capture utilities |
| `ghcr.io/zharia/vivarium-ci-linux-msrv:main` | 1.97.1 | Ubuntu 24.04, compiler/build tools and Bevy Linux development libraries |

The image build workflow itself runs on GitHub-hosted `ubuntu-24.04` and publishes images to GHCR. BuildKit's GitHub Actions cache preserves reusable image layers between builds. Linux CI jobs run inside these images as GitHub Actions job containers; the underlying runner remains GitHub-hosted.

The `:main` tag is the moving integration channel. The image workflow also publishes a unique run-number tag and reports the immutable digest. CI consumes immutable digest references, not the moving tag. The current CI pins are:

- Stable: `ghcr.io/zharia/vivarium-ci-linux-stable@sha256:e1b29bb4f0ff03eaca8fd27126351baf8ebcd9ca684d13d0b0563b69df262a03`
- MSRV: `ghcr.io/zharia/vivarium-ci-linux-msrv@sha256:577e05f05ec3bccfdb5936f94cc98c317f625675e0b69a5099d50eafe5d634ad`

Image updates are built only when image definitions change or when manually dispatched.

## Dependency and compilation caches

Standard GitHub-hosted runners are fresh VMs for each job. The GHCR job-container image is therefore pulled for each job; this avoids re-installing each OS package and toolchain individually, but it does not create a persistent VM-level image cache. GitHub-hosted custom VM images can prewarm that layer, but GitHub currently restricts custom images to larger runners available to organizations and enterprises on Team or Enterprise Cloud. This personal-account repository therefore uses standard hosted runners, GHCR job images and GitHub Actions' remote Cargo cache rather than self-hosted infrastructure.

GitHub-hosted runners are ephemeral, so the workflows use `Swatinem/rust-cache` to persist Cargo data in GitHub Actions' remote cache between runner instances:

- Stable Linux: shared cache key `linux-stable`.
- MSRV Linux: isolated cache key `linux-msrv-1.97.1`.
- Windows: its own platform-specific Rust cache.

The cache action retains downloaded crate registry data, Git dependencies and compiled target artefacts. Cache keys are scoped by platform/toolchain and Cargo inputs; a cache miss rebuilds safely on the GitHub-hosted runner. No host bind mounts or persistent external storage are required.

## Workflow execution matrix

| Workflow/job | GitHub-hosted execution |
|---|---|
| Linux quality, tests and render smoke | `ubuntu-24.04` + stable GHCR job image |
| MSRV check | `ubuntu-24.04` + MSRV GHCR job image |
| Dependency policy | `ubuntu-24.04` + stable GHCR job image |
| Windows quality | `windows-2025` |
| Dependency review | `ubuntu-24.04` |
| CodeQL | `ubuntu-24.04` |
| Lockfile refresh | `ubuntu-24.04` |
| Release packaging | GitHub-hosted Ubuntu, Windows and macOS runners |
| CI image publication | `ubuntu-24.04` |

## Updating the images

1. Change the relevant Dockerfile under `ci/images/`.
2. Push to `main`; the image workflow builds and publishes the updated image from a GitHub-hosted runner.
3. Confirm the image build succeeds and inspect the reported digest.
4. Update the pinned digest in `.github/workflows/ci.yml` and `.github/workflows/lockfile.yml` to the newly published digest; do not switch CI to the mutable `:main` tag. Retain the previous immutable digest for rollback.

The container image avoids reinstalling the operating-system libraries and Rust toolchain on every job. The remote Cargo cache separately avoids repeatedly downloading and compiling dependencies. The lockfile-maintenance workflow also runs in the stable prebuilt image with the same stable cache. The stable image includes the pinned cargo-deny 0.22.2 binary, so dependency policy checks no longer build a separate Docker action image each run. Release builds retain platform-native GitHub-hosted runners and use the Rust cache. GitHub may evict cached entries under its cache-retention policy; correctness never depends on a cache being present.


## Runtime executable reuse

The Linux quality job builds `vivarium` once with `cargo build --locked --package vivarium` after compilation and Clippy checks. It then reuses that exact `target/debug/vivarium` executable for:

- the ordinary-weather smoke capture and observation;
- fair, overcast, rain and storm captures;
- the virtual-ALSA thunder playback integration check;
- the integrated 24-hour application sequence.

The four runtime scripts (`smoke-launch.sh`, `capture-weather-states.sh`, `test-thunder-audio-virtual.sh` and `test-integrated-weather-sequence.sh`) build the application when run standalone. In CI, the Linux job sets `VIVARIUM_SKIP_BUILD=1`; each script verifies that the prebuilt executable exists and fails clearly if it does not. This preserves convenient standalone use while preventing repeated Cargo build invocations in the coordinated CI path. The virtual-ALSA check was included in the first audit pass only after a later source review found its unconditional Cargo build; commit [194d53f](https://github.com/zharia/uews_simulation_vivarium/commit/194d53f0d1ad356d8ec2b4868dc9cabbbadc1ec1) corrects it.

The all-target test suite still compiles its test harnesses as required. The release-mode weather benchmark also retains its separate release-profile build: it measures optimised code and cannot reuse the debug executable. Cargo's remote cache remains useful for these distinct build products, but it is not a substitute for reusing the same debug executable across runtime captures.


The exact-head CI run [52683870173](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52683870173) passed the complete four-script reuse path. It built the debug application once, then passed the M1 smoke observation, all four weather captures, the virtual-ALSA playback test and the integrated 24-hour application sequence without another debug application build. The full Linux and Windows quality/test jobs, MSRV, dependency policy and [CodeQL](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52683869909) also passed. The run uploaded M1 render, four-state validation, integrated-sequence and weather-performance artifacts. The release-mode benchmark remains a separate release-profile build by design.
