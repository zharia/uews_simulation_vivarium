# Procedural asset sources

This directory holds the human-reviewable source recipes and inputs for reproducible procedural assets.

Recommended structure:

```text
assets/procedural/
  recipes/
    geology/
      shoreline-boulder.geo
      shoreline-boulder.rhai
    vegetation/
      palm-family.rhai
  inputs/
    <source-family>/
```

Use RootCause-Pipe `.rcp` recipes for the preferred natural-world generator. Do not create empty or speculative recipes. Follow [Runbook 02](../../docs/runbooks/02-generate-natural-world-assets.md). Keep a short README beside a family when its parameters, intended variation or generation procedure need explanation.

For each accepted output, its `.asset.json` sidecar must point to the exact recipe path and SHA-256 digest, generator version/source, seed and full parameter set. Keep source inputs only when their licences permit repository storage and redistribution. Record every input asset and its licence/hash in the sidecar.

These files are production inputs, not a runtime content-authoring system. The shipped application consumes accepted assets from `assets/runtime/` only.
