# BFOS roadmap

Dependency-ordered roadmap, not a date promise. A milestone completes only when acceptance evidence is linked.

## M0 — research and design
- [x] Project charter and initial source-linked research.
- [x] Initial BBA proposal and security model.
- [ ] Extract original video's YouTube comments/replies through an authorized session or export.
- [ ] Audit original OS/compiler history, releases, issues, and CI.
- [x] Record the systems architecture synthesis and target/profile model (proposal, not a frozen kernel design).
- [x] Record the portable execution decision: BFIR + a declared Wasm profile + optional native slices; defer a custom BVM pending evidence.
- [x] Record the memory-object, paging, tiering, and virtualization architecture proposal.
- [x] Evaluate Wasmtime, Wasmi, WAMR, and wasm3 as distinct runtime candidates.
- [x] Specify explicit proposed BBA v0 header and directory offsets, field widths, CRC-32C parameters, and structural validation order.
- [x] Add an initial hand-checked BBA v0 valid artifact and malformed-input mutation corpus.
- [x] Record a provisional language split: Rust for host tooling/mainstream prototypes; C/assembly and target compilers for tiny/hardware-specific code.
- [ ] Validate the language strategy with a bootable kernel and cross-target compiler prototypes; finalize the target matrix.
- [ ] Choose a project license and dependency policy.

## M1 — BBA host tooling
- [x] Draft the v0 wire layout and structural validation order (still an RFC; validate with fixtures before freezing).
- [ ] Pin the initial Wasm Core specification release and feature allowlist; document the exact conformance target.
- [ ] Select a host runtime after prototype measurements; do not make it a mandatory runtime for every profile.
- [x] Implement an allocation-free, no-unsafe structural parser with checked arithmetic and borrowed payload slices.
- [x] Add the bba-inspect CLI with a 512 MiB input cap and stable usage/I/O/format exit codes.
- [ ] Add machine-readable output, hash verification, packing, signing, and installation workflows.
- [ ] Add stable diagnostics, exit codes, and machine-readable output.
- [x] Implement the golden vector and baseline malformed-input tests (22 passing tests; full mutation coverage and fuzzing remain open).
- [ ] Add official Wasm tests and differential tests for the pinned profile.
- [ ] Expand tests to every documented rejection mutation; fuzz parser and validator boundaries and retain regression cases.
- [ ] Benchmark throughput, peak memory, cold start, and small-file overhead.
- [x] Add main-branch CI for tests and Clippy, including explicit Git SHA-256 object-format initialization.

Acceptance: deterministic valid/invalid corpus; no panic on hostile input; CI fuzz harness; documented limits; reproducible output.

## M2 — compiler/language prototype
- Choose implementation language after dependency/bootstrap analysis.
- Define source semantics, ABI, type system, and unsafe model before syntax lock-in.
- Build lexer/parser/typed IR, diagnostics, and formatter.
- Lower BFIR through measured backends behind a clean interface; LLVM is an implementation option, not the public executable ABI.
- Produce the declared Wasm portable profile for capable targets and native AOT slices where a Wasm runtime is unsuitable.
- Support x86-64 first; add AArch64/RISC-V after target ABI tests.
- Keep 8/16-bit backends as restricted cross-compiled native profiles, not mandatory VM targets.

Acceptance: language tests, ABI differential tests, sanitizer builds, deterministic compilation where feasible, and debug symbols.

## M3 — boot/kernel vertical slice
- UEFI x86-64 boot path and QEMU CI; legacy BIOS only if justified.
- Serial diagnostics, memory map, page allocator, exceptions/interrupts.
- Minimal kernel main and deterministic panic path.
- Timer, scheduler, context switch, and per-process virtual memory.
- Implement the first supported memory profile only; advanced tiering, user pagers, snapshots, and VM migration remain later milestones.
- User-mode transition and syscall ABI.

Acceptance: reliable QEMU boot, asserted serial logs, and tested memory invariants.

## M4 — userland and services
- BBA loader with verified native/portable tiers.
- Capability handles, IPC, process lifecycle, and service supervision.
- VFS and read-only image first; writable filesystem after crash-consistency tests.
- Shell, init, core utilities, logging, and package manager.
- Driver model and isolated drivers.

## M5 — hardware and experience
- Virtio block/network/GPU/input for virtualization.
- PCI enumeration, ACPI, APIC, xHCI, and selected physical drivers.
- Framebuffer/compositor, input stack, audio, and networking.
- Accessibility, keyboard-first operation, and high-contrast UI.
- Real-hardware validation matrix.

## M6 — ecosystem and portability
- Stable BBA v1 and conformance suite.
- ELF interoperability and external toolchain adapters.
- ARM64 and RISC-V targets.
- Cross-project SDK, driver interface, package repository, and reproducible build service.
- Self-hosting compiler only after the bootstrap trust chain is designed.

## Performance gates

Track boot time, kernel image size, idle RAM, process creation, syscall/IPC latency, context switch, storage throughput, graphics frame time, compiler throughput, BBA parser throughput, and peak memory. Every major subsystem needs low-resource and high-resource baselines. No optimization is accepted without correctness tests and repeatable measurements.
