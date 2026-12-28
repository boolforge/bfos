# WebAssembly Runtime Evaluation

**Status:** Research snapshot and prototype plan; no runtime is selected as the permanent BFOS ABI implementation.
**Decision:** Prototype the host-side path with Wasmtime, evaluate Wasmi as the constrained/interpreter path, and benchmark WAMR as an independent embedded candidate. Do not select one engine as universal.

## 1. Requirements

The runtime must be evaluated against the actual BFOS execution contract:
- Correct implementation of a pinned WebAssembly Core feature profile.
- Bounded validation, instantiation, memory, stack, and execution resources.
- Explicit host imports; no ambient OS authority.
- Interpreter and/or AOT operation without requiring executable-memory permissions.
- Suitable embedding API and maintainable build integration.
- Clear licensing and upstream security/update policy.
- Support evidence for each target/profile, not broad claims such as "portable".
- Reproducible measurements for code size, static RAM, peak RAM, startup, validation, execution, and worst-case behavior.

A runtime's feature support does not define the BFOS host ABI. BFOS owns the capability interface and must not expose host resources merely because a runtime supports WASI.

## 2. Candidate comparison

| Candidate | Strengths supported by upstream documentation | Constraints / risks | BFOS role to evaluate |
|---|---|---|---|
| Wasmtime | Standalone Rust runtime; optimizing Cranelift compiler; configurable resource controls; Core/WASI/Component Model work; official spec-test conformance claims | Cranelift compiler support is currently 64-bit only (x86-64, AArch64, s390x, RISC-V); JIT/AOT compilation needs executable-memory support; no_std embedding requires platform hooks and precompiled artifacts when compiler features are absent | Host-side reference runtime and mainstream 64-bit prototype |
| Wasmi | Rust interpreter; no_std embedded focus; deterministic execution; fuel metering; compiler/JIT-bomb-resistant translation; upstream reports full spec-suite compliance and two audits for listed older release ranges | Interpreter performance and exact current feature/profile coverage must be measured; upstream audit statements are version-bounded and must not be generalized to all future releases | Constrained interpreter candidate and possible second-engine differential testing |
| WAMR | C runtime; configurable interpreter, AOT and JIT modes; designed for embedded, IoT, edge and server deployments; AOT compiler | Feature configuration and target coverage vary by build; C integration and configuration surface need security review; verify current license, maintenance and exact profile compatibility | Independent embedded benchmark candidate |
| wasm3 | Small interpreter; broad historical MCU/architecture coverage; upstream README reports approximately 64 KiB code and 10 KiB RAM minimum useful system | Project README currently states it has entered minimal-maintenance mode; feature set and maintenance risk make it unsuitable as the default strategic dependency without a compelling measured reason | Historical footprint baseline only; not a default dependency |

Sources:
- Wasmtime overview: https://docs.wasmtime.dev/
- Wasmtime platform support: https://docs.wasmtime.dev/stability-platform-support.html
- Wasmtime embedding features: https://docs.wasmtime.dev/api/wasmtime/
- Wasmi project and security notes: https://github.com/wasmi-labs/wasmi
- WAMR project: https://github.com/bytecodealliance/wasm-micro-runtime
- wasm3 project and maintenance notice: https://github.com/wasm3/wasm3

## 3. Provisional prototype split

### 3.1 Host reference: Wasmtime

Use Wasmtime for the first host-side executable prototype on a supported 64-bit host. Keep enabled features minimal and explicit. Begin with a Core module profile, not the Component Model, WASI, threads, GC, or other proposals by default.

Wasmtime is a reference implementation choice, not a normative part of BBA. BBA identifies the portable profile; any conforming runtime may implement it.

### 3.2 Constrained interpreter: Wasmi

Build a separate experiment using Wasmi's interpreter API. Evaluate its no_std path and resource controls. Do not assume its current defaults match the BFOS feature allowlist; pin exact crate/runtime versions and test every enabled feature.

Use Wasmi as an independent implementation for differential testing only where both engines implement the same pinned semantics. A mismatch must be minimized and classified before either result is treated as authoritative.

### 3.3 Embedded candidate: WAMR

Build WAMR only as a benchmark candidate after the host BBA reader and portable module corpus exist. Compare interpreter and AOT configurations separately. Do not compare unlike feature sets or include the AOT compiler in the runtime footprint unless the deployment actually ships it.

### 3.4 Tiny targets

No current evidence justifies promising Wasm execution on 8-bit targets. The P0 contract remains restricted BFIR/source-to-native AOT. Any Wasm interpreter experiment on a tiny MCU must first prove fit against measured ROM, RAM, stack, and cycle budgets.

## 4. Benchmark protocol

Publish the full target, toolchain, build flags, runtime configuration, and test corpus with each result.

Measure separately:
1. Runtime binary/library size and transitive dependency size.
2. Static RAM and minimum stack.
3. Peak memory during validation, instantiation, and execution.
4. Validation throughput and worst-case validation time.
5. Cold-start and instantiation latency.
6. Interpreter throughput.
7. AOT compile time, output size, and execution throughput.
8. Host-call overhead.
9. Fuel-metering overhead and exhaustion behavior.
10. Worst-case latency under memory pressure and concurrent instances.

Use a common corpus: integer arithmetic, control flow, calls, memory growth, bounded loops, host imports, malformed modules, deep nesting, large types/sections, and resource exhaustion. Include official spec tests for every enabled feature.

Do not publish a single "fastest" score. Report each metric and the trade-offs. A runtime is rejected if it cannot enforce BFOS quotas or if its required host API bypasses the capability boundary.

## 5. Initial profile constraints

For the first prototype:
- Core WebAssembly only.
- Pin one exact Core specification release in a separate profile manifest before conformance claims.
- Disable threads/shared memory, GC, exceptions, tail calls, memory64, component model, and relaxed SIMD until individually justified and tested.
- Bound module bytes, section sizes, functions, locals, operand/control stack, table elements, memories, and execution fuel.
- Do not provide WASI by default.
- Start with one host import: bounded logging with explicit instance grant and byte quota.
- Reject unknown imports and unsupported features before instantiation.
- Keep JIT disabled in the initial security baseline.

The feature list above is a proposed conservative starting point, not a claim about a runtime's defaults or the final BFOS profile.

## 6. Decision gates

Select the initial production runtime only after:
- The same pinned module corpus passes the official spec tests for the enabled profile.
- The BBA loader and runtime reject malformed and unsupported modules safely.
- Capability isolation and quotas are tested adversarially.
- Host-side performance and memory costs are measured.
- At least one constrained target experiment has measured code/RAM/stack requirements.
- Dependency license, security response, release cadence, and upgrade costs are reviewed.

If no single engine covers all supported profiles, BFOS will retain a small runtime abstraction with per-profile engines. This abstraction must remain narrow: module validation, instantiation, bounded execution, explicit imports, and resource accounting. Do not build a generic plugin framework around it.
