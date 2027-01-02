//! `roundtrip [--card NAME] [--filter TEXT] [--limit N] [--write PATH] [--check] [--ast]
//! [--list] [--all] [--clusters N]`: renders every fully supported card's compiled abilities back
//! to Oracle-style text ([`mtg_engine::oracle::render`]) and compares it with the card's
//! Oracle text.
//!
//! * `--card NAME`: only that card (prints both sides).
//! * `--filter TEXT`: only cards whose Oracle text contains TEXT (case-insensitive).
//! * `--limit N`: with `--list`, print at most N mismatching cards (default 20).
//! * `--list`: print mismatching cards with both sides.
//! * `--all`: print every checked card with both sides (to diff the compiler's output
//!   before and after a change).
//! * `--write PATH`: write the Markdown report (and `docs/roundtrip-passing.txt`, the
//!   checked-in list of passing cards that must stay passing).
//! * `--check`: exit 1 if a card in `docs/roundtrip-passing.txt` no longer passes.
//! * `--ast`: print the compiled abilities' AST of `--card`.
//! * `--clusters N`: print the N largest mismatch clusters.
//! * `--probe`: rank the mismatches by how likely they are misreadings rather than other
//!   wordings (see [`crate::roundtrip_probe`] for its options).
//! * `--mutate`: change the compiled abilities of the passing cards a node at a time, and
//!   report the changes that still pass (see [`crate::roundtrip_mutate`] for its options).

use mtg_engine::card::CardDef;
use mtg_engine::oracle::render::compare::{check_card, normalize_unit, CardCheck};
use std::collections::{BTreeMap, BTreeSet};

pub const PASSING_LIST: &str = "docs/roundtrip-passing.txt";

