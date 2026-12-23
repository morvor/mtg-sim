# shared-turns-your-turn: "your turn" for each player of the active team, and what research-settled-2 left (Dec 23)

**Done (Dec 23)**, all five points, with their tests in `tests/cr/r805_004a_your_turn_for_each_player.rs`, `r508_003_who_attacked_with_shared_team_turns.rs`,
`r701_017c_milled_card_shuffled_back.rs`, `r733_001_library_exceptions.rs` and `mtg-api/tests/hidden_info.rs`. Left: Glen Elendra (a plane, not in the pool): "At end of combat, ... target creature that
player controls ..." after "each creature that dealt combat damage to a player" isn't compiled (it was compiled as the active player's creature, which is wrong); a loop of mandatory actions still ends at
a limit instead of a draw (register `endless-process-stops-at-a-limit`).

Found by the review of research-settled-2 (proven at c4310626); each test below fails until fixed. They're written for `tests/cr/` with the
helpers `thg` and `attack` of `tests/cr/r508_003_who_attacked_with_shared_team_turns.rs`, and `set_library` of `tests/cr/r701_017c_milled_card_shuffled_back.rs`
where `library` is called.
1. With shared team turns the whole team is active (CR 805.4a), but these ask `g.turn.active == p`, true for its first player only. `g.is_active_player(p)` is right. Proven: foretell (`kw/foretell.rs`,
   52 cards), sneak (`kw/sneak.rs`, 27), "if you cast this spell during your main phase" (`casting.rs`: 10 addendum cards, Careful Consideration, Haunting Hymn, Might of Old Krosa, Return to Dust,
   Sulfurous Blast, Tail Swipe), The Ninth Doctor (`kw/trigger_events.rs`). By reading only: Elvish Refueler (`kw/exhaust.rs`), Birgi (`kw/boast.rs`), Weftwalking (`kw/proposal_qualities.rs`), Ian Malcolm,
   Chaotician and Share the Spoils (`eval.rs`). Search for other uses.
2. Loops work: Grindstone with Painter's Servant, two cards that shuffle themselves back and Leyline of the Void or Rest in Peace: the owner must in the end let one of the two be exiled (CR 733.3; register
   `endless-process-stops-at-a-limit`, a deviation). The engine asks them 1,998 times and stops. Same: Sphinx's Tutelage; Progenitus with Nexus of Fate without the Servant. An idea: once a pass has milled only
   cards the process already returned by choice, and all but the last were returned again, offer the last one only the effects that don't return it.
