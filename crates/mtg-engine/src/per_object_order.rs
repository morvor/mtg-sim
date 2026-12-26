//! Who orders one player's objects when an instruction is performed for each of several
//! objects one at a time (CR 608.2f; register `per-object-actions-in-given-order`,
//! decided by the user, Nov 19).
//!
//! The players' groups go in APNAP order (608.2f's primary order; `simultaneous.rs`). Within
//! one player's group, before each object is considered, a player chooses which of the
//! group's remaining objects comes next, knowing what the earlier ones did (608.2f's
//! Soulfire Eruption example: "they first choose which target they are considering, then
//! ..."):
//!
//! * the player the instruction has perform it for that object ("its controller reveals
//!   cards ...", Chaotic Transformation and its ruling: "that player first chooses which
//!   target they're considering"), ordering their own repetitions of it;
//! * otherwise the player performing the instruction: the controller of the resolving
//!   spell or ability (608.2f; Kaboom!, whose caster chooses the next target as it
//!   resolves), or, inside "each player ...", that player. Such a player orders each
//!   player's group in turn, the groups still in APNAP order.
//!
//! The same goes for objects several players may pay for ("unless any opponent pays 3 life"):
//! what's done to them is done at the same time, but each player decides for one object knowing
//! what was decided for the ones before (`simultaneous::choose_next_to_pay_for`).
//!
//! Nobody is asked when the order can't matter: when the action isn't a process of several
//! steps, and so is processed for all the objects at the same time (608.2f: "In most
//! cases, each such action is processed simultaneously"; doubling each creature's power,
//! putting counters on each), even where the engine carries it out one object after
//! another; or when the process is the same for every object (it doesn't refer to the
//! object beyond naming who performs it, as Divergent Transformations' "its controller
//! reveals cards ... until they reveal a creature card"). The default answer keeps the
//! order given (register `default-order-as-listed`).

use crate::ability::{Effect, PlayerRef, Var};
use crate::eval::Ctx;
use crate::game::Game;
use crate::types::{Entity, ObjectId, PlayerId};

/// The groups of a "for each object" instruction's objects, and who orders each group.
#[derive(Clone, Debug)]
pub(crate) struct ObjectOrder {
    /// The variable each object is bound to.
    pub var: Var,
    /// Each object, its group (the APNAP position of the player it belongs to) and the
    /// player who chooses the next object of that group.
    groups: Vec<(Entity, usize, PlayerId)>,
}

impl ObjectOrder {
    /// The groups of `objects` (each bound to `var`), as `simultaneous::for_each_object`
    /// sorts them: by the player `deciding` names for the object if the body names one
    /// for each object ("its controller ..."), otherwise by the object's controller (a
    /// player: itself).
    pub fn new(
        g: &Game,
        objects: &[Entity],
        var: Var,
        deciding: Option<&PlayerRef>,
        ctx: &Ctx,
    ) -> ObjectOrder {
        let order = g.pregame_order_or_apnap();
        let pos = |p: PlayerId| order.iter().position(|x| *x == p).unwrap_or(usize::MAX);
        let own = |e: Entity| match e {
            Entity::Player(p) => pos(p),
            Entity::Object(o) => g.try_obj(o).map_or(0, |x| pos(x.controller)),
        };
        // A player named once for all of the objects ("you ...") doesn't merge the players'
        // groups: they order each of them.
        let per_object =
            deciding.is_some_and(|who| serde_json::to_value(who).is_ok_and(|j| mentions(&j, var)));
        let groups = objects
            .iter()
            .map(|&e| {
                let (key, chooser) = match deciding {
                    Some(who) => {
                        let mut c = ctx.clone();
                        c.vars.insert(var, vec![e]);
                        let p = g.eval_player(who, &c);
                        let key = if per_object {
                            p.map_or(usize::MAX, pos)
                        } else {
                            own(e)
                        };
                        (key, p.unwrap_or(ctx.controller))
                    }
                    None => (own(e), ctx.controller),
                };
                (e, key, chooser)
            })
            .collect();
        ObjectOrder { var, groups }
    }

    /// The group of `e` and the player who orders it.
    pub fn group_of(&self, e: Entity) -> Option<(usize, PlayerId)> {
        self.groups
            .iter()
            .find(|(x, ..)| *x == e)
            .map(|&(_, k, p)| (k, p))
    }
}

/// Whether `j` (an ability AST as JSON) refers to variable `var`, other than in only
/// storing or noting something.
fn mentions(j: &serde_json::Value, var: Var) -> bool {
    match j {
        serde_json::Value::Object(m) => m.iter().any(|(k, x)| {
            (k == "Var" && x.as_u64().is_some_and(|n| n == u64::from(var)))
                || (!matches!(k.as_str(), "Store" | "StoreValue" | "Note") && mentions(x, var))
        }),
        serde_json::Value::Array(a) => a.iter().any(|x| mentions(x, var)),
        _ => false,
    }
}

/// Whether performing `e` for an object depends on which object it is (so the order of
/// one player's objects can matter): `e` refers to the object's variable other than in
/// naming who performs it or in only recording it ("flip a coin for each creature. Destroy
/// each creature whose coin comes up tails", Rakdos, the Showstopper: the flips don't
/// depend on the creature, which is only noted for the later destruction).
pub(crate) fn depends_on(e: &Effect, var: Var) -> bool {
    match e {
        Effect::AsPlayer { effect, .. } => depends_on(effect, var),
        e => serde_json::to_value(e).is_ok_and(|j| mentions(&j, var)),
    }
}

/// `chooser` chooses which of `options` (one player's remaining objects) is considered
/// next; returns its index. The first by default (`default-order-as-listed`).
pub(crate) fn choose_next(
    g: &mut Game,
    chooser: PlayerId,
    source: Option<ObjectId>,
    options: &[Entity],
) -> usize {
    let pick = g.ask_entities(
        chooser,
        source,
        "Choose the one to consider next",
        options.to_vec(),
        1,
        1,
    );
    pick.first()
        .and_then(|e| options.iter().position(|x| x == e))
        .unwrap_or(0)
}
