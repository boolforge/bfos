# Implementation Language Strategy

**Status:** Provisional engineering recommendation; validate with a bootable vertical slice before freezing.
**Scope:** Host tooling, kernel, userland, boot code, embedded profiles, and compiler backends.
**Non-goal:** Force one implementation language onto every CPU from 8-bit MCUs to 128-bit research targets.

## 1. Recommendation

Use a deliberately mixed implementation strategy with BFIR and explicit binary/interface contracts as the portability boundary:

1. **Rust for host-side tooling and the first mainstream kernel/userland prototypes.** Start with BBA parsing, inspection, validation, manifest handling, test tooling, and runtime integration. Use Rust for freestanding kernel components where the target and required low-level operations are supported and measurable.
2. **C and assembly for bootstrapping and narrow hardware-specific boundaries.** Keep assembly limited to reset/entry code, context switching, interrupt entry, and architecture-specific instructions. Use C where target toolchains, vendor support, or existing 8/16-bit compiler backends make it the practical choice.
3. **Target-specific backends for tiny processors.** Do not require Rust or Wasm execution on every target. Evaluate SDCC and native assembly/C output for 8051, Z80-family, STM8, and 6502-family targets; validate each port independently.
4. **BFIR remains language- and backend-neutral.** Source languages and compiler front ends lower into a semantic IR; native and portable outputs are separate backends. No Rust ABI, C ABI, LLVM IR, or one compiler's internal representation becomes the universal BFOS executable contract.

## 2. Why Rust for the first host implementation

Rust is a strong fit for hostile-input parsers and systems components because its ownership and type system can eliminate many classes of memory-safety defects without requiring a garbage collector. Its freestanding/no_std model supports components that do not use the standard library, while target support is explicitly tiered by the Rust project.

The Rust platform matrix distinguishes:
- Tier 1: builds and tests are guaranteed by the project.
- Tier 2: official builds are produced, but target tests are not necessarily run.
- Tier 3: support may exist but is not automatically built/tested and may break.

BFOS must record the exact Rust toolchain and target tier for every supported build. A target triple existing is not proof that the full kernel, allocator, atomics, compiler backend, or runtime works on the hardware.

Initial Rust use:
- BBA parser and validator with no unsafe code in the parsing core.
- Host-side CLI and fixture generator.
- Test harnesses, fuzz targets, and Wasmi integration experiments.
- Kernel services and memory-management prototypes on supported 64-bit targets.
- Small, audited unsafe modules for architecture boundaries only.

Do not expose Rust's unstable native ABI across process, module, or long-term binary boundaries. Use explicitly versioned C ABI or BBA-defined contracts where a stable boundary is required.

## 3. Why C/assembly remain necessary

Rust's target support is broad but not universal. BFOS's 8/16-bit ambition includes processors that do not have a maintained Rust compiler target or a practical Rust runtime.

SDCC is an existing retargetable C compiler with maintained targets including MCS-51/8051, Z80-family processors, STM8, MOS 6502, and WDC 65C02, among others. This is a practical reason to retain C as a tiny-target implementation and backend option rather than inventing a Rust port for every architecture.

C is not automatically safe. Enforce:
- Freestanding, explicitly sized types and target data-layout declarations.
- Strict compiler warnings and conversion diagnostics.
- No implicit assumptions about int, long, pointer width, alignment, or endianness.
- Small, reviewed hardware interfaces.
- Sanitizers and static analysis on host builds where available.
- Fuzzing of parsers and protocol boundaries.
- No C pointer or struct layout treated as a portable wire format.

Assembly should be architecture-specific and minimal. It must not leak into portable application semantics.

## 4. Language boundary matrix

| Subsystem | Preferred implementation | Boundary / constraint |
|---|---|---|
| BBA host tools | Rust | Safe parser core; no unsafe required |
| BBA format and manifests | Language-neutral specification | Explicit little-endian fields and canonical encodings |
| BFIR optimizer | Rust initially, subject to compiler/backend experiments | IR semantics independent of implementation language |
| Mainstream kernel prototype | Rust + minimal assembly | no_std; explicit target/ABI; unsafe isolated |
| Boot and CPU entry | Assembly + small C or Rust shim | Architecture-specific, minimal trusted code |
| 64-bit drivers/services | Rust preferred | Capability/IPC interfaces, not shared Rust ABI |
| 32-bit embedded | Rust or C after target evidence | Compare compiler support, memory footprint, interrupt latency |
| 8/16-bit firmware | C/assembly and target-specific compiler | SDCC or other proven target compiler; no Wasm runtime requirement |
| Portable module execution | Wasm runtime independent of BFOS implementation language | Wasmi/Wasmtime/WAMR candidates, per profile |
| Native compiler backends | Multiple | LLVM/Cranelift/SDCC/custom backends behind BFIR |

## 5. Build and bootstrap policy

- Pin toolchain versions and record target triples, target tiers, linker versions, and build flags.
- Keep host tools buildable without a booted BFOS system.
- Avoid circular bootstrap dependencies: BFOS must not require its own unfinished compiler to build its first kernel.
- Preserve a simple external toolchain path until reproducible self-hosting is proven.
- Use a minimal C/assembly or Rust bootstrap path only where the chosen toolchain is demonstrably available.
- Separate build-host tools from target artifacts in Cargo/workspace and CI configuration.
- Generate SBOM and license inventories for every shipped tool/runtime.
- Do not bundle a compiler or runtime into the kernel unless a specific deployment requires it.

## 6. License policy remains a separate decision

The implementation-language choice does not determine the BFOS project license. Rust, LLVM, SDCC, Wasmtime, Wasmi, WAMR, and their transitive dependencies have their own licensing terms. The repository must inventory actual selected dependencies before choosing a project-wide or per-component license.

Do not add a license header, SPDX identifier, or license file that implies a project license has been approved. Keep this decision open until the user/project owners choose the intended copyleft and linking policy.

## 7. Validation gates before freezing

1. Build the BBA parser/CLI with the pinned Rust toolchain and prove the parser core has no unsafe blocks.
2. Run the golden and malformed-input corpus on x86-64 and AArch64 CI.
3. Build a minimal freestanding x86-64 kernel component with the selected Rust toolchain and minimal assembly.
4. Measure kernel image size, stack use, and early boot reliability in QEMU.
5. Compile one restricted source/BFIR program to a maintained SDCC target and record code/data size.
6. Compare the same program's semantics across the mainstream and tiny-target backends.
7. Revisit language boundaries only with build, size, performance, or correctness evidence.

The recommendation is accepted only when these gates are reproducible. It does not claim that Rust supports all BFOS target architectures or that C is the preferred implementation for the whole OS.

## 8. References

- Rust compiler, [Platform Support and target tiers](https://doc.rust-lang.org/rustc/platform-support.html).
- Rust project, [Target Tier Policy](https://doc.rust-lang.org/nightly/rustc/target-tier-policy.html).
- Rust Embedded, [no_std overview](https://docs.rust-embedded.org/book/intro/no-std.html).
- SDCC, [official compiler and maintained target list](https://sdcc.sourceforge.net/).
- Zig, [official language overview and cross-compilation model](https://ziglang.org/learn/overview/).

Zig remains a useful cross-compilation/toolchain candidate, but it is not selected as a required BFOS implementation language. Compiler target availability and maturity must be checked per release and target.
