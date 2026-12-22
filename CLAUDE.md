# staging-lib

staging-lib is staging's test publisher: a small library released
through timber, for the follow suites' test drives. On staging, the
publisher test drive holds it: a fix merged here publishes a new version
through timber, beta takes it, and stable moves when the suite's own
member says yes. staging-app, staging's test follower, pins it on stable
through headwater, and the follow suite proves that the pin moves with
stable and moves back when stable does. Nothing here is any member's, so
a reset costs nothing.

The repository holds its seed, the merge queue, flume's binding, the
toolchain and OpenSpec, and the library: one Rust crate under `src/`,
its own moon project `staging-lib`, naming no version of its own. Its
timber policy (`.config/timber.toml`) makes every file under `src/` the
component `staging-lib`, and timber's one workflow
(`.github/workflows/timber.yml`), which `timber init actions` writes
from that policy, publishes each landing on main by one step of timber's
action, signed as `main`, then follows it. It is the only workflow, and
builds, tests or installs no tool of the family itself.

## The design

The design is part 9 of `design/research/2026-12-09-how-a-drive-shares-its-releases-with-another.html` in boomdrivedev/blueprints, "Every drive
on production; staging holds test drives". Its section "The first test
drives" says what the publisher's suite proves, and "The pair's
settings" gives this repository's `.config/timber.toml`, with the
follower's settings beside it. It rests on the claims
`every-drive-lives-on-production-and-staging-holds-test-drives` and
`staging-test-drives-hold-no-data-a-member-keeps`, in Boom. Where this
repository and the design disagree, the design wins: a part of it that
no longer holds changes there first, never worked around here.

## Specs

A fix or a chore that changes what a spec states edits that spec's
text in the same commit as the fix. It writes no OpenSpec change: no
proposal, no design, no tasks and no archive. "It just seems ridiculous
to write an OpenSpec change for what amounts to one tiny config version
fix" (the user, 2026-12-18).

An OpenSpec change stays the way a change, new behaviour designed as
one, alters `openspec/specs/`: a proposal, a delta spec, and tasks,
validated with `openspec validate --strict` and archived with
`openspec archive`, so the spec reconciles.

## Checks

Every tool runs through the shell, one command at a time:
`devenv shell -- <command>`. moon runs the checks, tagged by layer
(`.moon/workspace.yml`). `.config/sluice.toml` requires `#check-static`,
`#check-fast` and `#check-openspec` of main and every `bolt/*`, for the
projects a candidate affects, in a sandbox that reaches nothing past the
host (the person, 2026-12-18: "Agents shouldn't be running by hand. They need to
be part of the merge sluice gate and then they could run by hand using
`sluice exec`"). No slow tier is in any gate (the user, 2026-12-03: "we
do not want the slow tests running anywhere"):

| tag | what | who requires it |
|---|---|---|
| `check-static` | the root's format (treefmt, with shellcheck on the shell scripts) and the commits' messages (git-cliff, `cliff.toml`); the library's format (rustfmt), lint (clippy) and typecheck (cargo check) | main and `bolt/*` |
| `check-fast` | all of `check-static`; the library's tests | main and `bolt/*` |
| `check-openspec` | the root's specs, and each open change as it would archive, by plugin-openspec's program `check-openspec` | main and `bolt/*` |

The projects are `root`, what spans the tree, and `staging-lib`, the
library under `src/`, with the Rust that `.prototools` and
`rust-toolchain.toml` pin. Each has a task per check, each tagged
`check-fast` but `root:openspec`, tagged `check-openspec` alone, and its
format, lint and typecheck, and `root:commits`, tagged `check-static` too. Every task runs with no network, from what
the devenv shell fetched outside the gate: cargo runs `--offline` and
`--locked`, and the crate has no dependency. Run the gate's layers
before a submit with `sluice exec main`, and one task with `sluice exec
main -- moon run <project>:<task>`, under sluice's bound on this host.

flume launches staging-lib's work (`.config/flume.toml`): plain git
worktrees, OpenSpec changes, landed through sluice.

## Commits

Stage by pathspec and commit the paths you wrote: `git add <paths>`,
then `git commit -m "<subject>" -- <paths>`. Never `-a`, never `add .`.
Conventional Commits subjects, scope the part of the tree touched:
`root:commits` refuses any other in the gate.
