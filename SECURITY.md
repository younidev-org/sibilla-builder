# Handle untrusted files safely

[< Back to Sibilla Dataset Builder](README.md) • [Documentation Hub](docs/README.md)

Sibilla E processes raw files. Sibilla B reads published feature packages and tables. Verify the source of a package before importing it. A checksum validates the bytes against the manifest, and the manifest needs a trusted source.

## Before you start

- Use a dedicated VM/container for untrusted files, including benign-labeled samples.
- Do not execute or render samples or open them in a viewer.
- Do not put scripts, attachments, raw payloads, or credentials in logs or issues.
- Supply labels explicitly; they must not influence extracted features.

## Understand the protection limits

| Sibilla E applies during extraction… | It does not provide… |
| --- | --- |
| Worker address-space, CPU, and file-descriptor limits | Complete protection from parser vulnerabilities |
| Core-dump restrictions and `no_new_privs` | Full filesystem isolation |
| A seccomp network-denial filter | Isolation from every kernel attack surface |
| Supervised wall-clock timeouts | A replacement for a dedicated VM/container |

This is a development implementation; treat the public extraction pipeline as not ready for unrestricted deployment. Process limits alone are not complete isolation.