/// What the round trip found in the compiler, kept with the generated report.
const FINDINGS: &str = "## Compiler bugs found by the round trip\n\n\
Each was a card the compiler accepted but misread; each is fixed and has an in-game test in \
`crates/mtg-engine/tests/cards/oracle_roundtrip.rs`.\n\n\
| Bug | Cards (examples) | Fix |\n|---|---|---|\n\
| A probe noun's \"is a card\" part stayed in object filters, so tokens were left out (\"Creatures your opponents control enter tapped\", \"Colorless creatures you control enter with ... counters\", \"each other creature named ~\") | Kinjalli's Sunwing, Curator Beastie, Seven Dwarves, Thalia, Heretic Cathar, Archon of Emeria (about 20) | `phrases::without_probe_card` (the same fix landed upstream for the \"enters\" patterns) |\n\
| \"[trigger], you may pay [cost]. If you do, return this card from your graveyard ...\" functioned from the battlefield, so it never triggered | Punishing Fire, Akoum Firebird, Asgardian Inspiration (about 150) | `trigger_zone` for may-pay triggers (also fixed upstream the same way) |\n\
| \"... deals damage to any other target\" with no earlier target lost \"other\": the object dealing the damage could be the target | Pain for All, Black Panther, Most Dangerous, Red Hulk | `damage_removal::any_other_than` |\n\
| \"with a single target\" swallowed the rest of the sentence: \"unless its controller pays {2}\" was dropped | Divert | qualifier only at the end; new pattern \"[effect] unless its controller pays [cost]\" (5 more cards supported) |\n\
| \"Equip ... Activate only once each turn.\" wasn't enforced (it was for crew) | Dark Knight's Greatsword and 3 others | `kw/equip.rs` |\n\
| \"[...] doesn't untap during your next untap step\" was compiled as its controller's next untap step, so a permanent another player gained control of stayed tapped in that player's untap step | Mogg Hollows, Arbalest Elite, Rhonas's Last Stand | `Duration::ThroughYourNextUntapStep` |\n\
| \"it\" after the card names itself (\"put a +1/+1 counter on ~. It gains flying\", \"sacrifice ~ and it deals 3 damage\", \"~ gets +1/+1 ... Untap it.\") was the triggering object or spell | Mogg Bombers, Machine Man, Model X-51, Blistercoil Weird, Aria of Flame, Vivi Ornitier (about 20) | `oracle_hardening_referents::note_object_last` |\n\
| \"another target creature\" after an earlier target creature also excluded the source, which may be that other target (after an earlier target of another kind, \"other\" is other than the source: interpretation `other-target-than-the-last-of-its-kind`) | Itzquinth, Firstborn of Gishath, Ulvenwald Tracker (about 30) | `Builder::add_target` |\n\
| \"Each player discards a card. If you discarded a card this way, ...\" counted any player's discarded card (test in `tests/cards/roundtrip_renderer_gaps.rs`) | Fanatic of the Harrowing | `conditions_this_way::if_this_way`: only cards you own |\n\
| \"For each creature card exiled this way, each opponent loses 1 life and you gain 1 life\" scaled only the first half (test in `tests/cards/roundtrip_renderer_gaps.rs`) | Graveyard Trespasser // Graveyard Glutton | `hand_graveyard_grammar::scale` reaches each-player instructions |\n\
| \"Equipped creature gets +X/+X, where X is its mana value\" used the Equipment's mana value | Hedron Matrix | `r107_numbers::enchanted_gets_xy` (tests in `tests/cards/roundtrip_parser_bugs_1.rs`, as below) |\n\
| \"Target creature ... gets +X/+X ..., where X is its power\" used the source's power, not the target's | Winged Temple of Orazca (Fatal Frenzy now compiles) | `r107_numbers::where_x_is_parts` |\n\
| \"Whenever ... this turn, put three +1/+1 counters on it. It gains trample ...\": the second sentence was the creating ability's own instruction (about the source) | The Last Ronin | `patterns/this_turn_trigger_followup.rs` |\n\
| \"~ deals damage to any target equal to that card's mana value\": \"that card\" was the damage's target | Undying Flames | `damage_removal::damage_part` |\n\
| \"Whenever a creature enters from your graveyard\" triggered for creatures entering from any graveyard (also \"from your hand\") | Dredging Claw, Flayer of the Hatebound | `patterns/triggers.rs` (owned by you) |\n\
| \"As long as you have 30 or more life and an opponent has 10 or less life\" was read as one condition, \"you have 30 or less life\" (tests for this and the rows below in `tests/cards/roundtrip_tail_1.rs`) | Blood Baron of Vizkopa | `statics::parse_condition_core` (the whole rest) |\n\
| \"Choose up to one target creature. If it's suspected, exile it.\": \"it\" was the source | Agrus Kos, Spirit of Justice | `a701_action_triggers::designation_condition` (only \"~\"; \"it\" is the referent grammar's) |\n\
| \"Add {B} or {G} for each permanent destroyed this way\", \"Add X {G} or X {W}\": the count was dropped (one mana) | Culling Ritual, Muerra, Trash Tactician, Brigid, Doun's Mind | `effects::p_add_mana` (only symbols), `damage_removal_foreach::multiply`, `mana_production::add_amount` |\n\
| \"Search your library for up to X cards\" (quantity only) had to find exactly X (tests for this and the rows below in `tests/cards/roundtrip_clusters_2.rs`) | Diabolic Revelation | `patterns/card_flow_search.rs`: the search grammar |\n\
| \"Put a creature card exiled with ~ onto the battlefield. It gains haste\": \"it\" was the source | Yggdrasil, Rebirth Engine | `r600_linked.rs` |\n\
| \"Whenever ~ becomes blocked by a creature, it deals 2 damage to that creature\": \"it\" was the blocker | Acolyte of the Inferno | object resolver in `oracle/effects.rs` |\n\
| \"Each player mills cards equal to your Ring-bearer's power\" used each player's own Ring-bearer | One Ring to Rule Them All | `a701_actions::with_action_referent` |\n\
| \"during turns other than yours\" was \"during an opponent's turn\" (a teammate's turn didn't count) | Mesa Lynx | `patterns/statics.rs` `turn_condition` |\n\
| \"spells you cast from your graveyard cost less\" also reduced spells cast from another player's graveyard | Patrician Geist | `r601_cost_by_cast_zone.rs` |\n\
| \"enchanted creature or enchantment creature\" kept only the first phrase | Feast of Dreams | `phrases::two_phrases_same_head` |\n\
| \"Reveal a [card] you own from outside the game and put it into your hand\" put the card into the hand without revealing it (tests for this and the row below in `tests/cards/roundtrip_tail_2.rs`) | Golden Wish, Burning Wish, Living Wish, Fae of Wishes (8 cards) | `r108_cards.rs` |\n\
| \"Whenever a player attacks one of your opponents, that attacking player ...\": \"that attacking player\" was the attacked player (\"one or more of your opponents\" also triggered once per opponent attacked) | Jolene, the Plunder Queen, Combat Calligrapher, Ellie, Brick Master, Breena, the Demagogue | `choice_grammar.rs` (the active player, as `cards-tokens-copies` fixed it too), `patterns/combat.rs` (once per attack) |\n\
| \"Enchant artifact or non-Aura enchantment\" was read as artifact enchantments or non-Aura enchantments (tests for this and the rows below in `tests/cards/roundtrip_tail_3.rs`) | Puppet Crafting | `oracle/keywords.rs` |\n\
| \"For each card drawn this way, discard a card unless you sacrifice a permanent\" was one choice for all the cards | Read the Runes | `unless_grammar.rs`, `unless_you_sacrifice.rs`, `hand_graveyard_grammar.rs` |\n\
| \"N damage divided as you choose among X target creatures\" allowed one to N targets whatever X was | Meteor Swarm | `oracle/effects.rs` (divided damage) |\n\
| \"Target opponent blights 2\": the subject tried with each player keyword action's verb left a target behind for each verb that didn't fit (six targets; tests for this and the row below in `tests/cards/roundtrip_gaps_1.rs`) | Champion of the Weird | `patterns/a701_actions.rs` (`player_verb`, `object_verb`) |\n\
| \"At the beginning of the next end step, exile that token unless ~ is your Ring-bearer\": \"that token\" was the exiled card (the token stayed) and the condition was checked as the token was created | Sauron, the Necromancer | `patterns/created_token_delayed_unless.rs` |\n\
| \"You may reveal that card and put it on top of your library instead\": the reveal was dropped | Nephalia Academy | `patterns/replacement_grammar_zones.rs`, `replacement.rs` (`RevealAndMoveInstead`) |\n\
| \"If any source would deal 1 or more damage ..., it deals 2 damage ... instead\": 1 damage stayed 1 (the amount minus 2 was clamped at 0) | Equal Treatment | `replacement.rs` (`Subtract`) |\n\
| \"Target creature gets +3/+0 ... For each Spirit sacrificed this way, that creature gets an additional +3/+0\": \"that creature\" was each sacrificed Spirit, so the target got only +3/+0 (tests for this and the row below in `tests/cards/roundtrip_gaps_2.rs`) | Devouring Rage | `iteration_grammar::for_each_object` |\n\
| \"Each opponent who has three or more poison counters exiles the top card of their library ... You may look at and play those cards\": \"those cards\" were only the last opponent's (none if that opponent exiled nothing) | Ixhel, Scion of Atraxa | `simultaneous.rs` (`Frames::finish`) |\n\
| \"Look at the top five cards ... You may reveal a creature card from among them and put it into your hand. ... If you didn't put a card into your hand this way, draw a card\": whether a card was taken wasn't recorded, so the instruction depended on an earlier one (you could take the card and draw too; tests for this and the rows below in `tests/cards/roundtrip_clusters_3.rs`) | Adventure Awaits, Contagious Vorrac, Blossom Prancer, Pulsar Squadron Ace, Rosecot Knight | `library::dig` |\n\
| \"As ~ enters, look at an opponent's hand\" revealed that hand to every player (CR 701.20a) | Sorcerous Spyglass, Anointed Peacekeeper, Arachne, Psionic Weaver | `patterns/etb_choices.rs` (`LookAtHand`) |\n\
| \"Whenever a land you control enters, ~ deals 1 damage to any target. If that land is a Mountain, ...\": \"that land\" was the damage's target | Akoum Hellkite | `patterns/conditions_referents.rs` (any target is never \"that land\") |\n\
| \"If ~ would be put into a graveyard from anywhere, reveal ~ and shuffle it into its owner's library instead\": the reveal was dropped (also when sacrificed as a cost) | Darksteel Colossus, Blightsteel Colossus, Progenitus, Nexus of Fate, Legacy Weapon | `patterns/r400_zones.rs`, `patterns/control_exile_graveyard.rs`, `patterns/replacement_grammar_zones.rs` (`RevealAndMoveInstead`) |\n\
| \"You may have ~ enter tapped as a copy of ...\": it entered tapped even when it copied nothing (their rulings: untapped; tests for this and the row below in `tests/cards/roundtrip_tail_5.rs`) | Vesuva, Echoing Deeps, Callidus Assassin | `ReplacementAction::EnterAsCopy` `tapped` (`patterns/etb_choices_others.rs`, `replacement.rs`) |\n\
| \"Reveal the first card you draw each turn. Whenever you reveal a [card] this way, ...\": the static ability was dropped, so the card was never revealed (Rowen's ruling: a continuous ability) | Primitive Etchings, Rowen, Keranos, God of Storms | `kw/reveal_first_draw.rs`, `patterns/draw_reveal_first.rs` |\n\
| \"You may reveal the first card you draw each turn as you draw it. Whenever you reveal ... this way, ...\": the card wasn't revealed, the triggered ability triggered either way and the choice waited until it resolved (its rulings: chosen as it's drawn) | Inquisitor Eisenhorn | `kw/reveal_first_draw.rs` (`REVEALED_FIRST_DRAW`), `patterns/draw_reveal_first.rs` |\n\
| \"Mill X cards. Target player loses 2 life for each creature card put into your graveyard this way\": the count included milled cards a replacement effect exiled instead (Rest in Peace, Leyline of the Void; tests for this and the rows below in `tests/cards/roundtrip_tail_4.rs`) | Liliana's Indignation, Song of Blood, Coerced Confession (every \"put into a graveyard this way\" count) | `value_results::this_way_sel` (only cards now in a graveyard) |\n\
| \"Put one of them into your hand and the rest into your graveyard. You gain life equal to the greatest power among creature cards put into your graveyard this way\": the count was of the card put into the hand | Discerning Taste | `library::dig`, `dig_steps` (`DUG_PLACED`: the cards a dig put anywhere, forgotten once another instruction acts on other objects, `Ctx::set_var`) |\n\
| \"Then you may exile a creature or planeswalker card from each graveyard\" exiled one card from any one graveyard | King Narfi's Betrayal | `hand_graveyard_grammar` (`Cards::per_owner`: one chosen from each player's graveyard) |\n\
| \"Counter target loyalty ability of a planeswalker\" could target a loyalty ability of a permanent that isn't a planeswalker (CR 606.2) | Verdant Command | `phrases.rs` (`AbilityFrom` a planeswalker) |\n\
| \"Put a +1/+1 counter on enchanted creature if it attacked or blocked since your last upkeep\": \"it\" was the Aura, which never attacks (tests for this and the rows below in `tests/cards/roundtrip_gaps_3.rs`) | Shape of the Wiitigo | `patterns/conditional_followups.rs` (`trailing_if`: \"it\" after an instruction naming enchanted or equipped creature) |\n\
| \"If your team gained life this turn\" looked only at your own life gain (CR 102.4: you and/or your teammates) | Regna, the Redeemer | `patterns/history_conditions.rs` (`team_condition`) |\n\
| \"If it entered from your graveyard or you cast it from your graveyard\": any graveyard counted, so a creature an opponent returned from their own graveyard triggered it | Prized Amalgam, Grist, Voracious Larva, Archfiend's Vessel, Fblthp, the Lost | `patterns/history_conditions.rs` (owned by you for \"your [zone]\") |\n\
| \"Each opponent may put a +1/+1 counter on each creature they control. For each opponent who does, ...\": an opponent who accepted with no creatures wasn't counted (CR 118.12; the tempting offer rulings count those who accepted) | Tempt with Glory | `patterns/followup_each_player.rs` (`done_cond`) |\n\
| \"You can't cast ~ unless an opponent lost life this turn\" (and every \"you can't cast ~ if/unless\", \"cast ~ only during your turn\") was checked for the card's owner, not the player who would cast it (CR 109.5) | Rakdos, Lord of Riots | `layers::collect_statics` (the condition checked for each would-be caster) |\n\
| \"you may return that card to the battlefield at the beginning of the next end step if ~ is still on the battlefield\": a one-shot delayed trigger whose intervening \"if\" was false at that end step waited for a later one, and a phased-out Shirei counted as still on the battlefield (CR 603.7b, 603.4, 702.26b; tests in `tests/cards/roundtrip_gaps_4.rs`) | Shirei, Shizo's Caretaker | `triggers.rs` (spent at its event), `kw/delayed_conditions.rs` |\n\
| \"The same is true for spells you control and nonland cards you own that aren't on the battlefield\" (and every \"cards you own that aren't on the battlefield\") left out the stack, so a spell you own that another player controls wasn't affected (CR 112.1; tests for this and the rows below in `tests/cards/roundtrip_tail_6.rs`) | Celestial Dawn, Biotransference, Arcane Adaptation, Maskwood Nexus, Dune Chanter (10 cards) | `patterns/statics_other_zones.rs` (`NOT_ON_BATTLEFIELD`), `becomes_grammar.rs`, `choice_grammar_statics.rs` |\n\
| \"Each player can't cast more than one noncreature spell each turn\" limited and counted only cards: a cast copy of a card (Isochron Scepter) was neither stopped nor counted (CR 112.1b, 707.12) | Deafening Silence, Phyrexian Censor, Ethersworn Canonist | `patterns/cast_restrictions_more.rs` (`spells`) |\n\
| \"~ is also a Cleric, Rogue, Warrior, and Wizard\" applied only on the battlefield (their rulings: in all zones; a characteristic-defining ability, CR 604.3) | Stonework Packbeast, Tajuru Paragon, Veteran Adventurer | `patterns/r604_is_also_subtypes_cda.rs` |\n\
| \"When a creature dealt damage this way dies this turn, create a ... token with \\\"{B}: Regenerate this token.\\\"\": capturing the creating ability's source for the delayed trigger also rewrote the token's own \"this token\", so it regenerated the spell, never the token | Skeletonize | `patterns/delayed_grammar.rs`, `triggers_delayed.rs` (abilities a delayed effect creates or grants are left alone) |\n\
| \"Look at the top two cards of your library ... An opponent guesses whether the top card of your library is the chosen kind. Reveal that card.\": you chose which of the two cards looked at to reveal | Gollum, Scheming Guide | `patterns/dig_grammar.rs` (\"that card\" isn't one of several dug), `choice_grammar_hidden.rs` (the top card the guess was about) |\n\
| \"you may have creatures you control other than ~ become copies of that card until end of turn\": \"other than ~\" was read as \"other than the card copied\", so Deceiver of Form became a copy too (CR 707.2; test in `tests/cards/roundtrip_pairs_1.rs`) | Deceiver of Form | `patterns/r707_becomes_copy.rs` (\"other than ~\" names the source) |\n\
| \"~ deals X plus 3 damage to you, where X is the number of creatures that died this way\": X stayed the X of the spell (0), so it dealt only 3 (tests for this and the row below in `tests/cards/roundtrip_pairs_2.rs`) | Hellfire | `patterns/damage_removal.rs` (`amount_phrase`: the defined X in any amount) |\n\
| \"Whenever one or more creatures an opponent controls deal combat damage to you, that opponent gets a poison counter\": \"that opponent\" was the player dealt damage, so you got the poison counter | Norn's Decree | `patterns/triggers.rs` (the creatures' controller) |\n\
| \"When you pay this cost one or more times, ... exile up to that many target instant and/or sorcery cards ... and copy them. You may cast any number of the copies ...\": the casting was left in the triggered ability, which offered it before the reflexive ability made the copies, so they were never cast (CR 603.12; tests for this item in `tests/cards/roundtrip_gaps_5.rs`) | Bloodthirsty Adversary | `patterns/reflexive_continues.rs` (a later sentence continues \"When you pay this cost one or more times\" too) |\n\
| \"While doing so, the player can activate mana abilities only if they're from lands that player controls and only if mana they produce is spent to activate other mana abilities of lands the player controls and/or to play that card\": the mana could be spent on anything (left in the pool after the card was played) | Word of Command | `player_control.rs` (`lands_only_mana_restriction`: a spending restriction on that mana, `ManaRestriction::ActivateManaAbilityOf`) |\n\
| \"Tap enchanted land: ...\", \"Tap enchanted creature: ...\" (a cost) could be paid by tapping any untapped land or creature you control with an Aura on it, not only the one this Aura enchants (test in `tests/cards/roundtrip_pairs_3.rs`) | Tourach's Gate, Earthlore, Krovikan Plague, Nature's Chosen, Veteran's Voice | `oracle/costs.rs` (the attached permanent, `Filter::AttachedToSource`) |\n\
| \"..., discard a card at random, then shuffle\", \"Put it into your hand, then discard a card at random. Then shuffle.\": the shuffle was done with the search, before the discard, so a card Library of Leng put on top of the library stayed there (CR 608.2c; tests in `tests/cards/roundtrip_pairs_3.rs`) | Gamble, Wild Research | `patterns/search_grammar.rs` (the shuffle as its own instruction after those that follow the search) |\n\
| \"~ gets +1/+1 for each other creature named ~ you control\" (every \"named ~\" outside \"card named ~\") was \"with the same name as ~\", so a Seven Dwarves that Spy Kit gave every nonlegendary creature's name counted Grizzly Bears (CR 201.2, 201.5; tests for this and the rows below in `tests/cards/roundtrip_pairs_4.rs`) | Seven Dwarves, Plague Rats, Relentless Rats, Hare Apparent, Detention Sphere (\"not named ~\") | `phrases::named_this_card` (the card's name) |\n\
| \"If ~ would enter, sacrifice a Swamp instead. If you do, put ~ onto the battlefield. If you don't, put it into its owner's graveyard.\" was an offer (\"you may sacrifice\", as for Mox Diamond's \"you may discard\"), so a player could keep the land and put ~ into the graveyard | Lake of the Dead, Heart of Yavimaya, Soldevi Excavations, Balduvian Trading Post, Kjeldoran Outpost, Lotus Vale, Scorched Ruins | `patterns/replacement_bodies.rs` (`enter_only_if_sacrificed`: the sacrifice, then whether all of it was done) |\n\
| \"Whenever you activate an ability of an artifact or creature that isn't a mana ability\" (and \"... of an artifact, if it isn't a mana ability\") also triggered for an ability of a card in another zone, such as a creature card's cycling from a hand (CR 109.2) | Crackdown Construct, Kurkesh, Onakke Ancient, Ashnod the Uncaring | `patterns/triggers_ability_of_activated.rs`, `patterns/triggers_activate_ability.rs` (of a permanent unless a zone is named) |\n\
| \"Put a creature card from any graveyard onto the battlefield under your control. When that creature dies, its owner loses the game.\": \"its owner\" was the owner of a target the delayed ability doesn't have, so nobody lost (test in `tests/cards/roundtrip_pairs_5.rs`) | The Deck of Many Things | `patterns/r104_game_end.rs` (\"its owner\"/\"its controller\" through `effects::player_ref`: the object \"it\" is) |\n\
| The grandeur cost \"Discard another card named ~\" was read as a card sharing a name with the object as it is now, not as a card with the printed name: with Spy Kit equipped (CR 612.7) a Grizzly Bears card could pay it (found reading the equivalence list, item register-sweep-1; test in `tests/cards/register_sweep_1.rs`) | Baru, Fist of Krosa; Korlash, Heir to Blackblade; Oriss, Samite Guardian; Page, Loose Leaf; Skoa, Embermage; Tarox Bladewing | `oracle/costs.rs` (`phrases::named_this_card`) |\n\
| \"Flip a coin for each creature that isn't a Demon, Devil, or Imp. Destroy each creature whose coin comes up tails.\" destroyed each creature as its coin came up tails, so a creature another of them made indestructible (Knight Exemplar) died with it (tests for this and the row below in `tests/cards/roundtrip_pairs_6.rs`) | Rakdos, the Showstopper | `dice_coin_ext::f_whose_coin_objects` (the objects collected over the flips, one action after them; `simultaneous::adds_to_collected` reaches a flip's results) |\n\
| \"You may reveal the top card of your library. If you do, counter that spell if it has the same mana value as the revealed card\" could be chosen with an empty library, so a spell with mana value 0 was countered (CR 608.2d: an impossible option can't be chosen) | Counterbalance | `draw_rules::can_choose` (a look at or reveal of the top cards of an empty library) |\n\
| \"Another target\" in a trigger about another object was other than the source: a creature that died with a +1/+1 counter could be returned by Colfenor's own trigger, against its ruling, the creature that died by Puca's Covenant (an enchantment), and the creature Blade of Shared Souls (an Equipment) is attached to could copy itself (found by the probe; tests in `tests/cards/roundtrip_probe_1.rs`) | Colfenor, the Last Yew; Jackdaw Savior; Puca's Covenant; Illicit Masquerade; Blade of Shared Souls | `patterns/other_than_trigger_object.rs` (`rebind_target`) |\n\
| \"They\", \"them\" and \"those creatures\" after several targets named one by one were only the last of them: \"exile up to one target artifact you control and up to one target creature you control. Then return them to the battlefield\" left the artifact in exile, and \"those creatures gain vigilance\" gave it to one of three (tests in `tests/cards/roundtrip_probe_1.rs`) | Don & Leo, Problem Solvers; Arm the Cathars | `patterns/pronoun_groups.rs` (`several_targets`) |\n\
| \"Whenever a creature dies, if ~ isn't a creature, put a charge counter on it\": \"it\" was the creature that died (or the spell cast), not the source the condition is about (tests for this and the rows below in `tests/cards/cards7_review.rs`) | Sarcophagus, Ship of the Dead; Romulan Bird-of-Prey | `patterns/source_condition_referents.rs` |\n\
| \"Sacrifice him unless you sacrifice three creatures, pay 3 life, and have target opponent draw three cards\": the opponent drew the cards whether or not you paid | Tresserhorn's Lord, Returned | `patterns/unless_grammar.rs` (`have_target_draw`: the draw is part of the cost) |\n\
| \"Gain control of target nonland permanent an opponent controls. That opponent draws three cards\": \"that opponent\" was looked up after the control change, so you drew them | Rules of Acquisition | `patterns/player_before_control_change.rs` |\n\
| \"Whenever you discard one or more land cards, you may exile one of them from your graveyard. If you do, put that card onto the battlefield tapped ...\" put every card discarded onto the battlefield | Goramou the Coral-Taken | `patterns/referents_batches.rs` (`verb_one_of_them`) |\n\
| A station card's power and toughness box was always given to its last striation, so a card whose box is in an earlier one became a creature too late (CR 722.2b; test in `tests/cr/r721_station_cards.rs`) | U.S.S. Prometheus, Prototype | `patterns/r721_station.rs` (the number the reminder text names) |\n\
| A sentence after \"At the beginning of ..., [instruction].\" that belongs to the delayed ability was done at once: \"put it on the bottom of your library. When you do, draw a card\", \"gain control of that creature until end of turn. Untap it. It gains haste until end of turn.\" | U.S.S. Farragut, Bold Explorer; The Wrath of Khan | `patterns/delayed_grammar.rs` |\n\
| \"Whenever ~ or another creature you control enters, exile up to one target ... card ... from your graveyard. If a card is exiled this way, that creature gains \\\"... copy the exiled card ...\\\"\": \"that creature\" was the exiled card, and the granted ability had no exiled card to copy | Massimo, the Magician | `patterns/conditions_this_way.rs` (`if_this_way`), `patterns/grants_5.rs` |\n\
| \"Klingon or Warrior creature card\", \"Kraken, Leviathan, Octopus, or Serpent creature card\": only the last type had to be a creature card, so a kindred card with another of the types was put onto the battlefield | The Sword of Kahless; Kenessos, Priest of Thassa | `patterns/conditions_referents.rs` (`subtypes_of_one_noun`), `oracle/phrases.rs` |\n\
| \"If you don't draw a card this way\" asked whether you were told to draw, not whether you drew, so a replaced draw (dredge) counted as one (CR 614.6) | B'Elanna Torres, Scrapper; Trade Route Envoy; Mr. Foxglove | `draw_rules::you_drew_none_this_way` |\n\
| \"You may cast this card from your graveyard. If you do, it enters with a finality counter on it\" also applied when it was cast from there with another card's permission | Storied Veteran; Hundred-Battle Veteran | `patterns/permission_riders.rs` (a separate pattern for these two removed) |\n\
| \"Other Officers, Artificers, Doctors, Pilots, Scientists, and Spacecraft creatures you control get +2/+2\": a Spacecraft that isn't a creature was one of them too, which shows only in other sentences (\"destroy all ... Spacecraft creatures\"): it has no power and toughness (tests for this and the two rows below in `tests/cards/cards7_review_2.rs`) | Kirk, Man of Action | `oracle/phrases.rs` |\n\
| \"Create two ... tokens, then artifact creatures you control gain protection from the color of your choice\": the color was chosen before the tokens were created (CR 608.2c: in the order written) | Borg Incursion | `patterns/choice_grammar_values.rs` (`of_your_choice`) |\n\
| \"a Doctor spell or creature spell with doctor's companion\", \"a Plains card or nonland permanent card with mana value 3 or less\": the second phrase's quality was asked of the first too, so a Doctor spell without doctor's companion didn't count | Rose Noble; There's Coffee in that Nebula | `oracle/phrases.rs` (`two_phrases_same_head`) |\n\
| \"Exile all opponents' graveyards. Choose a nonland card exiled this way. You may cast that card for as long as it remains exiled\": every card exiled could be cast, not only the chosen one (the round trip passed it; found by `--mutate`'s rules for the compiled form) | Author of Shadows | `patterns/permission_grammar.rs`, `patterns/choice_grammar_objects.rs` (test in `tests/cards/referents_values_4.rs`) |\n\
| \"Create a ... token named Cadet, then put a +1/+1 counter on each other Wizard token you control\", \"Regenerate target creature. ... also regenerate each other creature you control\": \"other\" was other than the spell, so the new token got a counter and the target regenerated twice (CR 608.2c; the round trip passed both; found, as were the rows below, by reading what the mutations showed that the round trip can't see; tests in `tests/cards/roundtrip_mutate_bugs.rs`) | Command the Stage; Dark Dabbling | `patterns/other_than_created.rs`, `patterns/r113_spell_ability_word_followup.rs` |\n\
| \"From your hand or from the command zone\" was a card in both zones, so there never was one | Next of Kin | `patterns/zone_move_grammar.rs` (`from_zone`) |\n\
| \"Flip five coins. ... where X is the number of coins that came up heads\": the flips were called, so players won and lost them (CR 705.2) | Ral Zarek, Guest Lecturer | `patterns/r705_706_dice.rs` |\n\
| \"When that creature dies this turn, return a creature card from its owner's graveyard to the battlefield under the control of that creature's owner\": the card could be in anyone's graveyard, and it went to the owner of a second card chosen | Reincarnation | `patterns/delayed_grammar_3.rs` |\n\
| \"The next noncreature spell you cast this turn has cascade\", \"Sliver spells you cast have cascade\", \"Each noncreature spell you cast has conspire\", \"You may cast noncreature spells as though they had flash\": only cards did, not a copy of a card that is cast (with Isochron Scepter, or a prepare spell), which is a spell too (CR 112.1b, 723.3c; the round trip passed most of them) | Dark Apostle; Sloppity Bilepiper; Smoldering Stagecoach; Quicken; Savage Summoning; The First Sliver; Quandrix, the Proof; Wildsear, Scouring Maw; Silverquill, the Disputant; Silverquill Lecturer; Raiding Schemes; Wort, the Raidmother; Rassilon, the War President; Hunting Velociraptor; Oath of Nissa; Case File Auditor; Nathan Drake, Treasure Hunter; Altar of the Lost; and for flash Valley Floodcaller; Raff Capashen, Ship's Mage; Kianne, Corrupted Memory; Skittering Cicada; Final-Word Phantom; Teferi, Time Raveler; Arlinn, the Pack's Hope | `phrases::without_probe_card` in the patterns that read \"[quality] spells\" as \"[quality] cards\" |\n\
| \"Sacrifice it and attach ~ to a creature you control. If you do, untap all creatures you control and ... there is an additional combat phase\": \"if you do\" asked only whether the Aura was attached, so it was so for a creature that can't be sacrificed (CR 118.12; the round trip passed it) | Breath of Fury | `patterns/conditions_this_way.rs` (`if_you_sacrificed_and_attached`) |\n\n\
Approximation the comparison accepts: \"cycle or discard\" triggers are compiled as discard \
triggers; cycling discards the card (CR 702.29a) and such a trigger triggers once for a \
cycled card (CR 702.29d), so the two are the same.\n\n";

