//! CR 608.2d, 118.12: "You may [do something to an object of your choice]" isn't offered to a
//! player who has no such object to choose: they can't choose an impossible option.

use mtg_engine::decision::Decision;
use mtg_engine::events::Event;
use mtg_engine::facedown::turn_face_down;
use mtg_engine::reveal::REVEALED;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

fn obj(o: ObjectId) -> Entity {
    Entity::Object(o)
}

/// Who was asked a yes/no question, and which.
fn questions(t: &TestGame) -> Vec<(PlayerId, String)> {
    t.asked()
        .into_iter()
        .filter_map(|(p, d)| match d {
            Decision::YesNo { prompt, .. } => Some((p, prompt)),
            _ => None,
        })
        .collect()
}

/// The only permanent named `name`.
fn the(t: &TestGame, name: &str) -> ObjectId {
    let v = t.named_on_battlefield(name);
    assert_eq!(v.len(), 1, "{name}");
    v[0]
}

/// P0 casts `name`, paid for with `n` new lands named `land`, and it resolves.
fn cast(t: &mut TestGame, name: &str, land: &str, n: usize, target: Entity) {
    t.lands(P0, land, n);
    let c = t.hand(P0, name);
    t.cast(P0, c).target(target).go();
    t.resolve_all();
}

/// The creature named `name` attacks P1, and nothing blocks it.
fn attack(t: &mut TestGame, name: &str) {
    let c = the(t, name);
    t.attack(&[(c, Entity::Player(P1))], &[]);
    t.resolve_all();
}

/// A creature of `p`'s, face down.
fn face_down(t: &mut TestGame, p: PlayerId, name: &str) {
    let c = t.battlefield(p, name);
    assert!(turn_face_down(&mut t.g, c));
}

type Do = fn(&mut TestGame);

