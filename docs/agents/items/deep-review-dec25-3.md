# deep-review-dec25-3: items 123 to 128

Same rules and abbreviations as deep-review-dec24.md, -dec25.md and -dec25-2.md. Goes with -dec25-2. "Settled from outside sources" is never "decided by the user". 123 and 124 wait for the user: do them only once their answer is below.

## Settled from outside sources, Dec 25
- **128, Magma Pummeler: an engine change (96%).** It deals as much damage as counters were removed, not as much as was prevented (13 damage, five counters: 5). Rename the entry `that-much-damage-of-magma-pummeler-is-the-damage-prevented` and turn its decision round. Wizards' Japanese edition of the same release note says "damage
  equal to the number removed" (取り除いた個数と等しい点数のダメージ, page 37, https://media.wizards.com/2021/downloads/VOW_Release_Notes/JP_MTGVOW_ReleaseNotes_20211111.pdf), as does the printed Japanese card (https://gatherer.wizards.com/VOW/ja-jp/169/magma-pummeler). Same shape: Ashling the Pilgrim's ruling (2023-07-28, "That
  much damage" refers to the counters removed); Phyrexian Vindicator and New Way Forward say "When damage is prevented this way" where that is meant; Nathan Long, Cranial Insertion, 2021-12-06 (https://www.cranial-insertion.com/article/3682), 5 damage and 3 counters. Against: the English ruling of 2021-11-19, "it will still deal that
  much damage", names no number. Damage that can't be prevented still removes counters (Bloatfly Swarm, 2024-03-08), and their number is the amount. Code: `crates/mtg-engine/src/oracle/patterns/results_5.rs` (`when_counters_removed_this_way`); the test in `c5_results.rs` (Lightning Bolt on two counters: 2, not 3). Keep citing the ruling.
  Look for other cards where a reflexive trigger's "that many/much" could mean two numbers.
