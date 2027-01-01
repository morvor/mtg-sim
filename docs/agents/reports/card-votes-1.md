# card-votes-1: four projects' structured cards beside ours

Item: `docs/agents/items/outside-sources.md`, "card-votes-1". Forge's card scripts, mtgish's and Parun's card data and phase.rs's parsed
cards were compared with our compiled cards, and only the places where two or more unrelated ones disagree with us were read. Each was
decided from the Oracle text, the rulings and the CR.

**Result: two misreadings of ours, on 17 cards, both fixed.** About 1,900 leads were read; the 410 of the last run hold no further bug.
The check's own power is low (17 of 103 old misreadings found), so the small number says that the sources hold little more for this
method, not that our cards are right.

## The voting groups

| Group | Why |
|---|---|
| Forge | its own script language, written card by card; no sign of another source |
| mtgish + Parun | Parun's cards came from mtgish's |
| phase.rs | its own parser; see the caveat |

**Parun from mtgish.** Parun's history says so: commit `0565068` (Oct 23, 2026, "Translate mtgish card ASTs into card files") starts it,
`56d88dc` (Dec 22, "Read whole cards from their Oracle text and drop mtgish") ends it. Of today's 34,880 card files, by the commit that
added them: 15,242 by commits that name the translation or mtgish, 11,579 by others within those two months (some translated too), 2,955
before, 1,304 by a keyword import, 3,263 after mtgish was dropped, and 537 by Parun's own reader of Oracle text. Since Dec 22 that reader
has to reproduce every card, which corrects some of the translation. So at least 44% of the cards come from mtgish and the files don't say
which: one group for all of them.

**phase.rs.** It had a bridge that read Forge's scripts (`cf4a886`, `b00a131`, `3e79d3f`, March 2026), behind a switch, removed in
`a26ac79` (Dec 11, 2026), and an importer of mtgish as a second opinion, removed in `c96735f` (Aug 19, 2026). The published data has no
field of either left and comes from its own parser. That parser was corrected after comparisons with mtgish, so an error the two share may
have one origin. It is counted as a group of its own all the same: no card of it is generated from another source.

**mtgish** has its own grammar in Go. Its documentation calls its format similar to Forge's scripts; nothing shows cards taken from there.
None of the four uses our data, and we use none of theirs. Parun's and phase.rs's commits are largely written with language models, which
may share habits of misreading.

## Method

`mtg-tools card-votes` (how to run it: `docs/card-votes/README.md`) reads the four sources and ours into the same facets for each ability:
the event of a trigger, whose and on what, the intervening "if", the zone; targets with their number and restrictions; cost parts; the
kinds of effects and for each who, on what, how much, whether optional and whether delayed; durations; keywords gained and lost; power and
toughness changes; tokens.

