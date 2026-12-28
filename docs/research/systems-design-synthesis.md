# Systems Design Synthesis: TRON, Linux, DOS, BSD, CP/M, Plan 9, Mac, OS/2 and Experimental Systems

**Status:** Architectural research and proposed design direction. Not a frozen specification, implementation claim, or compatibility promise.

## 1. Design objective

BFOS should combine proven ideas from historically successful systems without inheriting their accidental limitations. It should scale from tiny bare-metal devices to large multiprocessor systems, support several kernel/runtime profiles, preserve strong isolation, and provide a stable portable program representation that can be compiled to native code quickly.

The target is not a monolithic clone. It is a coherent family of systems built around a small privileged core, composable services, explicit resource and capability ownership, real-time and general-purpose scheduling profiles, advanced virtual memory and machine virtualization, stable application and binary interfaces, and portable code with aggressively optimized native execution.

## 2. What to learn from each system

### 2.1 TRON family: real-time behavior and system diversity

“TRON” here means the Japanese TRON computer architecture/OS project, especially ITRON, μITRON, T-Kernel, μT-Kernel and BTRON—not the unrelated blockchain.

**Adopt**
- Deterministic task scheduling and bounded interrupt/handler paths.
- Explicit task states, priorities, event flags, semaphores, mutexes, mailboxes and message buffers.
- Cyclic and alarm handlers for predictable time-triggered work.
- A small kernel API suitable for 8- and 16-bit processors.
- Optional extensions rather than forcing filesystems, TCP/IP and process management into every tiny deployment.
- A family of related profiles rather than one kernel configuration for every workload.
- BTRON's emphasis on consistent human interfaces, multilingual text and uniform application behavior.

**Improve:** classic RTOS APIs can leave implementation, hardware and middleware details underspecified. BFOS should define versioned ABI, board support, driver model, object format, conformance tests and capability behavior together. Support hard real-time tasks with explicit budgets, deadline/period metadata, priority-inversion control and analyzable interrupt latency.

TRON's own history is instructive: μITRON deliberately targeted small processors, while T-Kernel standardized more of the platform and device/middleware environment. Its published specifications distinguish ITRON, BTRON and other system families rather than forcing all workloads into one kernel.

### 2.2 Linux: breadth, mechanisms and ecosystem

**Adopt**
- Broad hardware support, device model, driver ecosystem and mature filesystems/networking.
- Namespaces and cgroups as separate dimensions: isolation of views versus accounting/control of resources.
- eBPF-style verified, bounded programs for tracing, policy, packet processing and safe extension points.
- Seccomp-style syscall filtering and a small syscall surface per sandbox.
- KVM-style hardware virtualization as a first-class subsystem.
- io_uring-style shared submission/completion queues for high-throughput asynchronous I/O.
- /proc- and /sys-like introspection, but with structured, versioned interfaces rather than unstable text parsing as the only API.
- Loadable modules where deployment needs them, with signing, dependency declarations, revocation and strict ABI compatibility.

**Improve:** avoid making every subsystem depend on historical global namespaces and ambient authority. Avoid unlimited kernel interfaces and uncontrolled module privilege. Keep the kernel attack surface small; prefer user-space drivers/services and capability-limited extensions when latency and hardware permit.

### 2.3 DOS: directness, bootability and user control

**Adopt:** a small boot path, straightforward command interpreter, low-overhead process startup, easily inspected system, recovery environment from removable media or ROM, explicit device naming where useful, and command-line operation that remains useful without a desktop.

**Improve:** do not repeat global mutable current-directory/device state, unrestricted direct hardware access, weak memory protection, or the assumption that one program owns the machine. Preserve a safe compatibility personality for DOS software rather than exposing the native kernel to legacy assumptions.

### 2.4 BSD: engineering discipline and security

**Adopt:** clean base-system/toolchain integration; mature sockets/networking and filesystems; Jails for OS-level isolation and delegated resource trees; Capsicum capability mode, where explicitly delegated descriptors replace ambient global namespace authority; OpenBSD pledge/unveil-style reduction of syscall and filesystem authority; kqueue-style scalable event notification; strong regression tests and conservative security engineering.

**Improve:** capability boundaries should be part of the native process and object model from the beginning, not merely a sandbox retrofit.

### 2.5 CP/M: minimal stable interfaces