- **126 `cards-drawn-this-way-whoever-drew-them`: as the engine has it** (95% Read the Runes, 88% Ancient Excavation). Onslaught FAQ (https://archive.ormos.uk/en/articles/faq/2002/09-25-onslaught-frequently-asked-questions), Saturday School #17 (https://archive.ormos.uk/en/articles/saturdayschool/2003/03-01-saturday-school-17), Tabak,
  Dec 8, 2026 (https://bsky.app/profile/wotcmatt.bsky.social/post/3n466d5hhek2y, not tagged as official), Explosion of Riches' ruling. Against: Ancient Excavation's "you actually drew". Its clause on "if you don't draw a card this way": Tabak, Oct 28, 2026, on B'Elanna Torres with dredge, #WotCstaff
  (https://bsky.app/profile/wotcmatt.bsky.social/post/3myvyqtti2s2c, "means exactly that"), agrees with the engine; Jess Dunks, Oct 30, 2024, on Mr. Foxglove (118.12: only whether you started to draw) doesn't, and is seen only as a screenshot (https://bsky.app/profile/jseakle.bsky.social/post/3n53iugakac2m). The newer answer is followed; name
  both, there and in `put-a-card-this-way-asks-where-it-went` (decided by the user; its answer stays). Test with dredge or Underrealm Lich.
- **127 `counters-of-several-kinds-put-at-once`: as the engine has it, both halves** (96%, 94%). Vorinclex, Monstrous Raider and Innkeeper's Talent ("one or more counters ... of each of those kinds"); Cranial Insertion 2479, 4021, 3937; Tabak, June 28, 2025 (https://bsky.app/profile/wotcmatt.bsky.social/post/3lso7ueuwjk2w); Alms
  Collector's ruling (2017-08-25). Not Tabak's post of Feb 19, 2025. Drop the mtgsalvation link.
- **125 `an-if-about-the-cards-of-one-permanent-is-asked-of-each`: as the engine has it** (91%): only the Spirit gets a counter. The rule's first wording, "those actions are taken upon each of them" (https://archive.ormos.uk/en/articles/feature/2016/07-08-eldritch-moon-release-notes); Ikoria's release notes on Essence Flux's kind of effect;
  Cranial Insertion 4331. Likely only (60%), say so and leave it provisional: when both cards qualify, Splash Portal's "draw a card" happens once.

Done, Dec 30 (branch wip/deep-review-dec25-3). 123 and 124 weren't touched: they wait for the user.
- **128**: the entry is now `that-much-damage-of-magma-pummeler-is-the-counters-removed`; the engine changed, the test turned round and joined by two (damage that can't be prevented; several sources at once: one prevention and one trigger, 510.2, 615.13).
- **The pool, for "that many/much" of a reflexive trigger** (every card with "When you do" or "When ... this way"). Two engine bugs, both fixed:
  - *Craig Boone, Novac Guard*: "has Craig Boone deal that much damage to them" was the number of attackers; it's the damage he would deal the creature, his quest counters.
  - *Augusta, Order Returned*: the nonland cards exiled were counted as the reflexive ability resolved, so one that had left exile since wasn't counted; they are counted as it triggers.
- The rest are as they were, with the number the engine uses: *Seasoned Cryomancer* the nonland cards discarded; *Borborygmos and Fblthp* (twice), *Loamcrafter Faun*, *Miasma Demon* the cards discarded; *Specter of Mortality* the cards exiled; *Nyssa of Traken* the artifacts sacrificed, for the targets and the draw (ruling
  2023-10-13); *Yotia Declares War* the artifacts tapped; *Swashbuckler Extraordinaire*, *Ravenous Rotbelly* the permanents sacrificed; *Territorial Aetherkite* the {E} paid; *Leyline Tyrant* the {R} paid; *Hawkeye, Master Marksman*, *Tranquil Frillback* and the five Adversaries the times the cost was paid; *Phyrexian Vindicator*, *New Way Forward*, *Samite
  Ministration* the damage prevented; *Surtland Flinger* twice the creature's power; *Unleash the Inferno* the excess damage; *Black Panther, Wakandan King* (an "if", not a trigger) the counters taken off the land. Two had a second number in reach and are registered: `twice-that-many-of-an-adversary-is-the-times-paid` (decided, the
  Japanese card) and `counters-moved-are-those-taken-off` (provisional: no source).
- **127, 126, 125**: settled with the sources above, each opened. The Splash Portal point is the entry `one-card-drawn-though-both-cards-of-the-permanent-qualify` (provisional, 60%). Cranial Insertion 3937 shows one trigger for six counters of *one* kind only, and 4331's "any further instructions are applied to each card
  individually" speaks rather against drawing once; both entries say so.
- Not done: `docs/verified-cards.tsv` keeps its tiers for Magma Pummeler, Craig Boone and Augusta until the next refresh.

## For the user (asked Dec 25)
- **123 `madness-card-found-only-where-its-ability-put-it`**: recommended to change (67%): found once the madness ability has resolved, whoever moved the card; not before. Either way the entry's "The exceptions of 400.7 are each for a move by the ability or rule they name" isn't true of 400.7k. Sources: the bulletin of Apr 28, 2017
  (https://archive.ormos.uk/en/articles/feature/2017/04-28-amonkhet-update-bulletincomprehensive-rules-changes); Shadow of the Grave's ruling (2017-04-18); Nathan Long, May 4, 2017 (https://apps.magicjudges.org/forum/topic/34954/); Tabak, Sep 18, 2025, on mayhem (https://bsky.app/profile/wotcmatt.bsky.social/post/3lz3l2gzxg22h),
  with r0b0am's unanswered question under it. Against: 702.35a's two outcomes; Trickbind's ruling (2006-09-25). Drop the mtgnexus link.
- **124 `mana-made-at-once-capped`** (a policy): recommended to keep.
