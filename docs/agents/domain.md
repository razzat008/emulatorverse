# Domain Docs

How engineering skills should consume this repo's domain documentation.

## Before exploring, read these

- `GLOSSARY.md` at the repo root, or `GLOSSARY-MAP.md` if it exists; read the relevant context glossary.
- `docs/adr/`: read decisions relevant to the area being changed.

If these files do not exist, proceed without treating their absence as a blocker. Create them when domain terms or decisions are resolved.

## Layout

This is a single-context repository. Use a root `GLOSSARY.md` and `docs/adr/` for domain terms and architecture decisions.

## Use the glossary's vocabulary

Use terms as defined in the glossary. If a needed term is missing, reconsider whether it is project terminology or note the gap for domain modeling.

## Flag ADR conflicts

If work contradicts an existing ADR, surface the conflict explicitly rather than silently overriding it.
