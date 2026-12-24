//! Rulings of damage replacement and prevention: Furnace of Rath, Torbran, Gisela,
//! Worship, Pariah, Circle of Protection: Red, Stuffy Doll, Soul-Scar Mage.

use crate::common::*;

/// Mending Hands: "Prevent the next 4 damage that would be dealt to any target this
/// turn."
fn mending_hands(eff: EffectId, to: Target) -> Effect {
    prevent_next(eff, P0, to, 4)
}

/// Torbran: "If a red source you control would deal damage to an opponent or a
/// permanent an opponent controls, it deals that much damage plus 2 instead."
fn torbran(s: &mut S, eff: EffectId, id: ObjectId, controller: PlayerId) -> EffectId {
    s.bf(
        id,
        controller,
        Chars {
            colors: vec![Color::Red],
            ..creature_chars("Torbran, Thane of Red Fell", 2, 4)
        },
    );
    s.eff(Effect::static_ability(
        eff,
        id,
        controller,
        Pattern::damage(
            ObjFilter::any()
                .color(Color::Red)
                .controlled_by(PlayerRel::You),
            RecipientFilter::either(
                PlayerRel::Opponent,
                ObjFilter::any().controlled_by(PlayerRel::Opponent),
            ),
        ),
        Action::AddDamage { amount: 2 },
    ))
}

/// Gisela: doubles damage to opponents and their permanents; prevents half (rounded
/// up) of damage to you and your permanents. Returns (double, prevent).
fn gisela(s: &mut S, eff: EffectId, id: ObjectId, controller: PlayerId) -> (EffectId, EffectId) {
    s.creature(id, controller, "Gisela, Blade of Goldnight", 5, 5);
    let a = s.eff(Effect::static_ability(
        eff,
        id,
        controller,
        Pattern::damage(
            ObjFilter::any(),
            RecipientFilter::either(
                PlayerRel::Opponent,
                ObjFilter::any().controlled_by(PlayerRel::Opponent),
            ),
        ),
        Action::MultiplyDamage { factor: 2 },
    ));
    let b = s.eff(Effect::static_ability(
        eff + 1,
        id,
        controller,
        Pattern::damage(
            ObjFilter::any(),
            RecipientFilter::either(
                PlayerRel::You,
                ObjFilter::any().controlled_by(PlayerRel::You),
            ),
        ),
        Action::Prevent {
            amount: PreventAmount::HalfRoundedUp,
            then: vec![],
        },
    ));
    (a, b)
}

fn red_creature(s: &mut S, id: ObjectId, controller: PlayerId, p: i64) -> ObjectId {
    s.bf(
        id,
        controller,
        Chars {
            colors: vec![Color::Red],
            ..creature_chars("Red Creature", p, p)
        },
    )
}

#[test]
fn furnace_of_rath_two_of_them_and_the_source() {
    cr!("614.5", "120.7");
    ruling!(
        "Furnace of Rath",
        "If you have two of these on the battlefield, the damage is multiplied by 4."
    );
    ruling!("Furnace of Rath", "The multiplied damage counts in all ways as if it came from the original source. Furnace of Rath is not the source.");
    let mut s = S::new(2);
    furnace(&mut s, 1, 20, P0);
    furnace(&mut s, 2, 21, P1);
    s.creature(10, P0, "Source", 3, 3);
    s.step(vec![Event::damage(10, Target::Player(P1), 3)]);
    let out = s.run();
    assert_eq!(damage_dealt(&out), vec![(10, Target::Player(P1), 12)]);
}

#[test]
fn furnace_of_rath_divides_before_doubling() {
    cr!("614.5", "120.4b");
    ruling!("Furnace of Rath", "If a spell or ability damages multiple things, divide up the damage before applying this effect.");
    ruling!(
        "Furnace of Rath",
        "The trample rules cause damage to be divided before it is doubled."
    );
    let mut s = S::new(2);
    furnace(&mut s, 1, 20, P0);
    s.creature(10, P0, "Trampler", 5, 5);
    s.creature(11, P1, "Blocker", 2, 2);
    // The 5 is divided (2 to the blocker, 3 to the player) before doubling.
    s.step(vec![
        Event::combat_damage(10, Target::Object(11), 2),
        Event::combat_damage(10, Target::Player(P1), 3),
    ]);
    let out = s.run();
    assert_eq!(
        damage_dealt(&out),
        vec![(10, Target::Object(11), 4), (10, Target::Player(P1), 6)]
    );
}

