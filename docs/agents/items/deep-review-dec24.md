# deep-review-dec24: readings settled from outside sources, and one bug

The user, Dec 24: "Can you run deep review on all open questions for me? I want to skip any that are answerable from outside sources". Each open reading was researched by an investigator who wasn't told our answer, then
checked by a skeptic. These are settled. For each entry: status "decided", and in Decision "Settled from outside sources, Dec 24" (never "decided by the user"; the user can overrule any of them), the sources below added (open
each link and check the words before quoting it), and any "nothing found" taken out. Tests cite the new rulings where they exercise them. No engine change but where it says so. CI = https://www.cranial-insertion.com/article/<n>;
JF = https://apps.magicjudges.org/forum/topic/<n>/; NG = https://groups.google.com/g/rec.games.trading-cards.magic.rules/c/<id>; wz = https://archive.ormos.uk/en/articles/; Bluesky posts by id (Tabak wotcmatt, Dunks wotcjess, .bsky.social).
Never cite tumblr.com or tappedout.net (their robots.txt shut out Anthropic's crawler); RulesGuru by id only, never its text.

## The bug: 702.16n (Spectra Ward)
`exempts` in crates/mtg-engine/src/kw/protection.rs lets any Aura become attached to a creature with "This effect doesn't remove Auras." 702.16n speaks only of Auras not being put into graveyards by the state-based action, so only an
Aura already attached is exempt; another can't become attached (Sun Titan, Light-Paws). Auras entering together with Spectra Ward stay legal. Tabak, Sep 23, 2025: "The exception seems to cover only Auras that are already there." The words
"can legally enchant that creature and" were in the rule from Jan 2015 to Nov 2020 (https://api.academyruins.com/cr/trace/702.16n), so Long's yes of 2014 (JF 11050) and Stack Exchange 36903 are of their time; against, after the change:
CI 3738 (Mar 14, 2022). About 85%. A fix, a test and an entry with both sides; check the other "doesn't remove" cards (White Ward, Floating Shield, Tattoo Ward, Flickering Ward, Benevolent Blessing) and the settle reference.

## Settled entries (all as the engine has them)
- 80 `duration-ended-by-its-own-effect` (88%): NetRep DeLaney on Old Man of the Sea itself, Apr 30, 2000, NG PTEO7Xiks-o, and May 18 and June 24, 2000 (JMKKLOk36rI, a1sy5-z1a_g); how 611.2b's cut-off came to be the moment the effect would first be
  applied (Feb 2002). Against: a report in the first thread of "a recent ruling" the other way.
- 81 `triggers-put-on-the-stack-one-after-another` (93%): NetRep Rune Horvik, Saturday School, Sep 27, 2003 (wz saturdayschool/2003/09-27-saturday-school-45), with Barclay on who makes rulings (wz askwizards/2003/06-02-ask-wizards-june-2003); rulings on Kazuul (2010-03-01)
  and Deathbringer Liege (2008-08-01); Carter, wz saturdayschool/2006/07-01-out-for-summer-out-forever.
- 83 `cornered-market-names-the-card-played` (98%): a Gatherer ruling on Vesuva of 2006-10-15, dropped in 2021 without being contradicted: "Cornered Market won’t prevent Vesuva from being played (unless there’s a Vesuva on the battlefield copying nothing), since
  you play it before it becomes named something else." (https://github.com/sgtFloyd/mtg-db, data/sets/tsp.json; `ruling!` can't cite it.) Clone other repositories only through add_repo.
- 84 `x-of-a-copiers-spell-isnt-a-copied-abilitys-x` (97% counters, 90% cards): Shadows over Innistrad Update Bulletin, Apr 7, 2016 (Altered Ego with X = 5 as Hangarback Walker: five counters); the ravenous rulings of 2022-10-07 and 2024-07-26; Shiffrin, Guilds of
  Ravnica (Sep 28, 2018) and Throne of Eldraine (Sep 27, 2019) changes; CI 3126. No source has the draw itself.
- 85 `aura-judged-as-it-would-be-on-the-battlefield` (90%): 614.17d; Teferi's Time Twist ruling 2019-05-03; Tabak 2024 and Mar 15, 2025 (3lkgn7a4yvc2a); RulesGuru 851 (its row in docs/rulesguru/index.tsv too). Under Alternatives the four old answers the
  other way (DeLaney, NG cwPPxzImlig 2001, 3HITiZlAEYc 2003), lapsed with the Ixalan change of Sep 2017. Take Painter's Servant out of Affects (it colors spells and cards too).
- 86 `already-on-the-battlefield-isnt-put-onto-it` (93%): CI 1037, Stack Exchange 49031, RulesGuru 5768, Animate Dead ruling 2016-06-08, Yarok 2019-07-12.
- 87 `replacement-effects-modify-an-exchange-of-zones` (88%, by structure): 701.12d "work the same as other" exchanges; CI 245, 2465, 3230, 4413; rulings on Magus of the Mirror, Soul Conduit, Axis of Mortality, Profane Transfusion, Mister Negative.
- 88 `volraths-shapeshifter-over-volraths-shapeshifter` (92%): NetRep DeLaney on this board, NG jkPpkdpnnMs (June 3, 1998), 2002 and 2003; Marcelais 1998 and Judging For the Win "No Mercy 3" (Dec 17, 2016, no byline): two abilities. RulesGuru 3137 differs.
- 89 `text-changes-dont-depend-on-each-other` (88%): 613.9's example; rulings on Melira (2011-06-01) and Earthbind (2004-10-04); CI 6, 177, 3280. Against: Long on Necrotic Ooze and Yixlid Jailer (JF 34692), DeLaney 2000 (NG o8WnO2fHmWM).
- 90 `state-trigger-one-at-a-time`, that it triggers once (92%): Shiffrin on City in a Bottle "(Functional)", wz feature/2020/01-10-oracle-changes; Stephenson on Bomb Squad, NG vzzV-0z5ryU. Who picks the creature has no source: 603.7b by analogy (say so).
- 91 `state-trigger-never-put-on-the-stack-triggers-again` (90%): the rulings' "while the ability is on the stack" (Bronze Bombshell 2006-05-01 and others); the rule of 1999-2003; Carter, wz saturdayschool/2005/09-10-two-weeks-until-ravnica; CI 438, 2767.
  Against: 603.8's letter, CI 1471.
- 95 `another-target-than-the-triggering-object` (96%): rulings on The Lord of Pain (2024-09-20) and Farrel's Mantle (2011-01-25); CI 4273; Protean Thaumaturge (2020-01-24) as the contrast.
- 97 `replaced-spell-or-ability-exiles-the-permanent-too` (87%, by structure): umbra armor with Karmic Justice; Firesong and Sunspeaker 2018-04-27; NetRep Long, JF 34839 (May 10, 2017); DeLaney, NG 0AMw-AarGuY (Oct 28, 2002).
- 99 `soulbond-pair-ends-as-either-creature-phases-out` (96%): CI 3577 (June 28, 2021), this case.
- 100 `manifested-card-is-a-creature-card-as-it-is-on-the-battlefield` (91%): same answer for Grist, but the ground is wrong: the *printed* types count, type-changing effects ignored, its own too, so a manifested Thassa or Heliod can be turned up whatever the
  devotion (CI 1545, 1515; Grist CI 3656). Retitle and reword; add a test with a God; RulesGuru 4200 becomes answered. The code already does so.
- Lich and Infernal Denizen, all or nothing (95%): 118.12 and Egon's ruling (2021-02-05), noted where the register lists them.
- 78, loops that can be done at once: `for-each-tokens-counters-life-one-event` stays decided by the user; add 608.2f, Tempting Contract (2021-04-16), Wurmquake, Clone Legion and Mirror March, Tabak Feb 27, 2025 (3lj5vfzdobk2t).

## Sources only (the reading stays provisional)
- 82 `could-produce-from-a-card-the-unpaid-cost-would-mill` (75-80%): CI 170 and Ask Wizards, Apr 2008. 94 `die-modifier-once-for-each-die-rolled` (85%): the card's ruling's "a 0 or a 7" against Snickering Squirrel's "83", 706.2a, String of Disappearances 2019-06-14.
- 96 for Grizzly Bears (88%): Rise from the Grave's ruling 2018-07-13, Imposter Mech's of 2022-02-18 ("It won't gain those subtypes if it is later crewed."), which also support `subtypes-removed-with-a-card-type-stay-removed-once-it-returns`.
Not here: 101 (items/mana-payment-question.md) and conjure (deferred by the user, docs/DEFERRED.md).

## Decided by the user, Dec 24 ("Agree with all five"; rows 104, 102, 98, 103 and 78 of user-decisions-dec23.md): change the engine, tests and entries
1. **104: a returned permanent that isn't a creature as it enters never gets the creature type.** Take `returned-permanent-is-the-type-whenever-it-can-be` back into `subtype-gained-only-if-it-corresponds-as-the-effect-begins` (what the user decided on
   Nov 19), for "is" (611.2e) as for "becomes"; merge or retire `type-given-on-returning-goes-with-the-creature-type` (the Copter now never is one; the Bears as before). The types it has as it enters are those with its own abilities and the static abilities
   that apply to it then (611.2e, 613.7n, 614.12: a God with enough devotion is a creature and becomes a Zombie, and keeps following its card types afterwards). `is_as_it_enters`, `with_mods` (actions.rs), `subtype_still_valid` (layers.rs); the tests of
   tests/rulings/subtype_gain_as_effect_begins.rs that pin the old answer; the layers reference already checks 205.3d as each effect applies (its reading 11): rerun layers-diff and remove the known difference. Sources: Ghouls' Night Out ruling 2021-09-24
   ("those permanents won't be Zombies, but they will gain decayed."); Tabak, Mar 28, 2026 (3mi5evxxsyk2p) and Sep 24, 2025 (3lzm437tf622t); Glasspool Mimic 2020-09-25; Shadow Puppeteers 2023-09-01; 208.3a as the contrast for power and toughness.
   For the old answer: CI 1082 and 613.7n (a God whose devotion rises; no official source names one).
2. **102: a replacement effect's own ability doesn't exile.** `EXILED_BY_YOURS` and the others (trigger_events.rs), `EtbInfo::exiled_by`, `TurnHistory::exiled_by_replacement`: the resolving spell or ability whose event was replaced exiles, whoever controls the
   replacement effect; a state-based action, combat damage and a cost: nothing. Also a replacement effect that a resolved spell left (Magma Spray) and a finality counter. Check what else came to use these (linked abilities, 607.2b, stay as they are). Sources:
   umbra armor's ruling (Felidar Umbra 2024-06-07, with Karmic Justice's form), Long JF 11458, Stack Exchange 56129; for the old answer 614.14, 607.2b, 614.16 and the Oracle changes of Apr 20, 2021.
