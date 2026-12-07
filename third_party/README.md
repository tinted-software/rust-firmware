# Third-party sources

## `patina` and `patina-paging`

`patina` is a git submodule of [OpenDevicePartnership/patina][patina] (24.6.x)
and `patina-paging` is a git submodule of
[OpenDevicePartnership/patina-paging][patina-paging]. Every Patina crate the
workspace depends on is resolved into those submodules by path via
`[patch.crates-io]` in the workspace `Cargo.toml`, so the framework is one
consistent set of sources instead of independently published crates.

Two patches sit on top of the submodules:

- `patches/dxe-core-loaded-image-system-table.patch` (`third_party/patina`):
  the DXE core's own `EFI_LOADED_IMAGE_PROTOCOL` recorded a pointer to Patina's
  Rust `EfiSystemTable` wrapper in `SystemTable` instead of the
  `EFI_SYSTEM_TABLE` it wraps. Images Patina loads later get the right pointer;
  the core's own record is what a platform component reaches the system table
  through (to publish the console in `ConOut`, for one), and it read a table
  whose "signature" was the wrapped pointer and whose `BootServices` was null.
- `patches/paging-protection-only-attributes.patch` (`third_party/patina-paging`):
  falls back to write-back attributes on AArch64 when a page table entry update
  specifies protection-only attributes without a cacheability attribute.

`scripts/prepare-patina.sh` applies both patches idempotently and reports when
it does. It is safe to run before every build;
`git -C third_party/<name> checkout .` removes them again.

[patina]: https://github.com/OpenDevicePartnership/patina
[patina-paging]: https://github.com/OpenDevicePartnership/patina-paging