**Adopt:** the BIOS/BDOS/CCP separation—hardware-specific primitives below a stable machine-independent service interface, with the command processor above it; a small predictable system-call table; low resource requirements; transient program execution that returns to a resident command environment; replaceable hardware-specific code.

**Improve:** use explicit versioned interfaces, long filenames, hierarchical namespaces, modern metadata and safe process isolation. Do not copy fixed directory limits or global memory assumptions.

This is especially useful for BFOS P0/P1 profiles: board-specific HAL/BSP, common minimal services, replaceable shell.

### 2.6 Plan 9: namespaces and resource uniformity

**Adopt:** per-process mutable namespaces. Each process can compose its own view of files, devices, services and remote resources without changing other processes' views. Study the 9P message-oriented resource protocol, network transparency, and the ability to mount remote services into a process namespace. Treat files, devices, process services, network endpoints and synthetic resources uniformly where this genuinely simplifies composition.

**Improve:** one file protocol is not automatically optimal for every high-performance data path. BFOS should have a common resource naming/authority model with specialized zero-copy, streaming and message transports underneath.

### 2.7 Classic Mac OS and modern macOS: usability and integration

**Classic Mac OS ideas worth preserving:** coherent application-oriented user experience, strong human-interface conventions, event-driven application structure, efficient event dispatch, resource-oriented application packaging, localization and consistent document/application workflows.

**Do not copy:** cooperative multitasking as the only scheduler, shared address-space assumptions, or resource-fork dependence as the sole packaging format.

**Modern Darwin/macOS ideas worth studying:** Mach VM, IPC and messaging primitives combined with mature BSD process, filesystem and networking facilities; explicit shared memory and message-based transfer; frameworks and application bundles that package resources and metadata with the program; integration between launch services, signing, application identity and resource management.

BFOS should make application bundles reproducible and content-addressable, with localized resources and metadata separate from executable slices. Keep the desktop optional and do not couple the kernel to one UI.

### 2.8 OS/2: advanced memory, compatibility and virtual machines

OS/2 combined a 32-bit flat application model and paged virtual memory with compatibility for 16-bit OS/2, DOS and Windows applications. Its Multiple Virtual DOS Machine subsystem could run concurrent DOS environments, virtualize devices and provide EMS/XMS behavior backed by the host's pageable virtual memory.

**Adopt**
- A clean flat virtual address model for ordinary modern processes, while supporting segmented/legacy address models inside compatibility VMs.
- Per-process virtual address spaces and page-based protection.
- Shared memory objects and explicit mapping APIs.
- Demand paging, copy-on-write, memory-mapped files and pageable shared regions.
- Multiple concurrent compatibility VMs, each with virtual CPU state, interrupt model, timers, memory map and virtual devices.
- Virtual device drivers that mediate shared physical devices and maintain independent guest-visible state.
- Per-VM profiles for CPU model, memory, devices, boot media, timers, DOS version and compatibility quirks.
- The ability to boot a guest OS image rather than hard-code one legacy version into the host.
- A stable application ABI and compatibility subsystem that evolves independently of the native system.

**Go beyond the historical design, as a research objective**
- Hierarchical memory objects with explicit ownership, sharing, protection, residency and backing-store policies.
- Sparse, very large virtual address spaces where the target architecture supports them; do not make a 32-bit process pay for a 64-bit model.
- Memory tiers spanning caches, local DRAM, persistent memory, device/accelerator memory and remote memory where hardware supports them.
- NUMA-aware allocation and scheduling, memory placement hints, page migration and locality-aware shared objects.
- User-space pagers and pluggable backing stores behind strict authority and liveness rules.
- Snapshot, checkpoint, restore and clone of process/VM state with versioned device-state contracts.
- Memory deduplication and copy-on-write snapshots where security policy permits; prevent cross-tenant information leaks.
- Memory compression and transparent tiering as optional policies, not hidden latency guarantees.
- Explicit huge-page, pinned-page, DMA and IOMMU mappings with separate permissions and accounting.
- Nested virtualization and VM introspection only where hardware and threat model support them.
- Resource budgets and back-pressure so overcommit cannot silently destroy real-time guarantees.

These are design goals, not a claim that one OS can provide unlimited memory or that all hardware supports every feature. Define memory capabilities and guarantees per platform profile. Real-time deployments must be able to disable paging, compression, overcommit and migration.

## 3. Experimental systems worth mining

