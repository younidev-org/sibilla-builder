# Sibilla B quick start

Run from the extracted archive directory on Linux x86-64 GNU. Copy the complete base directory produced by [Sibilla E](https://github.com/younidev-org/sibilla-extractor) and your reviewed split assignments to the builder host.

```sh
./sibilla-b --help
./sibilla-b inspect ./base --json
./sibilla-b dataset assemble --base ./base --assignments ./splits.jsonl -o ./dataset
```

Each JSONL assignment needs a `sample_id` and a `split` of `train`, `validation`, or `test`. Choose a new output directory. For standalone feature tables, see `./sibilla-b dataset build --help`.

See the [full documentation](https://github.com/younidev-org/sibilla-dataset-builder/tree/main/docs) and [security limits](https://github.com/younidev-org/sibilla-dataset-builder/blob/main/SECURITY.md). License terms are in the bundled `LICENSE`.
