//! Structure-coverage tests (item `verified-gap-6`): triggered abilities that return cards or
//! permanents, second part: when a creature enters.

use super::vg6a_common::*;

#[test]
fn it_enters_and_returns_something() {
    cr!("603.6a", "603.3d", "115.1d");
    cases(&[
        // "When Donnie & April enter, choose one or both. Each mode must target a different
        // player. • Target player draws two cards. • Target player returns an artifact, instant,
        // or sorcery card from their graveyard to their hand."
        ("Donnie & April, Adorkable Duo", |_, n| {
            cr!("700.2b", "700.2d", "608.2d");
            let t = &mut TestGame::new(3);
            let mine = t.graveyard(P0, "Shock");
            t.graveyard(P1, "Sol Ring");
            let [a, b, c, m] =
                ["Sol Ring", "Terminate", "Divination", "Memnite"].map(|c| t.graveyard(P2, c));
            t.graveyard(P2, "Grizzly Bears");
            modes(t, &[0, 1]);
            t.answer_targets(P0, &[pl(P1)]);
            t.answer_targets(P0, &[pl(P2)]);
            let d = arrives(t, n);
            could_choose(t, (1, 2), &[0, 1]);
            could_target(t, P0, (1, 1), &[pl(P0), pl(P2)]);
            take(t, P2, &[b]);
            does(t, &[Draws(P1, 2), To(b, Zone::Hand(P2)), Picks(P2)]);
            picked_from(t, P2, (1, 1), &[a, b, c, m]);
            vanish(t, d);
            // One of them.
            modes(t, &[1]);
            t.answer_targets(P0, &[pl(P0)]);
            let d = comes(t, n);
            could_target(t, P0, (1, 1), &[pl(P0), pl(P1), pl(P2)]);
            does(t, &[To(mine, HAND)]);
            vanish(t, d);
            modes(t, &[0]);
            t.answer_targets(P0, &[pl(P0)]);
            comes(t, n);
            could_target(t, P0, (1, 1), &[pl(P0), pl(P1), pl(P2)]);
            does(t, &[Draws(P0, 2)]);
        }),
        // "When Layla Hassan enters and whenever one or more Assassins you control deal combat
        // damage to a player, return target historic card from your graveyard to your hand."
        ("Layla Hassan", |_, n| {
            cr!("700.6", "603.2c", "510.2");
            let t = &mut TestGame::new(3);
            // (A legendary sorcery is historic too.)
            let [_, _, ring, kira, saga, karn] = bury(
                t,
                [
                    "Grizzly Bears",
                    "Pacifism",
                    "Sol Ring",
                    "Kira, Great Glass-Spinner",
                    "Niko Defies Destiny",
                    "Karn's Temporal Sundering",
                ],
            );
            t.graveyard(P1, "Sol Ring");
            aim(t, saga);
            let l = arrives_on_loan(t, n);
            tgt(t, &[ring, kira, saga, karn]);
            ruling!(
                "Layla Hassan",
                "A card, spell, or permanent is historic if it has the legendary supertype, the artifact card type, or the Saga subtype."
            );
            does(t, &[To(saga, HAND)]);
            // Combat damage: not by the Bears, not to a creature, not an opponent's Assassin's.
            let [bears, widow] =
                ["Grizzly Bears", "Black Widow, Natasha Romanoff"].map(|c| t.battlefield(P0, c));
            let wall = t.battlefield(P1, "Wall of Wood");
            let theirs = t.battlefield(P1, "Black Widow, Natasha Romanoff");
            next_main(t, P1);
            strikes_quietly(t, &[(theirs, pl(P2))], &[]);
            next_main(t, P0);
            strikes_quietly(t, &[(bears, pl(P2)), (widow, pl(P1))], &[(wall, widow)]);
            pings_n(t, widow, pl(P1), 0);
            next_main(t, P0);
            // Both hit P1: once.
            let royal = on_loan(t, "Royal Assassin");
            vanish(t, wall);
            aim(t, kira);
            strikes_n(t, &[(royal, pl(P1)), (widow, pl(P1))], 1);
            tgt(t, &[ring, kira, karn]);
            does(t, &[To(kira, HAND)]);
            // One hits P1 and one, a token, P2: twice.
            let token = copy_token(t, royal, 0);
            next_main(t, P0);
            aim(t, ring);
            aim(t, ring);
            strikes_n(t, &[(royal, pl(P1)), (token, pl(P2))], 2);
            all_do(t, &[To(ring, HAND)]);
            // Combat damage that Layla herself, untapped, deals to P0 counts too.
            let card = t.graveyard(P0, n);
            aim(t, card);
            t.g.deal_damage(l, pl(P0), 1, true);
            stacked(t, 1, "she dealt combat damage to P0");
            tgt(t, &[karn, card]);
            does(t, &[To(card, HAND)]);
            takes_itself(t, n, false, HAND, &[], 0);
        }),
        // "When Brinelin enters and whenever you cast a spell with mana value 6 or greater, you
        // may return target nonland permanent to its owner's hand."
        ("Brinelin, the Moon Kraken", |t, n| {
            cr!("603.5", "202.3e", "601.2i");
            let bears = t.battlefield(P0, "Grizzly Bears");
            give(t, bears, P1);
            let ring = t.battlefield(P1, "Sol Ring");
            tap(t, ring);
            let token = one_token(t, P1);
            let land = t.battlefield(P1, "Forest");
            tap(t, land);
            land_token(t, P1);
            t.battlefield(P1, "Forest");
            aim(t, bears);
            t.answer_yes(P0, true);
            let b = arrives_on_loan(t, n);
            tgt(t, &[bears, ring, token, b]);
            does(t, &[Asks(P0), To(bears, HAND)]);
            // Mana value 5 (Serra Angel), and an opponent's Craw Wurm.
            casts(t, P1, "Craw Wurm", &[], 0);
            jump(t, P0);
            casts(t, P0, "Serra Angel", &[], 0);
            aim(t, ring);
            t.answer_yes(P0, false);
            cast_n(t, P0, "Steel Hellkite", &[], 1);
            top_does(t, &[Asks(P0)]);
            t.resolve_all();
            // Blaze ({X}{R}) with X = 6, and with X = 4.
            ruling!(
                "Brinelin, the Moon Kraken",
                "use the value chosen for X to determine the spell's mana value."
            );
            for (x, k) in [(6, 1), (4, 0)] {
                let c = pay(t, P0, "Blaze");
                t.lands(P0, "Wastes", x);
                t.answer_targets(P0, &[pl(P1)]);
                if k == 1 {
                    aim(t, ring);
                    t.answer_yes(P0, true);
                }
                let s = t.cast(P0, c).x(x as i64).go();
                stacked(t, 1 + k, "a spell with {X} was cast");
                ruling!(
                    "Brinelin, the Moon Kraken",
                    "It resolves even if that spell is countered."
                );
                counter_it(t, s);
                if k == 1 {
                    does(t, &[Asks(P0), To(ring, Zone::Hand(P1))]);
                }
            }
            // P1's card, which P0 casts.
            let c = theirs_to_cast(t, P0, "Opportunity", 6);
            aim(t, token);
            t.answer_yes(P0, true);
            cast_card_as(t, P0, c, CastMethod::Normal, &[pl(P0)], 1);
            top_does(t, &[Asks(P0), To(token, Zone::Nowhere)]);
        }),
        // "When Night Nurse enters, choose target permanent card in your graveyard that was put
        // there from anywhere this turn. Return it to your hand."
        ("Night Nurse, Healer of Heroes", |t, n| {
            cr!("400.7");
            t.graveyard(P0, "Hill Giant");
            let yours = t.battlefield(P0, "Savannah Lions");
            next_main(t, P1);
            dying(t, yours, 0);
            next_main(t, P0);
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.hand(P0, "Memnite");
            let c = t.library_top(P0, "Forest");
            let d = t.hand(P0, "Shock");
            let e = t.battlefield(P1, "Memnite");
            for x in [a, b, c, d] {
                moves(t, x, GRAVE);
            }
            moves(t, e, Zone::Graveyard(P1));
            let all = [a, b, c].map(|x| t.g.current(x));
            aim(t, c);
            arrives(t, n);
            tgt(t, &all);
            does(t, &[To(c, HAND)]);
            takes_itself(t, n, false, HAND, &[], 0);
        }),
        // "When Samwise enters, choose up to one target permanent card in your graveyard that was
        // put there from the battlefield this turn. Return it to your hand. Then the Ring tempts
        // you."
        ("Samwise the Stouthearted", |t, n| {
            cr!("400.7", "701.54a", "608.2b", "115.6");
            t.graveyard(P0, "Hill Giant");
            let [old, a, b] =
                ["Savannah Lions", "Grizzly Bears", "Forest"].map(|c| t.battlefield(P0, c));
            next_main(t, P1);
            dying(t, old, 0);
            next_main(t, P0);
            let c = t.hand(P0, "Memnite");
            let e = t.battlefield(P1, "Memnite");
            for x in [a, b, c] {
                moves(t, x, GRAVE);
            }
            moves(t, e, Zone::Graveyard(P1));
            // A manifested instant card came from the battlefield, but it's no permanent card.
            let d = t.library_top(P0, "Shock");
            cast_resolve(t, P0, "Soul Summons", &[]);
            assert!(t.obj_now(d).face_down);
            dying(t, d, 0);
            let all = [a, b].map(|x| t.g.current(x));
            aim(t, a);
            let s = arrives(t, n);
            tgt_n(t, (0, 1), &all);
            does(t, &[To(a, HAND), Tempts(P0)]);
            vanish(t, s);
            aims(t, &[]);
            let s = comes(t, n);
            does(t, &[Tempts(P0)]);
            vanish(t, s);
            // Its only target gone, nothing happens.
            ruling!("Samwise the Stouthearted", "The Ring won't tempt you.");
            aim(t, b);
            comes(t, n);
            vanish(t, b);
            does(t, &[]);
            takes_itself(t, n, false, HAND, &[Tempts(P0)], 0);
        }),
        // "When this creature enters, flip a coin. If you lose the flip, return this creature to
        // its owner's hand."
        ("Wild Wurm", |t, n| {
            cr!("705.2");
            for won in [true, false] {
                t.answer(P0, DecisionKind::Option, Answer::Index(0));
                t.g.dice.loaded_coins.push_back(won);
                let w = arrives(t, n);
                if won {
                    does(t, &[]);
                } else {
                    does(t, &[To(w, Zone::Hand(P1))]);
                }
            }
            assert_eq!(coin_flippers(t), [P0, P0]);
        }),
    ]);
}

