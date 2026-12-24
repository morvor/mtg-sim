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
Waiting for the user (don't touch): 78's loops with a draw, 79, 92, 93, 98, 101-104 of user-list-dec23.md, and conjure.
