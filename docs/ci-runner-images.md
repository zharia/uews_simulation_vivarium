# CI runner images and persistent caches

Vivarium CI uses prebuilt Linux environments published to GHCR. The Linux jobs target the project's persistent self-hosted runner (Kobus); Windows remains on a Windows-hosted runner because a Linux OCI image cannot provide native Windows/MSVC coverage.

## Images

| Image | Rust | Contents |
|---|---|---|
| `ghcr.io/zharia/vivarium-ci-linux-stable:main` | Stable, rustfmt, Clippy | Ubuntu 24.04, compiler/build tools, Bevy audio/udev/X11/Wayland libraries, Vulkan loader, Mesa lavapipe, Xvfb, Vulkan diagnostics and capture tools |
| `ghcr.io/zharia/vivarium-ci-linux-msrv:main` | 1.97.1 | Ubuntu 24.04, compiler/build tools and Bevy Linux development libraries |

The image workflow builds only when image definitions change or is manually dispatched. BuildKit layer caching avoids rebuilding unchanged layers. `:main` is the deployment channel; runner deployments should use the immutable run-number tag and digest emitted by the image build.

## Runner requirements

- Linux self-hosted runner labels: `self-hosted`, `linux`, `x64`.
- Docker-compatible GitHub Actions job-container support.
- GHCR package read access.
- Persistent host directory `/var/cache/vivarium`, writable by the runner/container user.
- Pre-pull the selected image onto each Kobus node and retain its layers in the node's container runtime cache.

## Persistent cache mounts

Stable and MSRV caches are deliberately separate:

| Host path | Container path | Purpose |
|---|---|---|
| `/var/cache/vivarium/cargo-stable/registry` | `/usr/local/cargo/registry` | Stable crate registry cache |
| `/var/cache/vivarium/cargo-stable/git` | `/usr/local/cargo/git` | Stable Git dependency cache |
| `/var/cache/vivarium/target-stable` | `/workspace/target` | Stable compiled dependencies and build artefacts |
| `/var/cache/vivarium/cargo-msrv/registry` | `/usr/local/cargo/registry` | MSRV crate registry cache |
| `/var/cache/vivarium/cargo-msrv/git` | `/usr/local/cargo/git` | MSRV Git dependency cache |
| `/var/cache/vivarium/target-msrv` | `/workspace/target` | MSRV compiled dependencies and build artefacts |

Create these host directories and grant the runner access before enabling CI. Never share a mutable target directory between stable and MSRV or between concurrent builds.

## Updating

1. Change the relevant Dockerfile and push to `main`.
2. Wait for the image build to publish successfully.
3. Pin the newly published immutable tag/digest in CI and the Kobus deployment.
4. Pre-pull the image on Kobus nodes; retain the prior digest for rollback.
5. Verify the workflow mounts persistent caches.

The image caches the OS and toolchain. The bind-mounted Cargo home and target directory separately cache downloaded crates and compiled dependencies.