#[test]
fn furnace_of_rath_and_mending_hands_in_either_order() {
    cr!("616.1", "616.1e", "615.7");
    ruling!("Furnace of Rath", "That player can either (a) prevent 4 damage first and then let Furnace of Rath double the remaining 1 damage, taking 2 damage, or (b) double the damage to 10 and then prevent 4 damage, taking 6 damage.");
    for (first, taken) in [(2, 2), (1, 6)] {
        let mut s = S::new(2);
        furnace(&mut s, 1, 20, P1);
        s.eff(mending_hands(2, Target::Player(P0)));
        s.add(50, P1, Zone::Stack, chars("Lava Axe", &[Sorcery]));
        s.step(vec![Event::damage(50, Target::Player(P0), 5)]);
        s.script(vec![pick_effect(first)]);
        let out = s.run();
        assert_eq!(out.decisions[0].chooser, P0);
        assert_eq!(life(&out, P0), 20 - taken);
    }
}

#[test]
fn torbran_divides_then_adds() {
    cr!("614.1a", "120.4b");
    ruling!(
        "Torbran, Thane of Red Fell",
        "These amounts are then modified to 4 and 5, respectively."
    );
    ruling!(
        "Torbran, Thane of Red Fell",
        "The additional 2 damage is dealt by the same source as the original source of damage."
    );
    let mut s = S::new(2);
    torbran(&mut s, 1, 20, P0);
    red_creature(&mut s, 10, P0, 5);
    s.creature(11, P1, "Blocker", 2, 2);
    s.step(vec![
        Event::combat_damage(10, Target::Object(11), 2),
        Event::combat_damage(10, Target::Player(P1), 3),
    ]);
    // Not to me, not from a nonred source.
    s.creature(12, P0, "Green", 2, 2);
    s.step(vec![
        Event::damage(12, Target::Player(P1), 2),
        Event::damage(10, Target::Player(P0), 1),
    ]);
    let out = s.run();
    assert_eq!(
        damage_dealt(&out),
        // (the second step's events in APNAP order of the affected players)
        vec![
            (10, Target::Object(11), 4),
            (10, Target::Player(P1), 5),
            (10, Target::Player(P0), 1),
            (12, Target::Player(P1), 2)
        ]
    );
}

#[test]
fn torbran_after_all_damage_is_prevented() {
    cr!("614.7a", "616.1e");
    ruling!(
        "Torbran, Thane of Red Fell",
        "If all of the damage is prevented, Torbran's effect no longer applies."
    );
    ruling!("Torbran, Thane of Red Fell", "the player being dealt damage or the controller of the permanent being dealt damage chooses an order");
    for (first, taken) in [(2, 0), (1, 2)] {
        let mut s = S::new(2);
        torbran(&mut s, 1, 20, P0);
        red_creature(&mut s, 10, P0, 3);
        s.eff(prevent_next(2, P1, Target::Player(P1), 3));
        s.step(vec![Event::combat_damage(10, Target::Player(P1), 3)]);
        s.script(vec![pick_effect(first)]);
        let out = s.run();
        assert_eq!(out.decisions[0].chooser, P1);
        assert_eq!(life(&out, P1), 20 - taken);
        if first == 2 {
            assert_eq!(out.applied(), vec![2]);
        }
    }
}

#[test]
fn gisela_doubles_from_any_source_and_divides_first() {
    cr!("614.1a", "120.4b");
    ruling!(
        "Gisela, Blade of Goldnight",
        "including sources controlled by those opponents"
    );
    ruling!(
        "Gisela, Blade of Goldnight",
        "These amounts are then doubled to 4 and 6 damage, respectively."
    );
    let mut s = S::new(2);
    gisela(&mut s, 1, 20, P0);
    s.creature(10, P0, "Trampler", 5, 5);
    s.creature(11, P1, "Blocker", 2, 2);
    s.creature(12, P1, "Their Own", 1, 1);
    s.step(vec![
        Event::combat_damage(10, Target::Object(11), 2),
        Event::combat_damage(10, Target::Player(P1), 3),
    ]);
    s.step(vec![Event::damage(12, Target::Player(P1), 1)]);
    let out = s.run();
    assert_eq!(
        damage_dealt(&out),
        vec![
            (10, Target::Object(11), 4),
            (10, Target::Player(P1), 6),
            (12, Target::Player(P1), 2)
        ]
    );
}

