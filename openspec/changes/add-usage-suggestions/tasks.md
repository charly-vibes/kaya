# Tasks: add-usage-suggestions

## 1. Red

- [x] 1.1 Test: `kaya statu` → usage envelope whose message contains
      "Did you mean `kaya status`?"
- [x] 1.2 Test: `kaya frobnicate` → usage envelope whose message equals the
      pre-change clap text (no hint)
- [x] 1.3 Test: `kaya check` invalid flag still exits 2 with a
      `kaya.verification.*` envelope (regression guard for the untouched
      command-scoped contract)

## 2. Green

- [x] 2.1 Build a `genesis::suggestions::CommandRegistry` from kaya's
      subcommand + top-level flag names; enrich the generic usage arm's
      message only when a suggestion exists
- [x] 2.2 Confirm zero changes to dispatch order, labels, or exit codes

## 3. Verify

- [x] 3.1 Full `cargo test` green (existing usage-message assertions
      updated only where a hint now fires)
- [x] 3.2 `ah check --run-tests`, `openspec validate --strict`, clippy clean
