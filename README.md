# Vivarium

**Life, unfolding.**

*A world that does not wait for you.*

Vivarium is a modern ambient-world experience: a small, persistent 3D world whose environment and inhabitants continue to live, respond and change whether anyone is watching or not.

Imagine a tropical island seen from a quiet vantage point. The tide moves against the shore. Clouds gather and dissolve. Wind passes through the canopy. Birds cross the sky, forage, rest and interact. Small events happen without announcement; the light changes while the world carries on. Leave it for an hour and return to find that time has passed there, too.

Vivarium is being built to make that feeling tangible: **not a game to play, but a living place to observe.**

<details>
<summary><strong>The idea</strong></summary>

Most interactive worlds wait for an instruction. Vivarium should not.

Its inhabitants are not actors following a performance for the observer. They exist within a bounded environment, respond to local conditions and one another, and follow simple, purposeful behavioural and ecological rules. Weather and time alter the conditions in which they live. Their activity creates the occasional unexpected moment worth noticing.

The result should feel coherent rather than choreographed, alive rather than busy, and quietly absorbing rather than demanding.

</details>

## The experience

<details>
<summary><strong>A place with its own rhythms</strong></summary>

The first environment is a tropical island ecosystem. Land, shoreline, ocean, vegetation, sky and atmosphere form one continuous setting. The world is designed to be encountered over time, not completed.

</details>

<details>
<summary><strong>Inhabitants, not game characters</strong></summary>

Creatures have needs and behaviours only to the extent required to make their lives convincing. They move, rest, forage, avoid, gather or interact as appropriate to their kind and surroundings. There are no quests, scores, inventories, combat systems or player progression.

</details>

<details>
<summary><strong>Weather that changes the world</strong></summary>

Weather is more than a visual filter. Wind affects foliage; cloud alters light; rain changes the atmosphere; the sea and shoreline keep their own rhythms. Environmental changes should be gradual, coordinated and perceptible.

</details>

<details>
<summary><strong>Time that keeps passing</strong></summary>

Day and night, tides, weather and longer-lived ecological processes operate at different timescales. The world is intended to retain meaningful continuity between visits, rather than reset to the beginning of a canned animation.

</details>

<details>
<summary><strong>Discovery without demands</strong></summary>

A flock passing in the distance, an animal emerging from cover, a sudden shower over the island: these moments are there to be noticed, never to be caught. Vivarium should remain satisfying when left unattended.

</details>

## What Vivarium is—and is not

Vivarium is a **desktop ambient-world application and screensaver**. Its purpose is to present a beautiful, autonomous, persistent environment.

It is deliberately not a video game, survival experience, general-purpose physics simulator, sandbox, world editor, scientific modelling platform, multiplayer world or extensible simulation framework. The project will use only the bounded models needed to create convincing environmental and ecological behaviour. Technical sophistication is subordinate to the experience.

This boundary is intentional. It protects the project from feature creep and keeps the work focused on the quality of the world itself.

The binding rules are in the [Project Mandate](PROJECT_MANDATE.md). All contributors and automated agents must follow it.

## Design philosophy

- **Autonomy over interaction:** the world does not need an operator.
- **Coherence over complexity:** a small set of connected rules is better than an expansive simulation for its own sake.
- **Atmosphere over spectacle:** light, weather, sound and movement should reward quiet attention.
- **Continuity over scripted repetition:** the world should evolve rather than replay a visible loop.
- **Craft over clutter:** every visual and audible element should support the sense of place.
- **Efficiency over brute force:** the experience must be suitable for sustained, unattended operation.

## Project status

Vivarium is in its foundation stage. The repository now establishes a multi-application Rust workspace, a Bevy desktop application entry point, an engine-independent core library, development standards and CI.

The tropical island, autonomous inhabitants, environmental systems, persistence and finished presentation are design goals—not completed features. They will be developed incrementally, with the mandate and design guides serving as acceptance constraints.

## Project documentation

| Document | Purpose |
|---|---|
| [Project Mandate](PROJECT_MANDATE.md) | Binding scope, prohibitions and agent constraints |
| [Product Design Guide](docs/design/product-design-guide.md) | Observer experience, behaviour, audio and interaction |
| [Visual Style Guide](docs/style/visual-style-guide.md) | Art direction, composition, colour, lighting and motion |
| [Architecture](docs/architecture/README.md) | System boundaries and architectural invariants |
| [Development Standards](docs/development/standards.md) | Rust, Bevy, testing, performance and asset standards |
| [Agent Instructions](AGENTS.md) | Mandatory instructions for coding agents |
| [Contributing](CONTRIBUTING.md) | Development workflow and quality gates |
| [Security](SECURITY.md) | Vulnerability reporting |

## Repository structure

```text
apps/
  vivarium/                  Primary desktop ambient-world application
crates/
  vivarium-core/              Engine-independent domain primitives
docs/
  architecture/               Architecture and decision records
  design/                     Product experience guidance
  development/                Engineering standards
  style/                      Visual art direction
.github/
  workflows/                  Continuous integration
AGENTS.md                     Instructions for coding agents
PROJECT_MANDATE.md             Binding project boundary
```

Applications live under `apps/`; reusable libraries live under `crates/`. Domain logic should remain independent of Bevy wherever practical. Additional applications or crates are introduced only when a concrete, in-scope responsibility warrants them.

## Getting started

### Requirements

- Rust stable toolchain (minimum supported Rust version: 1.97.1).
- Native development libraries required by Bevy for your operating system and enabled windowing/audio backends.
- A graphics driver supporting the selected Bevy renderer.

Install Rust using [rustup](https://rustup.rs/). Consult the [Bevy setup guide](https://bevy.org/learn/quick-start/getting-started/setup/) for platform-specific dependencies.

### Build and run

```sh
cargo check --workspace
cargo test --workspace
cargo run -p vivarium
```

### Workspace quality checks

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --all-targets
cargo check --workspace --all-targets
```

## Contributing

Read [AGENTS.md](AGENTS.md), the [Project Mandate](PROJECT_MANDATE.md), and the relevant design and engineering guides before making changes. A technically interesting feature is not automatically a Vivarium feature. Work must improve the autonomous ambient-world experience and remain within the mandate.

## License

Unless a file or asset states otherwise, project source is licensed under [Apache License 2.0](LICENSE).
