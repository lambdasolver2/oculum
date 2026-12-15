# OCULUM documentation index

Docs were written **before** the first implementation (2026-12-15) and are updated alongside it.
On 2026-12-15 the implementation was **rewritten fully in Rust with Rune + WebGPU + wasm**, after
an initial Effect-TS + Three.js build was reviewed and then removed at the user's request; the case
content, field engine, calibration and clinical framing carried over. The current implementation is
all Rust under `crates/*` and `apps/web` (no TypeScript source). Sections 04–06 were added after a
review found the docs set lacked dedicated reviewer, benchmark and journal documents.

## 01 — Research (done first; still the clinical/design basis)

| Doc | Contents |
|---|---|
| [00-autoresearch.md](01-research/00-autoresearch.md) | Prior art research: eye atlases, procedural eye shaders, visual-field simulators, perimetry, path tracing, Effect/Three reference stack. |
| [01-ocular-anatomy-and-optics.md](01-research/01-ocular-anatomy-and-optics.md) | Dimensions, layers, chambers, vasculature, extraocular muscles, visual pathway, optics, field geometry. |
| [02-case-analysis.md](01-research/02-case-analysis.md) | Timeline, findings, exposures, COVID, VZV meningitis, Oct 2026 event, hypothesis matrix, red flags, open questions. |
| [03-visual-field-and-simulation.md](01-research/03-visual-field-and-simulation.md) | Field coordinates, normal limits, blind spot, retinal inversion, defect vocabulary, binocular summation, simulation limits. |

## 02 — Specification

| Doc | Contents |
|---|---|
| [00-requirements.md](02-spec/00-requirements.md) | Functional and non-functional requirements, acceptance criteria (written before the first implementation). |
| [01-anatomy-model.md](02-spec/01-anatomy-model.md) | Anatomy catalog, dimensions and interactions. |
| [02-pathology-scenarios.md](02-spec/02-pathology-scenarios.md) | Scenario catalog, evidence tiers, field programs, UI copy. |
| [03-visual-field-engine.md](02-spec/03-visual-field-engine.md) | Sampling, defect primitives, dynamics, metrics, scene compositing. |
| [04-rendering.md](02-spec/04-rendering.md) | Rendering design; updated with the current Rune/WGSL SDF pipeline and an honest note on the heavier "ray-traced" mode. |
| [05-architecture.md](02-spec/05-architecture.md) | **Current architecture**: Rust workspace, Rune views, WGSL shaders, wasm pipeline, Ajika dev cache. |
| [06-ui-ux.md](02-spec/06-ui-ux.md) | Layout, modes, guided tour, visual language, accessibility, responsive design. |
| [07-testing-verification.md](02-spec/07-testing-verification.md) | **Current verification record**: tests, commands, browser matrix, gaps. |

## 03 — Plan

| Doc | Contents |
|---|---|
| [00-roadmap.md](03-plan/00-roadmap.md) | Phases and checklists, plus the Rust/Rune rewrite phase. |
| [01-decisions.md](03-plan/01-decisions.md) | ADRs, including ADR-013…017 for the Rust/Rune/Ajika pivot. |
| [02-limitations.md](03-plan/02-limitations.md) | Medical, scientific, rendering and current Rust/Rune limitations; safety text. |

## 04 — Review

| Doc | Contents |
|---|---|
| [00-reviewer-report.md](04-review/00-reviewer-report.md) | Independent reviewer report on the Rust/Rune rewrite (read-only review, reproduced with scope, method, P0/P1/P2 findings and what is solid), plus the disposition of the earlier TypeScript review findings. |

## 05 — Benchmarks

| Doc | Contents |
|---|---|
| [00-benchmarks.md](05-benchmarks/00-benchmarks.md) | Machine budget, native domain micro-benchmarks, calibration values, Ajika incremental-cache timings, dev vs release wasm sizes, browser boot/interaction checks, and what was **not** measured (and why). |

## 06 — Journal

| Doc | Contents |
|---|---|
| [2026-12-15.md](06-journal/2026-12-15.md) | Chronological build log: docs-first TS/Three implementation → independent review → Rust/Rune rewrite, toolchain and dependency fixes, shader/UI bugs, Ajika integration, verification and release build. |

- [Anatomy reference images & licenses](01-research/refs/README.md) — documentation-only public references used for the 3D eye realism pass.
