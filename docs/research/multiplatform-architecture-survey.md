# Multiplatform Architecture Survey

**Status:** Research baseline. This is not a promise that every listed processor will receive a full BFOS kernel port.

**Scope:** 8-bit through 128-bit data and capability representations; microcontrollers, classic computers, workstations, servers, virtual machines, and emerging secure architectures.

## 1. Executive conclusion

BFOS should be a **portable systems family**, not one kernel expected to compile unchanged on every processor.

Evidence from Fuzix, ELKS, RIOT, RTEMS, seL4, Genode, HelenOS, NetBSD and OpenBSD points to five principles:

1. Separate machine-independent policy and services from machine-dependent mechanisms.
2. Make every supported target an explicit, testable platform profile.
3. Treat tiny MCUs, MMU-less systems and protected application processors as different execution environments.
4. Standardize interfaces, artifact metadata and application semantics without pretending their hardware capabilities are equivalent.
5. Preserve architecture-specific optimizations behind stable contracts.

A single mandatory kernel, scheduler, virtual-memory model, pointer width or filesystem would make the smallest targets impractical and the largest targets unnecessarily constrained.

## 2. Width is not one property

“8-bit to 128-bit” is ambiguous. BFOS must never infer all of these from a CPU's advertised word size:

- **Integer width:** widths efficiently supported by general-purpose arithmetic instructions.
- **Register width:** architectural register width; vector registers are a separate class.
- **Address width:** implemented virtual or physical address bits, which may be narrower than registers.
- **Pointer representation:** ordinary address, segmented/far pointer, banked address, capability, handle or fat pointer.
- **Bus width:** external data path; it does not determine ISA or pointer width.
- **ABI width and alignment:** argument passing, stack rules, structure layout, relocations and data model.
- **Atomic width:** operations guaranteed indivisible by the architecture.
- **Vector width:** SIMD lanes and register width; a 128-bit vector does not make a processor a 128-bit general-purpose CPU.
- **Capability width:** a protected pointer may be wider than its address. CHERI commonly uses 128-bit capabilities with 64-bit addresses; this is not a 128-bit address space.
- **Virtual address space:** an OS/architecture property, not synonymous with register width.

The architecture database must model these independently and distinguish hardware facts from ABI conventions and compiler emulation.

## 3. Project survey

### 3.1 8-bit and very constrained systems

| Project/toolchain | Targets and demonstrated scope | BFOS lessons |
|---|---|---|
| Fuzix | 6502/65C02/65C816, Z80-family, 680x, 8080/8085, 68000, ARM microcontrollers, ESP8266 and NS32K ports | Unix-like services can be adapted to constrained machines, but memory models, compiler support and port maturity vary. |
| Collapse OS | Z80, 8086, 6809 and 6502; self-hosting-oriented Forth environment | Offline bootstrap, serial-first interaction, tiny toolchains, recoverability and documentation are first-class goals. |
| Zeal 8-bit OS | Z80 assembly, ROM-able modular system | A small stable ABI and explicit hardware abstraction can be more valuable than importing desktop OS complexity. |
| cc65 | 6502-family cross compiler, assembler, linker, libraries and simulator; many historical computers and consoles | Cross-development tools and target-specific runtime libraries are essential; the compiler host need not resemble the target. |
| SDCC | 8051/MCS-51, Z80 derivatives, STM8, HC08/S08, Padauk and other small MCU families | 8-bit code generation needs specialized register allocation, calling conventions, memory-space qualifiers and linker behavior. |
| Millfork | 6502, 8080, Z80 and 6809 families | A language can expose high-level abstractions while remaining deliberately optimized for small processors. |

**Implication:** the 8-bit profile should not promise a full protected multitasking OS. It should support a compact monitor/runtime, cooperative tasks where feasible, static allocation, bank-aware memory access, interrupt-safe primitives, serial console and a small set of portable services. A profile may omit dynamic loading, virtual memory, process isolation, networking or even a filesystem.

### 3.2 16-bit systems

| Project | Targets and demonstrated scope | BFOS lessons |
|---|---|---|
| ELKS | Intel IA-16 family: 8086/8088/80186/80188/80286 and compatible systems | A Unix/Linux-derived system can work without a modern MMU; memory and executable constraints must be explicit. |
| Fuzix | Includes 8080/8085 and 68000-family work as well as Z80 | 16-bit-era machines are not homogeneous: segmented x86, flat 68000 and banked microprocessors need distinct machine models. |
| Collapse OS | Includes 8086 alongside 8-bit targets | Bootstrap and toolchain portability matter as much as kernel portability. |

