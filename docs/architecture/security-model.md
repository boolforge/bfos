# BFOS security model

Status: architecture baseline. Review threat model and enforcement mechanisms before kernel code is treated as security-sensitive.

## Assets and adversaries

Protect kernel integrity, process memory, user data, credentials, executable provenance, device state and availability. Assume malformed disk images, hostile executables, compromised user processes, malicious peripheral input, network attackers, supply-chain compromise and bugs in drivers/parsers. Physical attackers and firmware compromise are separate threat classes documented per deployment.

## Core rules

1. Least authority: processes start with no filesystem, network, device or privileged syscall authority unless explicitly granted.
2. Capabilities: unforgeable handles carry authority and transfer explicitly over IPC. Avoid ambient global namespaces and implicit root access.
3. Privilege separation: keep kernel small; move drivers/services to user mode where feasible. Early boot remains small, audited and architecture-specific.
4. Memory protection: per-process address spaces, supervisor/user separation, NX, W^X, guard pages, stack canaries where useful, and ASLR where supported.
5. Safe language profile: bounds-checked slices, explicit overflow behavior, initialized values, ownership/lifetime discipline, typed handles and no implicit pointer/integer conversions. Unsafe and inline assembly require explicit blocks and documented invariants.
6. No ambient authority: filesystem via directory capabilities; network via endpoint capabilities; devices via device capabilities.
7. Fail closed: malformed metadata, unknown mandatory ABI features, signature downgrade, invalid relocations and capability escalation are hard errors.
8. Auditability: deterministic builds, SBOM, signed release metadata, reproducible tests and vulnerability response.

## Execution tiers

- Tier 0 — native trusted: trusted system code with native privileges; strict signature and policy checks.
- Tier 1 — native isolated: native process with MMU protection and explicit capability handles; unsafe machine code still requires process isolation.
- Tier 2 — verified portable: validated WebAssembly module/component in sandbox, explicit WASI-like capabilities, bounded memory and execution fuel where practical.
- Tier 3 — freestanding/embedded: no MMU or limited memory; restricted APIs, static analysis, memory-safe subsets, MPU protection where available and a documented reduced threat model.

A signature proves who signed bytes and that they have not changed; it does not prove benign behavior. A sandbox limits authority; it does not eliminate denial of service or side channels. Hardware mitigations are defense in depth.

## Secure boot and updates

Define a chain of trust from firmware/bootloader to kernel and privileged modules. Support signed manifests, rollback protection where hardware permits, recovery images, staged updates, atomic activation and tested recovery. Never brick the system on failed update. Document key rotation and revocation.

## Validation

Every external parser gets fuzzing, resource limits and a clear ownership boundary. Privilege transitions, syscalls, IPC, executable loading, storage metadata and driver protocols receive adversarial tests. Use sanitizers/model checking on host-side components and test in QEMU and on real hardware.