3. **98: a cost doesn't exile (kept).** Status decided. For: Hero's ruling 2021-06-18 ("for any reason" of cards from hand, "if you controlled the spell or ability that exiled them" of permanents), the June 2021 Oracle changes, Tajuru Preserver 2010. Against:
   118.1, DeLaney, Mar 14, 2002 (NG z7uvIb5JqBI). A rules manager's statement of 2021 is reported by forum threads seen only through search: say so.
4. **103: a cost "causes".** `CAUSED_BY_SPELL_OR_ABILITY`, `CAUSED_BY_OPPONENTS`, `CAUSED_BY_EVENT_PLAYERS`: while the cost of a spell or ability is paid, that spell or ability causes what the payment does, with what replacement effects make of it (a mana ability's
   too: 109.4a). Every "a spell or ability [you control / an opponent controls] causes" card (Sahir, Firesong and Sunspeaker for spells, Psychogenic Probe, Widespread Panic, Sacred Ground, Guerrilla Tactics: an opponent's, so a cost you pay for your own spell never
   triggers it). "An effect" (Library of Leng) and the active verbs (item 3) stay without costs. Sources: Dunks, Aug 11, 2026 (3mst4m652l22f); Firesong's ruling 2018-04-27; against, as it was read before: Guerrilla Tactics and Psychic Purge 2004-10-04.
   List the cards whose play changes; check that no combo becomes a new endless loop in the sweep.