3. A mill cost of a cast that is reversed (`reversal.rs`, `Event::Milled`) doesn't tell "whenever a player mills" abilities about a card that was shuffled back, if it was the only one milled.
4. In two-player games too: some abilities read an attacker's *current* controller, so a creature taken with Ray of Command after attacking no longer counts as one "you attacked with" (CR 608.2i; rulings
   of Wings of the Guard, 2016-08-23, and Wedding Announcement, 2021-11-19): `kw/hideaway.rs` (Boros Strike-Captain, Minas Tirith, Ojer Taq, Wedding Announcement, Windbrisk Heights: compile them to the
   count of the turn's attacks Avengers Assemble! has), `kw/melee.rs`, `kw/pack_tactics.rs`, `PlayerFilter::AttackRelation` with `past` (`eval.rs`: Ever-Watching Threshold, Sandswirl Wanderglyph, Faramir)
   and `AttackedThisCombat` with `ControlledBy(You)` (Creepy Puppeteer). They need the controller recorded with the declaration. The tests that follow `attack_and_lose` below are for these.
5. `mtg-api/src/events.rs` says "milled a hidden card" of a card milled and shuffled back that everyone saw revealed. Nothing leaks; naming it would read better.

```rust
/// Whether `p`, given priority, is offered an action `f` accepts.
fn offered(t: &mut TestGame, p: PlayerId, f: impl Fn(&Action) -> bool) -> bool {
    t.g.turn.priority = Some(p);
    t.g.recompute();
    t.g.legal_actions(p).iter().any(f)
}

/// "Any time a player has priority during their turn, that player may pay {2} and exile a
/// card with foretell from their hand face down."
#[test]
fn each_player_of_the_active_team_may_foretell() {
    cr!("702.143a", "805.4a", "805.5a");
    let can = |who: PlayerId| {
        let mut t = thg();
        t.set_step(P0, Step::PrecombatMain);
        t.lands(who, "Mountain", 3);
        let bolt = t.hand(who, "Demon Bolt");
        t.battlefield(P2, "Hill Giant");
        // They have priority: they may cast it.
        assert!(offered(
            &mut t,
            who,
            |a| matches!(a, Action::Cast { card, .. } if *card == bolt)
        ));
        offered(
            &mut t,
            who,
            |a| matches!(a, Action::Special(SpecialAction::Foretell { card }) if *card == bolt),
        )
    };
    assert_eq!((can(P0), can(P1)), (true, true));
}

/// "Any time you could cast an instant during your declare blockers step, you may cast this
/// spell by paying [cost] and returning an unblocked creature you control to its owner's
/// hand rather than paying this spell's mana cost."
#[test]
fn each_player_of_the_active_team_may_cast_for_sneak() {
    cr!("702.190a", "805.4a", "805.5a");
    let can = |who: PlayerId| {
        let mut t = thg();
        t.lands(who, "Swamp", 1);
        t.lands(who, "Mountain", 1);
        let splinter = t.hand(who, "Splinter, Hamato Yoshi");
        let shock = t.hand(who, "Shock");
        attack(&mut t, &[(who, Entity::Player(P2))]);
        go_to(&mut t, Step::DeclareBlockers);
        // They have priority: they may cast an instant.
        assert!(offered(
            &mut t,
            who,
            |a| matches!(a, Action::Cast { card, .. } if *card == shock)
        ));
        offered(
            &mut t,
            who,
            |a| matches!(a, Action::Cast { card, .. } if *card == splinter),
        )
    };
    assert_eq!((can(P0), can(P1)), (true, true));
}

/// "Addendum — If you cast this spell during your main phase, draw a card."
#[test]
fn addendum_works_for_each_player_of_the_active_team() {
    cr!("505.1", "805.4a");
    let drawn = |who: PlayerId| {
        let mut t = thg();
        t.set_step(P0, Step::PrecombatMain);
        t.lands(who, "Island", 3);
        let giant = t.battlefield(P2, "Hill Giant");
        let spell = t.hand(who, "Arrester's Admonition");
        let hand = t.hand_size(who);
        t.cast(who, spell).target(Entity::Object(giant)).go();
        t.resolve_all();
        t.hand_size(who) + 1 - hand
    };
    assert_eq!((drawn(P0), drawn(P1)), (1, 1));
}

/// "Whenever The Ninth Doctor becomes untapped during your untap step, you get an additional
/// upkeep step after this step."
#[test]
fn the_ninth_doctor_gives_either_player_of_the_active_team_an_upkeep() {
    cr!("502.3", "805.4a", "805.8");
    let upkeeps = |who: PlayerId| {
        let mut t = thg();
        t.set_step(P2, Step::End);
        let doctor = t.battlefield(who, "The Ninth Doctor");
        t.g.obj_mut(doctor).tapped = true;
        t.advance_to(P0, Step::Draw);
        t.g.turn.upkeeps
    };
    assert_eq!((upkeeps(P0), upkeeps(P1)), (2, 2));
}

/// Grindstone (every two cards share a color with Painter's Servant) against a library with
/// two cards that shuffle themselves back, and an effect that would exile what is milled.
/// Their owner chooses the shuffle each time it's asked; also how often it was.
fn grindstone_against(exiler: &str) -> (TestGame, usize) {
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    library(
        &mut t,
        P1,
        &["Darksteel Colossus", "Island", "Progenitus", "Forest"],
    );
    let blue = Color::ALL.iter().position(|c| *c == Color::Blue).unwrap();
    t.answer(P0, DecisionKind::Option, Answer::Index(blue));
    t.enter(P0, "Painter's Servant");
    t.battlefield(P0, exiler);
    let stone = t.battlefield(P0, "Grindstone");
    t.lands(P0, "Wastes", 3);
    for _ in 0..5000 {
        t.answer(P1, DecisionKind::Replacement, Answer::Index(1));
    }
    t.activate(P0, stone, 0, &[Entity::Player(P1)]).unwrap();
    t.resolve_all();
    let asked: Vec<String> = t
        .asked()
        .iter()
        .filter_map(|(_, d)| match d {
            Decision::ChooseReplacement { options } => options.get(1).cloned(),
            _ => None,
        })
        .collect();
    let shuffles = asked.iter().filter(|o| o.contains("shuffle")).count();
    assert_eq!(
        shuffles,
        asked.len(),
        "option 1 is the shuffle: {:?}",
        asked.first()
    );
    (t, asked.len())
}

/// The loop goes on only by its owner's choices, so they must make another one in the end
/// (733.3), as for Helm of Obedience: at least one of the two cards is exiled. (Then they may
/// keep the other: one card alone doesn't share a color with another, and the process ends.)
#[test]
fn grindstone_exiles_one_of_two_cards_their_owner_keeps_shuffling_back() {
    cr!("733.3", "616.1");
    interp!("milled-card-revealed-into-a-hidden-zone-still-counts");
    for exiler in ["Leyline of the Void", "Rest in Peace"] {
        let (t, asked) = grindstone_against(exiler);
        let left = t.library_size(P1);
        assert!(
            left <= 1,
            "{exiler}: {left} cards left, asked {asked} times"
        );
    }
}


// Point 4 (`attack_and_lose` and `tokens` are in r508_003).

/// Whether `p`, given priority, may do something `f` accepts.
fn offered(t: &mut TestGame, p: PlayerId, f: impl Fn(&Action) -> bool) -> bool {
    t.g.turn.priority = Some(p);
    t.g.recompute();
    t.g.legal_actions(p).iter().any(f)
}

/// `kw/hideaway.rs` (`ATTACKERS_THIS_TURN`): Boros Strike-Captain, Minas Tirith, Ojer Taq,
/// Wedding Announcement, Windbrisk Heights.
#[test]
fn creatures_you_attacked_with_include_one_someone_took() {
    cr!("508.3c", "608.2i");
    // "If you attacked with two or more creatures this turn, draw a card. Otherwise, create
    // a 1/1 white Human creature token."
    ruling!(
        "Wedding Announcement // Wedding Festivity",
        "If you attacked with at least two creatures this turn, you will draw a card as the ability resolves"
    );
    let mut t = TestGame::new(2);
    t.library_top(P0, "Island");
    t.battlefield(P0, "Wedding Announcement");
    let a = t.battlefield(P0, "Hill Giant");
    let b = t.battlefield(P0, "Hill Giant");
    attack_and_lose(&mut t, P0, &[(a, P1), (b, P1)], a);
    let hand = t.hand_size(P0);
    go_to(&mut t, Step::End);
    t.resolve_all();
    let announcement = (t.hand_size(P0) - hand, tokens(&t));

    // "Activate only if you attacked with two or more creatures this turn."
    let mut t = TestGame::new(2);
    let tirith = t.battlefield(P0, "Minas Tirith");
    t.lands(P0, "Plains", 2);
    let a = t.battlefield(P0, "Hill Giant");
    let b = t.battlefield(P0, "Hill Giant");
    attack_and_lose(&mut t, P0, &[(a, P1), (b, P1)], a);
    go_to(&mut t, Step::PostcombatMain);
    let may = offered(
        &mut t,
        P0,
        |x| matches!(x, Action::Activate { source, .. } if *source == tirith),
    );
    assert_eq!((announcement, may), ((1, 0), true));
}

/// `kw/melee.rs`: every creature with melee, and Custodi Soulcaller's X.
#[test]
fn melee_counts_an_opponent_attacked_with_a_creature_someone_took() {
    cr!("702.121a", "608.2i");
    ruling!(
        "Wings of the Guard",
        "doesn’t matter if the attacking creatures are still attacking"
    );
    let mut t = TestGame::new(3);
    let giant = t.battlefield(P0, "Hill Giant");
    let wings = t.battlefield(P0, "Wings of the Guard");
    attack_and_lose(&mut t, P0, &[(giant, P1), (wings, P2)], giant);
    t.resolve_all();
    assert_eq!(
        t.pt(wings),
        (3, 3),
        "a 1/1 that attacked with a giant, two opponents attacked"
    );
}

/// `kw/pack_tactics.rs`: "if you attacked with creatures with total power 6 or greater this
/// combat", eight cards.
#[test]
fn pack_tactics_counts_the_power_of_an_attacker_someone_took() {
    cr!("508.3c", "603.4", "608.2i");
    let mut t = TestGame::new(2);
    let a = t.battlefield(P0, "Hill Giant");
    let b = t.battlefield(P0, "Hill Giant");
    let goblin = t.battlefield(P0, "Battle Cry Goblin");
    attack_and_lose(&mut t, P0, &[(a, P1), (b, P1), (goblin, P1)], a);
    t.resolve_all();
    assert_eq!(tokens(&t), 1, "3 + 3 + 2 power attacked");
}

/// `Filter::AttackedThisCombat` with `ControlledBy(You)`: Creepy Puppeteer.
#[test]
fn creepy_puppeteer_attacked_with_a_creature_someone_took() {
    cr!("508.3c", "603.4", "608.2i");
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let puppeteer = t.battlefield(P0, "Creepy Puppeteer");
    attack_and_lose(&mut t, P0, &[(bears, P1), (puppeteer, P1)], bears);
    t.answer(P0, DecisionKind::YesNo, Answer::Bool(true));
    t.resolve_all();
    assert_eq!(
        t.pt(bears),
        (4, 3),
        "\"that creature's base power and toughness\""
    );
}

/// `PlayerFilter::AttackRelation { past: true }` (`eval.rs`): Ever-Watching Threshold,
/// Sandswirl Wanderglyph, Faramir, Prince of Ithilien.
#[test]
fn an_opponent_attacked_you_though_you_took_the_attacker() {
    cr!("508.6", "608.2i");
    // "Whenever an opponent attacks, if they attacked you and/or a planeswalker you control,
    // draw a card."
    let mut t = TestGame::new(2);
    t.library_top(P0, "Island");
    t.battlefield(P0, "Ever-Watching Threshold");
    let giant = t.battlefield(P1, "Hill Giant");
    attack_and_lose(&mut t, P1, &[(giant, P0)], giant);
    let hand = t.hand_size(P0);
    t.resolve_all();
    let drawn = t.hand_size(P0) - hand;

    // "Each opponent who attacked you or a planeswalker you control this turn can't cast
    // spells."
    let mut t = TestGame::new(2);
    let glyph = t.battlefield(P0, "Unstable Glyphbridge // Sandswirl Wanderglyph");
    mtg_engine::dfc::transform(&mut t.g, glyph);
    t.lands(P1, "Mountain", 1);
    let shock = t.hand(P1, "Shock");
    let giant = t.battlefield(P1, "Hill Giant");
    attack_and_lose(&mut t, P1, &[(giant, P0)], giant);
    go_to(&mut t, Step::PostcombatMain);
    let may = offered(
        &mut t,
        P1,
        |x| matches!(x, Action::Cast { card, .. } if *card == shock),
    );
    assert_eq!((drawn, may), (1, false));
}
```
