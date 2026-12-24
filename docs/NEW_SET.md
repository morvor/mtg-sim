# A new card set: the data refresh pipeline

`scripts/new-set.sh` refreshes the Scryfall data and the Comprehensive Rules and reports
what the new data means for the engine. It changes nothing in `docs/`: the report and
the candidate tier file go to `target/new-set/`, and adopting them is a reviewed commit.

```sh
scripts/new-set.sh                       # download into data/, then report
scripts/new-set.sh --offline             # data/ files replaced by hand: just report
scripts/new-set.sh --data-dir /tmp/new   # new data elsewhere (the tools get MTG_DATA_DIR)
scripts/new-set.sh --help                # every option
```

The download overwrites the data files, which are tracked by git: the script stops if
the data directory has uncommitted changes (`--force` overwrites them; `--offline`
reports on them as they are).

## Steps

1. **Previous data.** `data/oracle_cards.jsonl.gz`, `data/comprehensive-rules.txt` and
   `docs/verified-cards.tsv` as of `--base` (default `HEAD`; `--prev-data DIR` takes the
   two data files from a directory instead).
2. **Download** (skipped with `--offline` / `--skip-download`, which only refreshes the
   manifests' sizes and hashes, rewriting a manifest only when one of its files changed):
   * Scryfall: the bulk-data list (`https://api.scryfall.com/bulk-data`) gives the
     download URL of `oracle_cards` and `rulings` (`jsonl_download_uri`, one object per line;
     or `download_uri`, a JSON array, the form it had until late 2026). Each is rewritten as
     one object per line, gzipped without a timestamp, into `data/<name>.jsonl.gz`, and
     `data/manifest.json` records `updated_at`, `size`, `sha256`, `fetched_at`, the source
     URL and the entry count. Every file is downloaded and converted in
     `target/new-set/download/` first, and moved into `data/` only once all of them are
     in: a failed download leaves `data/` as it was.
   * Oracle tags: the bulk-data list has a type `oracle_tags` (since late 2026), downloaded
     the same way. If the list has no such type (nor one naming both "oracle" and "tag"),
     `data/oracle_tags.jsonl.gz` is kept and the script says so. Refreshing tags is then manual: the file is one
     Scryfall tag object per line (`{"object":"tag","label":…,"type":"oracle",
     "taggings":[{"oracle_id":…,"weight":…}],…}`, `crates/mtg-data/src/tags.rs`); replace
     it and run with `--offline`.
   * The Comprehensive Rules: the newest `.txt` link on
     `https://magic.wizards.com/en/rules` (or `--cr-url URL`; `--no-cr` keeps the CR). The
     published file has a byte-order mark and CRLF line ends; it's stored without either
     (as the current file is), and `data/rules-manifest.json` records the effective date
     read from the text, the source URL, size and `sha256`.
3. **Build** `mtg-tools` and `mtg-sim` in release.
4. **New card names**: names in the new `oracle_cards` that the previous one doesn't have.
5. **CR changes**: rule numbers added, removed, and with changed text (the numbered
   rules between the contents and the glossary), and `mtg-tools cr-coverage --write
   target/new-set/cr-coverage.md` with the new CR.
6. **Tiers before the sweep**: `mtg-tools verified --fuzz-from <previous tiers> --out
   target/new-set/tiers-unswept.tsv`: every card compiled and round-tripped with the new
   data, the previous sweep results carried over. It needs the structure log
   (`--logs DIR`, default `target/structlog`); when there is none the script makes it with
   `MTG_STRUCTURE_LOG=… cargo test --workspace` (the tests read the repository's data).
   The new cards of the counted pool (playable paper cards legal somewhere) are the ones
   this file lists and the previous tier file doesn't, new names and cards that became
   legal: `target/new-set/new-cards.txt`. With the cards whose text changed they make
   `target/new-set/sweep-cards.txt`.
7. **Sweep the new and changed cards**: `mtg-sim --every-card --names target/new-set/sweep-cards.txt`
   (`--threads N`, default 3; `--no-sweep` skips it), then `verified --fuzz-from <previous
   tiers> --report <that sweep>` merges the new cards' results over the carried-over
   ones: `target/new-set/verified-cards.tsv`. Failing games are what the sweep is for
   (exit code 1: noted, and the tiers record them); a sweep that stops early on hung
   games (exit code 2) or crashes stops the script, since its report misses cards.
8. **Report**, `target/new-set/REPORT.md`:
   * the number of cards per tier before (the committed `docs/verified-cards.tsv`) and
     after;
   * the new cards by tier, each with the checks it fails;
   * existing cards whose tier changed (errata, data fixes: a drop needs a look) and cards
     no longer listed;
   * new CR rules without a test, citation or exemption (added rule numbers that
     `cr-coverage` reports uncovered), removed rules with the files still citing them
     (those `cr!` citations now fail), and rules whose text changed.

After a CR update, or a set whose release notes touch them, look again at the entries under
"Unresolvable by the current rules" in `docs/INTERPRETATIONS.md`: no rule or ruling settled
them when they were decided, and each names the rules whose change could (`grep -n
"^- Unresolvable:" docs/interpretations/*.md`). When a new rule or ruling settles one, follow
it, drop the field and tell the user if the answer differs from theirs.

Adopting the result: commit `data/` with its manifests, copy
`target/new-set/verified-cards.tsv` to `docs/verified-cards.tsv` and regenerate
`docs/CARD_COVERAGE.md` (`mtg-tools card-coverage --write docs/CARD_COVERAGE.md`), then
fix the citations of removed rules and work through the report. When the new CR changes the
subtype lists of 205.3, a test of `crates/mtg-layers-ref` fails until its copy of them
(`src/subtype_lists.rs`) is regenerated (diff-triage-2); its `tests/cr_lists.rs` does the
same for the keyword counters, card types, supertypes, zones and the like. A full re-sweep
(`.github/workflows/every-card.yml`, or the recipe in CLAUDE.md) re-checks the old cards
under the new data too.

Exit codes: 0 report written, 2 usage, 3 a download failed, 4 a build or tool failed.

## What was tested

* The offline path end to end, with a simulated new set: the previous data was today's
  `oracle_cards.jsonl.gz` with some cards removed (`--prev-data`), and the new CR was the
  November 6, 2026 one downloaded from media.wizards.com (the repository had September
  25's then).
  The run took 9 minutes on a 4-core machine (7 of them for the structure log, which a
  second run reuses; `verified` 45 s twice; the sweep of the 25 "new" cards 2 minutes).
  It listed the 25 cards by tier, and found that the November CR renumbers most of
  rules 712–732 (meld cards get a section of their own, 713, split out of 712 "Double-Faced
  Cards", and every section after it moves up one):
  135 rule numbers added, 117 removed (116 of them still cited by tests), 230 changed: so
  adopting that CR means renumbering those citations first.
* The CR download (`download-cr`, link discovery on the rules page included).
* The conversion of a Scryfall bulk file (a JSON array) into `.jsonl.gz`, offline, on a
  sample of the rulings: identical objects, byte-identical output on a second run.
* The Scryfall download (`download-scryfall`), first run on Dec 24, 2026: the 2026-12-24
  files, cards, rulings and tags, in the JSON-lines form.
* Requests send a generic User-Agent (`card-data-refresh/1.0`): never the project's name or
  the user's.
