# Portable Execution Architecture: Decision Record

**Status:** Architecture decision proposal, ready for prototype validation; not a frozen ABI.
**Decision scope:** Portable executable representation, compiler IR boundaries, runtime tiers, and the relationship between BBA and native targets.
**Non-goal:** Define a new proprietary virtual ISA before a demonstrated requirement justifies one.

## 1. Decision summary

BFOS will use three distinct representations with different stability and optimization requirements:

1. **BFIR (BFOS Intermediate Representation):** the compiler's evolving semantic IR. It is not a distribution format and carries source-language, type, aliasing, memory-effect, safety, and target-lowering information.
2. **WebAssembly (Wasm) as the initial portable executable payload:** BBA's `PORT` chunk will initially carry a declared, validated Wasm profile. BFOS will not fork the Wasm instruction set or silently reinterpret Wasm semantics.
3. **Native target slices:** optional architecture/ABI-specific payloads for fast startup, tiny targets, privileged components, and workloads where portable execution is unsuitable.

BBA remains the distribution container, not an instruction set. A future BFOS Virtual Machine (BVM) is a research option, not an approved implementation target. It must not be created unless measured requirements cannot be met by Wasm plus native slices and direct BFIR lowering.

This decision deliberately avoids two traps: treating LLVM bitcode as a stable universal executable, and assuming that one runtime can execute efficiently on every machine from an 8-bit microcontroller to a large 128-bit-address-capable system.

## 2. Why three representations

| Representation | Primary job | Stability | Target dependence | Distribution |
|---|---|---|---|---|
| BFIR | Optimization and lowering | Evolves with compiler | Target-aware, not necessarily ISA-specific | Normally no |
| Wasm profile | Portable, validated execution | Governed by upstream Wasm specifications plus BFOS profile version | Designed to be broadly portable | Yes, in BBA |
| Native slice | Direct execution | Defined by target object format and ABI | Explicitly target-specific | Yes, in BBA |

These layers must not be conflated.

- BFIR may contain facts that are valuable to optimization but inappropriate or unstable as a public ABI.
- Wasm provides a standardized virtual ISA with defined decoding, validation, execution, and a binary encoding. Its host interface remains the embedder's responsibility; BFOS must define its own capability-controlled host contract.
- Native code can provide the best startup and throughput on a known target, but it is not portable across incompatible ISAs, ABIs, or CPU feature sets.

A program can ship multiple forms in one BBA. The loader chooses only a slice whose declared target contract is satisfied. It must never guess an ABI from a filename or silently execute an incompatible native slice.

## 3. Portable profile policy

### 3.1 Baseline

The initial portable profile is based on the stable WebAssembly Core specification selected by the implementation's conformance matrix. The implementation must pin the exact specification release and supported feature set in a versioned profile document before claiming conformance.

The baseline profile should prefer:
- Core module semantics with deterministic validation.
- Explicit imports and exports.
- Bounded linear memory with explicit maximums.
- Structured control flow and statically validated operand types.
- Explicit traps for defined failure conditions.
- No ambient filesystem, network, device, clock, process, or kernel authority.
- No implicit access to host pointers or arbitrary host address spaces.
- A small, auditable set of enabled proposals/features.

Do not treat “Wasm supported” as a sufficient compatibility statement. The artifact manifest must identify the exact profile identifier/version and required features. A runtime must reject a module requiring unsupported features before instantiation.

### 3.2 Feature profiles

Define profiles by workload and implementation capability, not by vague labels such as “universal.”

