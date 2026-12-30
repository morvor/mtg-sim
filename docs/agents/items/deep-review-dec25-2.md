# deep-review-dec25-2: items 117 to 122 and new evidence on item 72

Same rules and abbreviations as deep-review-dec24.md and -dec25.md. Goes with wizards-answers-1 (docs/agents/items/outside-sources.md) or any later register session; after deep-review-dec25.

## Settled from outside sources, Dec 25 (all as the engine has them)
- 117 `toughness-rather-than-power-as-though-greater` (88%): rulings on Loot, the Anomaly (2026-08-21) and Ghalta the Immovable; Dunks, Feb 10, 2026 (3mejjumhb2c2e). Alternatives: three times the toughness; three times the power; and the notes of Mystery Booster 2 on Narod ("that creature's controller chooses which
  effect applies", https://magic.wizards.com/en/news/feature/mystery-booster-2-release-notes; by reference only). Giant Ox and Interface Ace say "using its toughness rather than its power"; only Stoic Star-Captain says "2 greater".
- 118 `stationing-creatures-own-ability-ends-as-it-leaves` (94%): Goblin Furrier's ruling (2006-07-15, https://gatherer.wizards.com/CSP/en-us/82/goblin-furrier); 604.2, 611.3b. Not 604.7: read that way it would contradict the Warden's second ruling.
- 122, the note on Arixmethes in `returned-permanent-is-the-type-whenever-it-can-be` or where deep-review-dec24 moved it (92%, never a Zombie): Tabak, Dec 23, 2024, on Kaito returned by Valkyrie's Call (3ldynz5cpsk2s: "That looks correct. He enters as a creature during your turn."); 613.7n with its bulletin; the last
  sentence of Arixmethes' ruling. The note's "Nor does any speak of a permanent that is something else because of the counters it enters with" is wrong. Add a test with Kaito.

## Decided by the user, Dec 25 (rows 121, 119 and 72 of user-decisions-dec23.md; quote the words there)
1. **121 `permission-judges-defined-power-on-the-stack`: an engine change** ("go with the judge quiz here"). A permission to cast "creature spells with power or toughness 1 or less" from a zone looks at the card where it is, as casting begins (601.3), but for what 601.3a-f let a player take into account: choices (X, a face, a
   half, face down) and another set of characteristics are judged as before, on the resulting spell. So Tarmogoyf with one land card in the graveyard (2/3 there, 1/2 as a spell), Lhurgoyf and Boneyard Wurm with one other creature card can't be cast with Leonardo; what is small enough in the graveyard can. Take back rulings-oct26-1's
   fix 5 (commit 325229da) and turn its test `a_permission_for_small_creature_spells_judges_the_resulting_spell` round; keep its other fixes. The entry gets a new title, "unresolved by Wizards", and agrees with `flash-permission-conditions-judged-as-casting-begins` and `cornered-market-names-the-card-played`. An effect on spells such
   as Encroaching Mycosynth's: 601.3e, as decided there. Sources for: the quiz, question 19 (Simon Matthee, Mar 4, 2026, https://blogs.magicjudges.org/nametherule/rules-quiz-tmt/); Graveyard Shift (2022-04-29); Shiffrin, July 6, 2018, on why 601.3a was written (choices). Against: Thundermane Dragon (2025-04-04), Chandra, Dressed to
   Kill (2025-01-24), Invoke Calamity (2022-02-18), Tabak, July 30, 2026 (3mrutrknkc22l); Dunks, Feb 9 and 11, 2026 (3meh4xagtgs2b, 3mem7n2pm6226), who leans to changing the rules so that such rulings stand.
2. **119 and The Mimeoplasm: an engine change for The Mimeoplasm.** The counters that go with a copy effect ("If you do, it enters with ...", "enters as a copy of one of those cards with a number of additional +1/+1 counters") are lost to a later copy effect, as 707.9e has it for exceptions. Entry
   `enters-with-if-it-copied-lost-to-a-later-copy-effect`: decided; add The Mimeoplasm to it. tests/cr/r616_001c_mimeoplasm_is_a_copy_effect.rs: with Essence of the Wild applied after it, a 6/6 without counters (the two cards are still exiled). Look for other cards of the kind. For: Shiffrin, July 3, 2019 ("copying something else wipes out
   the other bonuses of the first copy effect."); Nathan Long, JF 50139 (May 14, 2019). Against: 707.9e says "exception". The replacement reference by a clean-room subagent.
3. **72 `entering-counters-dont-count-as-it-enters`: kept, "Unresolvable".** Add Tabak's posts against it: Mar 28, 2025 (3llhhg2cd2227, 3llhhsddirc27, 3llfmdffaes2a and what follows it), May 19 (3lpkg5qhyjc2b: "Rules team is considering"), June 9, 2025 (3lr62irj2522c: no update).

## Done, Dec 25
All of it.
- 117 and 118 settled from outside sources, 122's note rewritten in `subtype-gained-only-if-it-corresponds-as-the-effect-begins`, with two Kaito tests (`tests/rulings/subtype_gain_as_effect_begins.rs`). Dunks' post for 117 is about another subject (what "as though" makes so) and is cited as an analogy only.
- 121: `spell_preview::characteristics_as_begun` judges a permission by the card where it is; the entry lists what is read from where. Not in the user's question: a type the card has only in the graveyard counts the same way (Ashes of the Fallen with Gisa and Geralf). No other permission in the card pool changes: the two others that name power are about the top of a library, whose cards no card's power counts.
- 119: The Mimeoplasm's counters are its copy effect's (`copy_rules::CopyExtra`), lost to a later one; no other card is worded so. The reference (3d47bd3f) and `crates/mtg-replace-compare` say the same, with nine scenarios. Left: a token's counters, and counters that depend on what is copied in the comparison (docs/agents/engine-gaps.md, "Left by deep-review-dec25-2").
- 72 kept, "Unresolvable", with Tabak's posts.
- Every source quoted was opened; none was refused. The two articles of Eli Shiffrin were read on archive.ormos.uk (guessed addresses on magic.wizards.com gave 404).
