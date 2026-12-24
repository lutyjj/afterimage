# AGENTS.md

Afterimage is a self-hosted server for TRMNL e-paper displays. [The design](docs/design.md) owns its scope, principles, contract and components.

## Maintenance rules

- **Treat this project as greenfield. No backwards compatibility:** no
  deprecated paths, compatibility shims, or transitional implementations.
  Rewrite a unit when extending it would make it harder to maintain.
- Complete replacements in one change: remove obsolete code, configuration,
  callers, tests, and documentation. Keep one implementation of each contract.
- Database migrations are the exception: never edit or delete a migration that
  a release or deployment has run. A schema change is a new migration.
- Follow the [design principles](docs/design.md#principles): implement TRMNL's
  device API as published, generate from TRMNL's published sources, and keep
  device facts in data, never in code paths.
- Prefer an established dependency when it removes substantial custom machinery.
  Evaluate its maintenance, integration cost, and behavior before adding it.
- Preserve unrelated edits. Do not run separate processes that concurrently
  mutate shared generated output or installed dependencies. Run cleanup
  separately from builds and checks.
- Write for a stranger reading the public repository. Nothing in the tree,
  commit messages, or issues may describe the maintainer's own environment,
  devices, or people: hostnames, addresses, paths, MAC addresses, access keys,
  deployment details, names, credentials. Use reserved example domains
  (`example.test`, `afterimage.example`), invented names and synthetic fixtures.
  Every commit must be fit for publication; read the diff with that reader in
  mind before committing.

## Contract and code

For API changes, update `model/smithy/` first, then regenerate and implement.
Generated output is never edited by hand. Each project builds on its own and
depends on the others only through code generated from the model, except that
any Rust project may use the shared library `crates/trmnl`, the server links the
renderer library `crates/render-typst`, which draws in its process, and the web
UI signs in through the routes of `eyelet-auth`. The Rust projects share one
Cargo workspace, so every Cargo command needs `gen/` (the contract and the
renderer's design): run `nix run .#generate` first in a fresh checkout and after
each change to the model.

The flake owns the toolchains; do not install unmanaged versions on the host.
[CONTRIBUTING.md](CONTRIBUTING.md) lists the commands.

## Workflow

- Working for the maintainer, work on `main`, committing and pushing each
  working step, and use a branch only when the maintainer asks for one. Anyone
  else proposes a change as a pull request against `main`. A release is the
  release pull request Release Please keeps, merged with a rebase when the
  maintainer asks for one. The project moves fast and fixes forward: a defect
  found after a push gets a follow-up commit, not a revert ritual.
- A spike answers one design question quickly. It lives in `spikes/<topic>/`
  with a README that records its method and measurements, outside every build,
  and it is deleted once its answer is in the design.
- Code that others will build on gets an independent review once it is on
  `main`: each major milestone, such as the device API, the management API, the
  renderer or the web UI. Its findings land as follow-up commits. Small changes
  and spikes do not need one.
- Changes proposed to upstream projects (TRMNL's firmware, framework or
  libraries) follow the upstream's own conventions, stand on public evidence,
  and are published only with the maintainer's approval.

## Verification and completion

- Run checks that exercise the changed behavior. Documentation-only edits need
  a read against the prose rules below and a check that every link and path
  they name exists.
- Relevant checks must pass before declaring the work complete. Report the
  commands and results, including failures or checks that could not run.
- Add tests where they protect meaningful behavior. Assert observable contracts
  with independently derived expectations. Exact strings and values are valid
  when they are part of the contract; avoid incidental implementation details.
- Tests must own their fixtures and control time-dependent inputs.
- Visually verify UI and rendered screens, in the running app or on a device.
  Check the web UI on each screen linen's
  [`LANGUAGE.md`](https://github.com/lutyjj/linen/blob/main/LANGUAGE.md#layout)
  names, at its check sizes: a phone, a foldable folded and open, and a desk.

## Collaboration

Use Conventional Comments for reviews: `label (decoration): subject`, such as
`issue: ...` or `suggestion (non-blocking): ...`.
Commit messages use `type(scope): imperative subject`, typed as
[CONTRIBUTING.md](CONTRIBUTING.md#commits-and-releases) sets out, since the
types decide releases.

Prose in documentation and comments states what is true now. No em dashes, no
attribution trailers, filler, or change-history narration; history belongs in
commit messages and in the `CHANGELOG.md` Release Please writes, which nobody
edits by hand.

Record durable lessons in their owning code, automation, or documentation.
Add a rule here only when it applies across the repository and fills a gap;
revise an existing rule when it already covers the lesson.
