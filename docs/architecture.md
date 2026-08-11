# Architecture

Current dependency direction:

```text
JSON specification (temporary serialization)
            ↓ parse/validate [Cycle 1]
narel-core: typed semantic model → canonical IR → verifier
            ↓ verified IR
narel-web: Web Platform lowering/code generation [Cycle 2]
            ↑
narel-cli: command orchestration

private npm package → future platform binary → narel-cli
```

`narel-core` owns meaning and deterministic semantic diagnostics. It must not
depend on JSON syntax after parsing or on any output target. `narel-web` owns
HTML/CSS/JS lowering and depends inward on core. `narel-cli` is a thin user
interface. The private JavaScript package will eventually dispatch a native
binary but cannot define compiler behavior.

Cycle 0 creates these boundaries without inventing semantic primitives. The
specification-versus-IR boundary, source locations, styling model, state model,
and diagnostics representation are Cycle 1 decisions. Generated output must be
escaped, deterministic, runtime-free by default, and omit empty CSS/JS files.