#[test]
fn gisela_prevention_and_another_effect_in_the_recipients_order() {
    cr!("616.1", "616.1e", "615.1a");
    ruling!("Gisela, Blade of Goldnight", "the player being dealt damage (or the controller of the permanent being dealt damage) chooses the order");
    for (first, taken) in [(3, 4), (1, 5)] {
        let mut s = S::new(2);
        gisela(&mut s, 2, 20, P0);
        furnace(&mut s, 1, 21, P1);
        s.creature(10, P1, "Source", 5, 5);
        s.step(vec![Event::damage(10, Target::Player(P0), 5)]);
        s.script(vec![pick_effect(first)]);
        let out = s.run();
        // Prevent half of 5 (3) then double 2 → 4; or double to 10 then prevent 5 → 5.
        assert_eq!(life(&out, P0), 20 - taken, "first {first}");
    }
}

/// Worship: "If you control a creature, damage that would reduce your life total to
/// less than 1 reduces it to 1 instead."
pub fn worship(s: &mut S, eff: EffectId, id: ObjectId, controller: PlayerId) -> EffectId {
    s.bf(id, controller, chars("Worship", &[Enchantment]));
    s.eff(
        Effect::static_ability(
            eff,
            id,
            controller,
            Pattern::LoseLife {
                player: PlayerRel::You,
                from_damage: Some(true),
            },
            Action::LifeFloor { floor: 1 },
        )
        .when(Condition::YouControl {
            filter: ObjFilter::typed(Creature),
            at_least: 1,
        }),
    )
}

#[test]
fn worship_reduces_the_life_total_to_one_not_the_damage() {
    cr!("120.4c", "120.3a", "614.1a");
    ruling!(
        "Worship",
        "It reduces your life total to 1, not the damage to 1."
    );
    ruling!("Worship", "Worship does not prevent damage.");
    ruling!("Worship", "loss of life bypasses Worship");
    let mut s = S::new(2);
    worship(&mut s, 1, 20, P0);
    s.creature(21, P0, "Any Creature", 1, 1);
    s.creature(10, P1, "Big", 25, 25);
    s.step(vec![Event::combat_damage(10, Target::Player(P0), 25)]);
    let out = s.run();
    // The 25 damage is dealt; the life loss is what's reduced.
    assert_eq!(damage_dealt(&out), vec![(10, Target::Player(P0), 25)]);
    assert_eq!(life(&out, P0), 1);
    // At the edge: damage that would leave 0 leaves 1; damage that leaves 1 or more
    // isn't changed.
    for (dealt, left) in [(20, 1), (19, 1), (18, 2)] {
        let mut s = S::new(2);
        worship(&mut s, 1, 20, P0);
        s.creature(21, P0, "Any Creature", 1, 1);
        s.creature(10, P1, "Big", 25, 25);
        s.step(vec![Event::combat_damage(10, Target::Player(P0), dealt)]);
        assert_eq!(life(&s.run(), P0), left, "{dealt} damage");
    }

    // Life loss that isn't damage isn't affected; nor is damage without a creature.
    let mut s = S::new(2);
    worship(&mut s, 1, 20, P0);
    s.creature(21, P0, "Any Creature", 1, 1);
    s.step(vec![Event::LoseLife {
        player: P0,
        amount: 25,
        from_damage: false,
    }]);
    assert_eq!(life(&s.run(), P0), -5);
    let mut s = S::new(2);
    worship(&mut s, 1, 20, P0);
    s.creature(10, P1, "Big", 25, 25);
    s.step(vec![Event::damage(10, Target::Player(P0), 25)]);
    assert_eq!(life(&s.run(), P0), -5);
}