**Implication:** define near/far/banked addressing as target ABI features, not assumptions hidden in generic pointers. Support overlays or bank switching where useful. Do not require flat address spaces or 32-bit atomics.

### 3.3 32-bit and 64-bit embedded, desktop and server systems

| Project | Scope | BFOS lessons |
|---|---|---|
| RIOT | Hundreds of boards; AVR, MSP430, ARM, RISC-V, ESP and more; networking, timers, IPC and embedded security | Broad MCU coverage is achievable with a disciplined HAL and common APIs. Excellent reference for low-footprint services and board support. |
| RTEMS | ARM, x86, x86-64, MIPS, PowerPC, SPARC, RISC-V, SuperH and other embedded families | BSPs, real-time scheduling, hardware support matrices and lifecycle management for ports matter. |
| seL4 | Arm 32/64, RISC-V 32/64, x86 32/64, with platform-specific verification records | Security claims must be scoped to exact configurations. A verified kernel does not imply every board, driver or user program is verified. |
| Genode | x86 32/64, ARM 32/64 and RISC-V; can use multiple kernel foundations | Component isolation and resource delegation can scale from embedded devices to general-purpose workloads. |
| HelenOS | IA-32, x86-64, ARM32/64, IA-64, MIPS32, PowerPC32 and SPARC64 | A multiserver microkernel is a useful reference for cross-architecture IPC, drivers, filesystems and user-space services. |
| NetBSD | Broad historical and current port ecosystem, with machine-independent/machine-dependent separation | Porting discipline and regression testing across diverse machines matter more than a large untested target list. |
| OpenBSD | Alpha, amd64, arm64, armv7, hppa, i386, landisk/SH4, luna88k, macppc and others | “Supported” should mean a release-quality platform with a coherent toolchain and basic system, not just code that compiles. |
| ToaruOS, xv6, Redox, SerenityOS | From-scratch, educational, Rust/microkernel and desktop-system comparisons | Study boot, memory management, device, userland and developer workflows separately; none alone solves the full portability problem. |

## 4. 128-bit: what is real and what is not

BFOS must not advertise “128-bit CPU support” based solely on a 128-bit integer type, SIMD register or pointer capability.

### 4.1 128-bit integers

A 32- or 64-bit CPU can support 128-bit integer values in software, compiler runtime routines or selected instructions. This is a language/compiler capability, not proof of a 128-bit general-purpose ISA.

The language should support fixed-width integer types independently of native register width, subject to target capability and code-generation costs. Arithmetic operations must specify overflow, shifts, division and conversion behavior consistently.

### 4.2 128-bit vectors

A 128-bit SIMD/vector register can hold packed lanes such as 16 × 8-bit, 8 × 16-bit, 4 × 32-bit or 2 × 64-bit values. This is a vector execution feature, not a 128-bit address model.

### 4.3 128-bit capabilities

CHERI is directly relevant to BFOS security architecture. A CHERI capability carries an address plus bounds, permissions and protected metadata. Common 128-bit capability representations are paired with 64-bit virtual addresses. Capability-aware ABIs affect pointers, function calls, relocations, dynamic linking, loaders, process state and system calls.

BFOS should model pointer *kind* and authority separately from integer address width. A capability must not be silently flattened into an integer pointer or serialized without its tag/authority semantics. CHERI support should be an explicit future profile, not a generic “128-bit mode”.

### 4.4 128-bit address spaces and general-purpose ISAs

This research found no basis for treating a mainstream, production 128-bit general-purpose CPU/OS platform as an ordinary near-term target. Common RISC-V application profiles are RV32 and RV64; RV128 should be treated as exploratory until a concrete specification, implementation, ABI, toolchain and emulator/hardware ecosystem can be demonstrated.

Therefore, BFOS's 128-bit roadmap should initially mean:
- portable 128-bit integer arithmetic;
- 128-bit vector operations where hardware supports them;
- CHERI-style 128-bit capability representation where the target defines it;
- format fields and parsers that do not truncate future wider values;
- explicit reserved space and versioning in binary formats.

It must **not** imply that BFOS currently boots on a 128-bit general-purpose processor.

## 5. Proposed BFOS target taxonomy

A target is a tuple, not a single label. The target descriptor should identify at least:

