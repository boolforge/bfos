# BFOS

**BFOS** is an independent, from-scratch operating-system and systems-toolchain project. It takes inspiration from the small, fast, assembly-centric OS tradition and from Bits Runner's custom-language approach, while aiming for a broader, safer, more portable and more rigorously engineered platform.

> Status: research, architecture, and first host-tool prototypes. The BBA parser is experimental; no kernel, compiler, ABI, or executable format is production-ready yet. Specifications in `docs/` are proposals until implemented and tested.

## Project goals

- A bootable, preemptive OS with a small trusted core and a usable graphical and command-line environment.
- A modern systems language with explicit representation, predictable costs, safe defaults, and carefully isolated unsafe operations.
- A compiler/toolchain that supports native code, verified intermediate representations, reproducible builds, and cross-compilation.
- A shared binary artifact and executable contract for kernels, applications, libraries, drivers, firmware tools, and other systems projects.
- Excellent performance from constrained machines to multicore, high-memory systems, without forcing heavyweight services on small targets.
- Strong compatibility boundaries: documented ABIs, stable formats, versioned interfaces, and migration tooling.

## Design principles

1. **Small trusted computing base.** Keep boot, parsing, loading, memory management, and privilege transitions auditable.
2. **Safe by default; unsafe by proof and boundary.** Validate untrusted bytes before use, make authority explicit, and isolate privileged code.
3. **Pay only for what is used.** Optional subsystems, static builds, feature tiers, bounded allocators, and no mandatory background daemons.
4. **Portable semantics, native performance.** Separate architecture-neutral formats and APIs from target-specific code generation and ABIs.
5. **Compatibility is a feature.** Version every public contract; preserve old readers; never silently reinterpret an existing format.
6. **Evidence over claims.** Benchmarks, fuzzing, differential tests, reproducible builds, and hardware/emulator matrices gate releases.
7. **Independent implementation.** Learn from public designs and standards; do not copy source code, branding, assets, or license-restricted material.

## Planned workspaces

- `docs/architecture/` — kernel, boot, process, memory, security, and platform architecture.
- `docs/specs/` — normative proposals for BFOS Binary Artifact (BBA), ABI, syscall, driver, and package formats.
- `docs/research/` — source-linked research, project comparisons, and video/comment research.
- `docs/decisions/` — architecture decision records.
- `spec/` — machine-readable schemas and conformance fixtures once the format stabilizes.
- `crates/` — shared Rust libraries and host-side components, beginning with the experimental BBA parser.
- `tools/`, `compiler/`, `boot/`, `kernel/`, `runtime/`, `userspace/`, `tests/` — implementation areas introduced incrementally.

## First milestones

1. Research and threat model; define non-goals and compatibility policy.
2. Specify and prototype the shared binary artifact container independently of the OS.
3. Build a host-side parser, validator, inspection CLI, fuzz harness, and golden corpus.
4. Define the language/IR/ABI boundary and implement a minimal compiler pipeline.
5. Boot a minimal x86-64 kernel in QEMU; add a 32-bit legacy target only where it provides measurable value.
6. Add memory/process primitives, userspace loading, capability-based services, storage, drivers, and UI.
7. Expand architectures and hardware only after conformance and test coverage exist.

## Development

Run the initial BBA parser tests with:

```sh
cargo test --manifest-path crates/bba-core/Cargo.toml --all-targets
cargo run --manifest-path crates/bba-core/Cargo.toml --bin bba-inspect -- FILE.bba
```

## Research baseline

See [Research and inspiration](docs/research/landscape.md), [Binary artifact proposal](docs/specs/bba-proposal.md), [Security model](docs/architecture/security-model.md), and [Roadmap](docs/roadmap.md).

## License

License selection is pending. No third-party code or assets are copied into this repository.