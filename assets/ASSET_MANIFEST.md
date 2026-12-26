# Asset provenance register

No third-party runtime assets are currently registered. Do not add external assets to the repository until their provenance and redistribution rights are recorded here.

For each imported asset, record:

| Field | Required information |
|---|---|
| Asset ID | Stable identifier used in the project |
| Local path | Repository-relative asset path |
| Description | What the asset depicts or contains |
| Creator | Author, studio or source organisation |
| Source | Canonical source URL or acquisition record |
| Licence | Exact licence name and version |
| Attribution | Required attribution text and placement |
| Modifications | Conversion, edits, retopology, resampling or other changes |
| Redistribution | Confirmation that repository and release redistribution are permitted |
| Date added | ISO date |
| Review | Reviewer and date |

## Per-asset records

The manifest is the human-readable index. Each accepted runtime asset must have a sibling `<asset-name>.asset.json` sidecar conforming to [schemas/asset-metadata.schema.json](schemas/asset-metadata.schema.json). The sidecar is authoritative for the asset's provenance and technical metadata. The validator checks the sidecar's required fields, repository-contained paths, redistribution approval and SHA-256 digests:

```sh
python scripts/validate-assets.py
```

Keep recipes and other reproducibility inputs in the repository when redistribution is permitted. Record the exact generator release/commit, seed and complete parameter set. A generator's licence does not grant rights to its inputs or automatically settle the licence of generated outputs.

## Rules

- Prefer original project-created assets.
- Do not assume that an asset being publicly downloadable makes it redistributable.
- Record source files and processing steps where licensing permits.
- Preserve notices and attribution requirements in distributed packages.
- Reject assets with unclear ownership, incompatible terms or missing provenance.
- Generated assets must record the generation source/tool and any applicable model or source-asset licence obligations.
- Keep asset provenance separate from technical metadata such as texture dimensions and compression settings.

## Registered assets

| Asset ID | Local path | Description | Creator / source | Licence | Attribution | Date added |
|---|---|---|---|---|---|---|
| — | — | No external runtime assets registered yet | — | — | — | — |
