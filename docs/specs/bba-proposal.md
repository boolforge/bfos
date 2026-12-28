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

All offsets are absolute from file start. The v0 fixed header is exactly 68 bytes. All arithmetic must be checked before converting a file offset to an in-memory index. Implementations with 16/32-bit native pointers must still parse the 64-bit on-disk fields without truncation.

| Field | Offset | Width | Meaning |
|---|---:|---:|---|
| magic | 0 | 8 | ASCII BFOSBBA followed by NUL |
| major | 8 | 2 | Major format version; v0 proposal uses 0 |
| minor | 10 | 2 | Minor format version; v0 proposal uses 0 |
| header_size | 12 | 4 | Must be 68 for this v0 layout |
| flags | 16 | 4 | Must be zero in v0 |
| file_size | 20 | 8 | Exact file length in bytes |
| directory_offset | 28 | 8 | Absolute directory offset; 8-byte aligned |
| directory_count | 36 | 4 | Bounded number of directory entries |
| directory_entry_size | 40 | 4 | Must be 48 for this v0 layout |
| manifest_offset | 44 | 8 | Absolute MANF payload offset; zero when absent |
| manifest_size | 52 | 8 | MANF payload size; zero when absent |
| header_crc32c | 60 | 4 | CRC-32C over the complete 68-byte header with this field zeroed |
| reserved | 64 | 4 | Must be zero |

The CRC-32C parameters are: reflected Castagnoli polynomial 0x82F63B78, initial value 0xFFFFFFFF, final XOR 0xFFFFFFFF. The standard check value for ASCII 123456789 is 0xE3069283. CRC is for accidental-corruption detection only; it is not an authenticity or security check. Signature and digest verification remain separate.

For v0, header_size and directory_entry_size are exact, not minimums. Future incompatible structural changes require a new major version. Do not silently interpret extension bytes under v0. Any padding bytes between the header, directory, and payload chunks must be zero; nonzero unclaimed bytes are rejected to keep the encoding canonical.

## Proposed v0 directory entry (little-endian)

Each directory entry is exactly 48 bytes:

| Field | Offset within entry | Width | Meaning |
|---|---:|---:|---|
| type | 0 | 4 | Four-byte chunk type |
| flags | 4 | 4 | Bit 0 = CRITICAL; bits 1–31 must be zero |
| offset | 8 | 8 | Absolute payload offset |
| stored_size | 16 | 8 | Number of bytes stored in the file; nonzero |
| unpacked_size | 24 | 8 | Exact decoded size; equals stored_size when codec is NONE |
| alignment | 32 | 4 | Power-of-two alignment from 1 through 1 MiB |
| codec | 36 | 2 | 0 = NONE in v0; other values are unsupported until specified |
| reserved | 38 | 2 | Must be zero |
| digest_index | 40 | 4 | Index into the HASH table; 0xFFFFFFFF means no digest record |
| reserved2 | 44 | 4 | Must be zero |

The previous field-width shorthand was ambiguous; the explicit offsets above are normative for the proposed v0 layout. The entry is 48 bytes, not 44 bytes. An unknown chunk type with CRITICAL set makes the artifact unsupported; an unknown non-critical chunk may be skipped after its structural bounds and digest metadata have been validated. A known chunk may also be marked critical. No other entry flag semantics are defined in v0.

## v0 structural validation order

1. Require at least 68 input bytes before reading the fixed header.
2. Check magic, major/minor, exact header_size, zero header flags (v0 defines none), and zero reserved field.
3. Verify CRC-32C with bytes 60–63 treated as zero.
4. Require file_size to equal the supplied file length and reject values not representable by the implementation's checked indexing operations.
5. Require directory_entry_size == 48; bound directory_count by implementation policy before multiplication.
6. Compute directory byte length with checked multiplication and validate the complete directory range without overflow.
7. Require the directory offset and count to be both zero or both nonzero. When nonempty, require the directory to be 8-byte aligned, begin at or after byte 68, fit entirely within the file, and not overlap the header.
8. Validate each entry's flags (only CRITICAL may be set), codec, reserved fields, nonzero stored size, alignment, checked end offset, and file bounds. Every chunk must begin at or after the end of the directory; v0 places the complete directory before all payload chunks.
9. Require entries to be sorted by ascending offset; reject overlapping payload ranges and any payload intersecting the header or directory. Require all unclaimed padding gaps to contain only zero bytes.
10. If manifest offset/size are nonzero, require exactly one MANF entry whose offset and stored size match them. If both are zero, reject any MANF entry. Reject half-present (only one zero) manifest fields.
11. Validate HASH/SIGN cross-references only after the directory structure is safe to traverse.
12. Reject duplicate singleton chunks such as MANF, SIGN, and HASH unless a later version explicitly defines multiplicity.

This is a parsing order, not a substitute for resource limits. Apply a policy maximum to file size, directory count, manifest size, chunk count, and any decoded size before allocation.

## Initial chunk taxonomy

- MANF: canonical manifest; deterministic CBOR preferred, schema/version mandatory.
- NATV: target-specific executable payload naming object format and ABI.
- RELO: relocation metadata only when not already self-contained in payload format.
- PORT: portable validated module; initially reuse WebAssembly Core profile, not a new VM.
- DEPS: dependency identities and version constraints.
- CAPR: requested capabilities and limits.
- SIGN: detached signature envelope over canonical manifest and ordered chunk digests.
- HASH: digest algorithm IDs and chunk hashes. The v0 HASH payload schema and digest-index bounds remain unspecified; structural readers must not claim to verify chunk digests until that schema is defined.
- DBUG: optional debug/symbol data.
- SRCM: optional source/build provenance map.
- DATA: resources/assets.
- SBOM: dependency inventory and license metadata.

Unknown non-critical chunks may be skipped. Unknown critical chunks make the artifact unsupported. Compression is deferred from v0: only codec NONE is defined initially. Any future codec must define maximum decoded size, maximum expansion ratio, streaming behavior, and failure semantics before implementation.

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
