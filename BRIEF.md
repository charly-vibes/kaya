# Project status brief

## Purpose / current state

none

## Focus

none

## In flight

- kaya-0a8 — native .ddl/kaya/ state lookup (ddl DDL-5e98.3.8) (status: open; priority: 2; age: 10d)
- kaya-kdj — evaluate: render specodelic graph views (states/precedence/wiring) in kaya docs (status: open; priority: 2; age: 24d)
- kaya-24c — Specodelic adapter: import spk parse IR as events (status: deferred; priority: 3; age: 38d)
- kaya-dt2 — Dont adapter: import claim store as events (status: deferred; priority: 3; age: 38d)

## Blocked / waiting

none

## Next / ready

- kaya-0a8 — native .ddl/kaya/ state lookup (ddl DDL-5e98.3.8) (status: open; priority: 2; age: 10d)
- kaya-kdj — evaluate: render specodelic graph views (states/precedence/wiring) in kaya docs (status: open; priority: 2; age: 24d)

## Parked

none

### Needs re-triage

none

## Recent

- 9847295f599471ea89dd09bd49c6f72bc537b1c7 chore(record): capture scheduled snapshot (2026-12-16T00:25:52Z)
- 5a22569c13d4175c2ed0b68330b8d40fcae9776b Merge pull request #3 from charly-vibes/feat/fleet-pass-0.15.0 (2026-12-15T19:55:21Z)
- ee32418b643aed90fd1b5f72925451f47102af4f chore: micro-pass follow-up - add .wai symlink for released wai (2026-12-15T19:39:31Z)
- 075e627f267e3875c2418f871a0c476572a207ab chore: micro-pass - bajan 0.4.2, ddl 0.15.1 bootstrap, wai relocation symlink (2026-12-15T19:36:41Z)
- 8ed6cb83367c8780e2022c87a8de683e3015da87 chore: fleet pass - ddl 0.15.0, verified bajan/kaya/podras releases, retire versions.ddl.toml, drop unverified escape (2026-12-15T18:47:01Z)
(195 more omitted)

## Health + confidence

