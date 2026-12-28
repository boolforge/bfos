# Memory and Virtualization Architecture

**Status:** Architectural proposal for review and prototyping. No kernel implementation or hardware support is implied.
**Scope:** Process address spaces, memory objects, paging, heterogeneous memory, NUMA, user-space paging, snapshots, device memory, and machine virtualization.
**Design lineage:** OS/2 virtual-memory and MVDM concepts, extended with modern capability security, NUMA, heterogeneous memory, and explicit real-time constraints.

## 1. Design goals

BFOS should make memory a first-class, inspectable resource rather than treating it as one undifferentiated pool of RAM.

The design must support:
- Tiny systems with static memory and no MMU.
- MPU-based embedded systems with region protection.
- MMU systems with isolated virtual address spaces.
- Large NUMA systems with multiple memory nodes and locality constraints.
- Systems with DRAM plus slower persistent or device-backed memory.
- Shared memory and zero-copy communication with explicit ownership.
- Multiple isolated virtual machines and compatibility environments.
- Checkpoint, restore, and migration where the platform can preserve the required state.
- Hard real-time profiles that can reject unpredictable memory operations.

The goal is not an unlimited or magically unified memory space. Each platform advertises concrete capabilities, limits, and guarantees.

## 2. Architectural separation

Do not collapse these distinct concepts:

1. **Virtual address:** an address interpreted inside one process or guest address space.
2. **Memory object:** a kernel-managed identity for a region of backing storage and its policy.
3. **Mapping:** a permissioned relationship between an address range and a memory object.
4. **Physical frame:** a unit of actual physical memory managed by a hardware-specific allocator.
5. **Memory tier:** a class of backing with defined properties such as latency, bandwidth, persistence, endurance, or device ownership.
6. **Capability:** authority to inspect, map, modify, delegate, pin, or destroy a memory object.
7. **Guest physical address:** an address in a VM's emulated or virtualized physical address space.
8. **Machine physical address:** a platform-specific address used by the host and hardware.

An object identifier is not a pointer. A virtual address is not a physical address. A guest physical address is not a host physical address. A 128-bit object ID, 128-bit integer, 128-bit vector, 128-bit capability, and 128-bit virtual address are separate design decisions.

## 3. Platform profiles

| Profile | Hardware | Memory model | Required behavior |
|---|---|---|---|
| M0 Static | 8/16-bit MCU, ROM, no MMU | Statically allocated regions | No paging, no dynamic virtual address spaces |
| M1 Protected | MPU or small MMU | Fixed regions and bounded heaps | Explicit region permissions, predictable allocation |
| M2 Virtual | General-purpose MMU | Per-process virtual address spaces | Demand mapping, COW, shared objects, page protection |
| M3 NUMA | Multi-socket or multi-node | Locality-aware memory nodes | Placement policies, accounting, optional migration |
| M4 Heterogeneous | DRAM plus persistent/device/accelerator memory | Tiered memory objects | Explicit placement and migration constraints |
| M5 Virtualized | Hardware virtualization support | Guest physical memory backed by host objects | Isolated VMs, virtual devices, snapshots where supported |
| M6 Research | CXL-like fabrics, remote memory, CHERI, unusual address models | Experimental object/backing types | Capability-gated, measured, no compatibility promise |

Profiles are additive only when the hardware and configuration provide the relevant capability. M0 must not inherit hidden paging or allocator dependencies from M2.

## 4. Memory object model

### 4.1 Object identity and authority

A memory object is a kernel-managed resource with:
- A stable opaque object identity.
- A size or bounded size range.
- An object type and backing policy.
- Owner and delegation metadata.
- Allowed operations and access-control policy.
- Residency and placement metadata where supported.
- Accounting and quota ownership.
- Optional integrity, encryption, persistence, and snapshot metadata.

Access is granted through capabilities. Capabilities may permit selected operations:
- Query metadata.
- Map read-only.
- Map read-write.
- Create a child/snapshot view.
- Resize within a declared limit.
- Pin or unpin pages.
- Delegate selected rights.
- Export to a VM or device service.
- Destroy the object.