/// What a passing card can still get wrong, kept with the generated report.
const LIMITS: &str = "## What the round trip can't see\n\n\
A card passes when its compiled abilities, put back into words, read like the card. Misreadings whose words come out the \
same pass. These kinds were found by reading the compiled abilities of new cards, and by changing them a node at a time and \
seeing which changes still pass (items cards7-review and roundtrip-mutate; \"The mutations\" below):\n\n\
- *When a sentence after a delayed ability is done.* An instruction inside \"At the beginning of ...\" and one done at once after it \
are the same words (The Wrath of Khan and U.S.S. Farragut passed). The renderer can't tell them apart: Oracle text doesn't mark the difference either.\n\
- *Which object \"it\" or \"that creature\" is.* The comparison reads \"it\", \"them\", \"that creature\" and the card's name alike where \
the renderer isn't sure which the card says (Massimo, the Magician passed). That the event has such an object or player at all is checked (`render/unsaid.rs`); the probe's checks of the compiled ability look for a pronoun bound to the wrong one. \
(\"He\", \"she\", \"him\" and \"her\" are the card itself, and only that matches them.)\n\
- *A card type that covers only the last of several subtypes.* \"Kraken, Leviathan, Octopus, or Serpent creature card\" was the rendering \
whether or not \"creature\" applied to all of them (Kenessos and The Sword of Kahless passed). This one the renderer now tells apart: \
where only the last has the type, the others are \"card\" on their own.\n\
- *When a player is looked up.* \"That opponent\" after a change of control was the rendering for the controller before and after it \
(Rules of Acquisition passed). The renderer now tells them apart, and a permanent's owner from its controller where the text has named one of them; \
Rules of Acquisition has an in-game test too.\n\
- *Which player \"that player\" is in a step of each player's turn.* In \"At the beginning of each end step, each opponent who lost life this turn loses that \
much life\" the player whose step it is and the one each instruction is done for read alike (Archfiend of Despair, which is right).\n\
- *Both qualities or either.* \"And\" isn't compared (it joins instructions, abilities and qualities alike), so \"Elves and Warriors\" and \
\"Elf Warriors\" read alike. A check of the compiled ability asks for one or the other by how the text lists the words (`either_or_both` in `render/unsaid.rs`); \
it sees card types and subtypes next to each other, not longer phrases.\n\
- *What the text leaves to the rules.* The zone an ability functions from (the probe checks that one), whether it's a mana ability (CR 605.1) \
or a characteristic-defining one (CR 604.3a), and whether a replacement effect is a self-replacement effect (CR 614.15) aren't in the words, \
and the rendering doesn't say them.\n\
- *Where a station card's power and toughness box is.* The box isn't in the Oracle text; only the reminder text \"It's an artifact creature at 4+\" \
says it, and reminder text isn't compared. The compiler reads that number, and a station card without the reminder text gets the box in its last striation. \
`tests/cards/roundtrip_mutate.rs` compares the box of every station card with the printed one.\n\n\
So a new card that passes still needs a test or a reading of its compiled form when it has one of these shapes.\n\n";

