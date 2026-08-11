# AI-native architecture

```text
Human → AI assistant → proposed semantic patch → deterministic verifier
      → human approval → compiler
```

AI sits above the semantic core. The compiler has no LLM SDK, provider
requirement, autonomous execution, or multi-agent system. Claude, Codex,
OpenAI, Gemini, and other providers are optional future assistants, not system
dependencies. Deterministic verification should replace AI review whenever a
rule can be encoded.

The project borrows process principles—not topology—from disciplined agent
systems: concise relevant context, explicit responsibility, specification
first, small reviewable increments, verification gates, and rigor proportional
to risk. Future work may extract relevant semantic subgraphs and select AI
effort according to uncertainty; neither exists in the MVP.