#[test]
fn it_enters_and_it_was_kicked() {
    cr!("603.6a", "603.4", "702.33d", "702.33e", "603.3d");
    cases(&[
        // "When this creature enters, if it was kicked, return target artifact card from your
        // graveyard to your hand." (Kicker {1}{W})
        ("Excavation Elephant", |t, n| {
            ruling!(
                "Excavation Elephant",
                "If you put a permanent with a kicker ability onto the battlefield without casting it, you can't kick it."
            );
            let [_, ring, strix] = bury(t, ["Grizzly Bears", "Sol Ring", "Baleful Strix"]);
            t.graveyard(P1, "Sol Ring");
            aim(t, strix);
            only_kicked(t, n, &["Wastes", "Plains"]);
            tgt(t, &[ring, strix]);
            does(t, &[To(strix, HAND)]);
            others_enter(t);
            // A copy of the kicked spell is kicked, and so is the token it becomes.
            ruling!(
                "Excavation Elephant",
                "If the copied spell is a permanent spell, the token the copy of that spell becomes when it enters is also kicked."
            );
            let c = pay(t, P0, n);
            for l in ["Wastes", "Plains"] {
                t.battlefield(P0, l);
            }
            jump(t, P0);
            let s = t.cast(P0, c).kicked(true).go();
            cast_n(t, P0, "Double Major", &[obj(s)], 0);
            aim(t, ring);
            t.resolve();
            stacked(t, 2, "the spell was copied");
            t.resolve();
            stacked(t, 2, "the token entered, with the spell still on the stack");
            top_does(t, &[To(ring, HAND)]);
            clear_stack(t);
        }),
        // "When this creature enters, if it was kicked, return target creature an opponent
        // controls to its owner's hand." (Kicker {2}{U})
        ("Ghitu Amplifier", |_, n| {
            let t = &mut TestGame::new(3);
            let bears = t.battlefield(P0, "Grizzly Bears");
            give(t, bears, P1);
            t.battlefield(P0, "Hill Giant");
            t.battlefield(P1, "Sol Ring");
            let giant = t.battlefield(P1, "Hill Giant");
            tap(t, giant);
            let token = one_token(t, P1);
            give(t, token, P2);
            aim(t, bears);
            only_kicked(t, n, &["Wastes", "Wastes", "Island"]);
            tgt(t, &[bears, giant, token]);
            does(t, &[To(bears, HAND)]);
            others_enter(t);
        }),
        // "When this creature enters, if it was kicked, return target creature card from your
        // graveyard to the battlefield." (Kicker {3}{B})
        ("Nullpriest of Oblivion", |t, n| {
            let [m, bears, _] = bury(t, ["Memnite", "Grizzly Bears", "Sol Ring"]);
            t.graveyard(P1, "Grizzly Bears");
            aim(t, bears);
            only_kicked(t, n, &["Wastes", "Wastes", "Wastes", "Swamp"]);
            tgt(t, &[m, bears]);
            does(t, &[To(bears, FIELD)]);
            others_enter(t);
            cast_takes_itself(t, n, &["Wastes", "Wastes", "Wastes", "Swamp"], FIELD);
        }),
        // "When this creature enters, if it was kicked, return target nonland permanent card with
        // mana value 2 or less from your graveyard to the battlefield." (Kicker {1}{W})
        ("Sun-Blessed Healer", |t, n| {
            cr!("202.3e", "110.4a");
            let [a, b, c, d, _, _, _] = bury(
                t,
                [
                    "Bonesplitter",
                    "Grizzly Bears",
                    "Mind Stone",
                    "Voracious Hydra",
                    "Forest",
                    "Shock",
                    "Centaur Courser",
                ],
            );
            t.graveyard(P1, "Grizzly Bears");
            ruling!(
                "Sun-Blessed Healer",
                "X is 0 for the purpose of determining its mana value."
            );
            aim(t, c);
            only_kicked(t, n, &["Wastes", "Plains"]);
            tgt(t, &[a, b, c, d]);
            does(t, &[To(c, FIELD)]);
            others_enter(t);
            cast_takes_itself(t, n, &["Wastes", "Plains"], FIELD);
        }),
        // "When this creature enters, if it was kicked, return target permanent to its owner's
        // hand." (Kicker {1}{U})
        ("Urborg Emissary", |t, n| {
            let bears = t.battlefield(P0, "Grizzly Bears");
            give(t, bears, P1);
            t.battlefield(P1, "Forest");
            one_token(t, P1);
            t.graveyard(P1, "Memnite");
            aim(t, bears);
            only_kicked(t, n, &["Wastes", "Island"]);
            let all = t.g.battlefield.clone();
            assert!(all.iter().any(|c| tapped(t, *c)));
            tgt(t, &all);
            does(t, &[To(bears, HAND)]);
            others_enter(t);
        }),
        // "When this creature enters, if it was kicked, return up to one other target creature to
        // its owner's hand." (Kicker {2}{U})
        ("Cunning Geysermage", |t, n| {
            cr!("115.6");
            let bears = t.battlefield(P0, "Grizzly Bears");
            give(t, bears, P1);
            let mine = t.battlefield(P0, "Hill Giant");
            tap(t, mine);
            t.battlefield(P1, "Sol Ring");
            let token = one_token(t, P1);
            for (pick, went) in [(vec![], vec![]), (vec![bears], vec![To(bears, HAND)])] {
                aims(t, &pick);
                let c = only_kicked(t, n, &["Wastes", "Wastes", "Island"]);
                tgt_n(t, (0, 1), &[bears, mine, token]);
                does(t, &went);
                others_enter(t);
                vanish(t, c);
            }
        }),
    ]);
}

