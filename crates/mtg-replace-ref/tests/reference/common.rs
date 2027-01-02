//! Scenario builder for the reference's tests.

#![allow(dead_code)]

pub use mtg_data::{cr, cr_example, ruling};
pub use mtg_replace_ref::*;
pub use CardType::*;

pub const P0: PlayerId = 0;
pub const P1: PlayerId = 1;
pub const P2: PlayerId = 2;

pub struct S {
    pub input: Input,
}

pub fn chars(name: &str, types: &[CardType]) -> Chars {
    Chars {
        name: name.into(),
        types: types.to_vec(),
        ..Default::default()
    }
}

pub fn creature_chars(name: &str, p: i64, t: i64) -> Chars {
    Chars {
        name: name.into(),
        types: vec![Creature],
        power: Some(p),
        toughness: Some(t),
        ..Default::default()
    }
}

impl S {
    pub fn new(players: u32) -> S {
        let mut input = Input::default();
        for id in 0..players {
            input.state.players.push(Player {
                id,
                life: 20,
                ..Default::default()
            });
        }
        input.state.active_player = 0;
        S { input }
    }

    /// Add an object; returns its id.
    pub fn add(&mut self, id: ObjectId, owner: PlayerId, zone: Zone, c: Chars) -> ObjectId {
        let controller = matches!(zone, Zone::Battlefield | Zone::Stack).then_some(owner);
        self.input.state.objects.push(Object {
            id,
            owner,
            controller,
            zone,
            chars: c,
            ..Default::default()
        });
        if zone == Zone::Library {
            self.input.state.player_mut(owner).unwrap().library.push(id);
        }
        id
    }
    pub fn bf(&mut self, id: ObjectId, controller: PlayerId, c: Chars) -> ObjectId {
        self.add(id, controller, Zone::Battlefield, c)
    }
    pub fn creature(
        &mut self,
        id: ObjectId,
        controller: PlayerId,
        name: &str,
        p: i64,
        t: i64,
    ) -> ObjectId {
        self.bf(id, controller, creature_chars(name, p, t))
    }
    pub fn token_creature(&mut self, id: ObjectId, controller: PlayerId, name: &str) -> ObjectId {
        self.creature(id, controller, name, 2, 2);
        self.obj(id).token = true;
        id
    }
    pub fn obj(&mut self, id: ObjectId) -> &mut Object {
        self.input.state.obj_mut(id).unwrap()
    }
    pub fn player(&mut self, id: PlayerId) -> &mut Player {
        self.input.state.player_mut(id).unwrap()
    }
    /// `n` anonymous cards on top of `p`'s library, ids from `first`.
    pub fn library(&mut self, p: PlayerId, first: ObjectId, n: u32) -> Vec<ObjectId> {
        (0..n)
            .map(|i| {
                self.add(
                    first + i,
                    p,
                    Zone::Library,
                    chars(&format!("card {}", first + i), &[Sorcery]),
                )
            })
            .collect()
    }
    pub fn eff(&mut self, e: Effect) -> EffectId {
        let id = e.id;
        self.input.effects.push(e);
        id
    }
    pub fn restrict(&mut self, r: Restriction) {
        self.input.restrictions.push(r);
    }
    pub fn step(&mut self, events: Vec<Event>) {
        self.input.steps.push(events);
    }
    pub fn script(&mut self, answers: Vec<Answer>) {
        self.input.policy = Policy::Scripted(answers);
    }
    pub fn run(&self) -> Outcome {
        let out = run(&self.input);
        // The JSON format round-trips every scenario the tests use.
        let json = serde_json::to_string(&self.input).unwrap();
        let back: Input = serde_json::from_str(&json).unwrap();
        assert_eq!(back, self.input, "input JSON round-trip");
        out
    }
}

pub fn pick(i: usize) -> Answer {
    Answer::Index(i)
}
pub fn pick_effect(id: EffectId) -> Answer {
    Answer::Value(OptionValue::Effect(id))
}
pub fn pick_object(id: ObjectId) -> Answer {
    Answer::Value(OptionValue::Object(id))
}
pub fn yes() -> Answer {
    Answer::Value(OptionValue::Yes)
}
pub fn no() -> Answer {
    Answer::Value(OptionValue::No)
}

pub fn zone_of(out: &Outcome, id: ObjectId) -> Zone {
    out.state.obj(id).unwrap().zone
}
pub fn life(out: &Outcome, p: PlayerId) -> i64 {
    out.state.player(p).unwrap().life
}

/// The damage events that were dealt: (source, recipient, amount).
pub fn damage_dealt(out: &Outcome) -> Vec<(ObjectId, Target, u32)> {
    out.events()
        .into_iter()
        .filter_map(|e| match e {
            Event::Damage {
                source,
                recipient,
                amount,
                ..
            } => Some((*source, *recipient, *amount)),
            _ => None,
        })
        .collect()
}

pub fn zone_changes(out: &Outcome) -> Vec<ZoneChange> {
    out.events()
        .into_iter()
        .filter_map(|e| match e {
            Event::ZoneChange(z) => Some(z.clone()),
            _ => None,
        })
        .collect()
}

