# ci-1: production engineering — CI, benchmarks, protocol versioning, no panics at the API boundary

WHY (user approved, Dec 10): the repository has no CI and no benchmarks. Production use needs them.

## Work
1. GitHub Actions (.github/workflows): on push and pull request: `cargo build --workspace --all-targets`,
   `cargo test --workspace`, `cargo fmt --check`, the register check (`cargo test -p mtg-data`), `mtg-tools
   manual-check`; cache cargo. Nightly: properties at a moderate size, `--random-decks --games 2000`, and the fuzz
   targets if coverage-fuzz-1 has landed. Weekly (or manual dispatch): the every-card sweep in chunks as a matrix,
   uploading the reports as artifacts. Keep within GitHub-hosted runner limits; say what each job costs in minutes.
   If pushing a workflow file is refused (token scope), stop and report it to the coordinator; don't work around it.
2. Benchmarks (criterion, `crates/mtg-engine/benches`): a full random game, recompute() on a large board, the
   payment solver, combat damage on a large board, compiling the whole card pool. Record a baseline in docs.
3. Agent protocol: a version field and a compatibility policy in docs/AGENT_PROTOCOL.md; a test that old messages
   still parse.
4. API boundary: audit `mtg_api` (Session, ExternalAgent, the JSON protocol) for panics on bad input; return errors
   instead; tests for each.
5. A new-card-set pipeline script (scripts/new-set.sh or an mtg-tools command): refresh Scryfall data and the CR, compile,
   diff unsupported/compiled/round-trip against the committed reports, list new cards by tier and new CR rules
   without tests, and run the every-card sweep on the new cards (`--names`). Document it in CLAUDE.md "Commands".
Report what each part does and costs. Effort high; reviewer at max. Parallel sessions: several. Merge the branch
before landing. `cargo test --workspace` passes; yield row; notify the coordinator.

STATUS (review, Dec 11, landed): done. CI workflows (`ci.yml` on every landing through pull request #1,
`nightly.yml`, `every-card.yml`; docs/CI.md has them verbatim with the minute estimates: ~6,500 a month,
free for a public repository), criterion benchmarks with a baseline (docs/BENCHMARKS.md), protocol
versioning with a version 1 corpus test (docs/AGENT_PROTOCOL.md, Versioning), 13 panics and crashes at the
API boundary fixed with tests (9 by the implementer, 4 by the review), and `scripts/new-set.sh`
(docs/NEW_SET.md). The workflow files land in a commit of their own after the rest: if
`.github/workflows/` is missing, pushing them was refused (the token's `workflow` scope) and they are to be
added by hand from docs/CI.md. The nightly and weekly workflows run only once their files are on the
default branch (`main`): merging #1 or making the development branch the default starts them (the user's
call). Review fixes: a partial every-card sweep (stopped on hung games) passed as a full one (now exit 2,
failing the job); land.sh retried HTTP 403 refusals as network errors; cache keys differed between
workflows; inflated sweep estimates; JSON arrays accepted as answers positionally; new-set downloads
staged in data/ and applied one by one. Report: docs/agents/reports/ci-1.md (Review section).
