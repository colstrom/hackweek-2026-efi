# Reusable Pattern: Post-Session Co-Change & Boundary Retrospective

Use this prompt template at the end of a multi-commit AI-assisted refactoring or feature session to extract architectural insights from the *actual edit history* rather than static code inspection alone.

---

## Prompt Template

```text
Let's run an architectural retrospective on the work we just completed across this session.
Analyze the actual sequence of file edits, compiler errors, and lint iterations rather than
only inspecting the final static tree:

1. **Co-Change Hotspots:** Which files had to be edited together repeatedly, and why?
   Does that co-change indicate split ownership or duplicated knowledge that should be
   merged into a single module?
2. **Change Direction & Bubbling:** Did changes in child modules force cascading edits in
   parent facades or sibling modules? Where is an interface boundary too leaky or mixing
   facade re-exports with implementation logic?
3. **Validated Seams:** Which boundaries absorbed change cleanly (edited zero or one times
   despite deep internal refactors), confirming the abstraction is solid?
4. **Type & Lint Signals:** What recurring compiler errors or lint suppressions appeared,
   and what domain invariants do they reveal that should be encoded in types or documented
   with `#[expect(..., reason = "...")]`?

Summarize findings into:
- Concise architectural takeaways (what worked vs. what still has friction)
- Concrete, commit-sized next steps for future sessions
```

---

## How to Apply This Pattern

1. **Run right after landing a coherent milestone** while the sequence of diffs, compiler diagnostics, and lint fixes is still in the active context window.
2. **Focus on edit vectors, not aesthetics:** Ask *what drove what* (`A -> B -> C`) rather than generic style critiques.
3. **Convert findings into small, independent chunks:** Every identified hotspot should become a self-contained task that fits comfortably into a single future coding session without cross-cutting rewrites.
