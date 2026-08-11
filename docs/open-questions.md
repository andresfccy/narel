# Open questions

Status values are Open, Investigating, Decided, or Deferred. Decision deadlines
are cycle gates, not calendar promises.

## P0 — shapes or blocks MVP

| ID | Status | Question | Why it matters | Deadline | Related |
|---|---|---|---|---|---|
| Q-001 | Open | Which of View, State, Event, Transition, Constraint, Invariant, Action are minimum primitives? | Prevents speculative core vocabulary. | Cycle 1 schema | EXP-0001 |
| Q-002 | Open | Is the typed semantic model initially the canonical IR, or is a separate IR required? | Defines normalization and crate boundaries. | Cycle 1 types | ADR-0003 |
| Q-003 | Open | No styling, tokens, or a small declarative style model for MVP? | Arbitrary CSS can undermine semantic intent. | Before Cycle 2 | EXP-0001 |
| Q-004 | Open | What is the minimal local state/transition/effect model? | Enables one stateful fixture without a runtime framework. | Cycle 2 design | EXP-0001 |
| Q-005 | Open | What observable behavior constitutes semantic equivalence? | Future exporter conformance depends on it. | Cycle 3 | EXP-0001 |
| Q-006 | Open | Is raw HTML entirely forbidden in MVP, and what evidence could justify an escape hatch? | Shapes safety and expressiveness. | Cycle 1 schema | Constitution |
| Q-007 | Open | Which source-location data survives parsing/normalization? | Diagnostics and future source maps need it. | Cycle 1 parser | Testing strategy |
| Q-008 | Open | Which npm bridge best supports Node, pnpm, and Bun? | Determines packaging and release complexity. | Cycle 4 | ADR-0009 |

## P1 — needed before serious adoption

| ID | Status | Question | Why it matters | Deadline | Related |
|---|---|---|---|---|---|
| Q-101 | Open | How are dependency graphs and relevant subgraphs represented/extracted? | Enables focused verification and agent context. | Post-MVP planning | AI-native |
| Q-102 | Open | What is a reviewable semantic diff/patch format? | Human approval needs stable meaning. | Before AI experiment | EXP-0002 |
| Q-103 | Open | How do DOM/JS source maps refer back to semantic nodes? | Supports debugging. | Before adoption | Q-007 |
| Q-104 | Open | What driver API and conformance suite govern framework exporters? | Prevents target drift. | Before first exporter | Q-005 |
| Q-105 | Open | How are external libraries, networks/resources, caching, concurrency, optimistic updates, and offline data modeled? | Defines safe expansion beyond local MVP behavior. | Post-MVP | Future ADRs |
| Q-106 | Open | What security-policy and accessibility constraint systems are needed? | Safe defaults must scale. | Before adoption | Constitution |
| Q-107 | Open | How are internationalization and design systems represented? | Common application requirements. | Before adoption | Q-003 |
| Q-108 | Open | How are specification migrations and semantic IR versions managed? | Preserves compatibility. | Before 0.1 | ADR-0003 |
| Q-109 | Open | Which open-source license, package namespace, and GitHub/npm release strategy apply? | Publication cannot proceed responsibly without them. | Before meaningful public release | ADR-0009 |
| Q-110 | Open | Which token methodology/tokenizers remain provider-neutral? | Credible claims need reproducibility. | Cycle 5 | EXP-0002 |

## P2 — future capability

| ID | Status | Question | Why it matters | Deadline | Related |
|---|---|---|---|---|---|
| Q-201 | Deferred | Should Narel gain a human DSL or token-oriented serialization such as TOON? | JSON is temporary but evidence must precede syntax. | After Cycle 5 | ADR-0003 |
| Q-202 | Deferred | Can conventional framework source be reverse-compiled? | Could aid adoption but ambiguity is high. | Unscheduled | Q-005 |
| Q-203 | Deferred | What visual editor and automatic target-selection model is useful? | Alternative authoring/targets may add leverage. | Unscheduled | Q-201 |
| Q-204 | Deferred | Should semantics extend to backend/full-stack behavior? | Materially expands the thesis. | Unscheduled | Vision |
| Q-205 | Deferred | Where can formal methods, SMT, or refinement types help? | Could strengthen invariant verification. | Unscheduled | EXP-0003 |
| Q-206 | Deferred | What semantic package ecosystem is safe? | Reuse creates compatibility and trust questions. | Unscheduled | Q-108 |
| Q-207 | Deferred | Are multi-agent orchestration, adaptive autonomy, and autonomous low-risk changes valuable? | Trust and cost must be evidence-based. | Post-MVP | AI-native |
| Q-208 | Deferred | How should enterprise audit/governance and semantic merge conflicts work? | Needed only at larger scale. | Unscheduled | Q-102 |