/// The section on `roundtrip --mutate`.
const MUTATE: &str = "## The mutations\n\n\
`roundtrip --mutate` (`crates/mtg-tools/src/roundtrip_mutate/`) asks which misreadings the round trip would miss. \
It takes the cards that pass, changes the compiled abilities of each one node at a time (a number, a player, a zone, a quality left out or added, \
a flag, a condition removed, one of several instructions dropped, one object noted for another) and compares each changed \
form with the real text again. A change that still passes is a *survivor*: had the compiler made that form, nobody would have seen it.\n\n\
- `--card NAME`, `--names FILE`, `--sample N` with `--seed S`, or every card that passes; `--minutes M` bounds the time and the report says how many cards \
weren't reached; `--jobs N` threads (default 2: the whole pool takes about 80 minutes). The largest kinds of survivor are printed, all of them written with `--write PATH`.\n\
- `--card NAME --set PATH JSON` shows both sides for one changed form.\n\
- `kinds.tsv` explains the kinds that may survive: *same* (the change means the same for the rules) or *unsaid* (it doesn't, and the text can't show it). \
Anything else is reported as not explained: teach the renderer to say it, `compare.rs` to tell it apart, or `render/unsaid.rs` to check the compiled form, \
and then see with `--check` whether a card that passed fails. A row needs a reason that holds for every card it matches.\n\n\
What it can't see:\n\n\
- a misreading that differs from the right form in more than one node, or in a way that isn't among its changes (it swaps names within their group and numbers for their neighbors, and the only things it adds are a few qualities of an object: \"other\", \"tapped\", \"token\", whose it is, a graveyard; \
it doesn't move an instruction into or out of a condition, an option or a later time);\n\
- anything about the cards that don't pass, and whether the engine plays a form as it reads;\n\
- what a named behavior does (`Custom`): the numbers and forms in its name are changed, not the words;\n\
- the *unsaid* kinds: which of several objects \"it\" is, the zone an ability functions from (the probe looks at both), what is noted for a later instruction;\n\
- names that only connect things (variables, links), beyond one variable for another.\n\n\
Run on Dec 25, 2026 over all 29,440 cards that pass, one change at a time: of 3,401,507 changed forms 218,706 still pass, of which 22,801 mean the same and 194,581 the text can't show (185,395 of them the zone an ability functions from, 6,351 which object or player \"it\" or \"they\" is). 1,324 on 622 cards aren't explained: most are phrases that a renderer recognizes as a whole for one or a few cards without looking at every part of the form (Phyrexian Splicer, Temporal Aperture, the cards that take what they revealed), so a wrong part there would pass. Before `unsaid.rs` checked what the text doesn't say of the form, 276,082 changed forms passed, of fewer tried, and 4,045 on 1,310 cards weren't explained.\n\n";