| System/research line | Idea to investigate | BFOS application |
|---|---|---|
| MIT Exokernel / ExOS | Securely multiplex hardware while applications implement specialized abstractions in library OSes | Optional low-level resource interface and LibOS |
| Barrelfish | Multikernel for heterogeneous multicore systems; message-based coordination rather than assuming one globally coherent kernel state | NUMA/multicore scalability and core-local state |
| Nemesis | Per-application resource allocation and QoS isolation; move work to user space to reduce interference | CPU, I/O and network reservations; real-time pipelines |
| seL4 | Small formally verified microkernel and explicit capability model | High-assurance profile with scoped proof claims |
| Genode | Component-oriented OS framework and resource delegation | Isolated user-space services and composable systems |
| Singularity | Software-isolated processes, contracts and language/runtime-assisted safety | Safe component boundaries; not a mandatory managed runtime |
| EROS / KeyKOS | Persistent capability systems and object-capability security | Durable object identity and authority delegation |
| Oberon | Compact language/OS integration and coherent programming environment | Small-system developer experience |
| Inferno | Portable virtual machine and distributed resource model | Portable execution and service namespaces |
| Unikernels | Compile application and selected OS services into a specialized image | Small appliance/cloud deployment artifacts |
| Redox / SerenityOS / ToaruOS | Modern from-scratch systems and practical developer experience | Driver, userland, desktop and systems-language comparisons |

Do not adopt a fashionable architecture wholesale. Prototype and measure each idea against portability, safety, determinism and performance requirements.

## 4. Cross-system synthesis

The most useful combination is:
- **Kernel:** small privileged core, capability-aware, with profile-specific extensions.
- **Services:** user-space components, optional library OSes, and a resource namespace per process.
- **Real-time:** TRON-like task/event primitives and explicit scheduling contracts.
- **General-purpose:** BSD/Linux-class processes, networking, filesystems, drivers and tooling.
- **Compatibility:** OS/2-like virtual machines, DOS/CP/M personalities and legacy object loaders.
- **Distributed resources:** Plan 9-inspired mountable services and remote namespaces.
- **User experience:** Mac/BTRON-style coherent application and UI conventions.
- **High assurance:** seL4/Capsicum/CHERI-inspired capabilities and verifiable boundaries.
- **Performance:** asynchronous queues, shared memory, zero-copy paths and specialized LibOSes.

## 5. Portable binary and compiler strategy

### 5.1 Do not standardize raw LLVM bitcode as the universal executable

LLVM IR/bitcode is excellent compiler infrastructure and useful for internal optimization and link-time optimization. It is not designed as a permanently stable, architecture-neutral application ISA. The WebAssembly FAQ explicitly discusses why LLVM bitcode does not directly meet the same portability, stability, compactness, deterministic semantics and fast-decoding goals as a portable VM instruction set.

Use LLVM IR as an optional compiler implementation layer and optimization backend. Do not make a compiler-version-specific LLVM bitcode file the sole long-term interchange artifact. Define a compact, stable BFOS portable representation with explicit semantics and versioning. Keep native object formats and ABI metadata for target-specific compilation and linking.

### 5.2 Three representations, three jobs

**A. BFIR — semantic compiler IR**
- Typed, SSA-oriented, target-aware but not tied to one CPU.
- Carries high-level types, aliasing/provenance, memory effects, calling-convention intent, exceptions and safety properties.
- Supports aggressive whole-program and interprocedural optimization.
- Evolves with compiler versions; not the long-term distribution ABI.

**B. BVM — stable portable executable bytecode**
- Small, deterministic, compact binary encoding.
- Fixed instruction semantics and versioned feature sets.
- Explicit integer widths, memory model, traps, atomics, function tables and calling conventions.
- No implicit host pointers, ambient filesystem access or arbitrary privileged operations.
- Validated before execution; capability imports declared in a manifest.
- Designed for fast decoding and streaming verification.
- Supports interpreter, baseline JIT and AOT compilation.
- Can be compiled on one architecture and executed or translated on another.

**C. Native slices**
- ELF, PE/COFF, Mach-O or a BFOS-native relocatable/executable format as appropriate.
- Target-specific ABI, relocation, unwind, debug and platform metadata.
- Optional precompiled slices in BBA for instant native startup.
- Signed and content-addressed independently of the portable payload.

BBA packages these representations and metadata together. BBA is a container, not itself an instruction set.

### 5.3 Fast compilation pipeline

Source → front end → BFIR → optimization passes → BVM and/or native backend → linker → BBA package.