#[test]
fn ali_from_cairo_destroyed_at_the_same_time() {
    cr!("120.4c", "614.1a");
    ruling!(
        "Ali from Cairo",
        "if he takes lethal damage or is destroyed at the same time you take damage, the ability helps you"
    );
    ruling!(
        "Ali from Cairo",
        "If the damage occurs after it goes to the graveyard, however, it is not affected"
    );
    // Ali from Cairo: "Damage that would reduce your life total to less than 1 reduces
    // it to 1 instead." Ali is destroyed at the same time P0 is dealt 25 damage: P0 is
    // left at 1. Damage dealt afterwards isn't affected.
    let ali = |s: &mut S| {
        s.creature(20, P0, "Ali from Cairo", 0, 1);
        s.eff(Effect::static_ability(
            1,
            20,
            P0,
            Pattern::LoseLife {
                player: PlayerRel::You,
                from_damage: Some(true),
            },
            Action::LifeFloor { floor: 1 },
        ));
        s.creature(10, P1, "Big", 25, 25);
    };
    let mut s = S::new(2);
    ali(&mut s);
    s.step(vec![
        Event::destroy(20),
        Event::damage(10, Target::Player(P0), 25),
    ]);
    let out = s.run();
    assert_eq!(zone_of(&out, 20), Zone::Graveyard);
    assert_eq!(life(&out, P0), 1);

    let mut s = S::new(2);
    ali(&mut s);
    s.step(vec![Event::destroy(20)]);
    s.step(vec![Event::damage(10, Target::Player(P0), 25)]);
    assert_eq!(life(&s.run(), P0), -5);
}

#[test]
fn fortune_thief_doesnt_apply_below_one_life() {
    cr!("614.1a", "120.3a");
    ruling!("Fortune Thief", "If your life total is less than 1 but you've somehow avoided losing the game, Fortune Thief's effect won't apply at all if you're dealt damage.");
    // Fortune Thief: "Damage that would reduce your life total to less than 1 reduces
    // it to 1 instead." At 0 life, 3 damage takes P0 to -3.
    let mut s = S::new(2);
    s.player(P0).life = 0;
    s.creature(20, P0, "Fortune Thief", 0, 1);
    s.eff(Effect::static_ability(
        1,
        20,
        P0,
        Pattern::LoseLife {
            player: PlayerRel::You,
            from_damage: Some(true),
        },
        Action::LifeFloor { floor: 1 },
    ));
    s.creature(10, P1, "Hitter", 3, 3);
    s.step(vec![Event::damage(10, Target::Player(P0), 3)]);
    let out = s.run();
    assert_eq!(life(&out, P0), -3);
    assert!(out.applications.is_empty());
}

/// Pariah: "All damage that would be dealt to you is dealt to enchanted creature
/// instead."
fn pariah(
    s: &mut S,
    eff: EffectId,
    aura: ObjectId,
    controller: PlayerId,
    enchanted: ObjectId,
) -> EffectId {
    s.bf(aura, controller, chars("Pariah", &[Enchantment]));
    s.eff(Effect::static_ability(
        eff,
        aura,
        controller,
        Pattern::damage(ObjFilter::any(), RecipientFilter::player(PlayerRel::You)),
        Action::Redirect {
            to: Target::Object(enchanted),
        },
    ))
}

#[test]
fn pariah_multiple_and_combat_damage() {
    cr!("614.9", "616.1", "616.1e");
    ruling!("Pariah", "you may have that 6 damage dealt to either of the enchanted creatures instead, but you can't choose to have 3 damage dealt to each one");
    ruling!("Pariah", "If you would be dealt combat damage, the damage dealt to the enchanted creature instead is still combat damage.");
    let mut s = S::new(2);
    s.creature(11, P0, "First", 1, 10);
    s.creature(12, P0, "Second", 1, 10);
    pariah(&mut s, 1, 21, P0, 11);
    pariah(&mut s, 2, 22, P0, 12);
    s.creature(10, P1, "Attacker", 6, 6);
    s.step(vec![Event::combat_damage(10, Target::Player(P0), 6)]);
    s.script(vec![pick_effect(2)]);
    let out = s.run();
    assert_eq!(out.decisions.len(), 1);
    assert_eq!(out.state.obj(11).unwrap().damage, 0);
    assert_eq!(out.state.obj(12).unwrap().damage, 6);
    assert!(matches!(
        out.groups[0][0],
        Event::Damage {
            combat: true,
            recipient: Target::Object(12),
            amount: 6,
            ..
        }
    ));
    assert_eq!(life(&out, P0), 20);
}

