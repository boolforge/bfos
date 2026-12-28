# Research: systems and hobby operating-system landscape

Research snapshot: 2026-12-28. This is a source-linked design survey, not an exhaustive audit.

## Primary inspiration: Bits Runner

Sources:
- https://github.com/rafalgrodzinski/bits-runner
- https://github.com/rafalgrodzinski/bits-runner-builder
- https://github.com/rafalgrodzinski/brc-vscode
- https://www.youtube.com/shorts/ZpkHzbLXhIM

The original is a from-scratch x86 OS written in x86 assembly and Bits Runner Code (BRC), a C-inspired language built with LLVM. Its README reports real-hardware boot from floppy or hard disk; paged per-process virtual memory; preemptive multitasking; user-mode processes/resources; FAT12/16; PS/2 input; VGA/VESA graphics; timer and PC speaker. Planned items listed upstream include FAT32, accelerated graphics, sound, networking, USB, CD, loadable drivers, ELF and possible 64-bit support. The OS repository is MIT-licensed and primarily Assembly. The compiler repository is MIT-licensed C++ and currently documents LLVM 20.

BRC's published ideas:
- Explicitly sized integer/floating types, explicit pointer/address handling, manual memory management and no mandatory runtime.
- Modules instead of headers; record-like blob types, proto interfaces, tagged enums, boxed generic-like values and explicit casts.
- if/match expressions, one rep loop construct, inline assembly via raw functions and LLVM constraints.
- Exposed compiler phases, tokens, AST and build statistics.
- Native object output with target triples, relocation/code models and optimization options.

BFOS should retain the compelling small-system, custom-language, direct-hardware and end-to-end ethos while improving formal semantics, safe defaults, diagnostics, portability, test discipline and shared ecosystem contracts. Do not copy upstream source, branding, syntax wholesale or artwork. Public source licenses do not license copying third-party dependencies or assets indiscriminately.

## Comparable systems

### KolibriOS — https://kolibrios.org/
Assembly-first x86 OS demonstrating a rich GUI, utilities, games, storage and drivers in a tiny footprint. Learn size budgets, directness and an integrated development kit. Improve modern boot paths, privilege boundaries, safe driver interfaces and automated conformance testing.

### MenuetOS — https://menuetos.net/
Long-running assembly-centric x86 system advertising preemption, real-time behavior and multiprocessor support. Learn compactness and low-level control. Improve public interface governance, portability and auditable source availability.

### ToaruOS — https://github.com/klange/toaruos
From-scratch x86-64 educational OS with bootloader, kernel, dynamic linker, libc, compositor, bytecode language, editor and utilities; experimental ARMv8 support is described upstream. Learn complete vertical integration. Improve formal executable contracts, isolation and conformance.

### xv6 — https://github.com/mit-pdos/xv6-riscv
Small teaching OS with clear source and a constrained scope. Learn clarity, concurrency and memory-management pedagogy. Extend only while preserving a small auditable core.

### Redox OS — https://gitlab.redox-os.org/redox-os/redox
Rust-based general-purpose OS with microkernel-oriented design and capability-inspired resources. Learn memory-safe implementation and message-passing services. Keep low-resource deployment a first-class profile.

### SerenityOS — https://github.com/SerenityOS/serenity
Broad from-scratch desktop OS with extensive native userland. Learn coherent platform engineering, tooling and GUI integration. Add explicit resource tiers and hardened executable loading.

### HelenOS — https://github.com/HelenOS/helenos
Research OS with multi-server microkernel architecture. Learn service boundaries and IPC. Quantify latency and memory overhead and allow static/small deployments.

### MikeOS — https://github.com/mikeos
Assembly teaching OS with approachable source. Learn accessible boot-to-shell documentation. Add modern privilege boundaries, multitasking and tests.

### Tilck — https://github.com/vvaltchev/tilck
Small x86 kernel targeting partial Linux binary compatibility and embedded portability. Learn compatibility as a practical differentiator and test infrastructure. Make compatibility claims suite-backed.

## Standards to reuse

- ELF gABI: mature native object/executable loading, program headers, dynamic linking and relocations. Interoperate with ELF rather than pretending native formats can be collapsed into one.
- WebAssembly 3.0 and WASI: validated portable bytecode, compact/streamable decoding, sandboxing and capability-based I/O. Adopt principles for portable safe execution.
- LLVM IR/bitcode: useful compiler infrastructure, but not a stable universal executable ABI or OS loader contract.
- UEFI, ACPI, PCI, USB, virtio, x86 psABI and RISC-V specifications: implement relevant hardware standards rather than inventing device behavior.

## YouTube comments: extraction status

The supplied Short was inspected in a public, unauthenticated browser session. Its comments section appeared, but no comment-thread items rendered. Successfully extracted YouTube comments: zero. Therefore we cannot truthfully claim all comments were collected or invent their contents. Complete extraction requires an authorized signed-in session or user-provided export, including replies and pagination. The public Reddit discussion at https://www.reddit.com/r/ProgrammingLanguages/comments/1pd6jyw/ive_created_bits_runner_code_a_modern_take_on_c/ is a separate source, not a substitute for YouTube comments.
