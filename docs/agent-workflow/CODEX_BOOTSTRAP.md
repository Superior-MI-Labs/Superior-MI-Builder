# Codex Bootstrap

This repository is designed so a fresh coding agent can continue without conversation history.

## First five minutes
1. Read `AGENTS.md`.
2. Read `ARCHITECTURE.md`.
3. Read `docs/status/CURRENT.md`.
4. Read `docs/plans/ROADMAP_R1.md`.
5. Read the single active plan under `docs/plans/active/`.
6. Run `./scripts/bootstrap-check.sh` and, when dependencies exist, `./scripts/verify.sh`.

Do not begin implementation until you can state:
- the current wave and exit gate;
- the structural authority;
- the mutable-state ownership rule;
- the only planned structural mutation path;
- compiler/runtime dependency restrictions;
- what is explicitly outside the current wave.

## Subagent topology
Default to one root/lead agent. Delegate only bounded independent work:
- Scout: repository census, external research, contract inventory; read-only by default.
- Implementer: one isolated package of work with frozen inputs/outputs.
- Falsifier: negative tests, edge cases, invariant attacks; does not redesign merely to be different.

Sequential dependencies stay sequential. Do not parallelize shared architectural interfaces before they are frozen.

## Worktrees
For meaningful parallel tasks, use one Git worktree per independent branch/task. The primary worktree is integration authority. Never use worktrees as independent architectural truths.

## End-of-task handoff
Use `skills/finish-handoff/SKILL.md`. A task is incomplete if the next fresh agent must infer hidden state from chat, shell history, or scratch files.
