---
type: question
status: open
created: 2026-12-17
asked_by: a consolidate
description: ray cast intersect line body exit point inspect classify_points host command
---
# Is there a host command that gives where a line leaves a body?

Teardrop finds a hole's exit by walking a line with `inspect.classify_points` and narrowing, a method its author says can step over thin gaps. If the host offers a direct ray cast or line-body intersection, a skill should point to it instead of teaching the walk.

## What we have
- [[claims/community-patterns#exit-face-by-classify-walk]] — Teardrop (SolidCraft 0.53.0) uses no ray-cast command; whether the host has one is not shown.

## What would answer it
The host's command list (the `inspect.*` and `model.*` commands) at a stated commit, or `solidcraft-cli` help for that version.

## Searched
Only the claims of this cortex (2026-12-17); no command reference has been searched for it.
