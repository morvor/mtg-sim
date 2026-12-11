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
