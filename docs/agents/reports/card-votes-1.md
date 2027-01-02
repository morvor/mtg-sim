# card-votes-1: four projects' structured cards beside ours

Item: `docs/agents/items/outside-sources.md`, "card-votes-1". Forge's card scripts, mtgish's and Parun's card data and phase.rs's parsed
cards were compared with our compiled cards, and the places where two or more unrelated ones disagree with us were read. Each was decided
from the Oracle text, the rulings and the CR. This report holds the results of the implementer and of the review.

**Result: 18 misreadings of ours on 56 cards, all fixed, and two engine errors met on the way.** The leads the method reports gave three of
the misreadings. One more lay in a lead it only reports on request, ten behind what it leaves out, and four came from searching our
compiled cards for certain forms. 21 of the 56 cards were in the verified tier.

**So "the yield is near zero" is true of the method's leads, not of our cards.** After the first two misreadings the leads gave one more,
and a second run over the same cards isn't worth it. But the method finds 19 of 103 old misreadings, and the review went on finding some
where it read one form of ours in all cards beside the texts. Cards read at random gave nothing any more: of 152 cards that only compile,
each read whole, none was wrong, so that under 2% of those 3,141 still are (at 95%). What's left is in the last section.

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
may share habits of misreading. Parun's notes say that it finds cards to test with phase.rs's tests and takes nothing from Forge.

## Method

`mtg-tools card-votes` (how to run it: `docs/card-votes/README.md`) reads the four sources and ours into the same facets for each ability:
the event of a trigger, whose and on what, the intervening "if", the zone; targets with their number and restrictions; cost parts; the
kinds of effects and for each who, on what, how much, whether optional and whether delayed; durations; whose turn a condition means;
keywords gained and lost; power and toughness changes; tokens.

