# Contributing

Thanks for helping. Small fixes can go straight to a pull request; for bigger changes please open
an issue first so we can agree on the approach.

## Setup

```sh
scripts/setup.sh     # add --android for the phone app
scripts/doctor.sh    # tells you what's missing
scripts/dev.sh       # the screens with made-up data at http://localhost:5173 (or: desktop, android)
```

## Before you push

```sh
scripts/format.sh
scripts/lint.sh      # rustfmt, clippy -D warnings, svelte-check, shellcheck, secrets scan
scripts/test.sh      # Rust and web tests; add --e2e for the browser test
```

CI runs the same scripts, then builds every platform.

## Commits

Use [Conventional Commits](https://www.conventionalcommits.org): `feat(web): ...`, `fix(core): ...`,
`docs: ...`. The changelog is generated from them with git-cliff, so write messages for users.
`scripts/setup.sh` installs a hook that checks the format.

## Ground rules

* **Core first.** Business logic belongs in `crates/core` with tests, so every platform gets it.
  The UIs only display and call commands.
* **Privacy.** No telemetry, analytics or requests beyond what's listed in the README. Never log
  places, names, distances or keys.
* **Made-up data only** in tests, fixtures and screenshots. Use the sample data generator.
* **Text** is written as `t("Plain English")`; `node scripts/strings.mjs` updates the list.
* **Accessibility:** keyboard reachable, labelled controls, WCAG AA contrast in light and dark.
* **Dependencies:** prefer none; justify new ones in the PR.
* **Mockups first.** New or reworked screens start as a clickable HTML mockup in `mockups/` that
  the maintainer approves before the real screens are built. See [mockups/README.md](mockups/README.md).

## Releases (maintainers)

`scripts/release.sh minor` bumps versions, writes the changelog, and makes an SSH-signed commit
and tag. Pushing the tag runs the release workflow, which builds, signs and publishes everything.

By contributing you agree your work is licensed under [Apache-2.0](LICENSE).
