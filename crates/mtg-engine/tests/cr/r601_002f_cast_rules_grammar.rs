//! Casting / playing / paying rules (`GameRule`s of `cast_rules.rs`, CR 601.2f, 601.3,
//! 305.1) compiled from neutral wordings (custom cards, not the cards the wordings come
//! from), with the scopes the grammar accepts. Most check the compiled ability and its
//! behaviour in a game; those that only check what compiles (and what doesn't) cite no
//! rule.

use super::r600_common::compile_def;
use mtg_engine::ability::*;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::types::*;
use mtg_engine::*;

/// The compiled abilities of a custom card with `text`, none unsupported.
fn compiled(name: &str, type_line: &str, text: &str) -> mtg_engine::card::CardDef {
    let def = compile_def(name, type_line, "{1}", text);
    assert!(
        !unsupported(&def),
        "{text}: {:?}",
        def.faces[0].chars.abilities
    );
    def
}

/// Whether a compiled definition has an ability the compiler didn't understand.
fn unsupported(def: &mtg_engine::card::CardDef) -> bool {
    def.faces[0]
        .chars
        .abilities
        .iter()
        .any(|a| matches!(a.kind, AbilityKind::Unsupported(_)))
}

/// The static rule of a definition's first ability.
fn rule_of(def: &mtg_engine::card::CardDef) -> GameRule {
    match &def.faces[0].chars.abilities[0].kind {
        AbilityKind::Static(s) => match &s.effect {
            StaticEffect::Rule(r) => r.clone(),
            other => panic!("not a rule: {other:?}"),
        },
        other => panic!("not a static ability: {other:?}"),
    }
}

#[test]
fn creature_spells_cost_at_least_four_mana() {
    cr!("601.2f");
    let def = compiled(
        "Quadsphere",
        "Artifact",
        "Each creature spell that would cost less than four mana to cast costs four mana to cast.",
    );
    assert!(matches!(
        rule_of(&def),
        GameRule::MinimumSpellCost { mana: 4, .. }
    ));
    let mut t = TestGame::new(2);
    t.custom(P1, def, Zone::Battlefield);
    t.g.recompute();
    // A creature spell: {G} costs four.
    t.lands(P0, "Forest", 3);
    let elf = t.hand(P0, "Llanowar Elves");
    assert!(t.cast(P0, elf).try_go().is_err());
    t.lands(P0, "Forest", 1);
    let elf = t.g.current(elf);
    t.cast(P0, elf).go();
    t.resolve();
    assert_eq!(t.named_on_battlefield("Llanowar Elves").len(), 1);
    // A noncreature spell isn't affected: Giant Growth costs {G}.
    let mut t = TestGame::new(2);
    let def = compiled(
        "Quadsphere",
        "Artifact",
        "Each creature spell that would cost less than four mana to cast costs four mana to cast.",
    );
    t.custom(P1, def, Zone::Battlefield);
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.g.recompute();
    t.lands(P0, "Forest", 1);
    let growth = t.hand(P0, "Giant Growth");
    t.cast(P0, growth).target(bears).go();
    t.resolve();
    assert_eq!(t.g.obj(bears).power(), 5);
}

#[test]
fn unequal_amounts_dont_parse() {
    let def = compile_def(
        "Oddsphere",
        "Artifact",
        "{1}",
        "Each spell that would cost less than three mana to cast costs four mana to cast.",
    );
    assert!(unsupported(&def));
}

/// The kind of every ability of a compiled definition, as text.
fn kinds(def: &mtg_engine::card::CardDef) -> String {
    format!("{:?}", def.faces[0].chars.abilities)
}

#[test]
fn each_player_cant_cast_spells_sharing_a_color_with_the_last_spell() {
    cr!("601.3");
    let def = compiled(
        "Color Lock",
        "Enchantment",
        "Each player can't cast spells that share a color with the spell most recently cast this turn.",
    );
    assert!(matches!(
        rule_of(&def),
        GameRule::CantCastSharingColorWithLastSpell(PlayerFilter::Any)
    ));
    let mut t = TestGame::new(2);
    t.custom(P1, def, Zone::Battlefield);
    t.g.recompute();
    t.lands(P0, "Mountain", 2);
    t.lands(P0, "Forest", 1);
    t.lands(P1, "Mountain", 1);
    let a = t.hand(P0, "Lightning Bolt");
    let b = t.hand(P0, "Shock");
    let theirs = t.hand(P1, "Shock");
    let fog = t.hand(P0, "Fog");
    t.cast(P0, a).target(P1).go();
    t.resolve();
    // After a red spell, neither player can cast another one.
    assert!(t.cast(P0, b).target(P1).try_go().is_err());
    assert!(t.cast(P1, theirs).target(P0).try_go().is_err());
    t.clear_answers();
    // A green one can be cast, and then a red one again.
    t.cast(P0, fog).go();
    t.resolve();
    t.cast(P1, theirs).target(P0).go();
    t.resolve();
    assert_eq!((t.life(P0), t.life(P1)), (18, 17));
}

