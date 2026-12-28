# BFOS Binary Artifact (BBA): initial proposal

Status: exploratory RFC, not a stable ABI or production format. Validate against real compiler, OS, firmware, embedded and cross-project use cases before freezing.

## Scope

BBA is a common container and contract for distributing executables, relocatable objects, libraries, drivers, firmware payloads, portable verified modules, debug data, resources and package metadata.

BBA is not a universal CPU instruction set, universal ABI, or replacement for ELF/PE/Mach-O. Native machine code remains architecture/ABI-specific. Portability comes from explicit target slices and an optional validated portable-module profile.

## Layers

1. Container: versioned header, bounded directory, typed chunks and optional index.
2. Payload: ELF/COFF/Mach-O, raw firmware, BFOS-native image, WebAssembly, or a future specified portable IR. Never infer payload semantics from filename.
3. Execution contract: target triple, architecture, endianness, pointer width, ABI, calling convention, CPU features, memory model, entry-point kind and required services.
4. Trust metadata: content hashes, signer identity, signature algorithm/key ID, provenance, build recipe digest and policy. Integrity is not authenticity; authenticity is not safety.
5. Authority: explicit resource requests; no ambient filesystem/network/device authority.
6. Debug/source metadata: optional, independently addressable and privacy-aware.

## Proposed v0 fixed header (little-endian)

All offsets are absolute from file start. Fixed-width fields, bounded counts and checked arithmetic are mandatory.

| Field | Width | Meaning |
|---|---:|---|
| magic | 8 | ASCII BFOSBBA followed by NUL |
| major/minor | 2 + 2 | format version |
| header_size | 4 | minimum fixed header size |
| flags | 4 | defined bits only |
| file_size | 8 | exact byte length |
| directory_offset | 8 | chunk directory offset |
| directory_count | 4 | bounded number of entries |
| directory_entry_size | 4 | exact versioned entry size |
| manifest_offset/size | 8 + 8 | optional manifest range |
| header_crc32c | 4 | corruption check, not security |
| reserved | 4 | must be zero |

Each directory entry: type (4), flags (4), offset (8), stored_size (8), unpacked_size (8), alignment (4), codec (2), reserved (2), digest_index (4), reserved (4). Directory entries are sorted by offset for streaming and overlap detection. Use 64-bit file offsets, while 16/32-bit implementations support bounded files without requiring a 64-bit address space.

## Initial chunk taxonomy

- MANF: canonical manifest; deterministic CBOR preferred, schema/version mandatory.
- NATIVE: target-specific executable payload naming object format and ABI.
- RELOC: relocation metadata only when not already self-contained in payload format.
- PORT: portable validated module; initially reuse WebAssembly core/component profile, not a new VM.
- DEPS: dependency identities and version constraints.
- CAPR: requested capabilities and limits.
- SIGN: detached signature envelope over canonical manifest and ordered chunk digests.
- HASH: digest algorithm IDs and chunk hashes.
- DBG: optional debug/symbol data.
- SRCM: optional source/build provenance map.
- DATA: resources/assets.
- SBOM: dependency inventory and license metadata.

Unknown non-critical chunks may be skipped. Unknown critical chunks make the artifact unsupported. Compression is per chunk, optional and bounded; enforce decompressed-size and ratio limits before allocation.

## Manifest requirements

Record artifact UUID/version/kind; target slices; ISA/subarchitecture/endianness/pointer width/ABI/calling convention/CPU minimums; entry-point type and symbol/offset; memory requirements; imports/exports with stable interface IDs and version ranges; dependencies; capability requests; minimum loader/runtime; reproducible-build metadata and source revision; signature policy and signer identity.

No arbitrary post-load constructor by default. Initialization order and relocation semantics must be explicit and deterministic.

## Security requirements

- Parse hostile bytes with checked arithmetic; validate all ranges before reading or mapping.
- Bound file size, chunk count, nesting, decompressed bytes, symbols, relocations, imports and validation time/fuel.
- Verify signatures before privileged installation/execution policy. Bind signatures to canonical manifest bytes, chunk type/length/digest and target identity; reject ambiguous encodings and downgrade.
- Separate parser, verifier, policy engine and loader. Loader consumes verified immutable structures, not attacker-controlled raw offsets.
- W^X, NX where available, relocation hardening and ASLR where supported.
- Enforce capabilities at runtime, not merely in descriptive metadata.
- Revocation/deny lists for compromised keys and artifact digests.
- No self-modifying code or unsigned privileged driver by default.
- Fuzz parser/loader boundaries and run differential parsers across 32/64-bit hosts.

## Performance profiles

Small profile: fixed header, bounded directory, streaming validation, zero-copy slices after validation, caller-supplied workspace, no mandatory compression, lazy debug/resources, no hidden background service. A small build may delegate signature verification to a trusted install stage, but must never silently treat unsigned artifacts as trusted.

Large profile: parallel chunk hashing/signature verification, caching and prefetching. Both profiles share byte-for-byte semantics and conformance tests.

## Evolution

Major versions may break structural compatibility; minor versions add optional fields/chunks only. Mandatory semantics never change in place. Unknown optional chunks are skippable; unknown critical features fail closed. Stable registries, canonical encoding, test vectors and conformance suite precede v1. Keep explicit adapters for ELF/PE/Mach-O and preserve their ABI semantics.

## Open questions

Choose canonical CBOR versus custom TLV based on measured implementation complexity; select signature algorithms and trust store model; decide single versus multi-target bundles; choose portable profile; define driver contract without pretending kernel ABIs are universal; prioritize x86-64 UEFI, i686 compatibility, AArch64 and RISC-V; specify package update/rollback/revocation.

## Conformance corpus

Golden valid files; truncated header/directory; integer overflow; overlapping chunks; alignment faults; duplicate IDs; invalid UTF-8/noncanonical manifest; unknown critical feature; decompression bomb; digest/signature mismatch; key downgrade; unsupported CPU features; invalid entry point; relocation overflow; import mismatch; path traversal; resource exhaustion; malicious nesting; fuzz regressions; deterministic rebuild tests.
