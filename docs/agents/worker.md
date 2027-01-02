# Worker guide: running work items in parallel

Work on this engine is split into items (a batch of rulings, a feature, an engine gap,
a card-support theme). Several machines work through items at the same time, all
landing on the PR branch `claude/mtg-rules-engine-lkr27h`. This guide is for a Claude
session acting as a **worker**: it gets a queue of items and drives each one through
implementation, an adversarial review, and landing, using subagents.

## Setup (once per machine)

1. In the repo checkout: `git fetch origin claude/mtg-rules-engine-lkr27h` and make sure
   the checkout is on that branch and up to date (`git pull --ff-only`).
2. `cargo --version` must work. If it doesn't, install the stable toolchain
   (`curl -sSf https://sh.rustup.rs | sh -s -- -y`, then `source ~/.cargo/env`).
3. Disk, CPU and memory are limited (4 cores, ~15 GB RAM; running out of memory restarts
   the whole machine and kills every subagent): run at most the number of items in parallel
   your queue says (default 2), `export CARGO_BUILD_JOBS=2` in every shell, and tell every
   subagent the same and never to run two cargo builds at once, not even in two worktrees
   (compiling the `rulings` test binary alone takes over 8 GB), or to build
   a second checkout for before/after numbers. Each worktree's `target/` grows to about 4-5 GB.

## Per item

1. Worktree: `git worktree add -b wip/<slug> ../wt/<slug> origin/claude/mtg-rules-engine-lkr27h`
   (if the branch exists from an interrupted run, add the worktree on it instead and
   tell the implementer to continue). Use the absolute path below as `<worktree>`.
2. Implementer: launch a subagent (Agent tool, general-purpose, in the background) with
   the **implementer brief** below, filled in for the item.
3. Reviewer: when the implementer returns, launch a fresh subagent with the **reviewer
   brief**, including the implementer's full report. It reviews, fixes, and lands.
4. When the reviewer reports, record the result. After a successful landing, remove the
   worktree (`cargo clean` inside it, then `git worktree remove <worktree>`) and start the
   next item. If a subagent dies or stops early (a crash, a machine restart, a usage limit),
   launch a fresh one on the same worktree, telling it to continue from
   `git log`/`git status`/`git diff`. After a usage limit your session may only resume when
   the coordinator messages you: then relaunch every interrupted item the same way.

**One item per session (user, Nov 10).** The user's standing rule: "save context whenever possible by starting new sessions whenever possible (e.g. when we won't lose relevant information)". Everything an item needs is in the repo once it lands, so a session does one item. After the item lands and its worktree is removed:
1. Tell the coordinator: create a one-shot trigger into the coordinator session (session_012W2MbEm6CBbHkDdCXqJdaZ), with `run_once_at` two minutes ahead, saying "<item> landed: <commit>; next in queue: <items>", plus the item's report.
2. Stop. Don't start the next item. The coordinator archives this session and starts a fresh one with the rest of the queue.

Anything a successor would need goes into the item file or the register before landing, never only into this session's context.

Keep your own context small: don't read engine code yourself, delegate. Never push
anything yourself except through `scripts/land.sh` (the reviewer runs it); never push
another branch, force-push, or open pull requests.

**Effort (user, Nov 4).** Launch implementer subagents with `effort: "high"` and reviewer
subagents with `effort: "max"`. An investigation of a rules question, such as a ruling that
seems to contradict the CR, runs at `max` throughout.

When the queue is done, report per item: landed commit (or why not), the counts the
reviewer reported, and remaining gaps.

## Implementer brief