#[test]
fn you_can_cast_only_two_more_spells_this_turn() {
    cr!("601.3");
    let def = compiled(
        "Two More",
        "Sorcery",
        "You can cast only two more spells this turn.",
    );
    assert!(kinds(&def).contains("OnlyMoreSpellsThisTurn { n: 2"));
    let mut t = TestGame::new(2);
    let s = t.custom(P0, def, Zone::Hand(P0));
    t.lands(P0, "Mountain", 4);
    t.cast(P0, s).go();
    t.resolve();
    for name in ["Lightning Bolt", "Shock"] {
        let c = t.hand(P0, name);
        t.cast(P0, c).target(P1).go();
        t.resolve();
    }
    let c = t.hand(P0, "Lightning Bolt");
    assert!(t.cast(P0, c).target(P1).try_go().is_err());
}

#[test]
fn the_player_with_the_most_permanents_cant_cast_creature_spells() {
    cr!("601.3");
    let def = compiled(
        "Damper",
        "Artifact",
        "A player who controls more permanents than each other player can't cast creature spells.",
    );
    // Only the casting restriction: lands may still be played.
    assert!(!kinds(&def).contains("CantPlayLands"));
    let mut t = TestGame::new(2);
    t.custom(P1, def, Zone::Battlefield);
    t.lands(P0, "Forest", 3);
    let bears = t.hand(P0, "Grizzly Bears");
    let land = t.hand(P0, "Forest");
    t.g.recompute();
    assert!(t.cast(P0, bears).try_go().is_err());
    assert!(t.play_land(P0, land).is_ok());
}

#[test]
fn tapping_only_permanents_you_dont_control() {
    cr!("605.3a", "106.6");
    let def = compiled(
        "Borrow Mana",
        "Instant",
        "Until end of turn, you may tap creatures you don't control for mana. Spend this mana only to cast spells.",
    );
    assert!(kinds(&def).contains("TapForManaOthers"));
    // P0 pays Giant Growth's {G} by tapping P1's Llanowar Elves; that mana can't pay for
    // an ability.
    let mut t = TestGame::new(2);
    let s = t.custom(P0, def, Zone::Hand(P0));
    t.lands(P0, "Island", 1);
    let elves = t.battlefield(P1, "Llanowar Elves");
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.cast(P0, s).go();
    t.resolve();
    let growth = t.hand(P0, "Giant Growth");
    t.cast(P0, growth).target(bears).go();
    t.resolve();
    assert!(t.g.obj(elves).tapped);
    assert_eq!(t.pt(bears), (5, 5));
    let elves2 = t.battlefield(P1, "Llanowar Elves");
    t.activate(P0, elves2, 0, &[]).unwrap();
    let pool = &t.g.players[0].mana_pool.mana;
    assert_eq!(pool.len(), 1);
    assert_eq!(
        pool[0].restriction,
        Some(mtg_engine::mana::ManaRestriction::SpellsOnly)
    );
    // Permanents you control are yours to tap already: not this rule.
    let def = compile_def(
        "Own Mana",
        "Instant",
        "{1}",
        "Until end of turn, you may tap lands you control for mana.",
    );
    assert!(!kinds(&def).contains("TapForManaOthers"));
}

#[test]
fn artifacts_tapped_rather_than_paying_mana() {
    cr!("602.1e");
    let def = compiled(
        "Clockwork Well",
        "Artifact",
        "{2}, {T}: You gain 2 life. For each mana in this ability's activation cost, you may tap an untapped artifact you control rather than pay that mana.",
    );
    assert!(kinds(&def).contains("TapRatherThanPayMana"));
    let mut t = TestGame::new(2);
    let well = t.custom(P0, def, Zone::Battlefield);
    let a = t.battlefield(P0, "Ornithopter");
    let b = t.battlefield(P0, "Ornithopter");
    t.g.recompute();
    t.activate(P0, well, 0, &[]).unwrap();
    t.resolve_all();
    assert_eq!(t.life(P0), 22);
    assert!(t.g.obj(a).tapped && t.g.obj(b).tapped);
}