| Profile | Intended systems | Execution policy |
|---|---|---|
| P0 Tiny | 8/16-bit MCUs, ROM, very small RAM | Native AOT from a restricted source/BFIR subset; no Wasm runtime requirement |
| P1 Embedded | 32-bit MCUs and small SoCs | Native AOT first; optional small interpreter only after footprint measurements |
| P2 Portable | 32/64-bit general-purpose systems | Wasm validation plus interpreter or AOT/JIT runtime |
| P3 High-performance | 64-bit desktops/servers/workstations | Native slice preferred when compatible; Wasm baseline and tiered compilation fallback |
| P4 Isolated service | Servers, appliances, plugin hosts | Wasm sandbox with explicit capability imports and quotas |
| P5 Research | CHERI, unusual pointer widths, vector/accelerator and future architectures | Experimental backends and explicit capability/ABI contracts; no stable portability promise |

P0/P1 are not “less complete” versions of P2. They are different execution profiles with different memory, latency, code-size, and hardware constraints. A program that requires a feature unavailable in P0 must be rejected or use a separately supplied native implementation; the runtime must not silently emulate unavailable hardware.

### 3.3 Tiny targets

A Z80, 6502, 8051, AVR, or similar target must not be required to:
- Implement a 32/64-bit Wasm value stack or address model.
- Reserve a large linear memory.
- Provide dynamic allocation.
- Run a JIT compiler.
- Support threads, floating point, or atomics when the hardware lacks them.

Instead, the compiler may lower a restricted language subset through BFIR directly to the target ABI. Unsupported operations must be diagnosed at compile time. Cross-compilation on a capable host is expected. An interpreter can be considered only when its code size, RAM use, and execution speed are measured and acceptable.

## 4. BFIR contract

BFIR is a compiler-owned representation. It should be typed SSA or an equivalently explicit data-flow representation, with structured control-flow and well-defined semantics.

Minimum semantic information:
- Integer and floating-point widths, signed interpretation, overflow behavior, and conversion rules.
- Pointer provenance, alignment, address-space identity, and object bounds where known.
- Volatile, atomic, synchronization, and memory-order semantics.
- Aliasing and no-alias facts, with conservative defaults.
- Memory effects and side effects for every operation and call.
- Calling convention, ABI intent, aggregate layout, and variadic-call constraints.
- Traps, exceptions, panic/unwind policy, and unreachable behavior.
- Capability/resource requirements for operations that cross the process boundary.
- Debug/source locations and deterministic identity for diagnostics.

BFIR must not make host pointer width or host endianness an implicit global assumption. Target data layout is an explicit compilation input. A 128-bit integer, a 128-bit vector, a 128-bit capability, and a 128-bit virtual address are four distinct concepts.

The optimizer must preserve language-defined behavior. Undefined or poison-like states must be specified narrowly; they must not be used as a shortcut for aggressive optimization without a source-language contract.

BFIR serialization, if introduced for caches or distributed compilation, is a separately versioned compiler-cache format. It is not automatically a stable executable ABI.

## 5. Portable module memory model

### 5.1 Wasm memory is not the BFOS process address space

A Wasm linear memory is a bounded guest memory object, not a promise that guest addresses equal host virtual addresses. The runtime may implement it with reserved virtual address space, guarded mappings, segmented storage, or another conforming mechanism.

The BFOS process address space is a separate OS abstraction. A process may contain:
- One or more Wasm memories.
- Native mappings and shared-memory objects.
- Device and accelerator mappings with explicit authority.
- Shared buffers exchanged with services.
- Memory objects backed by DRAM, persistent memory, remote memory, or other tiers.

The guest must not infer the host virtual address, physical location, NUMA node, page size, or persistence property of a memory object unless a specific capability API reports it.

### 5.2 Limits and growth

Every module instance receives a policy-defined memory budget. The manifest may declare minimum and maximum memory requirements, but these are requests, not authority to overcommit the host.

The runtime must:
- Validate declared limits before instantiation.
- Enforce per-instance and per-process quotas.
- Use checked arithmetic for page counts, byte lengths, and offsets.
- Fail memory growth predictably when limits or system policy prevent it.
- Avoid allocating the full maximum eagerly unless the selected profile explicitly requires it.
- Account for committed memory, reserved address space, pinned memory, and shared backing separately.

