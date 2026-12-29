# Architecture

| Crate | Responsibility |
| --- | --- |
| `sibilla-b-cli` | Package inspection, schema queries, dataset configuration, and assembly |
| `sibilla-b-schema` | Format registry and versioned observations |
| `sibilla-b-output` | Table schemas, CSV/Parquet I/O, and atomic publication |
| `sibilla-b-dataset` | Package validation, deduplication, and splits |

Sibilla E reads raw samples and publishes a base directory. Transfer the complete directory, including the manifest, ledger, feature tables, and masks. Sibilla B reconciles checksums and sample identities before publishing split memberships. It uses the local schema and output crates to read the package offline.

For standalone PDF tables, transfer each CSV or Parquet file and its hidden configuration sidecar. The builder validates feature profiles, deduplicates samples, and learns the projection from training rows. Both workflows stream split rows into Parquet.

See the [dataset protocol](DATASET_PROTOCOL.md) for file formats and split rules.