#[test]
fn an_action_on_an_object_of_your_choice_needs_such_an_object() {
    cr!("608.2d", "118.12");
    // The card; the player asked; a board with everything but an object that could be chosen;
    // such an object; what brings the question about; and whether the action was performed.
    let rows: [(&str, PlayerId, Do, Do, Do, fn(&TestGame) -> bool); 8] = [
        // "Target creature gets +2/+2 until end of turn. If it's a Warrior, you may attach an
        // Equipment you control to it."
        (
            "Resolute Strike",
            P0,
            |t| {
                t.battlefield(P0, "Elvish Warrior");
                t.battlefield(P1, "Bonesplitter");
            },
            |t| {
                t.battlefield(P0, "Bonesplitter");
            },
            |t| {
                let w = the(t, "Elvish Warrior");
                cast(t, "Resolute Strike", "Plains", 1, obj(w));
            },
            |t| {
                let axes = t.named_on_battlefield("Bonesplitter");
                axes.iter().any(|a| t.obj_now(*a).attached_to.is_some())
            },
        ),
        // "When enchanted land becomes tapped, destroy it. That land's controller may attach
        // this Aura to a land of their choice."
        (
            "Kudzu",
            P1,
            |t| {
                let land = t.battlefield(P1, "Forest");
                let aura = t.battlefield(P0, "Kudzu");
                assert!(t.g.attach(aura, obj(land)));
                t.g.recompute();
            },
            |t| {
                t.battlefield(P0, "Island");
            },
            |t| {
                let land = the(t, "Forest");
                t.g.tap(land);
                t.resolve_all();
                assert!(t.in_graveyard(P1, "Forest"), "destroyed");
            },
            |t| t.named_on_battlefield("Kudzu").len() == 1,
        ),
        // "Whenever you attack with creatures with total power 6 or greater, you may turn a
        // face-down creature you control face up."
        (
            "Ugin's Mastery",
            P0,
            |t| {
                t.battlefield(P0, "Ugin's Mastery");
                t.battlefield(P0, "Colossal Dreadmaw");
                face_down(t, P1, "Hill Giant");
            },
            |t| face_down(t, P0, "Hill Giant"),
            |t| attack(t, "Colossal Dreadmaw"),
            |t| t.named_on_battlefield("Hill Giant").len() == 1,
        ),
        // "Assassins, Mercenaries, and Rogues you control have deathtouch and "Whenever this
        // creature deals combat damage to a player, you may remove a hit counter from a card
        // that player owns in exile. If you do, draw a card and create two Treasure tokens.""
        (
            "Mari, the Killing Quill",
            P0,
            |t| {
                t.battlefield(P0, "Mari, the Killing Quill");
                t.exile(P1, "Shock");
                let mine = t.exile(P0, "Shock");
                t.g.add_counters(obj(mine), "hit", 1, None);
            },
            |t| {
                let c = t.exile(P1, "Shock");
                t.g.add_counters(obj(c), "hit", 1, None);
            },
            |t| attack(t, "Mari, the Killing Quill"),
            |t| t.named_on_battlefield("Treasure Token").len() == 2 && t.hand_size(P0) == 1,
        ),
        // "At the beginning of combat on your turn, this creature explores. Then you may have
        // it become a copy of another creature you control until end of turn."
        (
            "Deepfathom Echo",
            P0,
            |t| {
                t.battlefield(P0, "Deepfathom Echo");
                t.battlefield(P1, "Hill Giant");
                // A land: exploring asks nothing.
                t.library_top(P0, "Forest");
            },
            |t| {
                t.battlefield(P0, "Hill Giant");
            },
            |t| {
                t.advance_to(P0, Step::BeginningOfCombat);
                t.resolve_all();
                assert!(t.in_hand(P0, "Forest"), "it explored");
            },
            |t| t.named_on_battlefield("Hill Giant").len() == 3,
        ),
        // "Target opponent reveals their hand. You may copy an instant or sorcery card in it.
        // If you do, you may cast the copy without paying its mana cost."
        (
            "Reversal of Fortune",
            P0,
            |t| {
                t.hand(P0, "Shock");
                t.hand(P1, "Grizzly Bears");
            },
            |t| {
                t.hand(P1, "Divination");
            },
            |t| cast(t, "Reversal of Fortune", "Mountain", 6, Entity::Player(P1)),
            |t| t.hand_size(P0) == 3,
        ),
        // "Whenever Calix or an enchanted creature you control deals combat damage to a
        // player, you may create a token that's a copy of a nonlegendary enchantment you
        // control. Do this only once each turn."
        (
            "Calix, Guided by Fate",
            P0,
            |t| {
                t.battlefield(P0, "Calix, Guided by Fate");
                t.battlefield(P1, "Glorious Anthem");
            },
            |t| {
                t.battlefield(P0, "Glorious Anthem");
            },
            |t| attack(t, "Calix, Guided by Fate"),
            |t| t.named_on_battlefield("Glorious Anthem").len() == 3,
        ),
        // "At the beginning of your upkeep, you may attach a Curse attached to you to one of
        // your opponents. If you do, draw two cards." (The opponent is chosen first.)
        (
            "Lynde, Cheerful Tormentor",
            P0,
            |t| {
                t.battlefield(P0, "Lynde, Cheerful Tormentor");
                let curse = t.battlefield(P1, "Curse of the Pierced Heart");
                assert!(t.g.attach(curse, Entity::Player(P1)));
            },
            |t| {
                let curse = t.battlefield(P1, "Curse of Bloodletting");
                assert!(t.g.attach(curse, Entity::Player(P0)));
            },
            |t| {
                t.set_step(P0, Step::Untap);
                t.advance_to(P0, Step::Upkeep);
                t.resolve_all();
            },
            |t| {
                let moved = t.named_on_battlefield("Curse of Bloodletting");
                let to = moved.first().and_then(|c| t.obj_now(*c).attached_to);
                to == Some(Entity::Player(P1)) && t.hand_size(P0) == 2
            },
        ),
    ];
    for (name, who, almost, object, go, done) in rows {
        for has in [false, true] {
            let mut t = TestGame::new(2);
            almost(&mut t);
            if has {
                object(&mut t);
            }
            // To act on it (and to cast the copy).
            t.answer_yes(who, true).answer_yes(who, true);
            go(&mut t);
            let q = questions(&t);
            assert_eq!(!q.is_empty(), has, "{name}: {q:?}");
            assert!(q.iter().all(|(p, _)| *p == who), "{name}: {q:?}");
            assert_eq!(done(&t), has, "{name}");
        }
    }
}

/// "When this artifact enters, you may have target player reveal their hand. If you do,
/// choose a nonland card from it and exile that card.": whether there is such a card isn't
/// known before the hand is revealed, so the choice doesn't depend on it.
#[test]
fn a_hand_is_revealed_before_a_card_is_chosen_from_it() {
    cr!("608.2c", "608.2d");
    for card in ["Forest", "Grizzly Bears"] {
        for yes in [true, false] {
            let mut t = TestGame::new(2);
            let c = t.hand(P1, card);
            t.answer_targets(P0, &[Entity::Player(P1)]);
            t.answer_yes(P0, yes);
            t.enter(P0, "Thought Prison");
            t.resolve_all();
            assert_eq!(questions(&t).len(), 1, "{card}");
            let shown = t.g.turn_events.iter().any(|e| {
                matches!(e, Event::Custom { name, obj, .. } if name == REVEALED && *obj == Some(c))
            });
            assert_eq!(shown, yes, "{card} is revealed");
            let exiled = !t.in_hand(P1, card);
            assert_eq!(exiled, yes && card == "Grizzly Bears", "a nonland card");
        }
    }
}