pub fn you_creature() -> ObjFilter {
    ObjFilter::typed(Creature).controlled_by(PlayerRel::You)
}

/// "If [filter]'s object would die/go to the graveyard ..., exile it instead."
pub fn exile_instead() -> Action {
    Action::ChangeDestination {
        to: Zone::Exile,
        counters: Default::default(),
    }
}

/// Rest in Peace: "If a card or token would be put into a graveyard from anywhere,
/// exile it instead."
pub fn rest_in_peace(s: &mut S, eff: EffectId, id: ObjectId, controller: PlayerId) -> EffectId {
    s.bf(id, controller, chars("Rest in Peace", &[Enchantment]));
    s.eff(
        Effect::static_ability(
            eff,
            id,
            controller,
            Pattern::to_graveyard(ObjFilter::any()),
            exile_instead(),
        )
        .named("Rest in Peace"),
    )
}

/// "If a source would deal damage to a permanent or player, it deals double that
/// damage to that permanent or player instead." (Furnace of Rath)
pub fn furnace(s: &mut S, eff: EffectId, id: ObjectId, controller: PlayerId) -> EffectId {
    s.bf(id, controller, chars("Furnace of Rath", &[Enchantment]));
    s.eff(
        Effect::static_ability(
            eff,
            id,
            controller,
            Pattern::damage(ObjFilter::any(), RecipientFilter::any()),
            Action::MultiplyDamage { factor: 2 },
        )
        .named("Furnace of Rath"),
    )
}

/// A resolved "prevent the next N damage that would be dealt to [target] this turn".
pub fn prevent_next(eff: EffectId, controller: PlayerId, to: Target, n: u32) -> Effect {
    let recipient = match to {
        Target::Player(p) => RecipientFilter::player(PlayerRel::Is(p)),
        Target::Object(o) => RecipientFilter::object(ObjFilter::is(o)),
    };
    Effect::resolved(
        eff,
        None,
        controller,
        Pattern::damage(ObjFilter::any(), recipient),
        Action::Prevent {
            amount: PreventAmount::Shield,
            then: vec![],
        },
    )
    .with_shield(n)
}

/// Doubling Season's two effects.
pub fn doubling_season(
    s: &mut S,
    eff: EffectId,
    id: ObjectId,
    controller: PlayerId,
) -> (EffectId, EffectId) {
    s.bf(id, controller, chars("Doubling Season", &[Enchantment]));
    let a = s.eff(
        Effect::static_ability(
            eff,
            id,
            controller,
            Pattern::CreateTokens {
                controller: PlayerRel::You,
                effect_only: true,
            },
            Action::ModifyCount {
                multiply: 2,
                divide: 1,
                add: 0,
            },
        )
        .named("Doubling Season tokens"),
    );
    let b = s.eff(
        Effect::static_ability(
            eff + 1,
            id,
            controller,
            Pattern::PutCounters {
                // "on a permanent you control": an entering permanent is one as it would
                // exist on the battlefield (CR 614.12).
                on: RecipientFilter::object(ObjFilter {
                    zone: Some(Zone::Battlefield),
                    ..ObjFilter::any().controlled_by(PlayerRel::You)
                }),
                counter: None,
                effect_only: true,
                by: None,
            },
            Action::ModifyCount {
                multiply: 2,
                divide: 1,
                add: 0,
            },
        )
        .named("Doubling Season counters"),
    );
    (a, b)
}

/// Hardened Scales: "If one or more +1/+1 counters would be put on a creature you
/// control, that many plus one +1/+1 counters are put on it instead."
pub fn hardened_scales(s: &mut S, eff: EffectId, id: ObjectId, controller: PlayerId) -> EffectId {
    s.bf(id, controller, chars("Hardened Scales", &[Enchantment]));
    s.eff(
        Effect::static_ability(
            eff,
            id,
            controller,
            Pattern::counters(RecipientFilter::object(you_creature()), Some("+1/+1")),
            Action::ModifyCount {
                multiply: 1,
                divide: 1,
                add: 1,
            },
        )
        .named("Hardened Scales"),
    )
}

/// "As this enters, choose a color." (a self "as enters" choice)
pub fn choose_color_on_enter(eff: EffectId, source: ObjectId, controller: PlayerId) -> Effect {
    Effect::self_ability(
        eff,
        source,
        controller,
        Pattern::enters(ObjFilter::this()),
        Action::EnterChoose {
            label: "color".into(),
            options: ChoiceSet::Color,
        },
    )
}

/// "This permanent enters tapped."
pub fn enters_tapped(eff: EffectId, source: ObjectId, controller: PlayerId) -> Effect {
    Effect::self_ability(
        eff,
        source,
        controller,
        Pattern::enters(ObjFilter::this()),
        Action::EnterTapped { tapped: true },
    )
}

pub fn entered(out: &Outcome, id: ObjectId) -> ZoneChange {
    zone_changes(out)
        .into_iter()
        .rfind(|z| z.object == id && z.to == Zone::Battlefield)
        .expect("entered the battlefield")
}
