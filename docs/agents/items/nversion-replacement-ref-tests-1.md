# nversion-replacement-ref-tests-1: two reference behaviours no test pins

DONE Dec 23 by replace-ref-update (8164cb9).

WHY: nversion-replacement-4's review (Dec 12; docs/agents/reports/nversion-replacement-4.md,
"Review") mutated each construct the clean-room agent added to `crates/mtg-replace-ref`
(16 mutants). 14 fail a test; two don't, though what they change is behaviour the rules
decide. The constructs are right as they are: only the tests are missing. They must be
written by a clean-room agent (the clean-room rule in `crates/mtg-replace-ref/README.md`:
from the CR, the rulings and Oracle text only; it may read `crates/mtg-replace-ref`,
`data/` and `crates/mtg-data`'s macros, never `crates/mtg-engine`, `crates/mtg-replace-compare`,
other `*-ref` crates, `docs/interpretations` or `docs/agents`, this file included): the
coordinator gives it the "Work" section below, which is in rules terms only.

## Work (tests in `crates/mtg-replace-ref/tests/reference/`, citing the rules and rulings)

1. **Counters on a card moving between two zones other than the battlefield.** CR 122.2:
   "Counters on an object are not retained if that object moves from one zone to another.
   The counters are not “removed”; they simply cease to exist. See rule 400.7." A card in
   exile with time counters on it (suspend, CR 702.62a) that is put into its owner's hand,
   or into a graveyard, has no counters there; if a replacement effect changes where it
   goes to exile "with a void counter on it" (Dauthi Voidwalker: "If a card would be put
   into an opponent's graveyard from anywhere, instead exile it with a void counter on
   it."), it has the void counter only. (README reading 21 states it; the existing tests
   only move cards with counters off the battlefield.)
2. **Only the effect of Vorinclex, Monstrous Raider that applies is chosen among.**
   Vorinclex: "If you would put one or more counters on a permanent or player, put twice
   that many of each of those kinds of counters on that permanent or player instead. / If
   an opponent would put one or more counters on a permanent or player, they put half that
   many of each of those kinds of counters on that permanent or player instead, rounded
   down." Rulings (2021-02-05): "Vorinclex cares deeply about who is putting the counters on
   the permanent or player to determine which of its two last abilities applies." and "If a
   permanent enters the battlefield with counters on it, the effect causing the permanent
   to be given counters may specify which player puts those counters on it. If the effect
   doesn't specify a player, the object's controller puts those counters on it." CR 616.1
   and 616.1e: a choice is made among the effects that would modify the event. An
   opponent's permanent entering with counters that opponent puts is modified by the second
   ability only: the first isn't applicable, so no choice between the two is offered (no
   decision is recorded, whatever a policy would answer), and the counters are halved once.
   (The existing test checks only the numbers, which would be the same if the first
   ability were also offered and did nothing.)

Acceptance: each test fails if the behaviour it pins is broken (the reviewer mutates it);
`cargo test -p mtg-replace-ref` passes; no change to `src/` is expected (if one turns out to
be needed, the README's readings say why).
