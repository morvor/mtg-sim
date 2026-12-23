# engine-fixes-dec23: the known small engine gaps

Every one is written up; fix each with a regression test on real cards where one exists (cite rule and rulings), and strike it from its list.
1. docs/agents/engine-gaps.md, Mana Reflection and Nyxbloom Ancient with "any combination" and several-mana sources (Relic of Sauron, Gilded Lotus, Sage of the Maze).
2. The settle follow-ups in docs/agents/reports/nversion-settle-3.md: Aboleth Spawn owned by the leaving player but controlled by another; phased-out Aura or Equipment whose object left (702.26i/j).
3. engine-gaps.md, "CR 2026-11-06 follow-ups": 614.13a for "as enters" costs and for redirected entries; the merged permanent with a double-faced token component; the duplicated list in
   `as_enters_moves_objects`; round-trip rendering of assimilate, the 903.5e static and the dilemma condition. (Its dilemma tests are user-decisions-dec23-a's; its reference update is replace-ref-update's.)
4. docs/agents/items/library-reveal-fixes.md, what's left: a position event for cards rearranged within a library (mtg-api shows "put on the bottom" again), the random bottom
   order from the player's own randomness, a guard against finding a card twice in one open search.
5. The two found while writing the decisions brief: The Aetherspark ("can't be attacked") isn't offered to a creature that enters attacking (row 67: 508.4c and the "affect only the declaration of
   attackers" rulings say restrictions on declaring don't apply); Cursed Mirror's "As this artifact enters, you may have it become a copy ..." and "As ~ is turned face up / transforms" are still
   compiled as self-replacement effects (docs/agents/reports/nversion-replacement-4.md, left).
Reviewer at effort max on every fix. Re-sweep the cards touched (`--names`, --threads 2). Yield row; notify.

## Done (Dec 23)

All five parts are fixed, each struck from the list that named it. What's left, new or found on the way:
- `docs/agents/engine-gaps.md`: "What's left of the mana that pays a filter's cost" (fixed by the review below) and the two
  type-dependent triggered mana abilities on a source with more than 16 ways (both underestimates of the payment planner,
  both there before).
- The position event for a revealed card put back into a library names a hidden card, the new object, and not the card that
  was revealed.
- Random choices other than a random order in a library still use the game's randomness, not a player's own (a random card
  taken by a dig, a random order in a graveyard).

## Review (Dec 23)

Every fix was read against the CR and every ruling of its cards, and each part of it broken on purpose with the tests that should notice; what no
test noticed got one, or is listed under "Not pinned" below. The payment planner was also compared with what is really made and paid: the mana of
596 cards' mana abilities under 38 sets of effects, random boards and costs against trying every way to pay, and boards with a mana ability that
costs mana against activating every mana ability in every order. Found and fixed, each with a test on real cards:
- Part 1, what mana abilities make (`mana_abilities.rs`, `mana_change.rs`). Replacement effects were applied to mana they don't apply to, or in one
  order only (616.1f: a Forest under Mana Reflection and Damping Sphere). Never or wrongly planned: Caged Sun's mana, Nyx Lotus and Nykthos for a
  color of less devotion, "two mana of different colors" (Firemind Vessel), options of different amounts (Adarkar Unicorn), a counter put first
  (Empowered Autogenerator), abilities that may not be activated now (Vivi Ornitier; 602.5), and those that exile or exert their source (Ether, Oasis
  Ritualist: the provisional policy `source-exiled-or-exerted-for-mana-last`). What a triggered mana ability adds is its own source's mana, with its
  restrictions (106.3: Imperiosaur, Myr Superion, {S}). "Could produce" (106.7) with X in the cost (the provisional
  `could-produce-with-an-x-in-the-cost`), conditions and amounts (Reflecting Pool with Springjack Pasture, River of Tears, Gruul Turf under
  Damping Sphere), and abilities that aren't mana abilities (Crumbling Vestige's as it enters, by a rules NetRep's answer:
  https://apps.magicjudges.org/forum/topic/25604/). A multiplier sacrificed for the mana doesn't multiply it (Phyrexian Tower with Nyxbloom
  Ancient).
- Part 1, which are activated and when. A mana ability that costs mana was planned apart from the rest of the payment (`plan_with_filter`): its cost
  took mana the rest needed (Izzet Signet), or what it counts (Nykthos with a creature sacrificed for its {2}), and the mana and life it left weren't
  counted. The two are planned together now (`mana_abilities/filters.rs`). Mana abilities were activated in an order that didn't work: Tolarian
  Academy after an artifact it counted was sacrificed, Cabal Coffers after Peat Bog left, Ancient Tomb before Mana Confluence at 2 life, Ashnod's
  Altar before the Priest of Yawgmoth it later sacrifices. The player was offered creatures for a cost without which the payment failed.
- Part 1, time. A cost the choices of one color don't add up to, and one near the most mana that costs taking objects can make (Squandered
  Resources with nine lands, Heritage Druid or Ashnod's Altar with ten Elves), took exponential time (both before this item too).
- Part 2 (`triggers.rs`): a permanent looked back on as it leaves saw abilities trigger that trigger with it gone (603.10: only the
  abilities listed there look back).
- Part 3: "sacrifice ... instead" (Lotus Vale) and Frankenstein's Monster could take an object entering or leaving at the same time;
  Cursed Mirror couldn't copy one, nor Sin take its counters, though neither moves anything.
