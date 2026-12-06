# 0007 Share the VM character-class table during compilation

- Status: accepted
- Date: 2026-12-06

## Context

The VM resolves every `CharClass` and `CharClassNeg` operand against the compiled program's class table. The previous nested compiler assigned IDs in a separate table and rewrote its bytecode after merging. That walk stopped at an alternation scope marker and could leave later operands pointing at unrelated entries. The recursive brace patterns reported by LinkedSpec exposed the mismatch. [Repair and verification](../tasks/RECURSION-CLASS-PREFIX.md)

## Decision

Pass the existing table into each nested compilation. Deduplicate entries as they are registered, so main instructions, subroutines, assertions, and quantified bodies emit indices into the same table. At the public compilation boundary, reject more than 256 distinct classes because class operands are one byte wide.

## Consequences

New nested opcodes and changes to their operand layout can leave class operands alone. Class IDs remain stable as code generation appends new entries. The public API returns a compile error before it can expose a program with a truncated class ID. Exercise both recursive public examples and the class-count boundary with `cargo test -p rgx-core --test api_smoke_test`.
