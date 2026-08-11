# Constitution

These principles constrain implementation unless superseded through an ADR.

## Canonical intent

The versioned specification and typed semantic model are the source of truth.
Generated source is disposable and reproducible. Serialization is an input
format, not the semantic core.

## Web Platform first

Canonical output is semantic HTML, native browser capabilities, CSS when
needed, and standard JavaScript only when behavior cannot reasonably be
declarative. Prefer forms, validation, links, `details`/`summary`, `dialog`,
`popover`, semantic inputs, CSS layout, responsive CSS, and accessibility
semantics. Native-capable fixtures must generate exactly zero JavaScript.

## Semantic core

Framework concepts—hooks, JSX, services, stores, lifecycle APIs, or component
conventions—do not enter the core. Candidate vocabulary includes View, State,
Event, Transition, Effect, Constraint, Invariant, Resource, Action, and
Navigation, but only demonstrated semantic value justifies a primitive.

> No abstraction without semantic value.

## Deterministic system

Narel is AI-native, not AI-dependent. Verification, build, and inspection work
without an LLM. Deterministic checks replace probabilistic judgment wherever
possible. Compilation never requires an LLM SDK, generated code avoids runtime
dependencies by default, and identical inputs/compiler versions should produce
byte-identical output where practical.

## Trust and cost

The MVP is supervised: AI may propose a semantic change, deterministic tools
validate it, a human reviews and approves it, then the compiler runs. There is
no autonomous or multi-agent system in the MVP. Future AI cost should scale
with uncertainty and risk—semantic scope, ambiguity, invariants, security,
dependency radius, novelty, and architectural impact—not output size. That
scoring model is not part of the MVP.

## Security and discipline

Text is escaped; raw HTML is unavailable by default; generated code uses no
`eval`, dynamic execution, or inline event handlers. Prefer separate behavior
files and no runtime dependencies. Tests and diagnostics are product surfaces.
Do not introduce a DSL, plugin framework, graph subsystem, event bus, async
architecture, framework exporter, or runtime without evidence and an ADR.