It doesn't use `forge-compare`'s `Summary`, as the item proposed. That has no way to say "not known" for one field, and abstaining is
what this comparison depends on: each facet here can be *open* (what it has counts, what it lacks doesn't), and a construct a reader
doesn't know opens what it could touch.

Abilities are aligned by what they have in common, so order and splitting don't matter. A lead is a facet on which two groups differ from
us: rank 1 if they have the same token that we lack, or both lack one that we have, and no other source of their groups sides with us;
rank 2 if they only differ. 21 mapping rules, added class by class until what remained could be read, drop differences that are nearly
always ways of writing. With the two abstentions (something a reader doesn't know; an ability nothing is compared with) they decide what
can be found, so each can be switched off (`--without`), and the README's table says what each hides and how much of that was read.

## Counts

| | Forge | mtgish | Parun | phase.rs |
|---|---|---|---|---|
| faces compared (of 33,569) | 32,092 | 32,680 | 33,503 | 33,308 |
| left out, other Oracle text | 1,443 | 0 | 0 | 0 |
| abilities aligned / not | 40,506 / 2,883 | 40,752 / 4,743 | 43,127 / 3,000 | 43,477 / 2,480 |
| facets compared | 308,075 | 323,853 | 342,437 | 335,073 |
| facets that differ, after the rules | 2,557 | 1,607 | 2,513 | 4,198 |

31,001 faces have all four sources, 2,447 three, 121 two or fewer. The 389 cards that phase.rs parsed with warnings were left out. The
1,988 that it marks as misparsed, each in one respect, were meant to be left out too but never were (the mark is a word, and the reader
looked for `true`). They stay in: 30 rows of the index need their vote, one of them Catastrophe's.

Leads went from 8,644 in the first complete run to 411 as rules were added. The review narrowed three rules and made conditions tell whose
turn they mean, which brought 33 more, all read, none a misreading; with the fixes that makes 433 now: 373 of rank 1, 60 of rank 2. Most
are filters (139), optional or conditional parts (59) and the number of abilities (54). Another 309 (rank 3) show only where mtgish and
Parun, who have one vote, are divided.

What was read: the implementer about 1,900 leads; the review all of rank 1 to 3, and behind the rules and abstentions about 4,900 more
differences (the table in the README has them by rule), from each narrow rule all or nearly all, from the wide ones those the sources agree
on and samples with their seeds. Where a misreading was possible our compiled ability was read, not only the facets.

| The index | rows |
|---|---|
| `our-bug`: leads that led to a fix | 20 |
| `sources-wrong`: a source misreads the card, each checked in its data | 11 |
| `representation`: both sides mean the same, or our reader sees only a part | 397 |
| `judgment` | 0 |
| `out-of-scope`: not a card we compile | 25 |

## The misreadings

Tests are in `crates/mtg-engine/tests/rulings/card_votes_1.rs` unless said otherwise; each fails without its fix.

| What we read wrong | Cards | How it was found |
|---|---|---|
| "Equipped creature", "enchanted artifact" without an article meant any equipped or enchanted permanent in some triggers, costs and statics, not the one this is attached to (CR 301.5f, 303.4m) | Betrothed of Fire, Bilbo's Ring, Bloodfire Infusion, Hedron Blade, Infiltration Lens, Oppressive Rays, Power Artifact, Reaper's Talisman, S.H.I.E.L.D. Spy Kit, Seraphic Greatsword, Serra Bestiary, Shield of the Righteous, Sigil of Valor, Strong Back | leads |
| "Target creature and all white Auras you own attached to it": only a creature its caster owns could be the target | Word of Undoing | lead |
| "When this creature leaves the battlefield this turn, sacrifice that creature": that creature was the one that had just left (603.7c) | Phantasmal Mount | lead, first taken for a way of writing |
| "A card with the same name" could be any card with a name (201.2a) | Mimeofacture | rank 3 |
| The artifact was destroyed only if its ability was countered, which the text doesn't ask (608.2c). Test: `cards/basic_effects_counter.rs` | Ouphe Vandals | rule `may-words` |
| "Lands destroyed this way can't be regenerated": said of its creatures alone (701.19c) | Catastrophe | rule `words` |
| "A card milled [or discarded] this way" was looked for in the graveyard only, not where a replacement effect had put it (400.7j, 701.17c) | Avatar Destiny; The Cyber-Controller; Grub's Command; Mind Roots; Random Encounter; Summons of Saruman; Terra, Magical Adept; Vivien on the Hunt; Zoological Study | rule `words` |
| "You may put that creature on top ... instead": declining left it on the battlefield (608.2c) | Whirlpool Whelm | rule `open` |
| "None of those creatures attacked you", "any of those creatures have power ...": attackers that had left didn't count (608.2h) | Firemane Commando; Squall, Gunblade Duelist | `open`; a scan for the same form |
| "Mana value less than or equal to the number of void counters on it": the counters on each object, not on the Sphere | Sphere of Annihilation | rule `open` |
| "By a source of your choice": every source's damage was redirected (609.7a) | Oracle's Attendants | rule `open` |
| "If you do, choose a land you control. Then search ...": the search was made even if nothing was paid | Canoptek Wraith | rule `open` |
| "A creature card and/or a land card" had to be both | Green Sun's Twilight | rule `open` |
| "You may cast it ... if it's an instant or sorcery spell", "if that spell's mana value is ...": asked of the card, not of the spell, which can be its Adventure (601.3e, 716.3a) | Beseech the Mirror; Bre of Clan Stoutarm; Breaching Dragonstorm; Galvanoth; Rashmi and Ragavan; Rashmi, Eternities Crafter; Solstice Revelations | our compiled forms, next to Canoptek Wraith's |
| "If a white creature dies this way": asked of the card in the graveyard, not of the creature as it last existed on the battlefield (608.2h) | Cinder Cloud | rule `open` |
| "Create a Treasure token if .... Otherwise, you may pay {X}. When you do, ...": creating the Treasure set off "when you do" as well (603.12) | Rose Room Treasurer | our compiled forms: what every "if you do" follows |
| "Each Skeleton you control ... gets +X/+0, where X is the number of other Skeletons you control": each counted itself, as "other" was other than the enchantment | Skeletal Swarming | our compiled forms: every amount that counts "other" objects |
| "The exiled card" of an ability that exiles one itself was also every card it had exiled before (400.7j) | Apple of Eden, Isu Relic; Cemetery Desecrator; Duelist's Flame; Identity Thief; Keldon Flamesage; The Key to the Vault; Kotose, the Silent Spider; Lobelia Sackville-Baggins; Rashmi and Ragavan; Resplendent Marshal; Synthesis Pod; Venom, Deadly Devourer | our compiled forms, next to those casts |

21 of the 56 cards were **verified**: ten of the Auras and Equipment, Ouphe Vandals, Bre, Breaching Dragonstorm, Galvanoth, Cemetery
Desecrator, Duelist's Flame, Identity Thief, The Key to the Vault, Lobelia, Synthesis Pod and Venom. Their round trip passed because it
writes the wrong reading with the right words too, other cards had exercised their structures, and no game failed. For Galvanoth's kind the
round trip's words now tell the two readings apart; "its mana value" and "that spell's mana value" are still the same to it. The forms
that Rose Room Treasurer and Skeletal Swarming had, which their words can't show either, now fail a round trip (`oracle/render/unsaid.rs`).

The comparison of every card's compiled abilities before and after each change shows no others: Nettlevine Blight and Last Voyage of the
_____ (unsupported because of its stickers) changed their form only, and Remove Enchantments lost a repeated condition. For each kind the
texts of all cards were searched for the same words and the compiled cards for the same form. The 141 cards that changed or that the two
engine errors below concern went through the every-card sweep without a failure, and the tiers were refreshed (none fell).

**Engine errors met on the way.** "Whenever ... during an opponent's turn" looked for the opponent within the controller's range of
influence, against the decided entry `range-combat-conditions-combined`; it had come in the day before with a fix of rulings-notes-4. And
a player told to untap a permanent they control (Hokori, Dust Drinker; Rising Waters; White Plume Adventurer) could choose an untapped one,
for which nothing happens (701.26b, 608.2d); so with tapping.

## How much the method can find

`--known` puts back 103 misreadings that were fixed earlier (`docs/ROUNDTRIP.md`'s table). 54 of them change a facet; **19 are reported**.
Of the three that `forge-compare-2` fixed, two would be (Say Its Name's zone, Zenith Chronicler's players); Oft-Nabbed Goat's wouldn't,
because "its owner" and "you" are the same value here. Why the other 35 are missed:

- a rule hides it (7): `absent` Sauron, the Necromancer and Tajuru Paragon; `paid-with` Lake of the Dead; `ctrl-own` Illicit Masquerade,
  Jackdaw Savior and Puca's Covenant, where the difference it hides isn't the misreading; several rules together Breath of Fury;
- an abstention hides it (11): a reader met something it doesn't know there, or nothing was compared with our ability. For most of them
  the lead would only say that another source has nothing there;
- nothing would show it (17): the sources share the misreading, or only one undivided group says something else.

With every rule off 26 are found, with the two abstentions off as well 36.

The kinds it finds are a wrong object, a wrong qualifier and a wrong "may" that every other reader gets right. What a value refers to, what
"the exiled card" is, what declining an "instead" does: all sources say these in ways their readers here leave open, or not at all.

## Errors of the sources

Seen while reading, not counted over all cards. The 11 rows marked `sources-wrong` were checked in the data, and all are phase.rs's (five
of them on cards it marks as misparsed itself):

- it drops a qualifier of a target: Scrap Welder's "less than X", Callous Oppressor's "that isn't of the chosen type", Murasa
  Sproutling's and Spellpyre Phoenix's kicker and cycling;
- it takes the wrong player or object: Fervent Mastery's opponent is the caster, Wishclaw Talisman goes to its controller, Goblin Festival
  to the controller of what it damaged, Soul Tithe is sacrificed itself, Vampiric Embrace's counter goes on the dead creature, Delirium taps
  the caster's own creature;
- it drops half of a zone (Mister Immortal).

Forge's, mtgish's and Parun's disagreements turned out to be their way of writing or our readers' coarseness wherever the data was
looked at. Nothing was reported to the projects.

## Readings

One new register entry, `the-card-an-ability-exiled-this-time`: decided, because the user decided the same question for a card that an
ability's cost exiled (`token-copy-of-a-card-the-cost-exiled`, Dec 24). No provisional ones, and no evidence against a decided reading. A
ruling on Galvanoth of 2011 is narrower than its text since there are adventurer cards (`docs/RULING_DISCREPANCIES.md`). Dire-Strain Rampage
was left as it is: "Otherwise" after an optional instruction also covers declining it, as the rulings on Fecund Greenshell say.

## What is left

- **One form at a time, in all our compiled cards.** That is what found the last misreadings, and it needs no other project: list every
  card whose compiled abilities have a certain form, each with its text, and read the list. Done here: every "if you do" and "otherwise"
  with the instruction before it; "this way"; "the exiled card"; comparisons made for each of several objects, or with an object that may
  not exist; targets that nothing refers to; an X without a visible value; "other" in amounts, and where the form lacks it; numbers the
  form lacks; durations; under whose control a card enters. Not done: whose "its" and "their" are, which zone and time a condition looks
  at, what "instead" replaces.
- The cards that only compile (`docs/verified-cards.tsv`), one by one, are worth less: a seeded sample of 152 (seed 20270102) held no
  misreading.
- What the wide rules hide and wasn't read: about 11,000 differences behind `absent`, 1,400 behind `open`, 2,300 behind `unaligned`. All
  behind `open` on which the three groups agree were read (705, one misreading); what is left there has two groups against us. The last
  240 read behind the three at random held no misreading.
- After a new set, a run over its cards, where our compiler has had the least checking and a wrong noun is likeliest.
