# Architecture

Current dependency direction:

```text
JSON specification (temporary serialization)
            ↓ span-preserving parse into private raw values
            ↓ schema/semantic analysis and normalization
narel-core: SemanticDocument (current canonical IR) + diagnostics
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

Cycle 1 admits only Document, Heading, and Text semantics demonstrated by the
static fixture. JSON-facing spanned values and raw fields remain private to the
parsing module. `SemanticDocument` is the canonical IR until lowering evidence
demonstrates a separate representation has value. Diagnostics expose stable
codes, severity, messages, optional byte/line/column spans, and optional help.
Styling, state, effects, and generated-source mapping remain unresolved.
Generated output must be
escaped, deterministic, runtime-free by default, and omit empty CSS/JS files.
