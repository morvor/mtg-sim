# deep-review-dec25: items 105 to 116, settled from outside sources or waiting

Same rules as deep-review-dec24.md (read its head: status words, abbreviations, sites left alone; also slightlymagic.net). Start it after deep-review-dec24 has landed. The user's answers are at the end.

## Settled from outside sources, Dec 25 (record each entry as decided that way, with the sources; open each link before quoting it)
- 105 `flagbearer-that-cant-be-paid-for-stops-the-spell` (88%; with no targets 85%, which follows from the user's answer 66, `flagbearer-must-be-chosen-whatever-the-number`): 601.2c excuses only "can't be chosen" effects; Shiffrin on 601.2, July 3, 2019
  (https://magic.wizards.com/en/articles/archive/news/core-set-2020-comprehensive-rules-changes-2019-07-03); the 2001 FAQ correction, NG qj-wZtjJi9c. Against: 508.1d.
- 106 `tempt-with-discoverys-extra-lands-in-one-search` (88%): 701.23h; Dichotomancy's ruling (2007-02-01); Rules Tips, Nov 2013 (https://blogs.magicjudges.org/rulestips/2013/11/how-tempting-offer-really-works/); CI 1663 (the extra lands are one search); Tabak
  (3limcwq7syc2f), Dunks (3ms4skozol22d). Against: the 2013 ruling's "a number of times".
- 109 `noted-mana-excludes-cost-increases`, WHEN the player says it (91%; **an engine change**; the user's answer on what is noted stays): as they pay, like Jeweled Amulet (`jeweled-amulet-several-types`, decided Dec 23), not as the ability resolves. Long, JF 28576
  ("When you activate the ability, you'll have to note which mana you use to pay the 1 part of the cost"); Rulings & Errata, May 2001, NG 7rm4M6Ek46I. noted_mana.rs, `leave_out_increase`; an opponent who responds knows it.
- 112 `comparison-with-a-missing-object-is-false` (90%): Magic Online's patch note of Feb 27, 2024 names Soul Search with no card exiled (https://www.mtgo.com/news/mtgo-blog-02272024; by reference only); rulings on Cursed Scroll with an empty hand and Psychic Battle with an
  empty library; Tabak 2026. Against: Saturday School 35 (July 5, 2003) used 0 in a comparison.
- 113 `life-total-reduced-by-an-event-replaced-once`, that it looks at the whole event and applies once (88%): 120.4d's Worship example; Gottlieb, April 2010 bulletin (https://magic.wizards.com/en/articles/archive/feature/april-2010-update-bulletin-2010-04-13); CI 108.
- 114 `prevention-of-a-sources-damage-happens-for-each`, that it applies for each source and each opponent (92%): rulings on Djeru, With Eyes Open (2017-07-14), Battletide Alchemist (2008-04-01), Plated Pegasus (2006-09-25). Its "No ruling is about several
  opponents or sources at once" is wrong for this wording.
- 116 `a-costs-instructions-are-separate-events` (96%; one verb with several objects is one event 93%): Dunks (3mczpttz3i22m); Milne, JF 27428 and 44729; https://blogs.magicjudges.org/nametherule/rules-quiz-ecl/. Against: Tabak on cumulative upkeep (3mowdjupbgs2t).

- `doesnt-remove-auras-exempts-only-those-attached` (from deep-review-dec24, about 85%; told to the user as settled on Dec 24, not objected to): status decided, "Settled from outside sources, Dec 24". Its text already has both sides.

## Sources only (strong leans, kept provisional)
- 108 `sentences-after-a-delayed-gain-of-control` (90%): Giant Slug's ruling; against, Elemental Appeal (2009-10-01), where the time phrase comes last. 111 `delayed-ability-created-with-nothing-to-do` (88%): Oblivion Ring's "will trigger and do nothing"; against, Cauldron
  Dance (2004-10-04).

## Decided by the user, Dec 25 (rows 107, 110, 113, 114, 115 of user-decisions-dec23.md; quote the words there)
- **110 `controls-the-most-with-none`: an engine change.** A player who controls none doesn't control the most: nobody investigates (No Witnesses with no creatures). Status decided, with the register field "Unresolvable". For: Custodi Squire and Council's
  Judgment (2017-06-13) on votes, https://magic.wizards.com/en/articles/archive/feature/double-masters-release-notes-2020-07-31. Against: Tectonic Hellion (2019-08-23), CI 3431 and 3454; 609.5. `choice_grammar.rs`; retitle the entry; check Tectonic Hellion,
  Hooded Horror and Gor Muldrak ("the fewest": zero does count there, nothing changes) and turn the test of other_engines_xmage_2.rs round.
- 107 keep: decided. 615.7, 616.1 and the user's answer 31 (entering creatures); the Amonkhet bulletin (Apr 28, 2017).
- 113, second half, keep (ends at 3): decided. Judging FTW (https://blogs.magicjudges.org/ftw/2014/07/08/replacement-effects-2014-07-08/), RulesGuru 4760. Against: the gain isn't a reduction (5).
- 114, second half, keep (an event for each): decided, "Unresolvable". For: 615.5, CI 330. Against: CI 3011, Vizier of Remedies (2017-04-18). Name The Wise Mothman under Affects, and test it (it triggers twice).
- 115 keep: decided. The payment question of items/mana-payment-question.md must fit with it (one question, not two).
