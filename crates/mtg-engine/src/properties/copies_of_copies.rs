//! Copies "except ..." of a permanent, and copies of those copies (CR 707.3, 707.9b): a
//! part of the static check of [`super::copies`].
//!
//! For each face of a permanent card that can be up, a token is created that's a copy of it
//! with each list of exceptions of [`Exceptions::ALL`], then a token that's a copy of that
//! token, and (for a flip card or a Room) a creature becomes a copy of it. The first token's
//! copiable values must be the printed ones as the exceptions change them ([`expected`], which
//! says so without the engine: a permanent that isn't a creature gets no power and toughness,
//! Mindlink Mech's and Quicksilver Gargantuan's rulings), the others' must be the first
//! token's. Then each is turned over — a double-faced token transforms, a flip card flips, a
//! Room's doors are unlocked — and the same must hold for the side that wasn't up: the
//! exceptions are part of its copiable values too (CR 707.8a, 709.5, 710.1c).

use super::copies::{
    compare, fixture, names_of, new_permanents, permanent_faces, put_onto_battlefield,
    sets_copiable_values_as_it_enters, values, vanilla, CardResult, Values,
};
use crate::ability::*;
use crate::card::{CardDef, Layout};
use crate::events::MoveCause;
use crate::keywords::{Keyword, KeywordKind};
use crate::object::*;
use crate::testing::{TestGame, P0, P1};
use crate::types::*;
use std::sync::Arc;

/// The exceptions of a copy effect.
#[derive(Clone, Copy, Debug)]
enum Exceptions {
    /// "except it's 1/1" (Endless Evil).
    OneOne,
    /// "except its name is Someone Else, and it's a 4/4 green Spirit creature with flying in
    /// addition to its other types" (Mishra, Eminent One; Kaya, Intangible Slayer).
    GreenSpirit,
}

impl Exceptions {
    const ALL: [Exceptions; 2] = [Exceptions::OneOne, Exceptions::GreenSpirit];

    fn mods(self) -> Vec<Modification> {
        let pt = |n| Modification::SetPT(Some(Value::Const(n)), Some(Value::Const(n)));
        match self {
            Exceptions::OneOne => vec![pt(1)],
            Exceptions::GreenSpirit => vec![
                Modification::SetName("Someone Else".into()),
                pt(4),
                Modification::SetColors(ColorSet::single(Color::Green)),
                Modification::AddTypes(vec![CardType::Creature]),
                Modification::AddSubtypes(vec!["Spirit".into()]),
                Modification::AddKeyword(Keyword::new(KeywordKind::Flying)),
            ],
        }
    }

    /// What the names of the fields compared and the paths of mismatches say.
    fn paths(self) -> [&'static str; 3] {
        match self {
            Exceptions::OneOne => [
                "1/1 token copy",
                "token copy of the 1/1 copy",
                "becomes a copy of the 1/1 copy",
            ],
            Exceptions::GreenSpirit => [
                "4/4 green Spirit token copy",
                "token copy of the green Spirit copy",
                "becomes a copy of the green Spirit copy",
            ],
        }
    }
}

/// The values of a copy of a permanent whose copiable values are `c` with the exceptions,
/// except its abilities and color indicator (a copy effect that sets the colors or the power
/// and toughness doesn't copy what else defines them, CR 707.9d).
fn expected(mut c: Characteristics, exceptions: Exceptions, names: &[&str]) -> Values {
    match exceptions {
        Exceptions::OneOne => {
            // A creature's, or a Vehicle's printed ones.
            if c.is_creature() || c.power.is_some() {
                (c.power, c.toughness) = (Some(1), Some(1));
            }
        }
        Exceptions::GreenSpirit => {
            c.name = "Someone Else".into();
            c.colors = ColorSet::single(Color::Green);
            c.card_types.insert(CardType::Creature);
            if !c.subtypes.iter().any(|s| s == "Spirit") {
                c.subtypes.push("Spirit".into());
            }
            (c.power, c.toughness) = (Some(4), Some(4));
        }
    }
    values(&c, names)
}

/// The fields of `v` that [`expected`] gives.
fn without_text(mut v: Values) -> Values {
    let text = ["abilities", "color indicator", "printed card"];
    v.0.retain(|(field, _)| !text.contains(field));
    v
}

/// What a Room's locked doors take away (CR 709.5), besides its abilities.
fn of_doors(mut v: Values) -> Values {
    v.0.retain(|(field, _)| ["name", "mana cost", "colors"].contains(field));
    v
}

const COPIED: Var = vars::USER + 9611;
const COPY: Var = vars::USER + 9612;

