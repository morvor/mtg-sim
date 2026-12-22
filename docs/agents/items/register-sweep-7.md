# register-sweep-7: every behavioral difference written since Dec 10 06:09 registered or fixed

WHY: finish-line criterion C8 ("every behavioral difference in an item's 'Remaining' section registered or fixed").
register-sweep-6 (landed cb2192611) swept up to dbd6066d (Dec 10 06:09) and did NOT include the multiplayer/range.rs
mutation sample, which landed after it (15b6fb5e); verified-refresh-final then landed (ae4655baf, c927efa). Same method
as docs/agents/items/register-sweep-6.md and its report. Investigation item at effort max; changes no engine behavior
except small fixes of plain bugs. Quote every CR rule and ruling verbatim; check EVERY ruling of the cards involved, of
every date, before calling anything provisional. Standing policies (user): "an opponent chooses" means the controller
picks the opponent unless text/ruling/CR says otherwise; rulings that predate battles give way to the CR; pre-Dominaria
"a player" rulings are outdated in that part; a ruling contradicting Oracle text with no dated change gives way to the
Oracle text.

## Work

1. **Known, not yet settled:**
   - range.rs sample (docs/MUTATION.md, its sample and review, 15b6fb5e), "Not fixed (for the user)": a "put into [a
     zone] from anywhere" trigger (not a leaves-the-battlefield ability, CR 603.6c, and not looking back, 603.10a)
     judges a permanent that left the battlefield as it last existed (`event_object_in_range`), where 801.7a's "after
     the event as appropriate" points to the card in its new zone; it differs only for a permanent whose controller
     and owner are on different sides of the range. Fix if the CR settles it plainly (it reads that way: 603.6c's last
     sentence); otherwise register it (provisional). Also its latent `BatchPer::ObjectController` grouping of
     departures by owner: list (engine-gaps.md) or fix if small.
   - verified-refresh-final's "Remaining" (docs/agents/items/verified-refresh-final.md): each confirmed listed or
     registered. Don't fix the engine items there (gaps-fixes-6 takes the Land Equilibrium rider queue and the
     Lightstall Inquisitor ordering; it may run at the same time); register a reading only where one is chosen.
   - The two provisional entries verified-refresh-final added (`land-play-replaced-by-its-own-instead-is-played`,
     `together-choice-completed-by-the-player`): check their Rules fields quote every ruling of the cards named, of
     every date (Heart of Yavimaya, Lotus Vale, Scorched Ruins, Balduvian Trading Post, Kjeldoran Outpost, Lake of the
     Dead, Soldevi Excavations, Sheltered Valley, City of Traitors, Horn of Greed, Fastbond, Deep Gnome Terramancer,
     Land Equilibrium, Containment Priest; Jötun Grunt, Night Soil, Fabrication Foundry), and complete them if not.
   - Any decided entry a worker changed or added without the user since Dec 10 06:09: a plain consequence of the CR
     (say so in its Decision) or made provisional for the user.
2. **Sweep.** Every "Remaining", "Left", "Not done", "Found, not fixed", "unless noted", "deviation",
   "approximation", "reading", "we chose", "engine limit", "conservative" and "equivalent for today's cards" passage
   written since dbd6066d (`git log dbd6066d..HEAD` on docs/agents/items, docs/agents/reports, docs/MUTATION.md,
   docs/agents/engine-gaps.md, docs/EVERY_CARD.md, docs/PROPERTIES.md and docs/agents/yield.tsv), excluding
   register-sweep-6's own passages already swept by it. For each behavior a reasonable judge could read differently,
   or that knowingly deviates from the CR: a register entry (provisional, CR quoted, alternatives, every ruling of the
   cards in its Rules field) or a citation of an existing one, pinned by an `interp!` test. A difference the CR
   settles plainly is a bug: fix it if small, else add it to engine-gaps.md.
3. **Report** (docs/agents/reports/register-sweep-7.md): every passage read with its outcome; the new or changed
   provisional entries in full for the user.

Parallel sessions: gaps-fixes-6 (the Land Equilibrium rider queue, the Lightstall Inquisitor ordering). Merge the
branch before landing; re-run the every-card sweep (`--names`) for any card a fix here touches.

Regenerate with `mtg-tools interpretations --write`. `cargo test --workspace` passes; yield row; follow worker.md's
one-item-per-session rule and notify the coordinator.