5. **78, loops with a draw (kept).** One draw instruction, then one creation; "Unresolved by Wizards" in the entry with both sides: for, Tabak Feb 19-20, 2025, June 26 (3lsjzo5tio22n) and 28 (3lsncbsu4722w), 2025, Dunks on Braids, Feb 20, 2026 (3mfdcrygxu22g) and
   Mar 10, 2026 (3mgpqvx2y6k2d), Alms Collector 2017-08-25, Decoy Gambit 2020-04-17; against, Dunks on this card, Aug 2, 2026 (3ms4ptrpyuc2d), 608.2f's Soulfire Eruption example, Chaotic Transformation; last word, Aug 3 (3ms5jxooz7226): "One of these answers
   is probably wrong." Starving Revenant (docs/agents/engine-gaps.md) no longer waits: it follows this.
6. **79 (kept):** status decided; "Unresolvable by the current rules" in the entry, both sides: for, 702.30a's echo wording and Wizards' own explanations of it (wz saturdayschool/2004/03-20-saturday-school-70, wz feature/1999/12-22-the-delphi-test-1);
   against, Long, JF 10528 (June 10, 2014), CI 356 and 393 on the Werewolves after a restart, RulesGuru 5149. RulesGuru 303 is this case.
7. **92 (kept):** status decided. Add 115.3, Tabak's May 2011 bulletin (wz feature/2011/05-04-may-2011-update-bulletin-2: "You can't change all six targets of Hex to Spellskite, for example."), CI 1735; against, the Scourge FAQ
   (wz faq/2003/05-19-scourge-frequently-asked-questions: "Reselecting a target at random doesn't trigger any abilities that trigger on choosing targets").
8. **93 (kept, against the letter of the rules):** status decided, "Unresolved by Wizards" in the entry, with the user's reason ("otherwise the card would not work"). The strict reading and its sources under Alternatives: 118.3, 118.12, Tabak, Apr 6, 2026
   (3mis3nfjboc2x, 3mis3w5svyk2x), Haese under CI 1392 (Sept 8, 2014).

## Done, Dec 25
All of it. The user's answers are in the engine (102, 103, 104, and Starving Revenant for 78), 702.16n is fixed with a new provisional entry (`doesnt-remove-auras-exempts-only-those-attached`), and every entry has its sources. 82 and 94 stay provisional.
Not opened: Stack Exchange (robots.txt) and judgingftw.com (a bot challenge); Tabak's 2024 post named for 85 wasn't found. For the user, if they want: Arixmethes, Slumbering Isle returned as a Zombie (a note in `characteristics-layers.md`'s entry for 104), which they weren't asked about.
