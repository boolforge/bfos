# BFOS roadmap

Dependency-ordered roadmap, not a date promise. A milestone completes only when acceptance evidence is linked.

## M0 — research and design
- [x] Project charter and initial source-linked research.
- [x] Initial BBA proposal and security model.
- [ ] Extract original video's YouTube comments/replies through authorized session or export.
- [ ] Audit original OS/compiler history, releases, issues and CI.
- [x] Record the initial systems architecture synthesis and target/profile model (proposal, not a frozen kernel design).\n- [x] Record the portable execution decision: BFIR + a declared Wasm profile + optional native slices; defer a custom BVM pending evidence.\n- [x] Record the memory-object, paging, tiering, and virtualization architecture proposal.\n- [ ] Select the implementation language, finalize the target matrix, and choose a project license.

## M1 — BBA host tooling
- Finalize threat model and v0 wire layout.\n- Define the initial `PORT` payload as a pinned Wasm profile; specify feature allowlist and manifest fields.\n- Do not implement a proprietary bytecode VM unless the portable-execution decision's benchmark and semantic-gap gates are met.
- Implement no-unsafe parser with checked arithmetic and caller-provided workspace.
- Add inspect, validate, hash and pack commands.
- Add stable diagnostics/exit codes and machine-readable output.
- Fuzz parser; create golden fixtures and differential tests.
- Benchmark throughput, peak memory, cold start and small-file overhead.

Acceptance: deterministic valid/invalid corpus; no panic on hostile input; CI fuzz harness; documented limits; reproducible output.

## M2 — compiler/language prototype
- Choose implementation language after dependency/bootstrap analysis.
- Define semantics, ABI, type system and unsafe model before syntax lock-in.
- Build lexer/parser/typed IR, diagnostics and formatter.
- Lower to LLVM IR or another measured backend behind a clean interface.
- Support x86-64 first; add AArch64/RISC-V after target ABI tests.
- Produce BBA-wrapped native and portable outputs.

Acceptance: language tests, ABI differential tests, sanitizer builds, deterministic compilation where feasible and debug symbols.

## M3 — boot/kernel vertical slice
- UEFI x86-64 boot path and QEMU CI; legacy BIOS only if justified.
- Serial diagnostics, memory map, page allocator, exceptions/interrupts.
- Minimal kernel main and deterministic panic path.
- Timer, scheduler, context switch, per-process virtual memory.\n- Implement the first supported memory profile only; advanced tiering, user pagers, snapshots, and VM migration remain later milestones.
- User-mode transition and syscall ABI.

Acceptance: reliable QEMU boot, asserted serial logs, tested memory invariants.

## M4 — userland and services
- BBA loader with verified native/portable tiers.
- Capability handles, IPC, process lifecycle and service supervision.
- VFS and read-only image first; writable filesystem after crash-consistency tests.
- Shell, init, core utilities, logging and package manager.
- Driver model and isolated drivers.

## M5 — hardware and experience
- Virtio block/network/GPU/input for virtualization.
- PCI enumeration, ACPI, APIC, xHCI and selected physical drivers.
- Framebuffer/compositor, input stack, audio and networking.
- Accessibility, keyboard-first operation and high-contrast UI.
- Real-hardware validation matrix.

## M6 — ecosystem and portability
- Stable BBA v1 and conformance suite.
- ELF interoperability and external toolchain adapters.
- ARM64 and RISC-V targets.
- Cross-project SDK, driver interface, package repository and reproducible build service.
- Self-hosting compiler only after bootstrap trust chain is designed.

## Performance gates

Track boot time, kernel image size, idle RAM, process creation, syscall/IPC latency, context switch, storage throughput, graphics frame time, compiler throughput, BBA parser throughput and peak memory. Every major subsystem needs low-resource and high-resource baselines. No optimization is accepted without correctness tests and repeatable measurements.