At runtime:
1. Validate BVM structure and declared features.
2. Resolve only explicitly granted imports/capabilities.
3. Reuse a compatible signed AOT cache entry if available.
4. Otherwise compile a fast baseline native version.
5. Profile hot paths and optionally tier-up to optimized native code.
6. Persist cache artifacts keyed by payload hash, compiler identity, target triple, ABI, feature set and optimization policy.

For devices without a practical JIT, cross-compile ahead of time or interpret a restricted profile. For 8-bit targets, do not require a large runtime or dynamic code generation.

### 5.4 Compilation speed and optimization

Use a tiered strategy:
- **O0/quick:** minimal passes, fast startup and debugability.
- **O1/baseline:** cheap local optimization and register allocation.
- **O2/optimized:** inlining, loop transforms, devirtualization and target-specific tuning.
- **O3/profile:** PGO, LTO, specialization and expensive whole-program transforms.
- **Size:** code-size-oriented optimization for ROM/flash and tiny caches.
- **Deterministic:** reproducible builds and stable output for identical declared inputs.

Keep compile-time budgets measurable. Cache front-end modules, validated bytecode, object files and link products. Support parallel compilation at module/function granularity without nondeterministic semantics.

### 5.5 Portability contracts

A BVM module must declare required BVM version/features; memory/addressing model and resource needs; integer/floating-point semantics; threading and atomic requirements; imported capabilities and interface versions; ABI boundary and serialization rules; deterministic versus nondeterministic operations; optional acceleration hints.

A native slice must additionally declare ISA, extensions, ABI, endianness, pointer/capability model, relocation model, minimum CPU and loader contract.

Portability means a well-defined program has the same specified behavior across supported implementations—not that every device can execute every feature. Unsupported capabilities must fail at validation/load time with a clear error.

## 6. Proposed BFOS subsystem architecture

| Subsystem | Core responsibility | Optional profiles |
|---|---|---|
| Boot and recovery | Secure boot, fallback, diagnostics and rescue environment | ROM monitor, removable recovery, network boot |
| Scheduler | Tasks, threads, priorities, deadlines, CPU affinity and budgets | Cooperative, fixed-priority RT, fair, deadline |
| Memory manager | Virtual memory, physical pages, objects, mappings, paging and tiering | Static/region-only, MPU, MMU, NUMA, VM |
| Capability manager | Object authority, delegation, revocation and audit | Hardware capabilities, software handles |
| Namespace manager | Per-process resource views and mount composition | Local-only, remote 9P-like, service discovery |
| I/O subsystem | Drivers, queues, DMA and asynchronous completion | Polling, interrupts, shared-ring, zero-copy |
| Virtualization | VMs, virtual CPUs, devices, snapshots and compatibility profiles | DOS/CP/M, legacy OS/2, general hypervisor |
| Filesystem/storage | VFS, block/object stores, snapshots and integrity | FAT-like, POSIX-like, content-addressed, flash |
| Network | Protocol stack, sockets, message services and policy | Tiny embedded, full IP, deterministic industrial |
| Portable runtime | BVM validation, interpreter, JIT/AOT cache and imports | Tiny interpreter, JIT, AOT-only |
| User experience | Shell, event system, desktop and application bundles | Headless, embedded HMI, desktop |
| Observability | Tracing, counters, crash dumps, audit and profiling | Minimal serial log, verified probes |

## 7. Non-negotiable engineering constraints

1. **No universal-kernel fantasy:** P0 microcontrollers do not need a full P3 virtual-memory kernel.
2. **No unstable universal bitcode:** LLVM IR is an internal toolchain format, not the stable BFOS application contract.
3. **No ambient authority:** filesystem, device, network and process access must be explicitly granted.
4. **No hidden real-time violations:** paging, compression, JIT, global locks and background optimization must be controllable or excluded from hard-real-time profiles.
5. **No opaque compatibility:** legacy execution occurs in isolated, inspectable VMs/personality layers.
6. **No unsupported portability claims:** publish per-target conformance and test evidence.
7. **No binary-format dependence on host word size:** serialized fields have explicit widths, endianness and bounds.
8. **No forced desktop:** headless, embedded and command-line operation are first-class.
9. **No mandatory dynamic allocation:** tiny targets can use static/region allocation.
10. **No performance claims without benchmarks:** measure cold-start, validation, baseline compile, optimized compile, native throughput, memory use, I/O latency and worst-case interrupt/scheduling latency.