/// The probe's section of the report: measured with `roundtrip --probe --known` and
/// `--sample`.
const PROBE: &str = "## The probe\n\n\
`roundtrip --probe` (`crates/mtg-tools/src/roundtrip_probe/`) ranks the mismatches by how likely they are \
misreadings of the card rather than other wordings, so that the likeliest are read first. \
`docs/agents/items/roundtrip-probe-1.hits.tsv` is its list (`--write PATH` regenerates it), a line per hit: \
rank, score, card, ability (counted from 1 over the card's text; 0: not known), kind, the word, the text's \
span with what only it has in brackets, what the compiled ability has there, and the earlier item that read the card, if any.\n\n\
- *Text level*: the rendering is aligned with the Oracle text and each difference classified by what it touches: \
a referent, \"other\", a phrase or a word with rules weight (\"unless\", \"instead\", \"may\", a zone, a duration), a player, \
a number or X, any other word that isn't grammar, or the same words in another place. A difference many cards \
have is a habit of the renderer's and counts for less.\n\
- *The compiled ability*, for what the round trip can't tell apart (it reads \"it\", \"them\" and \"that creature\" alike), \
so also on passing cards: a pronoun bound to something other than the nearest object, \"that [noun]\" where nothing \
referred to is one, \"another\" as other than a source that can't be one, \"them\" as only the last of several targets, and the zone an ability functions from.\n\n\
Measured Dec 25, 2026 (a card is *flagged* from score 4):\n\n\
- Recall: 94 rows of the bug table above, recreated in `known_bugs.tsv` (`--known`). 7 weren't in the compiled ability. \
Of the other 87, 73 are flagged (84%); 18 would rank among the first 100 hits, 38 among the first 500, 56 among the \
first 1,000. The probe was tuned on rows 1 to 74 (57 of 67), and the checks of the compiled form (`render/unsaid.rs`), which it uses, on \
rows 88 to 94 (7 of 7), so neither says what to expect of bugs nobody has seen. Rows 75 to 87 were found by reading the cards of a new set (item cards7-review), \
without the probe: 7 of 13 were flagged then, which does; 9 are now, with checks written since. Missed of those thirteen: \
Tresserhorn's Lord, Returned; Goramou the Coral-Taken; U.S.S. Prometheus, Prototype; Borg Incursion. Missed of the others, scored too low: Ulvenwald Tracker; \
Graveyard Trespasser; Sauron, the Necromancer; Devouring Rage; Vesuva; Biotransference; Deafening Silence; Gollum, Scheming Guide; Gamble. Missed, no hit at all: \
Tempt with Glory (whom \"for each opponent who does\" counts). The old readings of Tempt with Glory and U.S.S. Prometheus would pass the round trip today.\n\
- False positives: 49 of the 29,440 passing cards are flagged (0.17%); of 100 random ones (`--sample 100`) none or one, depending on the seed and on which cards pass. \
All 49 were read and none is a misreading. Only the checks of the compiled ability can flag a passing card, so this \
says nothing about the text level.\n\
- Precision: 1,592 of the 3,167 mismatching cards are flagged, and most are probably only wordings. When the probe was written the first 100 were \
read, most by the listed difference alone, and no misreading was seen in them, after the ones found while writing it \
were fixed: Arm the Cathars at the text level, the five cards of row 73 by the checks of the compiled ability. That is \
not a precision: nobody has worked the list yet. Read from the top; the rank is worth more than the flag.\n\n";

