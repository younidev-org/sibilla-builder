<a href="https://github.com/younidev-org/sibilla-dataset-builder"><img src="docs/assets/sibilla-dataset-builder-banner.svg" alt="Sibilla Dataset Builder" width="100%"></a>

<div align="center">

  <p align="center">
    <a href="https://www.kernel.org/"><img src="https://img.shields.io/badge/Linux-5.6%2B-FCC624?style=for-the-badge&amp;logo=linux&amp;logoColor=black" alt="Platform: Linux 5.6 or newer"></a>
    <a href="https://www.rust-lang.org/"><img src="https://img.shields.io/badge/Rust-1.88%2B-000000?style=for-the-badge&amp;logo=rust&amp;logoColor=white" alt="Rust: 1.88 or newer"></a>
    <a href="https://github.com/younidev-org/sibilla-dataset-builder/releases"><img src="https://img.shields.io/badge/Release-View_Releases-2EA44F?style=for-the-badge" alt="View project releases"></a>
    <a href="LICENSE"><img src="https://img.shields.io/badge/License-GPL--3.0--or--later-2EA44F?style=for-the-badge" alt="License: GPL-3.0-or-later"></a>
    <a href="docs/README.md"><img src="https://img.shields.io/badge/Documentation%20Hub-0969DA?style=for-the-badge&amp;logo=mdbook&amp;logoColor=white" alt="Open the Sibilla Dataset Builder documentation hub"></a>
  </p>

  <p>Build reproducible multi-format datasets from Sibilla E feature packages.</p>

  <p align="center">
    <a href="#features">Features</a> •
    <a href="#quick-start">Quick Start</a> •
    <a href="#development">Development</a> •
    <a href="#guides">Guides</a>
  </p>
</div>

---

## Features

- Read Sibilla E feature packages and standalone PDF tables.
- Verify hashes, masks, feature profiles, and label consistency before publishing datasets.
- Assemble reproducible train, validation, and test memberships using frozen assignments or catalog years.
- Inspect package integrity, extraction outcomes, and feature schemas from the CLI.

> [!CAUTION]
> Process untrusted samples on a dedicated Sibilla E extraction host. See [security limits](SECURITY.md).

## Quick start

Use `sibilla-b` on Linux 5.6+ (x86-64 or AArch64). See [releases](docs/RELEASES.md) for packaged binaries or [Development](#development) to build from source. For a local release build, use `target/release/sibilla-b`.

Run [Sibilla E](https://github.com/younidev-org/sibilla-extractor) on the extraction host, then transfer the complete base directory to Sibilla B:

```sh
sibilla-b inspect ./base --json
sibilla-b dataset assemble --base ./base --assignments ./splits.jsonl -o ./dataset
```

Prepare one assignment per selected sample as described in the [dataset protocol](docs/DATASET_PROTOCOL.md). For extraction inputs and options, see the [corpus guide](docs/MIXED_FORMATS.md).

## Development

Build from source with Rust 1.88+ and Cargo:

```sh
cargo build --release --locked
```

See the [development guide](docs/DEVELOPMENT.md) for tests and checks.

## Guides

Visit the [documentation hub](docs/README.md) for usage, configuration, dataset preparation, architecture, and releases.

## License

Distributed under the [GNU General Public License v3.0 or later](LICENSE).