## 8. Recommended implementation order

1. Freeze vocabulary and target/profile model; separate ISA, ABI, board, execution profile and capability model.
2. Specify BVM semantics and binary encoding before implementing optimizers.
3. Implement a small independent BVM validator/interpreter with hostile-input fuzzing.
4. Implement a BFIR prototype and at least two backend paths: LLVM for mainstream CPUs and a small-target path evaluated against SDCC/cc65.
5. Build BBA packaging, signing, content hashes and a reproducible AOT cache.
6. Implement the smallest useful RT kernel profile using TRON-like primitives.
7. Implement one MMU-equipped general-purpose profile.
8. Add per-process namespaces, capabilities, asynchronous I/O and user-space services.
9. Add OS/2-inspired VDM/VM support after the memory/object model is proven.
10. Add advanced memory tiers, snapshots and nested virtualization only after instrumentation and correctness tests exist.

## 9. Primary references

### TRON
- TRON Forum, ITRON/μT-Kernel history: https://www.tron.org/rtos/rtos01/
- T-Kernel 2.0: https://www.tron.org/tron-project/what-is-t-kernel/t-kernel-2-0/
- μT-Kernel 3.0 specification: https://www.tron.org/wp-content/uploads/2015/03/utk3_30000_191211_en.pdf
- TRON specifications: https://www.tron.org/specifications/
- μITRON specification: https://www.tron.org/wp-content/themes/dp-magjam/pdf/specifications/en_US/TEF024-S001-04.03.00_en.pdf

### Linux and BSD
- Linux cgroups: https://docs.kernel.org/admin-guide/cgroup-v2.html
- Linux seccomp: https://docs.kernel.org/userspace-api/seccomp_filter.html
- Linux BPF: https://docs.kernel.org/bpf/
- Linux io_uring: https://man7.org/linux/man-pages/man7/io_uring.7.html
- FreeBSD Jails: https://docs.freebsd.org/en/books/handbook/jails/
- FreeBSD Capsicum: https://man.freebsd.org/cgi/man.cgi?query=capsicum
- OpenBSD pledge: https://man.openbsd.org/pledge
- OpenBSD unveil: https://man.openbsd.org/unveil

### CP/M and Plan 9
- CP/M internal organization: https://www.cpm.z80.de/manuals/HP82900A-CPM-Ref.pdf
- Computer History Museum, early CP/M source and architecture: https://computerhistory.org/blog/early-digital-research-cpm-source-code/
- Plan 9 namespaces paper: https://9p.io/sys/doc/names.html
- Plan 9 overview: https://9p.io/plan9/about.html
- Plan 9 architecture paper: https://www.usenix.org/legacy/publications/compsystems/1994/spr_welch.pdf

### OS/2 and Mac
- OS/2 2.0 MVDM technical reference: https://bitsavers.org/pdf/ibm/pc/os2/OS2_2.x/redbooks/GG24-3731-00_OS2_V2.0_Vol_2_DOS_and_Windows_Environment_199204.pdf
- OS/2 virtual DOS machine manager: https://www.os2.kr/komh/os2books/gg243731/096_L2_VirtualDOSMachineMan.html
- OS/2 memory management guide: https://www.edm2.com/index.php/CPGuide_-_Memory_Management
- Apple XNU: https://github.com/apple-oss-distributions/xnu
- Apple Darwin kernel architecture: https://developer.apple.com/library/archive/documentation/Darwin/Conceptual/KernelProgramming/Architecture/Architecture.html

### Experimental systems and portable code
- MIT Exokernel: https://pdos.lcs.mit.edu/archive/exo/
- Barrelfish: https://barrelfish.org/documentation.html
- Nemesis: https://www.usenix.org/legacy/publications/library/proceedings/osdi99/full_papers/hand/hand_html/hand.html
- seL4: https://sel4.systems/
- Genode: https://genode.org/
- WebAssembly FAQ, including LLVM bitcode comparison: https://webassembly.org/docs/faq/
- LLVM bitcode format: https://llvm.org/docs/BitCodeFormat.html
- WebAssembly core specification: https://www.w3.org/TR/wasm-core/

---
This document records design hypotheses and research directions. It does not claim that every feature is implemented, that every reference system uses the exact mechanisms proposed here, or that a universal bytecode can eliminate target-specific ABI and hardware constraints.