#[test]
fn it_enters_and_a_condition_is_true() {
    cr!("603.6a", "603.4", "603.3d");
    cases(&[
        // "Descend 4 — When this creature enters, if there are four or more permanent cards in
        // your graveyard, return target permanent card from your graveyard to your hand."
        ("Coati Scavenger", |t, n| {
            cr!("110.4a", "207.2c");
            let [a, b, c, _, _] = bury(
                t,
                ["Grizzly Bears", "Forest", "Memnite", "Shock", "Divination"],
            );
            t.graveyard(P0, "Lightning Bolt");
            for _ in 0..4 {
                t.graveyard(P1, "Grizzly Bears");
            }
            enters(t, P0, n, 0);
            let d = t.graveyard(P0, "Pacifism");
            aim(t, b);
            arrives(t, n);
            tgt(t, &[a, b, c, d]);
            vanish(t, d);
            ruling!(
                "Coati Scavenger",
                "If you don't have the required number of permanent cards in your graveyard at that time, the ability won't resolve"
            );
            does(t, &[]);
            bury(t, ["Sol Ring", "Craw Wurm"]);
            aim(t, b);
            comes(t, n);
            does(t, &[To(b, HAND)]);
            takes_itself(t, n, false, HAND, &[], 0);
            // It's the fourth itself.
            counts_itself(t, n, a, c, &[To(a, HAND)]);
        }),
        // "Threshold — When this creature enters, if there are seven or more cards in your
        // graveyard, return up to one target nonland permanent to its owner's hand."
        ("Tidecaller Mentor", |t, n| {
            cr!("115.6", "207.2c");
            let [x, y, _, _, _, _] = bury(
                t,
                [
                    "Grizzly Bears",
                    "Forest",
                    "Memnite",
                    "Shock",
                    "Divination",
                    "Pacifism",
                ],
            );
            for _ in 0..7 {
                t.graveyard(P1, "Grizzly Bears");
            }
            let bears = t.battlefield(P0, "Grizzly Bears");
            give(t, bears, P1);
            let ring = t.battlefield(P0, "Sol Ring");
            tap(t, ring);
            t.battlefield(P1, "Forest");
            land_token(t, P1);
            let token = one_token(t, P1);
            enters(t, P0, n, 0);
            let first = t.named_on_battlefield(n)[0];
            vanish(t, first);
            let seventh = t.graveyard(P0, "Sol Ring");
            aim(t, bears);
            let m = arrives(t, n);
            tgt_n(t, (0, 1), &[bears, ring, token, m]);
            vanish(t, seventh);
            does(t, &[]);
            bury(t, ["Sol Ring", "Craw Wurm"]);
            aims(t, &[]);
            comes(t, n);
            does(t, &[]);
            aim(t, bears);
            comes(t, n);
            does(t, &[To(bears, HAND)]);
            // It's the seventh itself.
            vanish(t, x);
            counts_itself(t, n, ring, y, &[To(ring, HAND)]);
        }),
        // "Tribute 2. When this creature enters, if tribute wasn't paid, it gains haste and
        // 'When this creature dies, return it to its owner's hand.'"
        ("Flame-Wreathed Phoenix", |t, n| {
            cr!("702.104a", "702.104b", "611.2a", "603.6c");
            t.answer_yes(P1, true);
            let c = enters(t, P0, n, 0);
            ruling!(
                "Flame-Wreathed Phoenix",
                "the creature will enter the battlefield with the specified number of +1/+1 counters on it."
            );
            assert_eq!((n1(t, c), t.pt(c), kw(t, c, K::Haste)), (2, (5, 5), false));
            dying(t, c, 0);
            assert_eq!(t.zone(c), GRAVE);
            t.answer_yes(P1, false);
            let c = arrives_tribute(t, n);
            does(t, &[Gains(c, K::Haste)]);
            others_enter(t);
            // It has no duration, and it's P0's card whoever controls it.
            next_main(t, P1);
            assert!(kw(t, c, K::Haste));
            give(t, c, P1);
            let m = t.battlefield(P1, "Savannah Lions");
            dying(t, m, 0);
            t.g.destroy(c, None);
            stacked(t, 1, "it died");
            does(t, &[To(c, HAND)]);
        }),
        // "Raid — When this creature enters, if you attacked this turn, return target creature
        // card with mana value 2 or less from your graveyard to the battlefield."
        ("Timely Hordemate", |t, n| {
            cr!("508.1", "202.3", "207.2c");
            let [m, bears, _, _] = bury(
                t,
                ["Memnite", "Grizzly Bears", "Centaur Courser", "Mind Stone"],
            );
            t.graveyard(P1, "Grizzly Bears");
            let a = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Hill Giant");
            attack_n(t, &[a], 0);
            end_combat(t);
            next_main(t, P1);
            attack_n(t, &[theirs], 0);
            end_combat(t);
            enters(t, P0, n, 0);
            next_main(t, P0);
            enters(t, P0, n, 0);
            ruling!(
                "Timely Hordemate",
                "It doesn't matter how many creatures you attacked with or which player, planeswalker, or battle those creatures attacked."
            );
            let walker = t.battlefield(P1, "Jace Beleren");
            attack_as(t, &[(a, obj(walker))], 0);
            vanish(t, a);
            ruling!(
                "Timely Hordemate",
                "That creature doesn't have to still be on the battlefield."
            );
            end_combat(t);
            aim(t, bears);
            arrives(t, n);
            tgt(t, &[m, bears]);
            does(t, &[To(bears, FIELD)]);
        }),
        // "Domain — When Bortuk Bonerattle enters, if you cast it, choose target creature card in
        // your graveyard. Return that card to the battlefield if its mana value is less than or
        // equal to the number of basic land types among lands you control. Otherwise, put it into
        // your hand."
        ("Bortuk Bonerattle", |t, n| {
            cr!("305.6", "207.2c", "608.2h");
            let [courser, giant, _, m] =
                bury(t, ["Centaur Courser", "Siege Rhino", "Sol Ring", "Memnite"]);
            t.graveyard(P1, "Memnite");
            t.lands(P1, "Mountain", 1);
            let b = enters(t, P0, n, 0);
            vanish(t, b);
            ruling!(
                "Bortuk Bonerattle",
                "Domain abilities count the number of basic land types among lands you control, not how many lands you control or how many of any type."
            );
            // Forest, Swamp and Plains: three.
            for l in ["Forest", "Swamp", "Plains", "Plains"] {
                t.battlefield(P0, l);
            }
            ruling!(
                "Bortuk Bonerattle",
                "Land types other than basic land types (such as Desert) don't contribute to domain abilities."
            );
            t.battlefield(P0, "Desert");
            for (c, to) in [(courser, FIELD), (giant, HAND), (m, FIELD)] {
                aim(t, c);
                let b = cast_and_enters(t, n, false);
                if c == courser {
                    tgt(t, &[courser, giant, m]);
                }
                does(t, &[To(c, to)]);
                give(t, b, P0);
                others_enter(t);
                vanish(t, b);
            }
            // It's checked as the ability resolves.
            let courser = goes(t, courser, GRAVE, 0);
            let island = t.battlefield(P0, "Island");
            let giant = goes(t, giant, GRAVE, 0);
            aim(t, giant);
            let b = cast_and_enters(t, n, false);
            top_with(t, &[To(giant, FIELD)], 1);
            clear_stack(t);
            vanish(t, b);
            aim(t, courser);
            cast_and_enters(t, n, false);
            let plains = t.named_on_battlefield("Plains");
            for l in plains.into_iter().chain([island]) {
                vanish(t, l);
            }
            does(t, &[To(courser, HAND)]);
            cast_takes_itself(t, n, &[], HAND);
        }),
        // "When this creature enters, if you cast it, return any number of target permanent cards
        // with cycling abilities from your graveyard to the battlefield."
        ("Herald of the Forgotten", |t, n| {
            cr!("702.29f", "110.4a", "115.6");
            let [a, b, c, _, _] = bury(
                t,
                [
                    "Wasteland Scorpion",
                    "Eternal Dragon",
                    "Barren Moor",
                    "Renewed Faith",
                    "Grizzly Bears",
                ],
            );
            t.graveyard(P1, "Wasteland Scorpion");
            enters(t, P0, n, 0);
            aims(t, &[]);
            cast_and_enters(t, n, true);
            tgt_n(t, (0, 3), &[a, b, c]);
            does(t, &[]);
            aims(t, &[a, b, c]);
            let h = cast_and_enters(t, n, false);
            // (Barren Moor enters tapped.)
            does(t, &[To(a, FIELD), To(b, FIELD), To(c, FIELD), Taps(c)]);
            give(t, h, P0);
            others_enter(t);
        }),
        // "When this creature enters, if you cast it, return up to two target creature cards with
        // mana value 2 or less from your graveyard to the battlefield."
        ("Sigardian Savior", |t, n| {
            cr!("115.6", "202.3");
            let [m, bears, lion, _, _] = bury(
                t,
                [
                    "Memnite",
                    "Grizzly Bears",
                    "Savannah Lions",
                    "Centaur Courser",
                    "Mind Stone",
                ],
            );
            t.graveyard(P1, "Grizzly Bears");
            enters(t, P0, n, 0);
            aims(t, &[]);
            cast_and_enters(t, n, true);
            tgt_n(t, (0, 2), &[m, bears, lion]);
            does(t, &[]);
            aims(t, &[m, bears]);
            let s = cast_and_enters(t, n, false);
            does(t, &[To(m, FIELD), To(bears, FIELD)]);
            give(t, s, P0);
            others_enter(t);
        }),
        // "When this creature enters, if you have four or more creature cards in your graveyard,
        // you may return target creature card from your graveyard to your hand."
        ("Pit Keeper", |t, n| {
            cr!("603.5");
            let [a, b, c, _] = bury(t, ["Grizzly Bears", "Memnite", "Hill Giant", "Sol Ring"]);
            for _ in 0..4 {
                t.graveyard(P1, "Grizzly Bears");
            }
            enters(t, P0, n, 0);
            let d = t.graveyard(P0, "Craw Wurm");
            aim(t, b);
            arrives(t, n);
            tgt(t, &[a, b, c, d]);
            vanish(t, d);
            does(t, &[]);
            bury(t, ["Craw Wurm", "Savannah Lions"]);
            for yes in [false, true] {
                aim(t, b);
                comes(t, n);
                t.answer_yes(P0, yes);
                if yes {
                    does(t, &[Asks(P0), To(b, HAND)]);
                } else {
                    does(t, &[Asks(P0)]);
                }
            }
            takes_itself(t, n, true, HAND, &[], 0);
            // It's the fourth itself.
            t.answer_yes(P0, true);
            counts_itself(t, n, a, c, &[Asks(P0), To(a, HAND)]);
        }),
    ]);
}
