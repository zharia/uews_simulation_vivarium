# Accepted runtime assets

Only reviewed and accepted assets belong here. Organise deliverables by ecological family:

```text
assets/runtime/
  geology/
    shoreline-boulder.glb
    shoreline-boulder.asset.json
  vegetation/
    palm-variant-a.glb
    palm-variant-a.asset.json
  coastal-ecology/
```

Every artifact must have a sibling `.asset.json` sidecar conforming to [the asset metadata schema](../schemas/asset-metadata.schema.json). The sidecar records the output digest, reproducible source recipe, generator, inputs, licence/redistribution decision, modifications and technical metadata.

Do not put unreviewed candidates, temporary previews, intermediate meshes or assets with unresolved redistribution rights in this directory. Validate the collection with `python scripts/validate-assets.py`.