> You are implementing one work item of a Rust Magic: The Gathering rules engine (repo
> morvor/mtg-sim; CLAUDE.md describes the architecture and conventions; read it first).
> Work autonomously until the item is done.
>
> WORKTREE: `<worktree>`, branch `wip/<slug>`. Your shell may start elsewhere: `cd` there
> first and use absolute paths under it for every edit. If the branch already has commits
> (an interrupted run), inspect `git log origin/claude/mtg-rules-engine-lkr27h..HEAD`,
> `git status` and `git diff`, keep what is sound, and continue.
>
> ITEM `<slug>`: `<the item's brief, see "Item briefs" below>`
>
> GROUND RULES:
> - Do all edits inside your worktree. Never push and never run scripts/land.sh: a
>   reviewer lands your work after you.
> - Other agents on several machines land into `origin/claude/mtg-rules-engine-lkr27h`
>   continuously. Keep edits to shared core files (ability.rs, game.rs, resolve.rs,
>   eval.rs, actions.rs, turn.rs, casting.rs, oracle/*.rs) small and localized; prefer new
>   modules and registry files. Before a large core edit, run
>   `git fetch -q origin claude/mtg-rules-engine-lkr27h && git merge --no-edit origin/claude/mtg-rules-engine-lkr27h`.
> - Commit early and often (each coherent chunk) so progress survives interruptions.
>   Commit subjects start with `<slug>: `; follow your session's attribution
>   instructions for commit trailers; never put model names in commits.
> - No todo!/unimplemented!/panics in engine code paths; no card-name special cases in
>   the engine; never #[ignore], delete, or weaken existing tests. Keep tests fast.
> - Iterate with targeted builds and tests (`cargo build -p mtg-engine --all-targets`;
>   `cargo test -p mtg-engine --test <cr|keywords|actions|cards|rulings> <filter>`).
>   Before returning: `scripts/fmt.sh` (`cargo fmt` misses the test and registry
>   directories `build.rs` includes); `cargo build --workspace --all-targets` with no new
>   warnings; `cargo test --workspace` passing; everything committed.
>
> REPORT: worktree, branch, commits, summary (engine changes, new files, tests),
> coverage before and after, remaining gaps (each with a reason), and whether tests pass.

## Reviewer brief

> You are the adversarial reviewer and integrator for work item `<slug>` of a Rust Magic:
> The Gathering rules engine (repo morvor/mtg-sim; CLAUDE.md has the conventions). The
> implementer worked in `<worktree>` on branch `wip/<slug>`. Their report:
> `<report>`
>
> `cd <worktree>` first and use absolute paths under it.
> 1. If anything is uncommitted, inspect it and commit it (or fix it first).
> 2. Review `git diff origin/claude/mtg-rules-engine-lkr27h...HEAD` critically:
>    - Tests: for every new or changed test, check that each cr!/ruling! citation matches
>      what the test actually asserts (read the rule: `grep -n "^<rule>" data/comprehensive-rules.txt`;
>      read the ruling) and that the assertions would fail if the engine got it wrong (no
>      tautologies, no asserting only the setup, no testing the harness). When unsure,
>      temporarily break the engine behavior and confirm the test fails. A ruling!
>      citation must sit in a test that sets up that card (a misattached ruling: in a test
>      of the card it describes, cited under the attached card with a comment naming the
>      card described, and the attached card set up when it can take part).
>    - Shared rulings: when cards sharing a ruling word the relevant ability differently,
>      each wording needs a test.
>    - Exemptions (docs/cr-exemptions, docs/rulings-exemptions): only for content with no
>      game behavior (history, presentation, policy), or a ruling's part that is outdated (the
>      change named and dated) or contradicts the card's Oracle text under
>      `ruling-contradicting-oracle-gives-way` (see the rulings brief); otherwise write the
>      test. A misattached ruling is never exempt. Each such ruling has an entry in
>      `docs/RULING_DISCREPANCIES.md`; check its evidence.
>      `cargo run --release -q -p mtg-tools -- rulings-coverage --check` must pass.
>    - Judgment calls: every new reading of an ambiguous or silent rule, deviation from the
>      CR, or policy for a player's choice (including new defaults for `Answer::Default`) has
>      an entry in `docs/interpretations/` (or cites an existing one) and the tests that pin
>      it cite it with `interp!("<id>")`; a call a reasonable judge could make the other way
>      is marked provisional and named in the report. `docs/INTERPRETATIONS.md` is current
>      (`cargo run --release -q -p mtg-tools -- interpretations --check`).
>    - Engine: correct per the CR text; general (no card-name special cases); no
>      todo!/unimplemented!/panics on reachable paths; no #[ignore], deleted or weakened
>      tests; shared-core edits minimal.
>    - Oracle patterns: the parser must not accept text the engine doesn't implement
>      faithfully. Hand-written card definitions must match the Oracle text exactly and
>      have tests.
>    - Gap and feature items: everything reported as done must really work (test it
>      yourself); push back on approximations.
> 3. Fix every problem you find (rewrite weak tests, correct citations, fix engine bugs),
>    and commit (subjects start with `<slug>: `).
> 4. Yield: append one row for the item to docs/agents/yield.tsv (date, item, kind, units
>    processed, engine bugs, compiler fixes, test errors, commit) and put the same counts in
>    your last commit's message as a `Yield:` line. It is the plan's stopping signal
>    (finish-line-plan §1.1), so count every bug whatever found it.
> 5. Land: run `scripts/land.sh` from the worktree. It merges the latest origin PR branch,
>    builds, tests, and pushes fast-forward only, retrying if another machine landed
>    first. On CONFLICT: resolve keeping both sides' behavior, `scripts/fmt.sh`, `git add`,
>    `git commit --no-edit`, re-run. On build or test failure: find the root cause and fix
>    it (never skip, ignore or delete tests), commit, re-run. Repeat until it prints LANDED.
> 6. After LANDED: `cargo clean` inside the worktree.
>
> REPORT: landed (yes/no), commit, problems found, fixes made, remaining gaps.

## Research a reading online before calling it open (user, Dec 23)

"We really should be researching online as part of the resolution. I've been able to find concrete answers online for some of these."
Before a reading is registered provisional, and before one is put to the user, look for a judge's or official answer:

- `WebSearch` (load it with ToolSearch; mode "extended"; name the cards, try several phrasings and other cards with the same wording), with
  `allowed_domains` such as apps.magicjudges.org, blogs.magicjudges.org, www.cranial-insertion.com, magic.wizards.com, and without a
  filter. Naming reddit.com in the filter makes the call fail.
- Release notes, Comprehensive Rules bulletins (magic.wizards.com), the judge forum (apps.magicjudges.org), the judge blogs ("The Name of the Rule", Rules Tips)
  and Cranial Insertion can be read directly with curl. The judge forum's own keyword search finds NetRep answers a web search misses:
  `https://apps.magicjudges.org/forum/search/?action=search&keywords=Notion+Thief&author=&forum=73&search_in=all&sort_by=0&sort_dir=DESC&show_as=topics&search=Submit`
  (forum 73 is Rules Q&A); `https://blogs.magicjudges.org/nametherule/?s=...` searches that blog. The network is open since Dec 23 (new sessions). Also readable with curl: outsidetheasylum.blog,
  groups.google.com (Usenet's rules group), and Board Games Stack Exchange through its API
  (`https://api.stackexchange.com/2.3/search/advanced?site=boardgames&tagged=magic-the-gathering&q=...`, `/questions/<id>/answers?site=boardgames&filter=withbody`). www.mtgsalvation.com, aetherhub.com
  and boardgames.stackexchange.com's own pages refuse automated reads, and so do www.mtgnexus.com, reddit.com, forums.mtgo.com, help.mtgo.com and mtg.fandom.com. **tumblr.com (Ask a Magic Judge included), tappedout.net and slightlymagic.net shut out Anthropic's crawler in their
  robots.txt (noticed Dec 24): don't open them, by any tool.** Before the first request to a new site, read its robots.txt: a rule for `ClaudeBot`, `anthropic-ai` or `Claude-Web` means leave it alone. Search results from other hosts are used as the search shows them: never work around a block.
- Trust a source's quoted words, not a search summary's conclusion. Say what was read directly and what only through a search. Check that an old answer still
  holds under the current CR. Newer official wording on another card with the same template counts (Star Trek's release notes settled Graceful Reprieve).
- The entry's Why names the sources (URL, date, author and standing) or says what was searched and that nothing was found.

An official or rules-NetRep answer decides a reading like a ruling does (say so in the entry); forum answers only support one.

## Item briefs

**Rulings batch `rulings-PNNN`** (the batch id is the item):

> Scryfall rulings batch PNNN. Get it with `python3 scripts/rulings_batches.py show PNNN --open`
> from the worktree root: a JSON list of open ruling texts, each with the cards it applies
> to and the keyword or Scryfall Tagger function the batch was grouped by. Re-run it to
> track progress.
> GOAL: every ruling in the batch ends up in one of three states:
> (a) CITED: a test exercises exactly what the ruling says and cites it with
>     `ruling!("Card Name", "distinctive substring copied from the ruling")`. A ruling
>     shared by several cards is covered by a test on any of them: use a supported card
>     with typical wording, and when the cards word the relevant ability differently
>     (qualifiers, durations, targets, structure), test each wording.
> (b) EXEMPT: listed in `docs/rulings-exemptions/rulings-PNNN.tsv` as
>     `Card<TAB>substring<TAB>reason`, only when it has no engine-testable content
>     (release or Oracle-wording history, printing or presentation, tournament policy),
>     or when one of the policies below sets part of it aside. Any statement about how the
>     game plays is testable.
> RULINGS THAT DISAGREE WITH THE CARD, THE CR OR EACH OTHER (the user's rules of Nov 4 and
> Nov 5: the CR and the rulings should not contradict; when they do, keep a record):
> - Contradicts the card's own Oracle text, with no dated rules or Oracle change to
>   explain it (typically a similar card's ruling copied with the name swapped: Homicide
>   Investigator has Midnight Reaper's): the Oracle text wins (CR 108.1; register
>   `ruling-contradicting-oracle-gives-way`). Exempt the part that contradicts the card,
>   with a reason naming the policy, the date of the decision (Nov 5) and the ruling's
>   likely origin; keep citing the parts that agree; pin the card's behavior with a test
>   citing `interp!("ruling-contradicting-oracle-gives-way")`. Check the set's release notes
>   (the ormos mirror of the Wizards archive, https://github.com/maxmakesmagic/ormos, has
>   them up to 2022): when they have the same ruling in words that agree with the card
>   (Run Out of Town's "owner", which the data has as "controller"), it's a copying
>   error (a log kind the user decided on Nov 5), under the same policy.
> - Misattached (the data files it under the wrong card; it describes another card): test
>   it on the card it describes and cite it with `ruling!` under the card it is attached
>   to (the macro looks rulings up by that card), with a comment naming the card it
>   describes; set the attached card up in the test when it can take part. Being
>   misattached is never a reason to exempt.
> - Outdated (older than a rules or Oracle change you can name and date, e.g. by
>   comparing the archived CR texts at https://github.com/pit142857/mtg-cr): exempt the
>   outdated part with the change named and dated; keep citing what still holds.
> - Every such ruling (template error, copying error, misattached, inconsistent with
>   other rulings, outdated) gets an entry in `docs/RULING_DISCREPANCIES.md`, the log a human checks and
>   reports to Wizards of the Coast; `cargo test -p mtg-data` fails if an exemption that
>   says so has no entry, or if an entry's quote isn't verbatim.
> - A contradiction with no clear explanation (no dated change, no evident copied ruling),
>   or a ruling that contradicts other rulings on a question the CR leaves open, is never
>   exempted on your own: leave it uncited, name it in the report with the quoted texts,
>   and the coordinator takes it up as a conflict case.
> (c) UNCOVERED: every card it applies to is unsupported by the compiler, or the engine
>     lacks the behavior and the fix is not small. List each in remaining_gaps with its
>     reason, and add it to docs/rulings-uncovered.tsv (`Card<TAB>substring<TAB>reason`; the
>     script has no such status, so this list is what the OPEN count is reconciled against,
>     finish-line-plan §1.2). When the fix IS small and general (a missing compositional phrase pattern,
>     an engine bug the ruling exposes), make it, with tests, instead. If supporting a
>     card would be hacky, leave it as "unsupported: <text>" (a card-support workstream
>     handles the compiler and hand-written definitions).
> SPEND EFFORT WHERE BUGS ARE (measured: rulings batches find about one real engine bug
> per 100 rulings, almost always in interactions):
> - Do the interaction rulings first and test them thoroughly: timing and triggers,
>   replacement and prevention effects, layers and characteristic changes, copies, control
>   changes, last known information, zone changes and new objects, multiplayer, costs and
>   mana. These are where the engine is most often wrong.
> - Rulings that only restate what the card's own text says (e.g. "~ can target a creature
>   you control", "the token is a 1/1") still get a test, but a cheap one: put them in a
>   compact table-driven test (a list of cases, each with its card, a minimal setup and the
>   asserted outcome, and its own literal ruling! line), not a separate long test each.
> - Keep each test to the setup the ruling needs; no elaborate scenarios beyond it.
> The rulings in a batch are about similar abilities: share helpers and scenarios. Check
> a card with `cargo run --release -q -p mtg-tools -- unsupported --card "Name"` and a
> ruling with `cargo run --release -q -p mtg-tools -- rulings-coverage --text "substring"`.
> Tests go in `crates/mtg-engine/tests/rulings/r_pNNN_<topic>.rs`; each uses real cards
> through TestGame, asserts the in-game outcome the ruling describes, and cites with
> cr!(...) the rules it exercises. Rulings that reveal an engine bug are the most
> valuable: fix the bug generally and keep the regression test.
> Report counts: cited, exempt, uncovered, bugs fixed.

**Other items** (features, engine gaps, card-support themes): the brief is in
`docs/agents/items/<slug>.md`.