A guest-visible out-of-bounds access traps. A host allocation failure must not become an unchecked host pointer or memory corruption.

### 5.3 Shared memory and concurrency

Threads and shared memory are optional profile features. A runtime must not advertise them unless it implements the exact selected Wasm memory and atomic semantics.

The BFOS host API must not invent weaker atomic behavior than the guest module expects. If a target lacks a required atomic width or memory-order primitive, the compiler/runtime must reject that feature or use a documented, correct lowering with explicit performance consequences.

Hard real-time profiles must use statically bounded memory and synchronization policies. Demand paging, compression, transparent migration, JIT compilation, and unbounded allocator paths are prohibited in the hard real-time execution domain unless a specific schedulability analysis proves their bounds.

## 6. Capability-based host interface

Wasm core deliberately does not define a universal operating-system API. BFOS will supply a versioned host interface whose imports represent explicit authority.

Principles:
- No ambient filesystem paths, network sockets, process handles, device access, environment variables, or unrestricted system calls.
- A module receives only imported handles/capabilities granted by its launcher or supervisor.
- Capabilities are unforgeable within the host ABI and are checked by the service that owns the resource.
- Resource limits travel with grants: byte quotas, message limits, timeouts, concurrency, and rate limits as appropriate.
- Revocation and lifetime are explicit. A closed or revoked capability must not remain usable through a stale numeric identifier.
- Cross-process transfer requires an explicit transfer operation and policy decision.
- Interface identity and version are stable and machine-readable.

Initial interface families to investigate:
- `bfos:log`: bounded diagnostic output.
- `bfos:clock`: explicitly granted clock sources and resolution.
- `bfos:random`: cryptographic or non-cryptographic random source declared by contract.
- `bfos:io`: capability-relative file and stream operations.
- `bfos:net`: explicitly granted network endpoints.
- `bfos:process`: narrowly scoped process/service lifecycle operations.
- `bfos:memory`: shared-memory object creation/mapping under quotas.
- `bfos:device`: device-service protocols, never raw hardware access for ordinary modules.

These are namespace candidates, not approved signatures. Define them using a machine-readable interface description and generated bindings. Do not bind a module to unstable kernel syscall numbers. Do not expose a catch-all “host call” escape hatch.

WASI may be supported as an interoperability adapter, but it must not be assumed to be the native BFOS security model. Compatibility adapters must map authority explicitly and fail closed when a requested WASI operation cannot be represented safely.

## 7. Runtime architecture and compilation tiers

The runtime should separate decoding, validation, policy, instantiation, execution, and host-service dispatch.

1. **Inspect:** parse BBA with checked arithmetic; identify candidate slices and profile requirements.
2. **Verify:** validate hashes and signatures, then evaluate signer and artifact policy.
3. **Select:** choose a compatible native slice or the permitted portable payload. Selection is deterministic and recorded for diagnostics.
4. **Validate:** decode and validate the portable module before granting capabilities or running guest code.
5. **Authorize:** resolve imports against explicit capability grants and quotas.
6. **Instantiate:** allocate bounded state and initialize the module according to specified semantics.
7. **Execute:** interpret, baseline-compile, or use a verified compatible native cache entry.
8. **Optimize:** collect policy-approved profile data and tier hot functions to optimized native code where permitted.

Compilation tiers:
- **T0 Interpret:** minimal startup and implementation complexity; useful for debugging and constrained runtime deployments.
- **T1 Baseline:** fast compile, low optimization, short time-to-first-execution.
- **T2 Optimized:** more expensive optimization for hot functions.
- **T3 Profile-guided:** optional PGO/LTO or workload-specific specialization.
- **AOT:** precompile on a build host or installation stage for known target/ABI combinations.

The runtime must be useful without JIT. JIT is disabled by default in secure or hard real-time profiles unless policy explicitly enables it. AOT output must preserve the module's capability boundary; native compilation must not turn imports into ambient host authority.

