# Upstream implementation audit and language feedback

Research snapshot: 2026-12-28. Sources are public repositories and issue tracker, not private communication.

## Original OS implementation surface

Bits Runner is a real vertical slice:
- Boot path: FAT12/16 boot sector, BIOS service stage and kernel loading.
- Kernel: x86 protected-mode paging, per-process address spaces, interrupt handling, timer, scheduling and user mode.
- Storage: FAT12/16.
- Input: PS/2 keyboard and mouse.
- Graphics: VGA, VESA and VMware SVGA II.
- Audio: PC speaker and AC'97.
- Userland: shell, player, fire and graphics demo applications, syscall libraries and allocator code.
- Build: NASM and BRC produce floppy/hard-disk images; QEMU recipes and real-hardware boot are documented.

Upstream lists FAT32, accelerated graphics, Sound Blaster, networking, USB, CD, loadable drivers and ELF as planned; 64-bit support is uncertain.

## BRC compiler architecture

The compiler is a C++/LLVM project. Its docs expose language reference, casts, target triples, relocation/code models, optimization levels, inline assembly constraints and compiler verbosity. Examples show object-file generation and external linking. The build docs name CMake, Clang and LLVM 20.

Strengths:
- Compiler designed alongside the OS.
- Explicit widths, casts, raw assembly constraints and modules expose low-level costs.
- Small feature set and no mandatory large runtime.
- Public design notes and issue tracker.

High-value engineering issues visible in the tracker:
- #191 reports pointer alignment using align 8 despite i686 pointer alignment being 4.
- #190 discusses aggregate argument/return ABI handling (byval/sret and stack layout).
- #172 reports optimizer/pointer behavior causing incorrect output or zeroed globals.
- #149 reports an inline-assembly constraint that can crash the compiler rather than being rejected.
- #175 notes invalid cast chains that should be rejected during analysis.
- #171 requests defined error handling, null values and Result-like values.
- #237 asks for explicit allocator selection (heap/stack/arena).
- #188, #187 and #186 identify lifetime markers, unnecessary argument allocas and parasitic address temporaries as optimization opportunities.
- #224 records a change to integer arithmetic semantics, including promotion and overflow behavior.
- #145 reports slow builds, large executables and crashes from large arrays.

These reports do not prove that the current default branch still contains each defect. They are regression-test targets. BFOS must specify ABI layout per target, validate assembly constraints before codegen, define overflow semantics and separate optimizer correctness from performance claims.

## Community feedback outside YouTube

A public Reddit discussion about BRC was indexed at:
https://www.reddit.com/r/ProgrammingLanguages/comments/1pd6jyw/ive_created_bits_runner_code_a_modern_take_on_c/

The indexed excerpt includes a language-design debate. The author says @ lets users add keywords without breaking parsers. A commenter questions whether rep instead of for and ret instead of return improve clarity or merely obscure familiar meaning.

This is a small sample, not community consensus. It suggests separating extensibility from keyword novelty: stable grammar, contextual identifiers/annotations, formatter and language-server support, and nonstandard keywords only when they provide measurable benefit.

## BFOS requirements derived from the audit

1. Specify target ABI tables and generate layout tests for every supported target; never hard-code host pointer alignment.
2. Reject invalid inline assembly constraints and illegal casts before LLVM code generation.
3. Define overflow, integer promotion, shift, division-by-zero and float conversion semantics precisely.
4. Provide Result/error types and explicit allocator interfaces; allow stack, arena, pool and heap policies where safe.
5. Track lifetimes and escape analysis so stack coloring and scalar replacement preserve semantics.
6. Build optimization differential tests: O0/O1/O2/O3 must preserve semantics; compare reference semantics against generated binaries.
7. Bound compiler resource use for huge arrays, nested types and hostile input.
8. Keep familiar syntax unless an alternative has demonstrable benefit; extensibility must not make parsing ambiguous.
9. Treat inline assembly as unsafe with declared inputs, outputs, clobbers, memory effects and target constraints.
10. Turn each upstream issue into a BFOS test or explicit non-goal, not a claim that the original project is defective today.