- ISA family, revision, extensions and endianness;
- register, integer, address, pointer, capability, atomic and vector widths;
- physical and virtual address limits, if defined;
- MMU, MPU, IOMMU and protection capabilities;
- privilege levels, exception model, interrupt controller and timer facilities;
- memory map, RAM/ROM/flash constraints, bank-switching and DMA properties;
- ABI, object format, relocation model, calling convention and stack alignment;
- boot protocol, firmware interface and device discovery;
- available atomics, cache coherence, SMP and memory ordering;
- required and optional hardware features;
- compiler backend, assembler, linker, debugger, emulator and test availability.

Target identifiers should be stable and machine-readable, but should not encode every board feature into an unmanageable ISA name. Separate ISA, ABI, platform/board and execution-profile identifiers.

### Proposed execution profiles

| Profile | Typical hardware | Required system shape | Features that may be absent |
|---|---|---|---|
| P0 — Bare metal | 8-bit MCU, tiny 16-bit MCU | Reset/interrupt runtime, static memory, drivers, optional cooperative scheduler | MMU, processes, dynamic loader, filesystem, network |
| P1 — Protected embedded | 16/32-bit MCU with MPU or equivalent | Bounded tasks, isolation where hardware allows, deterministic services | Full virtual memory, desktop UI, demand paging |
| P2 — MMU-less system | 16/32-bit CPU or SoC | Flat/banked memory kernel, static or region allocation, simple process model | Per-process virtual address spaces |
| P3 — General-purpose | 32/64-bit application CPU | Preemptive multitasking, virtual memory, userspace, drivers, storage and networking | Nothing assumed beyond declared platform capabilities |
| P4 — Capability-secure | CHERI-like or equivalent hardware | Capability-aware ABI, authority delegation, compartmentalization and verified boundaries | Legacy integer-pointer ABI as the security model |
| P5 — Virtual/portable | WebAssembly or another specified VM | Validated portable modules, bounded resources, host-mediated capabilities | Direct privileged hardware access |

Profiles are feature contracts, not quality rankings. A P0 device can be a fully supported target even though it does not run the P3 kernel.

## 6. Architecture and implementation principles

### 6.1 Layered portability

Separate the codebase into:
1. **Portable specification:** types, error model, serialization, system-call semantics and capability model.
2. **Portable core libraries:** collections, parsers, cryptography, scheduling policy and protocol logic with explicit resource bounds.
3. **Architecture layer:** CPU initialization, context switching, atomics, memory barriers, exceptions, low-level interrupt handling and MMU/MPU.
4. **Platform/BSP layer:** clocks, interrupt controllers, buses, timers, storage, consoles, firmware and board-specific memory maps.
5. **Execution profile:** selects which services and isolation guarantees are available.
6. **Userland and applications:** portable APIs with explicit capability requirements and target-specific optional features.

Avoid leaking board details into generic kernel policy. Avoid forcing every architecture through a fake lowest-common-denominator interface that erases useful hardware features.

### 6.2 Memory model

Do not make target-sized integers, native pointers or C-like long types the universal serialized size. Distinguish:
- fixed-width integers for file formats and protocols;
- target-sized integers for efficient local indexing;
- physical addresses, virtual addresses, bus/DMA addresses and capabilities as different types;
- object handles from raw pointers;
- bounded regions from ambient address access.

Support static, stack, region/arena, slab and heap allocators as selectable policies. A tiny profile should not pay for a general-purpose allocator it does not use.

### 6.3 Language and compiler

The BFOS systems language should:
- define integer widths and overflow semantics precisely;
- make address spaces and pointer/capability kinds explicit;
- avoid assuming pointers fit in 16, 32 or 64 bits;
- support target-specific calling conventions and address-space qualifiers;
- permit freestanding compilation without a mandatory runtime;
- support cross compilation and deterministic builds;
- provide a portable intermediate representation without claiming it is a universal native ABI;
- allow architecture intrinsics and inline assembly behind audited, target-specific interfaces.

LLVM is useful for mainstream backends, but its target list and code-generation model must be audited per architecture. Do not assume it provides production-quality 6502, Z80, 8051 or every legacy MCU backend. For small targets, evaluate SDCC, cc65, custom backends, assemblers and linkers rather than forcing an ill-fitting LLVM path.

### 6.4 Binary artifacts and BBA

BBA should describe *what a payload is and what it requires*, not pretend every target can load the same native executable.

Each native slice must declare ISA, ABI, endianness, pointer/address model, required extensions, relocation model and loader contract. Portable VM payloads should be distinct slice types. A capability-aware payload must declare its capability ABI and must not be treated as an ordinary pointer ABI.