Health: **amber** — basis: signals — owner: none — reason: orphan_commits: 18 commits in the 14-day window link no tracker id or open work-item path: 0019b3282f1645a94b93cc4960714766e7189ce9 (fix(ci): download the bootstrap artifacts under their checksums.txt names); 075e627f267e3875c2418f871a0c476572a207ab (chore: micro-pass - bajan 0.4.2, ddl 0.15.1 bootstrap, wai relocation symlink); 36b2a189aec8be09ea5860e6e61ea08bc273ae95 (style: cargo fmt - clears the pre-existing fmt-check baseline (DDL-v7xd release prep)); 49e9155ada8eb19abf1eef94aa2711f2f454f986 (fix(ci): ah-check validate needs the release binary - build it before validating); 4f52316170bb8517c9332a7f0753c5423af343e0 (docs: status Release row names v0.4.2 (record gate)); 66f6104972cd26dfa4611817bab1e71f9c1b8b6a (chore: pin ddl 0.14.2 - the invocation-name shim fix (DULCE-DE-LECHE v0.14.2)); 6bad4f5bd4081031ad20bbeee31cd75db1d836b8 (chore: pin ddl 0.14.3 - the npm launcher-in-place bind fix); 852d956219b2fb0a7df6e43770ef8ed22e195b63 (chore(record): capture scheduled snapshot); 8ed6cb83367c8780e2022c87a8de683e3015da87 (chore: fleet pass - ddl 0.15.0, verified bajan/kaya/podras releases, retire versions.ddl.toml, drop unverified escape); 97f864a6191db06fc57e7cdd62589abf3bbdd778 (fix(ci): the smoke runs ah - declare ah 0.13.0 as a repo-local row (a gate tool outside the fleet pins, registry-managed)); 9847295f599471ea89dd09bd49c6f72bc537b1c7 (chore(record): capture scheduled snapshot); a360702011014c4e0b010b827ca6625721ebed7c (fix(ci): the smoke also runs spk - declare specodelic 0.16.0 as a repo-local row); bdc1f7c69b4c47b46c8f950af39de02dba2d4a95 (chore: kaya self row to 0.4.2 (fleet pin follows the release)); db8d5440f7e8c8aec95246039b869f16b36b2a48 (chore(release): prepare kaya 0.4.2 (DDL-v7xd)); ecad6a01783c8ce2b74ae882ad79da325d6c7e63 (chore: declare the tool environment and convert CI to the lock (DDL-5f0m)); ee32418b643aed90fd1b5f72925451f47102af4f (chore: micro-pass follow-up - add .wai symlink for released wai); f8d12bdb62c7f96db088ada1ea370f779594addb (chore(gates): arm EGRP gates via ddl init --gates (DDL-c0a9.11)); faa8ada7ec23eb019e1ea85c7755ef401a7b7456 (fix(ci): bootstrap artifact name must match the release version)
- signal: orphan commits — 18 commits in the 14-day window link no tracker id or open work-item path: 0019b3282f1645a94b93cc4960714766e7189ce9 (fix(ci): download the bootstrap artifacts under their checksums.txt names); 075e627f267e3875c2418f871a0c476572a207ab (chore: micro-pass - bajan 0.4.2, ddl 0.15.1 bootstrap, wai relocation symlink); 36b2a189aec8be09ea5860e6e61ea08bc273ae95 (style: cargo fmt - clears the pre-existing fmt-check baseline (DDL-v7xd release prep)); 49e9155ada8eb19abf1eef94aa2711f2f454f986 (fix(ci): ah-check validate needs the release binary - build it before validating); 4f52316170bb8517c9332a7f0753c5423af343e0 (docs: status Release row names v0.4.2 (record gate)); 66f6104972cd26dfa4611817bab1e71f9c1b8b6a (chore: pin ddl 0.14.2 - the invocation-name shim fix (DULCE-DE-LECHE v0.14.2)); 6bad4f5bd4081031ad20bbeee31cd75db1d836b8 (chore: pin ddl 0.14.3 - the npm launcher-in-place bind fix); 852d956219b2fb0a7df6e43770ef8ed22e195b63 (chore(record): capture scheduled snapshot); 8ed6cb83367c8780e2022c87a8de683e3015da87 (chore: fleet pass - ddl 0.15.0, verified bajan/kaya/podras releases, retire versions.ddl.toml, drop unverified escape); 97f864a6191db06fc57e7cdd62589abf3bbdd778 (fix(ci): the smoke runs ah - declare ah 0.13.0 as a repo-local row (a gate tool outside the fleet pins, registry-managed)); 9847295f599471ea89dd09bd49c6f72bc537b1c7 (chore(record): capture scheduled snapshot); a360702011014c4e0b010b827ca6625721ebed7c (fix(ci): the smoke also runs spk - declare specodelic 0.16.0 as a repo-local row); bdc1f7c69b4c47b46c8f950af39de02dba2d4a95 (chore: kaya self row to 0.4.2 (fleet pin follows the release)); db8d5440f7e8c8aec95246039b869f16b36b2a48 (chore(release): prepare kaya 0.4.2 (DDL-v7xd)); ecad6a01783c8ce2b74ae882ad79da325d6c7e63 (chore: declare the tool environment and convert CI to the lock (DDL-5f0m)); ee32418b643aed90fd1b5f72925451f47102af4f (chore: micro-pass follow-up - add .wai symlink for released wai); f8d12bdb62c7f96db088ada1ea370f779594addb (chore(gates): arm EGRP gates via ddl init --gates (DDL-c0a9.11)); faa8ada7ec23eb019e1ea85c7755ef401a7b7456 (fix(ci): bootstrap artifact name must match the release version)

## Sources & freshness

| source | status | observed_at | staleness | detail |
| --- | --- | --- | --- | --- |
| beads | present | 2026-12-14T15:46:14Z | stale | none |
| git | present | 2026-12-16T00:25:52Z | stale | none |
| openspec | present | 2026-11-30T12:16:13Z | stale | none |
| whisper | present | 2026-11-25T18:47:21Z | stale | none |
| curation | missing | none | unknown | .podras/curation.toml does not exist |

Curation: updated_at none; confirmed_at none.

Freshness: generated_at 2026-12-24T19:46:21Z; per-source observed_at and staleness are listed above.