#[test]
fn double_x_only_of_a_triggering_spell() {
    cr!("107.3m");
    let def = compiled(
        "X Doubler",
        "Enchantment",
        "Whenever you cast a permanent spell with a mana cost that contains {X}, double the value of X.",
    );
    assert!(kinds(&def).contains("double the value of X"));
    // Endless One ("enters with X +1/+1 counters") cast with X = 2 enters with four.
    let mut t = TestGame::new(2);
    t.custom(P0, def, Zone::Battlefield);
    t.g.recompute();
    t.lands(P0, "Wastes", 2);
    let one = t.hand(P0, "Endless One");
    t.cast(P0, one).x(2).go();
    t.resolve_all();
    let one = t.named_on_battlefield("Endless One")[0];
    assert_eq!(t.counters(one, "+1/+1"), 4);
    // Not in a spell: there's no triggering spell whose X it would be.
    let def = compile_def("X Spell", "Instant", "{1}", "Double the value of X.");
    assert!(unsupported(&def));
}

#[test]
fn artifacts_entering_from_exile_are_shuffled_in() {
    cr!("614.1a", "614.12");
    interp!("would-enter-checks-the-permanent-as-it-would-exist");
    let def = compiled(
        "No Return",
        "Instant",
        "Until end of turn, if one or more artifacts would enter from exile or after being cast from exile, their owners shuffle them into their libraries instead.",
    );
    assert!(kinds(&def).contains("CastFrom(Exile)"));
    // Mind Stone, an artifact card in exile, is shuffled into its owner's library; Grizzly
    // Bears isn't an artifact and enters.
    let mut t = TestGame::new(2);
    let s = t.custom(P0, def, Zone::Hand(P0));
    t.lands(P0, "Island", 1);
    t.cast(P0, s).go();
    t.resolve();
    let lib = t.library_size(P1);
    for name in ["Mind Stone", "Grizzly Bears"] {
        let card = t.exile(P1, name);
        t.g.move_object_ev(mtg_engine::replacement::MoveEv {
            obj: card,
            to: Zone::Battlefield,
            pos: LibraryPosition::Top,
            cause: mtg_engine::events::MoveCause::Effect,
            by: Some(P1),
            etb: mtg_engine::replacement::EtbInfo {
                controller: Some(P1),
                ..Default::default()
            },
            source: None,
        });
        t.settle();
    }
    assert!(t.named_on_battlefield("Mind Stone").is_empty());
    assert_eq!(t.named_on_battlefield("Grizzly Bears").len(), 1);
    assert_eq!(t.library_size(P1), lib + 1);
}

#[test]
fn cast_a_spell_for_its_suspend_cost_or_an_alternative_cost_keywords() {
    interp!("keyword-cost-instruction-casts-that-way");
    let def = compiled(
        "Time Gate",
        "Artifact",
        "{1}, {T}: You may cast a spell with suspend from your hand. If you do, pay its suspend cost rather than its mana cost.",
    );
    assert!(kinds(&def).contains("keyword cost:Suspend"));
    // Evoke is itself an alternative cost: the card is cast that way, evoked (gaps-fixes-3;
    // `tests/cr/r118_009_cast_for_a_keyword_cost.rs`).
    let def = compile_def(
        "Evoke Gate",
        "Artifact",
        "{1}",
        "{1}, {T}: You may cast a spell with evoke from your hand. If you do, pay its evoke cost rather than its mana cost.",
    );
    assert!(kinds(&def).contains("keyword cost:Evoke"));
    // Flashback's cost is one to cast the card from a graveyard, with a rule about the cost
    // being paid that a cast from the hand wouldn't get; prowl's comes with a condition of
    // its own; whether emerge's includes the creature sacrificed with it is open: none is
    // compiled.
    for keyword in ["flashback", "prowl", "emerge"] {
        let def = compile_def(
            "Keyword Gate",
            "Artifact",
            "{1}",
            &format!(
                "{{1}}, {{T}}: You may cast a spell with {keyword} from your hand. If you do, pay its {keyword} cost rather than its mana cost."
            ),
        );
        assert!(!kinds(&def).contains("keyword cost"), "{keyword}");
    }
    // Nor does a spell with another quality: the instruction casts any card with the
    // keyword.
    let def = compile_def(
        "Picky Gate",
        "Artifact",
        "{1}",
        "{1}, {T}: You may cast a creature spell with suspend from your hand. If you do, pay its suspend cost rather than its mana cost.",
    );
    assert!(!kinds(&def).contains("keyword cost"));
}