/// Cards the coverage reports count: playable paper cards legal somewhere.
pub fn counted(c: &mtg_data::scryfall::ScryfallCard) -> bool {
    c.is_playable_card() && c.is_legal_somewhere() && c.is_paper()
}

/// A short description of how a mismatching card differs, used to group mismatches.
pub fn cluster_key(r: &CardCheck) -> String {
    if let Some(g) = r.gaps.first() {
        let g = g.split(['(', '{', ':']).next().unwrap_or(g).trim();
        return format!("gap: {g}");
    }
    let o: Vec<String> = r
        .unmatched_oracle
        .iter()
        .flat_map(|u| normalize_unit(u))
        .collect();
    let m: Vec<String> = r
        .unmatched_rendered
        .iter()
        .flat_map(|u| normalize_unit(u))
        .collect();
    if o.is_empty() {
        return "extra rendered ability".into();
    }
    if m.is_empty() {
        return "missing rendered ability".into();
    }
    let (a, b) = first_diff(&o, &m);
    let a = if a.is_empty() {
        "∅".to_string()
    } else {
        a.join(" ")
    };
    let b = if b.is_empty() {
        "∅".to_string()
    } else {
        b.join(" ")
    };
    format!("oracle `{a}` vs rendered `{b}`")
}

/// The first differing region of two token sequences (after their common prefix and
/// before their common suffix), each cut to a few tokens.
fn first_diff(a: &[String], b: &[String]) -> (Vec<String>, Vec<String>) {
    use mtg_engine::oracle::render::compare::token_eq;
    let p = a.iter().zip(b).take_while(|(x, y)| token_eq(x, y)).count();
    let (a2, b2) = (&a[p..], &b[p..]);
    let s = a2
        .iter()
        .rev()
        .zip(b2.iter().rev())
        .take_while(|(x, y)| token_eq(x, y))
        .count();
    let a3 = &a2[..a2.len() - s];
    let b3 = &b2[..b2.len() - s];
    let cut = |v: &[String]| v.iter().take(5).cloned().collect::<Vec<_>>();
    (cut(a3), cut(b3))
}

