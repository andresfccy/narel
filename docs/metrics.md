# Metrics

Metrics test claims; they do not decorate them.

## Correctness

Record verifier errors caught, behavior tests passed, invariant coverage,
mutation score when available, accessibility violations, and deterministic
build failures.

## Compiler and output

Per run, record cold/warm compilation time, peak memory where practical, input
size, and output size. Per fixture, record HTML/CSS/JS bytes, runtime dependency
count, framework/runtime bytes, and generated file count. Native-capable
fixtures target exactly 0 JavaScript bytes.

## Semantic efficiency

Record specification, equivalent hand-written baseline, and generated output
bytes. Informational metric:

```text
deterministic amplification = generated implementation bytes / specification bytes
```

High amplification is useful only when intent remains clear and correct.

## Token methodology (future)

Use declared, provider-neutral tokenizers and retain raw artifacts:

```text
context reduction ratio = tokens(full implementation context) / tokens(relevant semantic context)
agent output reduction = tokens(source-code change) / tokens(semantic patch)
semantic density ≈ verified semantic information / agent tokens
```

Semantic density is not yet operationally defined. Compare equivalent tasks,
models, prompts, budgets, and acceptance criteria; report variance, retries,
failures, wall time, and final correctness, not just favorable medians.

## Hypotheses

- **H1:** relevant semantic context reduces input tokens by at least 30% versus
  equivalent conventional frontend context.
- **H2:** compiler delegation substantially reduces agent output tokens.
- **H3:** explicit semantics and deterministic verification reduce repair loops.
- **H4:** applications without runtime-JS needs remain truly zero-JS.
- **H5:** appropriate native output is materially smaller than framework output.

All are unvalidated. Benchmark design must be capable of disproving them.

