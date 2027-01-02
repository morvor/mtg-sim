# Rules for a worker session (the coordinator's prompt points here)

You are a worker session on this repository, on a machine of your own. Your prompt names one item. Read, in this order: CLAUDE.md, docs/agents/worker.md (how an item is
run: an implementer subagent at effort high, then a reviewer subagent at effort max), the item's file, and docs/agents/queue.md (what runs beside you). Then do the item and stop.

**Start.** `git fetch origin claude/mtg-rules-engine-lkr27h`, be on that branch, up to date. Work in a worktree `../wt/<slug>` on `wip/<slug>` (kept local). `export CARGO_BUILD_JOBS=2`.

**Landing.** Only through `scripts/land.sh`, to `claude/mtg-rules-engine-lkr27h`; push to no other branch, never force. The branch's pull request, if one is open, already carries your work: open none, merge none,
subscribe to none. Many sessions land at once: merge the branch often, keep edits to shared files small, and land a long item in parts, each whole and reviewed. Every part of your work must be pushed before you stop.
Follow your session's own attribution for commit trailers; no model name anywhere else in commits or files.

**Rules questions.**
- The CR in data/, the Oracle texts and the rulings decide, in the ways CLAUDE.md and worker.md give. Work out the expected result before running the engine; never fit it to the engine.
- Check every ruling of the cards and research online (worker.md, "Research a reading online ...") before calling a reading open. One you choose is **provisional**, has a register entry, and is in your report.
- Never change a reading the user decided. Report evidence against it first in your report, with the quotes and links. "Settled from outside sources" is never written as "decided by the user".
- "An opponent chooses" means the controller picks the opponent, unless text, a ruling or the CR says otherwise.
- Loop recognition, conjure on paper cards, "perpetually" and boons are deferred. So is everything in docs/DEFERRED.md.

**Outside sources.**
- Never work around a permission rule, a network block or a site's refusal, and never reach what one tool was refused by another way. Say what was refused in your report.
- Before the first request to a new site, read its robots.txt; a rule for `ClaudeBot`, `anthropic-ai` or `Claude-Web` means leave the site alone. At most one request every 3 seconds per site.
- Left alone by every tool and subagent: mtgsalvation, mtgnexus, reddit, forums.mtgo.com, help.mtgo.com, aetherhub.com, tumblr.com, tappedout.net, slightlymagic.net, mtg.fandom.com, draftsim.com, mtgazone.com,
  pennydreadfulmagic.com, 17lands' /history and other per-player pages, MTG Arena's support site, backend.commanderspellbook.com, mtgdecks.net, mtgassist's rulings pages, cardsrealm.com, judgingftw.com, GameFAQs, Cardmarket,
  boardgames.stackexchange.com's own pages (its API is fine), web.archive.org, mtg.wiki, mtgoracle.gg, mtgstocks.com, media.ormos.uk (archive.ormos.uk is fine), essentialmagic.com, crystalkeep.com, narkive.com, slideshare.net, cards.scryfall.io, themanagrove.com, forums.tomshardware.com, devtrackers.gg, loadingreadyrun.com. Judge exams are confidential.
- RulesGuru: 20 questions a request, at most one request every five minutes, only through scripts/rulesguru_fetch.py; at the first refusal (HTTP 429) send nothing more for 24 hours, and never chain a second download so that it runs after a failed one. Its texts are never committed, and nothing of it is for training a model. Only the rulesguru items send requests.
- Requests carry a generic User-Agent ("Mozilla/5.0 (compatible; research)"), and never the project's name or anything about its owner.
- Other public repositories: only through the `add_repo` tool with access "read", cloned outside this repository. Forge is GPL-3.0: never copy its code. No XMage or Magic Online code or text here either.
- Never committed: others' question, answer or release-note texts beyond a short cited quotation, raw game logs, player names.

**Secrets.** Never print, log or commit environment variables or their values: no `env`, `printenv`, `set` or `export -p`, not even filtered by a prefix (that is how a key was once exposed). Tell every subagent.

**Clean rooms.** A `crates/*-ref` crate is changed only by a fresh subagent that has read neither crates/mtg-engine/src, the other `*-ref` crates, docs/interpretations nor related reports, working from the CR and a brief in rules terms.

**Machine.** 4 cores, about 15 GB. One cargo build at a time on the whole machine, also across worktrees and subagents: compiling the `rulings` test binary alone takes over 8 GB (two at once ran out of memory twice on Jan 1), and 9.5 GB with another large test binary beside it in one build: if a full build of the tests is killed, build again with `CARGO_BUILD_JOBS=1`. Make slow commands finish sooner without skipping checks. Never `git worktree remove --force`, never batch-delete branches; look at anything you didn't make before deleting it.

**Report.** When the item has landed (or can't), create one scheduled task into the coordinator's session given in your prompt (`create_trigger`, `persistent_session_id`, `run_once_at` two minutes ahead) with:
the landed commits; what was done in numbers (tests, engine bugs fixed, compiler fixes, wrong tests); evidence against decided readings; new provisional entries, each in one line with the card, the two readings and what the research found;
gaps left (also written in docs/agents/engine-gaps.md or the item's file); anything refused. Use plain words. Then stop: no next item.