A process must not gain access to an object merely by guessing an ID. Capability handles must be unforgeable in the process ABI and validated by the owning service. Revocation must prevent future operations and define what happens to existing mappings. For revocable writable mappings, revocation requires a coordinated unmap/protection transition; do not promise instantaneous revocation if the architecture cannot provide it.

### 4.2 Object types

Initial conceptual types:
- **Anonymous:** volatile private backing.
- **Shared:** explicitly shared between authorized processes.
- **File-backed:** backed by a versioned storage object.
- **Snapshot:** immutable or copy-on-write view of another object.
- **Persistent:** backed by storage with explicit durability/flush semantics.
- **Device:** memory owned by a device or accelerator, with device-specific mapping constraints.
- **Pinned:** backing whose residency is guaranteed for a bounded operation or lease.
- **Guest RAM:** backing exported to a VM's guest-physical address space.
- **Remote:** backing provided by a remote memory service; latency and failure are explicit.

Do not expose every type on every platform. A type is available only if a provider and policy implementation exist.

### 4.3 Mapping contract

A mapping specifies:
- Target address-space identity.
- Object and object offset.
- Length and alignment.
- Read/write/execute permissions.
- Sharing mode and copy-on-write behavior.
- Cacheability and device coherency attributes where relevant.
- Requested placement policy.
- Whether the mapping is fixed, relocatable, or address-independent.
- Lifetime and revocation behavior.

The kernel validates integer overflow, alignment, object bounds, permission escalation, overlapping mappings, and platform-specific restrictions. Writable and executable permissions must not be combined by default. W^X enforcement is mandatory for normal user mappings.

A memory object can be mapped at different virtual addresses in different processes. Programs must use explicit shared-memory protocols and offsets/handles, not assume identical virtual addresses.

## 5. Address spaces and paging

### 5.1 Address-space abstraction

On MMU systems, each process receives an address-space object with isolated mappings. On MPU systems, the implementation may expose a restricted region table. On M0, the process model may be absent or implemented as statically linked tasks with no virtual address-space promise.

The process ABI must expose address-width and pointer-width facts explicitly. It must not require every target to support a 64-bit pointer, much less a 128-bit pointer.

### 5.2 Page size and granularity

The architecture must not hard-code one universal page size. Each platform publishes supported base and large-page sizes, alignment rules, mapping granularity, and accounting units.

User APIs should express byte ranges and constraints; the VM subsystem rounds and validates against platform granularity. Metadata must report both requested and effective values. Huge pages are optional and must not silently break allocation or mapping semantics.

### 5.3 Demand paging

Demand paging is available only in profiles with suitable MMU and backing-store support. A page fault may be resolved by:
- Mapping an already resident page.
- Allocating a zero-filled page.
- Reading file-backed data.
- Copying a shared page on write.
- Asking an authorized pager to provide data.
- Reporting a terminal fault.

Every path needs bounded retry behavior, fault classification, and a failure policy. Kernel critical paths must not wait indefinitely for an untrusted pager.

### 5.4 Copy-on-write

COW is useful for process cloning, snapshots, and shared immutable data. The implementation must:
- Track backing-object identity and reference ownership.
- Break sharing on the first permitted write.
- Enforce quota before allocating the private copy.
- Preserve atomicity of mapping changes.
- Avoid exposing stale data across security domains.
- Handle concurrent writers and snapshot creation without torn state.

Deduplication across tenants is disabled by default unless side-channel and data-remanence risks are addressed.

## 6. Memory tiers and placement

### 6.1 Memory-node model

A memory node describes a backing domain with measured or platform-declared properties:
- Capacity and available capacity.
- Approximate read/write latency and bandwidth.
- Persistence and durability behavior.
- Endurance or write-cost information where applicable.
- CPU/device proximity and NUMA distance.
- Coherency and cache attributes.
- Encryption and isolation capabilities.
- Whether memory is pageable, pinnable, migratable, or directly addressable.

Examples include local DRAM, remote NUMA DRAM, persistent memory, accelerator memory, device-local memory, and remote memory services. These are not interchangeable. The OS must not promise DRAM-like latency or persistence without evidence.