struct Options {
    card: Option<String>,
    filter: Option<String>,
    limit: usize,
    write: Option<String>,
    check: bool,
    ast: bool,
    clusters: usize,
    list: bool,
    all: bool,
}

fn parse(args: &[String]) -> Options {
    let mut o = Options {
        card: None,
        filter: None,
        limit: 20,
        write: None,
        check: false,
        ast: false,
        clusters: 0,
        list: false,
        all: false,
    };
    let mut i = 0;
    while i < args.len() {
        let next = args.get(i + 1).cloned();
        match args[i].as_str() {
            "--card" => {
                o.card = next.map(|s| s.to_lowercase());
                i += 1;
            }
            "--filter" => {
                o.filter = next.map(|s| s.to_lowercase());
                i += 1;
            }
            "--limit" => {
                o.limit = next.and_then(|s| s.parse().ok()).unwrap_or(20);
                i += 1;
            }
            "--write" => {
                o.write = next;
                i += 1;
            }
            "--clusters" => {
                o.clusters = next.and_then(|s| s.parse().ok()).unwrap_or(30);
                i += 1;
            }
            "--check" => o.check = true,
            "--ast" => o.ast = true,
            "--list" => o.list = true,
            "--all" => o.all = true,
            _ => {}
        }
        i += 1;
    }
    o
}

/// The round-trip results for every counted, fully supported card.
pub fn check_all(filter: impl Fn(&mtg_data::scryfall::ScryfallCard) -> bool) -> Vec<CardCheck> {
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    for c in mtg_data::cards().iter() {
        if !counted(c) || !filter(c) || !seen.insert(c.name.clone()) {
            continue;
        }
        let def = CardDef::from_scryfall(c);
        if !def.is_fully_supported() {
            continue;
        }
        out.push(check_card(&def));
    }
    out
}

pub fn print_card(r: &CardCheck) {
    println!(
        "== {} — {}",
        r.name,
        if r.pass { "PASS" } else { "MISMATCH" }
    );
    for (i, (o, m)) in r.faces.iter().enumerate() {
        if r.faces.len() > 1 {
            println!("  -- face {i}");
        }
        for u in o {
            println!("  oracle:   {}", u.replace('\n', " / "));
        }
        for u in m {
            println!("  rendered: {}", u.replace('\n', " / "));
        }
    }
    for g in &r.gaps {
        println!("  gap: {g}");
    }
    if !r.pass {
        println!("  cluster: {}", cluster_key(r));
        for u in &r.unmatched_oracle {
            println!("  - {}", normalize_unit(u).join(" "));
        }
        for u in &r.unmatched_rendered {
            println!("  + {}", normalize_unit(u).join(" "));
        }
    }
}