#[test]
fn neutral_wordings_of_the_other_casting_patterns_compile() {
    for (name, ty, text, needle) in [
        (
            "Graveyard Lich",
            "Creature — Zombie",
            "You may cast ~ from your graveyard, but not from anywhere else.",
            "CastOnlyFromOwn",
        ),
        (
            "Deep Diver",
            "Creature — Fish",
            "While you're searching your library, you may cast ~ from your library.",
            "CastWhileSearching",
        ),
        (
            "Wizard of Both",
            "Creature — Human Wizard",
            "Whenever you cast an instant or sorcery spell, you may cast up to one target card of the other type from your graveyard. If a spell cast from your graveyard this way would be put into your graveyard, exile it instead.",
            "of the other type",
        ),
        (
            "Top Deck",
            "Artifact",
            "{3}, {T}: Shuffle your library, then reveal the top card. Until end of turn, for as long as that card remains on top of your library, play with the top card of your library revealed and you may play that card without paying its mana cost.",
            "while_on_top: true",
        ),
        (
            "Flip Contest",
            "Sorcery",
            "Each player exiles the top card of their library. Until end of turn, you may play the card you own exiled this way and each other card exiled this way with lesser mana value than it without paying their mana costs.",
            "ManaValue(Lt",
        ),
        (
            "Ember Bird",
            "Creature — Bird",
            "If ~ would die, return it to its owner's hand instead. Until that player's next turn, that player plays with that card revealed in their hand and can't play it.",
            "RevealedAndUnplayable",
        ),
        (
            "Charged Urn",
            "Artifact",
            "{T}: Add {C}. Spend this mana only to cast the last card exiled with ~.",
            "last card exiled",
        ),
        (
            "Mana Star",
            "Artifact",
            "{2}, {T}: For one spell this turn, you may spend mana as though it were mana of any type to pay that spell's mana cost.",
            "SpendAnyTypeForOneSpell",
        ),
    ] {
        let def = compiled(name, ty, text);
        assert!(kinds(&def).contains(needle), "{text}: {}", kinds(&def));
    }
}

#[test]
fn colored_mana_of_the_cost_paid_by_tapping_creatures() {
    cr!("602.1e");
    interp!("tap-rather-than-pay-covers-any-mana-of-the-total-cost");
    let def = compiled(
        "Green Well",
        "Artifact",
        "{G}{G}, {T}: You gain 2 life. For each mana in this ability's activation cost, you may tap an untapped creature you control rather than pay that mana.",
    );
    let mut t = TestGame::new(2);
    let well = t.custom(P0, def, Zone::Battlefield);
    let a = t.battlefield(P0, "Grizzly Bears");
    let b = t.battlefield(P0, "Grizzly Bears");
    t.g.recompute();
    // No mana at all: the two creatures pay {G}{G}.
    t.activate(P0, well, 0, &[]).unwrap();
    t.resolve_all();
    assert_eq!(t.life(P0), 22);
    assert!(t.g.obj(a).tapped && t.g.obj(b).tapped);
}

#[test]
fn mana_for_the_last_card_exiled_isnt_for_a_token_its_source_created_later() {
    cr!("106.6", "607.2a");
    let def = compiled(
        "Charged Urn",
        "Artifact",
        "{T}: You may exile a nonland card from your hand. You may cast that card for as long as it remains exiled.\n{1}: Create a 1/1 colorless Thopter artifact creature token with flying.\n{T}: Add {R}. Spend this mana only to cast the last card exiled with this artifact.",
    );
    let mut t = TestGame::new(2);
    let urn = t.custom(P0, def, Zone::Battlefield);
    t.g.recompute();
    let bolt = t.hand(P0, "Lightning Bolt");
    t.answer_choose(P0, &[Entity::Object(bolt)]);
    t.activate(P0, urn, 0, &[]).unwrap();
    t.resolve_all();
    assert!(t.in_exile("Lightning Bolt"));
    // The token is linked to the Urn too (it was created with it), after the Bolt.
    t.lands(P0, "Wastes", 1);
    t.activate(P0, urn, 1, &[]).unwrap();
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Thopter Token").len(), 1);
    // The Urn's mana pays for the Bolt, the last card exiled with it.
    t.g.untap(urn);
    let bolt = t.g.current(bolt);
    t.cast(P0, bolt).target(P1).go();
    t.resolve();
    assert_eq!(t.life(P1), 17);
    assert!(t.g.obj(urn).tapped);
}