### 6.2 Placement policies

Memory objects may request one of these policies:
- **Local:** prefer the node closest to the allocating CPU.
- **Preferred:** prefer a selected node, with documented fallback.
- **Bound:** allocate only from an allowed node set; fail if unavailable.
- **Interleaved:** distribute pages across a selected node set.
- **Weighted:** distribute according to configured weights.
- **Tiered:** place hot/cold data according to an explicit policy and measurable thresholds.
- **Device-local:** allocate from a named device memory provider.
- **Persistent:** require a backing with specified durability semantics.

Policy scope may be system default, process, mapping, or shared object. More-specific policy overrides less-specific policy, but hard quotas and administrator restrictions always win.

Placement is a request unless the API says it is a hard binding. APIs must distinguish preferred placement from guaranteed placement.

### 6.3 Migration and tiering

Page migration may improve locality or move cold data to a slower tier. It is not free: it consumes bandwidth, can stall access, may require pinning checks, and can interfere with real-time work.

The migration engine must:
- Be policy-controlled and observable.
- Respect pinned pages, DMA mappings, device ownership, and object constraints.
- Track migration failures and partial completion.
- Avoid endless ping-pong between tiers.
- Apply hysteresis and rate limits.
- Account for migration bandwidth and CPU time.
- Support disabling migration per process, object, VM, or real-time domain.

Transparent tiering is an optimization, not a correctness requirement. Applications that need predictable placement can request explicit placement and disable migration.

## 7. User-space pagers and external backing

User-space pagers can support custom backing stores, remote memory, compression, deduplication, and VM migration. They also create liveness and security risks.

The interface must use a capability to a specific memory object and a bounded fault-request queue. It must provide:
- Pager identity and permitted object set.
- Maximum outstanding faults and memory quota.
- Fault address/object offset and access type.
- Deadline or timeout policy.
- Supply, zero-fill, fail, or poison response.
- Cancellation and process-exit handling.
- Pager crash and restart semantics.
- Recursion prevention and deadlock rules.
- Audit and resource accounting.

A pager must not receive arbitrary kernel pointers or unrestricted access to the faulting process. The kernel retains authority over page-table changes and validates every supplied page.

If the pager is unavailable or exceeds its deadline, the configured policy applies: fail the fault, terminate the dependent process, or use a defined fallback backing. Do not deadlock the kernel waiting for a pager.

## 8. Persistence, snapshots, and checkpointing

### 8.1 Distinguish snapshots

A memory snapshot is not automatically a process checkpoint, VM snapshot, or durable backup.

- **Object snapshot:** stable view of a memory object's contents and metadata.
- **Address-space snapshot:** mapping graph plus referenced object versions.
- **Process checkpoint:** address space, registers, thread state, signal/exception state, handles, and service interaction state.
- **VM checkpoint:** guest RAM, virtual CPU state, virtual devices, virtual timers, and virtual machine configuration.
- **Durable image:** checkpoint data plus integrity metadata and storage durability confirmation.

A checkpoint is restorable only when every required state component has a defined serialization/version contract. Open sockets, DMA operations, external device state, timers, shared memory, and in-flight IPC may prevent a consistent checkpoint unless quiesced or virtualized.

### 8.2 Snapshot consistency

The initial design should support COW object snapshots and quiesced VM snapshots before attempting transparent live process migration.

Snapshot workflow:
1. Authorize the snapshot capability and reserve metadata/storage quota.
2. Quiesce or coordinate writers according to the requested consistency level.
3. Establish COW or immutable backing references.
4. Capture mapping/object metadata and required execution state.
5. Hash and persist data and metadata.
6. Mark the snapshot committed only after the backing provider confirms the required durability.
7. Resume execution and expose the snapshot handle.

Crash recovery must distinguish incomplete snapshots from committed snapshots. Restore must validate versions, signatures/integrity, object references, device compatibility, and resource limits before executing restored state.

### 8.3 Live migration

Live migration is a later M5/M6 feature, not a baseline guarantee. It requires compatible CPU state, memory layout, virtual device models, interrupt/timer semantics, and destination capacity.