It doesn't use `forge-compare`'s `Summary`, as the item proposed. That has no way to say "not known" for one field, and abstaining is
what this comparison depends on: each facet here can be *open* (what it has counts, what it lacks doesn't), and a construct a reader
doesn't know opens what it could touch.

Abilities are aligned by what they have in common, so order and splitting don't matter. A lead is a facet on which two groups differ from
us: rank 1 if they have the same token that we lack, or both lack one that we have, and no other source of their groups sides with us;
rank 2 if they only differ. The rest is mapping rules, added class by class until what remained had to be read.

One rule matters for what can be found: a token that only we have is dropped when the ability has words for it, and one that we lack when
it hasn't. `--all-tokens` turns the first half off: 1,322 leads instead of 410.

## Counts

| | Forge | mtgish | Parun | phase.rs |
|---|---|---|---|---|
| faces compared (of 33,569) | 32,092 | 32,680 | 33,503 | 33,308 |
| left out, other Oracle text | 1,443 | 0 | 0 | 1 |
| abilities aligned / not | 40,506 / 2,883 | 40,753 / 4,742 | 43,128 / 2,999 | 43,477 / 2,480 |
| facets compared | 307,993 | 323,780 | 342,365 | 335,000 |
| facets that differ, after the rules | 2,512 | 1,562 | 2,491 | 4,138 |

31,001 faces have all four sources, 2,447 three, 121 two or fewer. phase.rs marks 1,988 cards as misparsed and 389 with warnings; they
were left out.

Leads went from 8,644 in the first complete run to 3,952, 2,957, 1,310, 786, 441 and 410 as rules were added. Read: about 700 in the runs
before, all 786 of that run, the 382 of rank 1 that the textual rule hides, and what later runs brought up again.

| The last run's leads and those fixed | |
|---|---|
| (a) our bug | 8 rows, 2 misreadings |
| (b) a source misreads the card | 12 |
| (c) representation | 373 |
| (d) judgment | 0 |
| not a card we compile | 25 |

Rank 1 has 349 of the 410, rank 2 has 61. Most are filters (144), the number of abilities (54) and optional or conditional parts (39).

## The two bugs

**"Equipped creature" without an article.** "Whenever equipped creature attacks alone", "Sacrifice enchanted creature:", "Enchanted
artifact's activated abilities cost {2} less" compiled in some constructs to *any* creature with an Equipment or *any* enchanted permanent,
where CR 301.5f and 303.4m mean what this permanent is attached to. A second Equipment's wearer attacking alone drew cards for Bilbo's
Ring; Power Artifact made every enchanted artifact cheaper. Fixed with one phrase (`attached_object` in `oracle/phrases.rs`), used by the
combat triggers, sacrifice costs, sacrifice effects and the two kinds of cost and restriction statics that lacked it. 16 cards changed,
all read: Betrothed of Fire, Bilbo's Ring, Bloodfire Infusion, Hedron Blade, Infiltration Lens, Last Voyage of the _____, Nettlevine
Blight, Oppressive Rays, Power Artifact, Reaper's Talisman, S.H.I.E.L.D. Spy Kit, Seraphic Greatsword, Serra Bestiary, Shield of the
Righteous, Sigil of Valor, Strong Back. (Nettlevine Blight only changed form, and Last Voyage isn't supported because of its stickers.)

**Word of Undoing.** "Return target creature and all white Auras you own attached to it": "you own" was taken as said of the whole list, so
only a creature its caster owned could be the target. An owner after the last item is now the list's only together with a zone ("... from
your graveyard"). Remove Enchantments changed too: a repeated condition went away.

The tests are in `crates/mtg-engine/tests/rulings/card_votes_1.rs`; they fail without the fixes. The same file pins a doubt that turned
out to be unfounded: Vizier of Deferment doesn't return a creature it didn't exile.

## How much the method can find

`--known` puts back 103 misreadings that were fixed earlier (`docs/ROUNDTRIP.md`'s table). 72 of them change a facet; **17 are reported**.
Of the three that `forge-compare-2` fixed, two would be (Say Its Name's zone, Zenith Chronicler's players); Oft-Nabbed Goat's wouldn't,
because "its owner" and "you" are the same value here. Why the others are missed:

- the sources share the misreading, or only one group has it right;
- the difference is in something the readers leave open, or not compared at all (31 change no facet);
- the textual rule drops it. Without that rule the count is still 17.

Both bugs are of the kind the method is good at: a wrong object or a wrong qualifier that every other reader gets right.

## Errors of the sources

Seen while reading, not counted over all cards. The 12 rows marked `sources-wrong` were checked in the data, and all are phase.rs's:

- it drops a qualifier of a target: Scrap Welder's "less than X", Callous Oppressor's "that isn't of the chosen type", Murasa
  Sproutling's and Spellpyre Phoenix's kicker and cycling;
- it takes the wrong player or object: Fervent Mastery's opponent is the caster, Wishclaw Talisman goes to its controller, Soul Tithe is
  sacrificed itself, Vampiric Embrace's counter goes on the dead creature, Delirium taps the caster's own creature;
- it drops half of a zone (Mister Immortal).

Forge's, mtgish's and Parun's disagreements turned out to be their way of writing or our readers' coarseness wherever the data was
looked at. Nothing was reported to the projects.

## What is left

Nothing to rule on: no new register entry, and no evidence against a decided reading. No gap of the engine came up.

A second part isn't worth it as it stands: the last 1,100 leads read gave one bug. What could still pay: after a new set, a run over the
new cards only, where our compiler has had the least checking and a wrong noun is likeliest.