/// Has an effect of `p`'s about copying `of` (and `onto`) happen.
fn exec(t: &mut TestGame, p: PlayerId, effect: Effect, of: ObjectId, onto: Option<ObjectId>) {
    let mut ctx = crate::eval::Ctx::new(None, p);
    ctx.set_var(COPIED, vec![Entity::Object(of)]);
    ctx.set_var(COPY, onto.into_iter().map(Entity::Object).collect());
    t.g.exec(&effect, &mut ctx);
    t.g.recompute();
}

/// A token under `p`'s control that's a copy of `of` with the exceptions `mods`.
fn token_copy(
    t: &mut TestGame,
    p: PlayerId,
    of: ObjectId,
    mods: Vec<Modification>,
) -> Option<ObjectId> {
    t.answer_choose(p, &[]);
    t.answer_yes(p, false);
    let before = t.g.objects.len();
    let create = Effect::CreateTokenCopy {
        of: Sel::Var(COPIED),
        count: Value::Const(1),
        controller: PlayerRef::You,
        tapped: false,
        attacking: false,
        mods,
    };
    exec(t, p, create, of, None);
    new_permanents(t, before).first().copied()
}

/// Turns the permanent over: another side of the card `def` is up from now on.
fn turn_over(t: &mut TestGame, def: &CardDef, id: ObjectId) -> bool {
    let turned = match def.layout {
        Layout::Flip => crate::flip::flip(&mut t.g, id),
        Layout::Split => {
            [0, 1].map(|half| crate::rooms::unlock(&mut t.g, id, half, P1)) == [true; 2]
        }
        _ => crate::dfc::transform_by_day_night(&mut t.g, id),
    };
    t.g.recompute();
    turned
}

/// The check of one permanent card (see the module docs).
pub(super) fn check(def: &Arc<CardDef>, out: &mut CardResult) {
    let names = names_of(def);
    let card = def.name.to_string();
    if sets_copiable_values_as_it_enters(def, &names) {
        return; // Its copies make choices of their own as they enter.
    }
    let room = crate::rooms::is_room_card(def);
    for (face, face_name) in permanent_faces(def) {
        for exceptions in Exceptions::ALL {
            let mut t = fixture();
            let orig = put_onto_battlefield(&mut t, P0, def, face);
            let Some(first) = token_copy(&mut t, P1, orig, exceptions.mods()) else {
                continue; // An Aura with nothing to enchant.
            };
            // Each token is created by a player who controls no such permanent: some have an
            // effect on the tokens their controller creates (Holo-Engineer).
            t.g.move_object(orig, Zone::Exile, MoveCause::Effect, None);
            let mut copies = vec![first];
            copies.extend(token_copy(&mut t, P0, first, vec![]));
            if room || def.layout == Layout::Flip {
                let other = t.custom(P1, vanilla("Copy Target"), Zone::Battlefield);
                let become_copy = Effect::BecomeCopy {
                    what: Sel::Var(COPY),
                    of: Sel::Var(COPIED),
                    duration: Duration::Permanent,
                };
                exec(&mut t, P1, become_copy, first, Some(other));
                copies.push(other);
            }
            // A copy of a flipped permanent isn't flipped (CR 707.3, 110.5b).
            let up = match face {
                FaceState::Flipped => FaceState::Front,
                f => f,
            };
            let over = match (def.layout, up) {
                (Layout::Flip, _) => FaceState::Flipped,
                (Layout::Split, _) | (_, FaceState::Back) => FaceState::Front,
                _ => FaceState::Back,
            };
            for side in [up, over] {
                let printed = expected(def.characteristics(side), exceptions, &names);
                let of = |c: &Characteristics| values(c, &names);
                let theirs: Vec<GameObject> =
                    copies.iter().map(|id| t.g.obj(*id).clone()).collect();
                for (o, path) in theirs.iter().zip(exceptions.paths()) {
                    if o.id == first {
                        let got = without_text(of(&o.copiable));
                        let printed = without_text(printed.clone());
                        compare(out, &card, path, face_name, &printed, &got);
                        continue;
                    }
                    let (first, got) = (of(&theirs[0].copiable), of(&o.copiable));
                    compare(out, &card, path, face_name, &first, &got);
                    if room {
                        let (first, got) = (of(&theirs[0].chars), of(&o.chars));
                        compare(
                            out,
                            &card,
                            path,
                            face_name,
                            &of_doors(first),
                            &of_doors(got),
                        );
                    }
                }
                if !copies.iter().all(|id| turn_over(&mut t, def, *id)) {
                    break; // It has no other side.
                }
            }
        }
    }
}