Cache identity must include at least:
- Portable payload cryptographic digest.
- Runtime/compiler implementation identity and version.
- Target architecture, ABI, data layout, and CPU feature set.
- Portable profile and enabled feature set.
- Optimization and security policy.
- Relevant compilation options and ABI interface versions.

A cache hit is not a trust decision. Cached native code must be authenticated or regenerated, bound to the exact cache key, and subject to the same executable-code policy as installed native slices.

## 8. BBA integration

The current BBA proposal's `PORT` chunk will carry a portable module plus an explicit manifest profile. For the first implementation, that means Wasm, not an undefined future BFOS bytecode.

The BBA manifest should identify:
- Portable format identifier and exact version/profile.
- Required and optional features.
- Module entry-point/export contract.
- Memory minimums, maximums, and shared-memory requirements.
- Import interface identifiers and version ranges.
- Required capability grants and requested quotas.
- Runtime minimum version and policy constraints.
- Optional matching native slices and their exact target/ABI requirements.

The loader must never execute the `PORT` bytes merely because a `PORT` chunk exists. It must validate the declared format, feature set, signature policy, resource limits, imports, and runtime support.

Native slices and portable modules may coexist. A portable module is not automatically safer than native code if it receives excessive host capabilities; authority minimization remains mandatory.

## 9. Why not LLVM bitcode as the executable contract

LLVM IR/bitcode is a compiler infrastructure representation with evolving semantics and target-oriented assumptions. It is valuable as an internal or toolchain interchange layer, but BFOS must not promise that arbitrary LLVM bitcode is a stable, architecture-neutral, long-lived executable ABI.

The compiler may use LLVM, Cranelift, QBE, GCC, custom backends, or multiple backends. BFIR is the semantic boundary owned by BFOS; backends are implementation choices. LLVM bitcode can be an internal build/cache artifact under a pinned toolchain identity, never an implicit portable executable guarantee.

## 10. Why not invent BVM now

A custom VM would require BFOS to specify and maintain:
- Instruction encoding and canonicality.
- Numeric and floating-point semantics.
- Memory, references, bounds, and aliasing.
- Control flow, calls, stack limits, and tail calls.
- Atomics, threads, and synchronization.
- Traps, exceptions, and resource exhaustion.
- Module linking, imports, exports, and version negotiation.
- Validation proofs and adversarial parser behavior.
- Debugging, profiling, disassembly, and toolchain support.
- Conformance tests, fuzzing, differential testing, and long-term compatibility.

A proprietary VM is justified only if a measured gap remains after evaluating Wasm runtimes and direct native lowering. Candidate gaps include very small embedded footprints, deterministic hard real-time execution, unusually constrained integer/address models, or a required capability/reference model that cannot be represented cleanly.

Before any BVM proposal advances, produce:
1. A reproducible benchmark suite comparing at least one mature Wasm runtime, an interpreter, baseline/AOT compilation, and native code.
2. A memory/flash/ROM footprint report on representative 8-, 16-, 32-, and 64-bit targets.
3. A formal semantic gap list with concrete workloads and failure cases.
4. A threat model, validation strategy, fuzz corpus, and independent review plan.
5. Evidence that extending an existing standard or adding a BBA adapter is materially worse.

No custom bytecode implementation should begin before these gates are met.

## 11. Conformance and validation plan

### Format and loader
- Reject truncated and malformed BBA headers/directories.
- Detect integer overflow, out-of-range offsets, overlapping chunks, invalid alignment, duplicate critical records, and unknown critical features.
- Verify that the declared portable profile matches the actual module features.
- Reject noncanonical or ambiguous metadata encodings where canonical encoding is required.
- Ensure signature verification covers the portable payload digest, manifest, and relevant target/profile identity.