#[test]
fn circle_of_protection_red_shield() {
    cr!("615.8");
    ruling!("Circle of Protection: Red", "Can be used even when there is no damage to prevent. It prevents the next damage (if any) from the source this turn.");
    ruling!(
        "Circle of Protection: Red",
        "A source doesn’t need to be capable of dealing damage to be a legal choice."
    );
    // Activated with no damage coming: the shield waits. The chosen source is a red
    // land, later animated.
    let mut s = S::new(2);
    s.bf(
        10,
        P1,
        Chars {
            colors: vec![Color::Red],
            ..chars("Red Land", &[Land])
        },
    );
    s.eff(
        Effect::resolved(
            1,
            None,
            P0,
            Pattern::damage(
                ObjFilter::is(10).color(Color::Red),
                RecipientFilter::player(PlayerRel::You),
            ),
            Action::Prevent {
                amount: PreventAmount::All,
                then: vec![],
            },
        )
        .once(),
    );
    s.step(vec![Event::BeginStep {
        player: P0,
        step: Step::End,
    }]);
    s.step(vec![Event::damage(10, Target::Player(P0), 3)]);
    s.step(vec![Event::damage(10, Target::Player(P0), 3)]);
    let out = s.run();
    assert_eq!(life(&out, P0), 17);
    assert_eq!(out.prevented.len(), 1);
}

#[test]
fn stuffy_doll_choice_and_damage_beyond_toughness() {
    cr!("614.12a", "120.3e");
    ruling!(
        "Stuffy Doll",
        "if Stuffy Doll is dealt 3 damage, its triggered ability deals 3 damage, not 1"
    );
    let mut s = S::new(3);
    s.add(
        10,
        P0,
        Zone::Stack,
        Chars {
            types: vec![Artifact, Creature],
            ..creature_chars("Stuffy Doll", 0, 1)
        },
    );
    s.eff(Effect::self_ability(
        1,
        10,
        P0,
        Pattern::enters(ObjFilter::this()),
        Action::EnterChoose {
            label: "player".into(),
            options: ChoiceSet::Player,
        },
    ));
    s.step(vec![Event::resolve_permanent(10, P0)]);
    s.creature(11, P1, "Hitter", 3, 3);
    s.step(vec![Event::damage(11, Target::Object(10), 3)]);
    s.script(vec![Answer::Value(OptionValue::Player(P2))]);
    let out = s.run();
    assert_eq!(out.decisions[0].options.len(), 3);
    let doll = out.state.obj(10).unwrap();
    assert_eq!(doll.choices["player"], "player 2");
    assert_eq!(doll.damage, 3);
}

#[test]
fn soul_scar_mage_order_with_other_effects() {
    cr!("616.1", "616.1e");
    ruling!("Soul-Scar Mage", "chooses the order in which to apply them");
    ruling!("Soul-Scar Mage", "If a spell or ability an opponent controls causes a source you control to deal noncombat damage");
    for (first, counters, prevented) in [(5, 2, false), (1, 4, false), (6, 0, true)] {
        let mut s = S::new(2);
        s.creature(21, P0, "Soul-Scar Mage", 1, 2);
        s.eff(Effect::static_ability(
            5,
            21,
            P0,
            Pattern::Damage {
                source: ObjFilter::any().controlled_by(PlayerRel::You),
                recipient: RecipientFilter::object(
                    ObjFilter::typed(Creature).controlled_by(PlayerRel::Opponent),
                ),
                combat: Some(false),
            },
            Action::ReplaceWith {
                events: vec![Template::PutCounters {
                    on: RecipientExpr::EventRecipient,
                    counter: "-1/-1".into(),
                    amount: AmountExpr::EventAmount,
                }],
            },
        ));
        furnace(&mut s, 1, 20, P1);
        s.eff(
            Effect::resolved(
                6,
                None,
                P1,
                Pattern::damage(ObjFilter::any(), RecipientFilter::object(ObjFilter::is(10))),
                Action::Prevent {
                    amount: PreventAmount::All,
                    then: vec![],
                },
            )
            .at(30),
        );
        s.creature(10, P1, "Victim", 5, 5);
        // P0's creature deals noncombat damage (a fight an opponent's spell caused).
        s.creature(11, P0, "Fighter", 2, 2);
        s.step(vec![Event::damage(11, Target::Object(10), 2)]);
        s.script(vec![pick_effect(first)]);
        let out = s.run();
        assert_eq!(out.decisions[0].chooser, P1);
        let v = out.state.obj(10).unwrap();
        assert_eq!(
            v.counters.get("-1/-1").copied().unwrap_or(0),
            counters,
            "first {first}"
        );
        assert_eq!(v.damage, 0);
        assert_eq!(!out.prevented.is_empty(), prevented);
    }
}