Pre-copy can transfer most pages while the guest runs, then quiesce briefly to transfer the remaining dirty state. Post-copy can reduce pre-copy time but introduces a dependency on the source or remote page provider while the destination is running. A source failure during post-copy can lose the VM unless redundancy exists.

The migration protocol must be authenticated, encrypted where appropriate, resumable or explicitly abortable, versioned, and protected against replay and resource-exhaustion attacks.

## 9. DMA, accelerators, and device memory

Device access must be mediated by a driver/device service with explicit capabilities. A process must not pin arbitrary pages or program a device directly unless a profile grants that authority.

The design must account for:
- IOMMU availability and device isolation.
- DMA address width and segment constraints.
- Device/CPU cache coherency.
- Pinning quotas and lease duration.
- Bounce buffers on constrained platforms.
- Device reset and revocation behavior.
- Peer-to-peer DMA constraints.
- Accelerator memory ownership and mapping lifetime.

Pinned memory is a scarce resource and must be charged to a process/VM budget. Long-term pinning is denied by default. Devices must never be able to DMA outside the authorized IOVA ranges.

## 10. Virtual machines and OS/2-inspired compatibility

### 10.1 VM composition

A VM is a capability-owned object graph:
- Virtual CPU set and execution model.
- Guest physical memory object(s).
- Virtual device set.
- Virtual interrupt controller and timer model.
- Boot media and firmware.
- Resource budgets and policy.
- Snapshot and migration state where supported.

The VMM owns guest-physical-to-host-backing mappings. Guest code cannot choose arbitrary host physical frames. Device emulation and paravirtual interfaces are isolated services where feasible.

### 10.2 Multiple Virtual DOS Machines

OS/2's MVDM model is a key historical reference: multiple isolated DOS environments, virtual CPU/device state, and guest-visible compatibility behavior backed by host-managed memory.

BFOS should generalize this as a versioned compatibility VM:
- Independent guest memory and device state per instance.
- Explicit CPU and device compatibility profile.
- Virtualized timer, interrupt, keyboard, video, storage, and serial interfaces as required.
- Guest memory backed by ordinary memory objects.
- Configurable EMS/XMS-style services within the guest profile.
- Snapshot/restore at the VM level after device-state contracts exist.
- No direct guest access to host devices by default.

Compatibility quirks belong in named profiles, not scattered host-kernel conditionals. A guest OS image must be treated as untrusted executable content and constrained by VM resource/capability policy.

### 10.3 Nested virtualization

Nested virtualization is optional and hardware-dependent. It requires explicit policy for nested VMX/SVM or equivalent controls, virtualized interrupt behavior, second-level translation, resource accounting, and device isolation. It is not a requirement for the first general-purpose kernel.

## 11. Real-time and deterministic memory profile

Hard real-time execution requires stronger constraints than general-purpose memory management.

A hard RT domain must be able to require:
- Preallocated, bounded memory regions.
- No demand paging or page migration during critical execution.
- No compression, swap, or background tiering in the critical domain.
- Bounded allocation or no allocation after initialization.
- Bounded lock and fault paths.
- Pre-pinned DMA buffers with explicit leases.
- Fixed placement or a verified local-memory policy.
- Admission control based on worst-case memory and bandwidth budgets.

If a task faults on an unavailable page in a hard RT domain, the configured deterministic fault action runs; the scheduler must not silently block on storage or a user-space pager.

## 12. Failure model and resource accounting

Memory operations can fail because of capacity, quota, fragmentation, unsupported alignment, placement constraints, pager failure, device loss, migration failure, or backing-store errors.

APIs must distinguish:
- Invalid request.
- Unsupported platform feature.
- Permission denied.
- Quota exceeded.
- No suitable memory node.
- Out of memory.
- Pager timeout or failure.
- Device lost.
- Migration incomplete.
- Persistence not confirmed.

Track separately:
- Virtual address space reserved.
- Physical memory committed.
- Resident pages by tier/node.
- Shared and COW backing.
- Pinned/DMA memory.
- Device memory.
- Snapshot and backing-store bytes.
- Pager cache and migration buffers.