### Portable runtime
- Run upstream Wasm specification tests for every enabled feature.
- Differential-test at least two independent implementations where practical.
- Test malformed sections, invalid type stacks, invalid branch targets, bad indices, invalid imports, invalid memory declarations, and resource exhaustion.
- Verify that traps and host errors cannot bypass cleanup or capability revocation.
- Fuzz decoder, validator, linker/instantiator, host ABI adapters, and cache loader independently.
- Test determinism where promised; explicitly exclude nondeterministic host services from deterministic claims.

### Compiler
- Test source-to-BFIR and BFIR-to-Wasm/native equivalence on a shared semantic corpus.
- Test integer overflow, shifts, signed conversions, floating-point edge cases, pointer provenance, alignment, aliasing, atomics, and aggregate ABI.
- Preserve debug/source mappings through optimization and native tiering.
- Record compile time, startup latency, code size, peak memory, and steady-state throughput separately.

### Security
- Attempt import spoofing, capability confusion, stale-handle use, quota bypass, cache substitution, downgrade, signature mismatch, JIT policy bypass, and denial-of-service via pathological modules.
- Verify that no module can access resources absent an explicit grant.
- Verify that a crash or trap cannot corrupt another instance or the host runtime.

## 12. Prototype sequence and acceptance gates

**Prototype A — host-side feasibility**
- Select a pinned Wasm runtime and document enabled features, licensing, target support, and footprint.
- Implement a BBA reader that recognizes and validates a Wasm `PORT` payload without executing it.
- Run upstream validation tests and BBA malformed-input tests.
- Produce a command-line inspector that reports target/profile/import requirements.

**Prototype B — capability boundary**
- Define one small host interface (logging) with generated bindings and explicit grants.
- Execute an untrusted test module with no grants and prove it cannot access host resources.
- Add a quota-limited clock or byte-stream capability only after the logging boundary is tested.

**Prototype C — compiler path**
- Compile a small C-like test language or selected source subset to BFIR and Wasm.
- Compile the same corpus to one native target.
- Compare observable behavior and diagnostics.

**Prototype D — embedded feasibility**
- Evaluate Wasm interpreter feasibility on representative embedded hardware.
- Independently lower a restricted BFIR subset to at least one 8/16-bit target.
- Publish ROM/RAM/cycle measurements and limitations.

Acceptance requires reproducible test results and recorded toolchain versions. A successful host-side prototype does not establish support for all targets.

## 13. Open decisions

The following remain open and must be resolved by evidence:
- Which Wasm runtime best fits the initial host profile, licensing, supported targets, and security posture.
- Whether BFOS should support Core modules only initially or a selected Component Model/WIT interface layer.
- Exact portable profile version and feature allowlist.
- Exact BFOS capability interface schemas and revocation semantics.
- BFIR serialization and cache compatibility policy.
- Which tiny-target source subset is viable and which 8/16-bit target is the first reference backend.
- Whether any future BVM requirement survives the prototype gates.

## 14. References

- W3C, [WebAssembly Core Specification](https://www.w3.org/TR/wasm-core/): virtual ISA, binary format, validation, execution, and host embedding boundary.
- W3C, [WebAssembly Core Specification 3.0 publication](https://webassembly.github.io/esm-integration/versions/core/WebAssembly-3.0.pdf): current specification text available during this research pass; pin the actual implementation target before claiming conformance.
- WebAssembly, [Core specification repository and drafts](https://github.com/WebAssembly/spec): test suites and specification development.
- LLVM, [Bitcode File Format](https://llvm.org/docs/BitCodeFormat.html): LLVM bitcode format documentation; this does not establish a stable universal executable ABI.

---

## Decision record

**Proposed decision:** BFIR + Wasm portable profile + optional native slices in BBA.

**Rejected for now:** LLVM bitcode as a stable distributed executable; an immediate custom BFOS bytecode/VM; a single mandatory runtime for every CPU width.

**Revisit when:** Prototype A–D produce measurements and a documented gap that cannot be addressed cleanly by the chosen Wasm profile, BFIR lowering, or native slices.