pub fn run(args: &[String]) {
    // "--norm TEXT...": the normalized tokens of each text, as the comparison sees them.
    if args.first().is_some_and(|a| a == "--norm") {
        for t in &args[1..] {
            println!("{}", normalize_unit(t).join(" "));
        }
        return;
    }
    if args.iter().any(|a| a == "--probe") {
        super::roundtrip_probe::run(args);
        return;
    }
    if args.iter().any(|a| a == "--mutate") {
        super::roundtrip_mutate::run(args);
        return;
    }
    let o = parse(args);
    if o.ast {
        for c in mtg_data::cards().iter() {
            if o.card.as_ref().is_some_and(|n| c.name.to_lowercase() != *n) {
                continue;
            }
            let def = CardDef::from_scryfall(c);
            for f in &def.faces {
                println!("== {} ==\n{}", f.chars.name, f.chars.rules_text);
                for a in &f.chars.abilities {
                    println!("{:#?}", a.kind);
                }
            }
            break;
        }
        return;
    }
    let card = o.card.clone();
    let filter = o.filter.clone();
    let results = check_all(|c| {
        if card.as_ref().is_some_and(|n| c.name.to_lowercase() != *n) {
            return false;
        }
        if let Some(f) = &filter {
            let text = c
                .faces()
                .iter()
                .map(|f| f.oracle_text.clone().unwrap_or_default())
                .collect::<Vec<_>>()
                .join("\n")
                .to_lowercase();
            if !text.contains(f.as_str()) {
                return false;
            }
        }
        true
    });
    if o.card.is_some() {
        for r in &results {
            print_card(r);
        }
        if results.is_empty() {
            println!("no fully supported card by that name");
        }
        return;
    }
    let total = results.len();
    let passing: Vec<&CardCheck> = results.iter().filter(|r| r.pass).collect();
    // Cards with hand-written abilities are counted apart: what those abilities do is in
    // code, not in the ability language the renderer reads.
    let failing: Vec<&CardCheck> = results
        .iter()
        .filter(|r| !r.pass && !r.hand_written)
        .collect();
    let hand_written = results.iter().filter(|r| !r.pass && r.hand_written).count();
    let mut clusters: BTreeMap<String, Vec<&str>> = BTreeMap::new();
    for r in &failing {
        clusters.entry(cluster_key(r)).or_default().push(&r.name);
    }
    let mut cl: Vec<(&String, &Vec<&str>)> = clusters.iter().collect();
    cl.sort_by(|a, b| b.1.len().cmp(&a.1.len()).then(a.0.cmp(b.0)));
    println!(
        "Round trip: {} of {total} fully supported cards pass ({:.1}%); {} mismatch; {hand_written} with hand-written abilities not checked",
        passing.len(),
        100.0 * passing.len() as f64 / total.max(1) as f64,
        failing.len()
    );
    if o.list {
        for r in failing.iter().take(o.limit) {
            print_card(r);
        }
    }
    if o.all {
        for r in &results {
            print_card(r);
        }
    }
    if o.clusters > 0 {
        for (k, v) in cl.iter().take(o.clusters) {
            println!(
                "{:5}  {k}  [{}]",
                v.len(),
                v.iter().take(3).cloned().collect::<Vec<_>>().join("; ")
            );
        }
    }
    if o.check {
        let path = super::repo_root().join(PASSING_LIST);
        let list = std::fs::read_to_string(&path).unwrap_or_default();
        let now: BTreeSet<&str> = passing.iter().map(|r| r.name.as_str()).collect();
        let checked: BTreeSet<&str> = results.iter().map(|r| r.name.as_str()).collect();
        let mut regressions = Vec::new();
        for name in list
            .lines()
            .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        {
            if !now.contains(name) && (o.filter.is_none() || checked.contains(name)) {
                regressions.push(name);
            }
        }
        if !regressions.is_empty() {
            println!("{} cards no longer pass the round trip:", regressions.len());
            for r in &regressions {
                println!("  {r}");
            }
            std::process::exit(1);
        }
        println!("all cards in {PASSING_LIST} still pass");
    }
    if let Some(path) = &o.write {
        let md = report(total, &passing, &failing, hand_written, &cl);
        std::fs::write(super::repo_root().join(path), md).expect("write report");
        // The list is by name: leave out a name the card database resolves to another card
        // (two cards with the same name, e.g. a digital-only one), which the engine test
        // would check instead.
        let db = mtg_engine::card::CardDb::global();
        let mut names: Vec<&str> = passing
            .iter()
            .map(|r| r.name.as_str())
            .filter(|n| db.get(n).is_some_and(|d| check_card(&d).pass))
            .collect();
        names.sort();
        let mut list = String::from(
            "# Cards whose compiled abilities render back to their Oracle text.\n# Generated by `mtg-tools roundtrip --write docs/ROUNDTRIP.md`; `roundtrip --check` and\n# the engine test `oracle_roundtrip` fail if one of them stops passing.\n",
        );
        for n in names {
            list.push_str(n);
            list.push('\n');
        }
        std::fs::write(super::repo_root().join(PASSING_LIST), list).expect("write list");
        println!("wrote {path} and {PASSING_LIST}");
    }
}

fn report(
    total: usize,
    passing: &[&CardCheck],
    failing: &[&CardCheck],
    hand_written: usize,
    clusters: &[(&String, &Vec<&str>)],
) -> String {
    use mtg_engine::oracle::render::compare::{EQUIVALENCES, IGNORED_WORDS};
    let squash = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut md = String::new();
    md.push_str("# Oracle round trip\n\n");
    md.push_str("Generated by `cargo run --release -p mtg-tools -- roundtrip --write docs/ROUNDTRIP.md`.\n\n");
    md.push_str("Every fully supported card's compiled abilities are rendered back into Oracle-style text (`crates/mtg-engine/src/oracle/render/`, written independently of the parser) and compared with the card's Oracle text after the same normalization on both sides (reminder text, self-references, case, punctuation, number words, grammatical number). A card *passes* when every ability matches. `docs/roundtrip-passing.txt` lists the passing cards; they must stay passing (`roundtrip --check`, engine test `oracle_roundtrip`).\n\n");
    md.push_str(&format!(
        "- Fully supported cards checked: **{total}**\n- Round-trip verified: **{}** ({:.1}%)\n- Mismatches: **{}**\n- With hand-written abilities (`crates/mtg-engine/src/cards/`), not checked: **{hand_written}**\n\n",
        passing.len(),
        100.0 * passing.len() as f64 / total.max(1) as f64,
        failing.len()
    ));
    md.push_str(FINDINGS);
    md.push_str(LIMITS);
    md.push_str(PROBE);
    md.push_str(MUTATE);
    md.push_str("## Allowed equivalences\n\nApplied to both sides (`compare.rs`, `EQUIVALENCES`):\n\n| Pattern | Replacement | Why |\n|---|---|---|\n");
    for e in EQUIVALENCES {
        md.push_str(&format!(
            "| `{}` | `{}` | {} |\n",
            e.pattern.replace('|', "\\|"),
            e.replacement,
            squash(e.why).replace('|', "\\|")
        ));
    }
    md.push_str("\nSentence forms made uniform (`SENTENCE_FORMS`, `sentence_rewrites`):\n\n");
    for (form, why) in mtg_engine::oracle::render::compare::SENTENCE_FORMS {
        md.push_str(&format!("- {form}: {why}\n"));
    }
    md.push_str("\nIgnored words (`IGNORED_WORDS`):\n\n");
    for (w, why) in IGNORED_WORDS {
        md.push_str(&format!("- `{w}`: {}\n", squash(why)));
    }
    md.push_str(
        "\nQuantifiers that may be left out but never stand for one another \
         (`OPTIONAL_QUANTIFIERS`):\n\n",
    );
    for (w, why) in mtg_engine::oracle::render::compare::OPTIONAL_QUANTIFIERS {
        md.push_str(&format!("- `{w}`: {}\n", squash(why)));
    }
    md.push_str("\n## Mismatch clusters\n\n| Cards | Difference | Examples |\n|---:|---|---|\n");
    for (k, v) in clusters.iter().take(200) {
        md.push_str(&format!(
            "| {} | {} | {} |\n",
            v.len(),
            k.replace('|', "\\|"),
            v.iter().take(3).cloned().collect::<Vec<_>>().join("; ")
        ));
    }
    md.push_str("\n## Sample mismatches\n\n");
    for r in failing.iter().take(80) {
        md.push_str(&format!("### {}\n\n", r.name));
        for u in &r.unmatched_oracle {
            md.push_str(&format!("- Oracle: {}\n", u.replace('\n', " / ")));
        }
        for u in &r.unmatched_rendered {
            md.push_str(&format!("- Rendered: {}\n", u.replace('\n', " / ")));
        }
        for g in &r.gaps {
            md.push_str(&format!("- Gap: {g}\n"));
        }
        md.push('\n');
    }
    md
}