The container parser must use fixed-width fields, checked arithmetic, strict bounds validation, explicit alignment and versioning. The format must be parseable on 8-bit targets even if they cannot execute every payload type. Small readers may use caller-provided workspace and reject unsupported chunks without allocating large buffers.

## 7. Testing strategy across the width range

A port is not supported merely because its code compiles. Require a per-target evidence record:

- compiler, assembler, linker and debugger versions;
- emulator and hardware test availability;
- boot result and serial/log evidence;
- ABI conformance tests;
- integer and pointer-width tests;
- relocation and loader tests;
- memory-boundary and alignment tests;
- interrupt, atomic and memory-ordering tests where applicable;
- deterministic artifact hashes;
- kernel and userland test status;
- known limitations and unsupported hardware features.

Use emulation for repeatability (QEMU where supported, architecture-specific simulators for legacy MCUs), then validate selected targets on real hardware. Test the same portable library suite across profiles, but do not require features that a profile explicitly does not provide.

## 8. Prioritized architecture portfolio

A realistic first portfolio should maximize diversity and test the abstractions:

1. **x86_64 QEMU:** host tooling, BBA loader, virtual memory and developer iteration.
2. **AArch64 QEMU/board:** mainstream 64-bit ARM, firmware and device-tree paths.
3. **RV64 QEMU:** modern open ISA and a clean architecture port.
4. **RV32 microcontroller/SoC:** 32-bit embedded and constrained memory.
5. **ARM Cortex-M:** MPU/no-MMU embedded profile and interrupt-driven operation.
6. **Z80 or 6502 via emulator:** prove the specification and small-profile runtime do not depend on modern CPU assumptions.
7. **8086/ELKS-like target:** segmented 16-bit ABI and no-MMU constraints.
8. **CHERI-RISC-V or Morello-class environment:** capability ABI and memory-safety research, gated on toolchain/emulator availability.

After these, evaluate 68000, 6809, 8051, MSP430, AVR, MIPS, PowerPC, SPARC, SuperH, Alpha, IA-64, OpenRISC and FPGA soft cores according to toolchain and hardware evidence. This is a research queue, not a promise of immediate ports.

## 9. Open decisions and risks

- **Kernel strategy:** a small portable core with multiple profile-specific kernels/runtimes is more credible than a single universal kernel. Decide after a prototype on one tiny target and one MMU-equipped target.
- **Compiler strategy:** do not commit to LLVM-only until actual 8/16-bit backend quality is measured.
- **BBA standardization:** keep it experimental until canonical manifest encoding, signatures, relocations, capability metadata and compatibility rules are specified and tested.
- **128-bit language support:** distinguish software-emulated 128-bit integers from native instruction support, vector widths and capability widths.
- **Legacy support cost:** toolchain rot, emulator fidelity, hardware availability and licensing can make nominal ports unmaintainable.
- **Security claims:** hardware isolation, formal verification and safe-language guarantees must be scoped to exact configurations and trusted components.

## 10. Primary references

- Fuzix — https://fuzix.org/
- Collapse OS — https://collapseos.org/
- Zeal 8-bit OS — https://github.com/Zeal8bit/Zeal-8-bit-OS
- cc65 — https://cc65.github.io/
- SDCC — https://sdcc.sourceforge.net/
- Millfork — https://github.com/KarolS/millfork
- ELKS — https://github.com/ghaerr/elks
- RIOT supported CPUs — https://www.riot-os.org/cpus.html
- RIOT project — https://github.com/RIOT-OS/RIOT
- RTEMS architectures — https://www.rtems.org/architectures/
- seL4 platforms — https://docs.sel4.systems/Hardware/index.html
- Genode — https://www.genode.org/about/index
- HelenOS hardware support — https://www.helenos.org/wiki/HardwareSupport
- NetBSD ports — https://www.netbsd.org/ports/
- NetBSD port history — https://www.netbsd.org/ports/history.html
- OpenBSD platforms — https://www.openbsd.org/plat.html
- CHERI capabilities — https://ctsrd-cheri.github.io/cheri-c-programming/background/cheri-capabilities.html
- CHERI pure-capability systems — https://www.cheri-alliance.org/build/technology/pure-capability-systems/
- CHERI-RISC-V specification — https://github.com/riscv/riscv-cheri
- WebAssembly Memory64 — https://github.com/WebAssembly/memory64

---
This survey is a research artifact, not a conformance specification. Every support claim must be revalidated against the exact upstream release, target board, toolchain and test configuration before BFOS adopts it.