- Part 3, the eight cards whose own ability replaces their entering ("If this land would enter, sacrifice two untapped lands instead. If you do, put
  this land onto the battlefield.": Lotus Vale and six other lands, Mox Diamond). "Put this land onto the battlefield" was carried out at once, as an
  entering of its own. So the others of its event found it there (a second Lotus Vale sacrificed it, Copperline Gorge counted it, Sculpting Steel copied
  Mox Diamond); a permanent entering as a copy of one entered as itself (Vesuva), and a token copy not at all (Saheeli Rai); and what had it enter lost it
  ("It gains haste. Return it to your hand", Nahiri, the Harbinger; warp) with what that says about it ("It's a 1/1 Spirit creature with flying",
  Abuelo's Awakening). It's now what the event becomes (614.6; `own_move` in `zones.rs`). Two provisional entries:
  `copy-put-onto-the-battlefield-by-the-instead-it-copied` and `own-instead-keeps-how-the-instruction-has-it-enter` (Splendid Reclamation's "tapped").
  The log of replacement effects left these enterings out (`replace_log.rs`), and the comparison with the reference now labels where the two order them
  differently.
- Found on the way: Kodama of the East Tree triggered again for the permanent its own ability had put onto the battlefield (603.4), and the test that
  two of them trigger for each other's permanents proved nothing: the legend rule had left one.
- Part 4: nothing wrong. (Discover now puts the rest on the bottom at the same time, like cascade: no difference a player sees.)
- Part 5: nothing wrong; its test cited Portal Mage without playing it.

Not pinned by a test, because nothing in a game tells them apart:
- what `unattach_quietly` resets besides the attachment (the next check of state-based actions ends a bestow anyway), and an Aura on a player who left
  phasing in unattached (704.5m puts it into the graveyard either way);
- `tell_position`'s own sorting (mtg-api names no card there), and each of `already_found`'s two resets (each does the other's work);
- in `effect_reach`, `ChooseCounterKind` (no card has it in an "as enters" effect) and costs that tap (their choice doesn't look at what moves);
- "as ~ is turned face up / transforms" no longer being self-replacement effects (no two effects apply to one permanent then);
- of how a permanent put onto the battlefield by its own "instead" stays the object it was (`EtbInfo::same_object`): its face, the copy effects it
  had before the last one, what "as it enters" abilities set; no card has these together with such an ability. Nor does one have such a permanent
  enter while another's instructions are carried out;
- in the payment planner, that mana left over from a filter's cost whose type its player still chooses isn't counted on (no card's ability makes such
  mana and takes what the filter counts), and two conditions of `Planner::twins`: no card, or the order the sources are tried in, makes them matter.
That `costs_export.rs` applies "tapped for mana" effects only to abilities with {T} is checked by reading and `mtg-tools costs-diff` only.

Left, in `docs/agents/engine-gaps.md`: more than one mana ability that costs mana in a payment (and three rarer kinds of payment the comparison
found missing there), mana abilities the payment never activates, Snowfall's optional mana, and an effect that changes only some of the types an
ability chooses among.

## For the merge with the development branch (Dec 23)

While this was reviewed, engine-fixes-dec23-2, engine-fixes-dec23-4 and research-settled-1 fixed ten of the same bugs. The item's new tests were run
on the development branch's engine (d798cf70) to tell which:
- **Fixed there too**: a move redirected to the battlefield as an entry of its batch, the costs of entering (614.13a), Cursed Mirror in the copy class
  (616.1c), "sacrifice ... instead" and Mox Diamond taking what moves with them, Sin's counters, and the eight cards whose own ability replaces their
  entering. Its version is the one to keep (`entry_actions.rs`; `EtbInfo::as_instructed` and `put_there_instead`), without this branch's
  `begin_own_event`, `own_move`, `told_entry`, `redirected_entry`, `moving_together` and `Reach::Moves`, some of which merge beside it without a
  conflict.
- Its entries `replaced-entry-is-the-entry-as-modified` and `instead-of-entering-keeps-the-copy` say what `own-instead-keeps-how-the-instruction-has-it-enter`
  and `copy-put-onto-the-battlefield-by-the-instead-it-copied` say here, but for Spelunking: Lotus Vale enters untapped in either order there.
- Three tests of `r614_006_put_onto_the_battlefield_instead.rs` pin what the development branch settled otherwise, and its own tests cover: a land counts
  the lands sacrificed for a Lotus Vale entering with it (`entries-worked-out-before-anything-moves`), Spelunking, and Cultivator Colossus's draw for a
  Lotus Vale that went to the graveyard (`if-you-do-holds-though-the-action-was-replaced`). The other 14 pass there once they cite its entries and
  don't expect to be asked for an order that makes no difference there.
- **Still needed there** for part 3: `Effect::BecomeCopy` and `BecomeCopyExcept` among the effects that move nothing (`as_enters_moves_objects`; Cursed
  Mirror copying a creature that leaves), Frankenstein's Monster (`MAY_BE_TAKEN`), and three kinds of cost (`cost_sets.rs`'s two, and a card put from the
  hand on the library). With these alone the item's tests of 614.13a pass there.
- **Every other engine fix of the item is still needed there**: each has a test that fails there. Nine of the item's other tests pass there; they guard what
  worked before.