#[test]
fn mirrorwood_treefolk_redirects_all_simultaneous_damage() {
    cr!("614.9");
    ruling!(
        "Mirrorwood Treefolk",
        "in which case damage from all of those sources is redirected"
    );
    // Mirrorwood Treefolk's ability resolved targeting P1: "The next time damage would
    // be dealt to this creature this turn, that damage is dealt to any target instead."
    // Two creatures deal combat damage to it at once: both are redirected, and the
    // effect is used up (README reading 1); later damage is dealt to it.
    let mut s = S::new(2);
    s.creature(20, P0, "Mirrorwood Treefolk", 2, 4);
    s.creature(10, P1, "A", 2, 2);
    s.creature(11, P1, "B", 3, 3);
    s.eff(
        Effect::resolved(
            1,
            Some(20),
            P0,
            Pattern::damage(ObjFilter::any(), RecipientFilter::object(ObjFilter::is(20))),
            Action::Redirect {
                to: Target::Player(P1),
            },
        )
        .once(),
    );
    s.step(vec![
        Event::combat_damage(10, Target::Object(20), 2),
        Event::combat_damage(11, Target::Object(20), 3),
    ]);
    s.step(vec![Event::damage(10, Target::Object(20), 1)]);
    let out = s.run();
    assert_eq!(life(&out, P1), 15);
    assert_eq!(out.state.obj(20).unwrap().damage, 1);
    assert_eq!(out.effects[0].uses, Some(0));
}

/// "If you would gain life, you gain twice that much life instead." (Boon Reflection, an
/// enchantment; Rhox Faithmender, a creature.)
pub fn life_doubler(s: &mut S, eff: EffectId, id: ObjectId, controller: PlayerId, name: &str) {
    if name == "Rhox Faithmender" {
        s.creature(id, controller, name, 3, 5);
    } else {
        s.bf(id, controller, chars(name, &[Enchantment]));
    }
    s.eff(Effect::static_ability(
        eff,
        id,
        controller,
        Pattern::GainLife {
            player: PlayerRel::You,
        },
        Action::ModifyCount {
            multiply: 2,
            divide: 1,
            add: 0,
        },
    ));
}

#[test]
fn life_gain_doublers_are_cumulative_and_only_for_their_controller() {
    cr!("614.1a", "614.5");
    ruling!(
        "Boon Reflection",
        "The effects of multiple Boon Reflections are cumulative. For example, if you control two Boon Reflections, you'll gain four times the original amount of life."
    );
    ruling!(
        "Rhox Faithmender",
        "If you control two Rhox Faithmenders, life you gain will be multiplied by four."
    );
    for name in ["Boon Reflection", "Rhox Faithmender"] {
        let mut s = S::new(2);
        life_doubler(&mut s, 1, 20, P0, name);
        life_doubler(&mut s, 2, 21, P0, name);
        s.step(vec![Event::GainLife {
            player: P0,
            amount: 3,
            source: None,
        }]);
        // The opponent's life gain isn't doubled.
        s.step(vec![Event::GainLife {
            player: P1,
            amount: 3,
            source: None,
        }]);
        let out = s.run();
        assert_eq!(life(&out, P0), 20 + 12, "{name}");
        assert_eq!(life(&out, P1), 20 + 3, "{name}");
    }
}
