# GitHub-hosted CI images and dependency caches

**Execution location:** Every Vivarium GitHub Actions workflow runs on GitHub-hosted runners. Linux jobs use GitHub-hosted `ubuntu-24.04` runners with prebuilt job-container images pulled from GHCR. Windows jobs use GitHub-hosted `windows-2025` runners. CodeQL, lockfile maintenance, releases and image publication also execute on GitHub-hosted runners.

No workflow targets Kobus, any other self-hosted runner, or an external cluster.

## Prebuilt Linux environments

| Image | Rust | Contents |
|---|---|---|
| `ghcr.io/zharia/vivarium-ci-linux-stable:main` | Stable, rustfmt, Clippy | Ubuntu 24.04, compiler/build tools, Bevy audio/udev/X11/Wayland development libraries, Vulkan loader, Mesa lavapipe, Xvfb, Vulkan diagnostics and render-capture utilities |
| `ghcr.io/zharia/vivarium-ci-linux-msrv:main` | 1.97.1 | Ubuntu 24.04, compiler/build tools and Bevy Linux development libraries |

The image build workflow itself runs on GitHub-hosted `ubuntu-24.04` and publishes images to GHCR. BuildKit's GitHub Actions cache preserves reusable image layers between builds. Linux CI jobs run inside these images as GitHub Actions job containers; the underlying runner remains GitHub-hosted.

The `:main` tag is the moving integration channel. The image workflow also publishes a unique run-number tag and reports the immutable digest. CI consumes immutable digest references, not the moving tag. Image updates are built only when image definitions change or when manually dispatched.

## Dependency and compilation caches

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

The container image avoids reinstalling the operating-system libraries and Rust toolchain on every job. The remote Cargo cache separately avoids repeatedly downloading and compiling dependencies. The lockfile-maintenance workflow also runs in the stable prebuilt image with the same stable cache; release builds retain platform-native GitHub-hosted runners and use the Rust cache. GitHub may evict cached entries under its cache-retention policy; correctness never depends on a cache being present.
