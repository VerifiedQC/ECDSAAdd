# Almond 629-qubit feasibility audit (2026-12-09)

This audit runs a build and small checks; it does **not** certify the candidate
point-adder or run its 2,971,799,442-row full benchmark. No challenge contract,
entry point, score, or acceptance policy is changed.

## Pinned evidence and estimated benefit

Candidate: [ecdsafail-challenge 3fde85575cd48d46347f3e5fec7beab8943a4513](https://github.com/Layr-Labs/ecdsafail-challenge/tree/3fde85575cd48d46347f3e5fec7beab8943a4513).
The shared candidate result reports 629 qubits and 1,101,099,175 average
Toffolis: product **692,591,381,075**. This audit does not reproduce that result.
The generator's `layer629p::stream_final` asserts 2,971,799,442 emitted rows;
rows and Toffolis are different counts.

[Lean PR 1100](https://github.com/Layr-Labs/ecdsafail-lean/pull/1100), merged on
2026-12-09, reports 1,518 qubits and a 2,025,238 Toffoli bound: product
**3,074,311,284**. Its full benchmark was not reproduced here. The reported
products differ by approximately 225.28x. At 629 qubits, a score improvement
would require a Toffoli bound below 3,074,311,284 / 629 (approximately 4.89
million), before any interface overhead. This supports studying low-space
techniques, not expecting a direct port to improve the product score.

These are not interchangeable metrics: Rust averages executed gates over
sampled shots, whereas the Lean contract requires uniform bounds over every
classical addend and counts static instructions. Further adaptation can change
both width and gates. There is no proved lower bound on every algorithm that
could be derived from this candidate.

## Executed checks

1. `cargo check --locked --all-targets` on the pinned candidate: **PASS** with
   upstream warnings, Rust 1.93.0. This checks compilation, not circuit correctness.
2. `FeedbackBoundary.lean`: **PASS** on Lean 4.28.0. Both theorems depend only on
   `propext`; independent `leanchecker` replay: **PASS** (exit 0).
3. `python3 audits/almond/check_tracker.py /path/to/pinned/candidate`: **2 PASS**.
   The script checks the SHA-256 of the original `layer629p.rs`, appends test
   code in a temporary directory, and compiles the actual Rust tracker. It
   does not translate or replace the tracker. Unused full-stream linkage is
   stubbed; invoking that path would panic. The script compiles and executes
   third-party Rust source; run it in a sandbox suitable for untrusted code.

The challenge `Semantics.lean` read from the public Lean repository has Git
blob `20046d31d63d6921fa01285f130dc6d344503d4c`, identical to the local source
used for the theorem. These checks do not require any new axioms, admissions,
native evaluation of Lean proofs, or raised Lean limits.

## What is a language limitation?

`AlmondAudit.basis_independent` proves that any
current `Program`, given equal initial basis states, has the same final basis
for **any two measurement records**, even when their phases differ. Only the
phase corrections depend on those records. This follows directly from the
four instruction cases in `Framework/Semantics.lean`.

`no_recordwise_translation` then proves that no such program can implement a
small feedback operation that writes a retained measurement bit into a data
wire, for every record. This is an expressivity witness, **not** a point-addition
algorithm or a proof that the Almond adder is inexpressible. An exact adder's
final answer can be independent of the record even when intermediate states
are not. Reorganizing that computation may remove the feedback, with a cost
that still needs analysis.

Rust allows retained classical measurement results, mutable classical bits,
conditional X/CX, and condition stacks. The candidate's row converter exposes
these operations. The current Lean `Program` has only immediate Z/CZ measurement
corrections. Therefore arbitrary **instruction-by-instruction**, recordwise
translation is impossible; whole-program translation or a richer semantics
would need a new proof. This audit does not establish which actual candidate
feedback sites are irreducible. Lean itself is not the limitation: the fixed
challenge language and specification are. The existing language still supports
exact reversible Boolean arithmetic and measurement-based uncomputation with
immediate Z/CZ corrections; the proved limitation concerns record-dependent
data operations, not the ability to express efficient arithmetic in general.

## What needs a proof rather than a different language?

The 629 pass tracks XOR expressions with 64-bit fingerprints and treats zero
fingerprints as evidence that a wire is free. `synthetic_linear_fingerprint_collision`
introduces 65 independent input wires, finds a nonempty linear dependence among
their 64-bit fingerprints by Gaussian elimination, and XORs those wires into
wire 100. The tracker calls wire 100 zero; a concrete input with only one of
the selected inputs set makes that wire one. This needs no birthday search.

This is a counterexample to **unrestricted reuse of the tracker as a sound
zero oracle**, not a counterexample to the candidate's actual gate stream or
to its point-addition function. A proof of this fixed stream could instead
reconstruct exact expressions or certify each reuse site individually.

The pass also treats classical guard 768 as true when `premise=true`.
`premature_premise_drops_guard` demonstrates why that precondition matters:
a guarded X followed by an unconditional X is not an identity when the guard
is false. The candidate may establish the precondition for its valid inputs;
this audit neither proves nor refutes that. The complete proof must establish
it where the pass uses it rather than accepting the switch as an assumption.

## Global allocation and modular proofs

The final pass consumes `closed_pieces` flattened into one stream and carries
its placement (`phys`), free-hole choice, symbolic wire states, and guard stack
across those pieces. Earlier `mod.rs::map_lanes` and `walkplan.rs::run` also map
logical wires to physical lanes; the walk maps `cfg.loan` into its workspace
and rebinds relay roles within blocks. Thus the final 629 allocation cannot be
justified by adding independently allocated whole-module widths.

This does **not** invalidate compositional proofs. Existing
`Framework/CleanWireRebind.lean` already proves sound boundary rebinding of
known-zero sites and preserves Toffoli/measurement counts. It can serve as a
building block, not a ready-made certificate for the candidate's partial
630-to-629 map. A port needs finer segment boundaries, a logical-to-physical
state relation, live-wire distinctness, exact zero facts at each reused site,
and restoration of the designated output layout. If a loan is dirty rather
than clean, its module contract must preserve its incoming value instead of
assuming zero. The source's alias checks alone do not prove these facts.

The challenge counts distinct physical wire IDs, including all 514 I/O wires.
Reusing a proven-clean physical ID is allowed; global packing is not forbidden
by the metric. A peak-live report is not automatically a static-wire certificate.

## Recommendation

Do not undertake a full 629 port for a Q×Toffoli score improvement based on
these numbers. For a low-width objective, first replace fingerprint-based
zero decisions with checked equalities on a small actual segment and prove
its placement invariant. Separately trace actual measurement-dependent
arithmetic to determine whether existing phase-correction semantics suffice
or whether a new, independently checked semantics is needed. Neither changing
the proof language nor relaxing the contract is authorized by this audit.

To reproduce the Lean leaf after building the repository's existing imports:

```sh
lake env lean -R audits/almond -o audits/almond/FeedbackBoundary.olean audits/almond/FeedbackBoundary.lean
```

Add the absolute `audits/almond` directory to the `LEAN_PATH` supplied by
`lake env`, then run `leanchecker --verbose FeedbackBoundary` for independent
kernel replay. The audit leaf is intentionally separate from the competition
entry and its certificates. It is not included in `scripts/verify.sh`; reproduce
its elaboration and kernel replay explicitly with the commands above.