Overcommit is a policy choice, not a default promise. It must be disabled or tightly bounded for RT and high-assurance profiles. Global memory pressure must not let one tenant consume the recovery reserve needed by the kernel or supervisor.

## 13. Security invariants

1. No mapping without a valid object capability and permission check.
2. No writable-executable user mapping by default.
3. No user-controlled physical address mapping.
4. No unbounded pinning or DMA.
5. No cross-tenant deduplication without an explicit side-channel analysis and policy.
6. No pager may mutate page tables directly.
7. No stale capability may regain authority after revocation.
8. No snapshot may restore unverified executable or device state.
9. No guest may access host physical memory outside VMM-owned mappings.
10. No real-time guarantee may depend on an unbounded page fault, migration, compression, or storage operation.

## 14. Implementation sequence and acceptance gates

**Stage 0 — contracts**
- Define object, mapping, capability, address-space, page, node, tier, and guest-memory terminology.
- Specify M0–M5 feature matrices and error semantics.
- Decide which APIs are kernel primitives and which belong to user-space memory services.

**Stage 1 — small systems**
- Implement static/region allocator and MPU abstraction for one M0/M1 target or emulator.
- Verify bounds, permissions, allocation determinism, and no-MMU behavior.
- Demonstrate a minimal RT workload with bounded memory.

**Stage 2 — MMU foundation**
- Implement address-space creation, map/unmap/protect, anonymous objects, shared objects, and COW.
- Test permission isolation, overflow, alignment, concurrent mappings, and resource quotas.
- Fuzz object and mapping APIs.

**Stage 3 — placement**
- Add NUMA topology discovery, per-object/process placement, accounting, and explicit migration.
- Measure local/remote latency and bandwidth; publish placement and migration overhead.
- Add migration only after correctness and pinning tests.

**Stage 4 — external backing**
- Add a bounded user-space pager interface.
- Test pager crash, timeout, cancellation, recursive faults, malicious responses, and process teardown.
- Add remote backing only after local pager safety is proven.

**Stage 5 — VM foundation**
- Implement guest physical memory objects and one virtual device model.
- Run multiple independent guest instances and test isolation.
- Add MVDM-style compatibility profiles only with a documented guest compatibility target.

**Stage 6 — snapshots and migration**
- Start with immutable/COW object snapshots.
- Add quiesced VM snapshots with versioned virtual-device state.
- Consider live migration only after a complete consistency, failure, and security model exists.

**Stage 7 — advanced memory**
- Evaluate persistent/device/remote memory providers, compression, tiering, and nested virtualization independently.
- Publish measured capacity, latency, throughput, CPU cost, failure behavior, and hardware prerequisites for every feature.

No stage is complete because an API exists. Completion requires implementation, tests, target evidence, and published limitations.

## 15. References

- IBM OS/2 2.0 MVDM technical reference: https://bitsavers.org/pdf/ibm/pc/os2/OS2_2.x/redbooks/GG24-3731-00_OS2_V2.0_Vol_2_DOS_and_Windows_Environment_199204.pdf
- OS/2 virtual DOS machine manager reference: https://www.os2.kr/komh/os2books/gg243731/096_L2_VirtualDOSMachineMan.html
- OS/2 memory management guide: https://www.edm2.com/index.php/CPGuide_-_Memory_Management
- Linux NUMA memory policy: https://docs.kernel.org/admin-guide/mm/numa_memory_policy.html
- Linux physical memory and NUMA nodes: https://www.kernel.org/doc/html/next/mm/physical_memory.html
- Linux page migration: https://kernel.org/doc/html/v5.18/vm/page_migration.html
- Linux user-space fault handling and QEMU/KVM post-copy migration: https://docs.kernel.org/admin-guide/mm/userfaultfd.html
- Linux memory pressure and overcommit controls: https://docs.kernel.org/admin-guide/sysctl/vm.html

These references demonstrate specific mechanisms and implementation experience. They do not prove that BFOS can support all such features on every architecture. Platform support and performance must be established independently.
