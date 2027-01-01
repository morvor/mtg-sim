//! Triggered abilities ([`TriggeredAbility`], [`TriggerCond`], CR 603).

use super::effects::lower_first;
use super::nouns::Det;
use super::players::Case;
use super::*;

/// A trigger event as (subject, verb phrase) so that conditions on the same subject can
/// be joined ("When ~ enters or dies").
struct Ev {
    subj: String,
    vp: String,
}

impl Ev {
    fn new(subj: impl Into<String>, vp: impl Into<String>) -> Ev {
        Ev {
            subj: subj.into(),
            vp: vp.into(),
        }
    }
    fn text(&self) -> String {
        if self.subj.is_empty() {
            self.vp.clone()
        } else {
            format!("{} {}", self.subj, self.vp)
        }
    }
}

impl Renderer<'_> {
    /// The players of a trigger event that triggers once for a whole batch of events
    /// ("one or more opponents"), or of one event ("an opponent").
    fn batch_players(&mut self, who: PlayerRel) -> String {
        match who {
            PlayerRel::Any if self.batch_once => "one or more players".into(),
            PlayerRel::Opponent if self.batch_once => "one or more opponents".into(),
            other => self.rel_subject(other),
        }
    }

    pub(crate) fn triggered(&mut self, t: &TriggeredAbility) -> String {
        // CR 702.178a: "Max speed — [triggered ability]": it triggers only while you have
        // max speed (the object has the ability only then).
        if let TriggerCond::Where {
            trigger,
            cond: Condition::MaxSpeed,
        } = &t.trigger
        {
            let mut inner = t.clone();
            inner.trigger = trigger.as_ref().clone();
            let (i, c) = self.two_ways(|r| r.triggered(&inner), |r| r.triggered_plain(t));
            return format!("{{alt:Max speed — {i}|{c}}}");
        }
        let pushed = t
            .intervening_if
            .as_ref()
            .and_then(super::compared_values)
            .map(|p| self.compared.push(p))
            .is_some();
        let s = self.triggered_plain(t);
        if pushed {
            self.compared.pop();
        }
        s
    }

    fn triggered_plain(&mut self, t: &TriggeredAbility) -> String {
        let attack = format!("{:?}", t.trigger).contains("PlayerAttack");
        let saved = std::mem::replace(&mut self.attack_trigger, attack);
        let pair = super::block_pairs::is_block_pair(&t.trigger);
        let saved_pair = std::mem::replace(&mut self.block_pair_trigger, pair);
        let damager = matches!(&t.trigger, TriggerCond::Dies(Filter::And(v))
            if v.iter().any(|f| matches!(f, Filter::DealtDamageThisTurnBy(s)
                if matches!(s.as_ref(), Sel::AttachedTo))));
        let saved_damager = std::mem::replace(&mut self.attached_damager_trigger, damager);
        let saved_dealt = std::mem::replace(
            &mut self.extra.event_amount,
            super::more_terms::event_amount_words(&t.trigger),
        );
        let saved_ring = std::mem::replace(
            &mut self.extra.ring_tempts,
            matches!(&t.trigger, TriggerCond::PlayerAction { name, .. } if name == "the ring tempts you"),
        );
        let s = self.triggered_plain_inner(t);
        self.extra.ring_tempts = saved_ring;
        self.extra.event_amount = saved_dealt;
        self.attack_trigger = saved;
        self.block_pair_trigger = saved_pair;
        self.attached_damager_trigger = saved_damager;
        s
    }

    fn triggered_plain_inner(&mut self, t: &TriggeredAbility) -> String {
        // Saga chapters (CR 715.2b): "I — effect".
        if let TriggerCond::Custom(name) = &t.trigger {
            if let Some(nums) = chapter_numbers(name) {
                if t.once_per_turn
                    || t.do_once_per_turn
                    || t.cant_be_countered
                    || t.intervening_if.is_some()
                {
                    return self.gap("terms of a chapter ability");
                }
                let body = self.body(&t.body);
                let romans: Vec<String> = nums.iter().map(|n| roman(*n)).collect();
                return format!("{} — {body}", romans.join(", "));
            }
        }
        // A Case's "To solve — [condition]" (CR 720.3a): at your end step, if the
        // condition is met and it isn't solved, it becomes solved.
        if matches!(&t.body.effect, Effect::Custom(n) if n == "case: becomes solved") {
            let at_your_end_step = matches!(
                &t.trigger,
                TriggerCond::BeginningOf {
                    step: TriggerStep::End,
                    whose: PlayerRel::You,
                }
            );
            if !at_your_end_step
                || t.once_per_turn
                || t.do_once_per_turn
                || t.cant_be_countered
                || !t.body.targets.is_empty()
                || !matches!(&t.intervening_if, Some(Condition::And(v))
                    if v.iter().any(|c| matches!(c, Condition::Not(x) if is_solved(x))))
            {
                return self.gap("terms of a \"To solve\" ability");
            }
            let cond = match &t.intervening_if {
                Some(Condition::And(v)) => {
                    let rest: Vec<Condition> = v
                        .iter()
                        .filter(|c| !matches!(c, Condition::Not(x) if is_solved(x)))
                        .cloned()
                        .collect();
                    if rest.len() == v.len() {
                        return self.gap("to solve what is solved");
                    }
                    if rest.len() == 1 {
                        Some(rest[0].clone())
                    } else {
                        Some(Condition::And(rest))
                    }
                }
                other => other.clone(),
            };
            let c = match &cond {
                Some(c) => self.condition(c),
                None => self.gap("to solve without condition"),
            };
            return format!("To solve — {}", capitalize(&c));
        }
        // "Solved — [ability]" (CR 720.3b).
        if t.intervening_if.as_ref().is_some_and(is_solved) {
            let mut t2 = t.clone();
            t2.intervening_if = None;
            let s = self.triggered(&t2);
            return format!("Solved — {s}");
        }
        let saved_zone = self.zone;
        self.zone = t.zone;
        let saved_attached_left = std::mem::replace(
            &mut self.attached_left,
            matches!(
                &t.trigger,
                TriggerCond::Dies(Filter::AttachedToSource)
                    | TriggerCond::LeavesBattlefield(Filter::AttachedToSource)
                    | TriggerCond::ZoneChange {
                        filter: Filter::AttachedToSource,
                        ..
                    }
            ),
        );
        self.self_salient = false;
        // "this creature deals 2 damage to that spell's controller".
        fn targeted(t: &TriggerCond) -> bool {
            match t {
                TriggerCond::BecomesTarget { .. } => true,
                TriggerCond::Where { trigger, .. } | TriggerCond::Batched { trigger, .. } => {
                    targeted(trigger)
                }
                _ => false,
            }
        }
        // "Whenever you become the target of a spell or ability an opponent controls,
        // counter that spell or ability unless its controller pays {1}": the event's
        // player is the spell's controller.
        fn player_targeted(t: &TriggerCond) -> bool {
            match t {
                TriggerCond::Custom(n) => crate::kw::activated_ability_kind::is_player_targeted(n),
                TriggerCond::AnyOf(v) => v.iter().any(player_targeted),
                TriggerCond::Where { trigger, .. } | TriggerCond::Batched { trigger, .. } => {
                    player_targeted(trigger)
                }
                _ => false,
            }
        }
        // "Whenever an opponent attacks", "Whenever ~ deals damage to an opponent": the
        // event's player is an opponent ("that opponent").
        fn opponent_event(t: &TriggerCond) -> bool {
            match t {
                TriggerCond::PlayerAttacks(PlayerRel::Opponent) => true,
                // "Whenever an opponent attacks with one or more creatures, ... that
                // opponent".
                TriggerCond::PlayerAttacksWith {
                    who: PlayerRel::Opponent,
                    ..
                } => true,
                TriggerCond::DealsDamage {
                    to: DamageRecipient::Player(PlayerRel::Opponent),
                    ..
                } => true,
                TriggerCond::Batched { trigger, .. } => opponent_event(trigger),
                _ => false,
            }
        }
        if player_targeted(&t.trigger) {
            self.trigger_player = Some("{alt:that spell's controller|that player}");
        } else if targeted(&t.trigger) {
            // The event's player controls the spell or ability that targeted (CR 115.1):
            // "... a spell or ability an opponent controls, that player loses 4 life" (the
            // opponent named).
            fn by_opponent(t: &TriggerCond) -> bool {
                match t {
                    TriggerCond::BecomesTarget { by, .. } => matches!(by, PlayerRel::Opponent),
                    TriggerCond::Where { trigger, .. } | TriggerCond::Batched { trigger, .. } => {
                        by_opponent(trigger)
                    }
                    _ => false,
                }
            }
            self.trigger_player = Some(if by_opponent(&t.trigger) {
                "{alt:that spell's controller|that spell or ability's controller|that player}"
            } else {
                "{alt:that spell's controller|that spell or ability's controller}"
            });
        } else if opponent_event(&t.trigger) {
            self.trigger_player = Some(super::players::OPPONENT_EVENT);
        } else if crate::teams::names_step_player(&t.trigger) {
            // "At the beginning of enchanted player's upkeep, that player ...".
            self.trigger_player = Some("that player");
        }
        self.excess_trigger = matches!(t.trigger, TriggerCond::DealtExcessDamage { .. });
        self.several_spell_targets = targets_one_or_more(&t.trigger);
        self.trigger_actions = match &t.trigger {
            TriggerCond::AnyOf(v) => v
                .iter()
                .map(|x| match x {
                    TriggerCond::PlayerAction {
                        name,
                        who: PlayerRel::You,
                    } => Some(name.clone()),
                    _ => None,
                })
                .collect::<Option<Vec<_>>>()
                .unwrap_or_default(),
            _ => Vec::new(),
        };
        let trig = self.trigger_text(&t.trigger);
        self.trigger_names_opponent =
            trig.contains("an opponent controls") || trig.contains("your opponents control");
        let saved_salient = self.self_salient;
        // "You may exert ~ as it attacks. When you do, it gets ...": the object was just
        // named.
        // When the trigger condition also names another object ("Whenever ~ becomes
        // blocked by a creature", "Whenever ~ or another creature enters"), a later "it"
        // could be that object, so the object itself isn't "it" there.
        let saved_other = self.other_salient;
        let saved_named = std::mem::replace(&mut self.self_named_in_clause, false);
        self.other_salient = names_another_object(&trig);
        self.self_salient = (trig.contains('~') && !self.other_salient)
            || matches!(&t.trigger, TriggerCond::Custom(n) if n == crate::kw::exert::EXERTED);
        // The event is about the object itself ("Whenever ~ attacks"): the triggering
        // object is the object itself.
        let saved_is_self = std::mem::replace(&mut self.trigger_is_self, self.self_salient);
        // ("Whenever ~ attacks alone, it gets ...".)
        let mine = matches!(
            &t.trigger,
            TriggerCond::AttacksAlone(Filter::Source)
                | TriggerCond::Attacks(Filter::Source)
                | TriggerCond::EntersBattlefield(Filter::Source)
        );
        let saved_mine = std::mem::replace(&mut self.event_is_mine, mine);
        let saved_self_other = std::mem::replace(
            &mut self.trigger_self_and_other,
            trig.contains('~') && self.other_salient,
        );
        let mut s = trig;
        self.intervening_exists = match &t.intervening_if {
            Some(Condition::Exists(f)) => Some(f.clone()),
            _ => None,
        };
        if let Some(c) = &t.intervening_if {
            // "if you didn't attack with a creature this turn": you declared no
            // attackers this turn (CR 508.1).
            let c = match c {
                Condition::Not(x) if matches!(x.as_ref(), Condition::Custom(n) if n == "you_attacked_this_turn") => {
                    "you didn't attack with a creature this turn".to_string()
                }
                c => self.condition(c),
            };
            s.push_str(&format!(", if {c}"));
        }
        // (Only the first instruction can be read as the intervening clause.)
        let first = match &t.body.effect {
            Effect::Seq(v) => v.first(),
            e => Some(e),
        };
        self.trigger_body_if =
            t.intervening_if.is_none() && matches!(first, Some(Effect::If { .. }));
        let body = self.body(&t.body);
        self.trigger_body_if = false;
        self.self_salient = saved_salient;
        self.other_salient = saved_other;
        self.self_named_in_clause = saved_named;
        self.trigger_is_self = saved_is_self;
        self.event_is_mine = saved_mine;
        self.trigger_self_and_other = saved_self_other;
        self.zone = saved_zone;
        self.attached_left = saved_attached_left;
        s = format!("{s}, {}", lower_first(&body));
        if t.once_per_turn {
            s.push_str(" This ability triggers only once each turn.");
        }
        if t.do_once_per_turn {
            // (Before "Whenever you reveal a card ... this way", a reflexive trigger:
            // Priority Boarding.)
            let once = " Do this only once each turn.";
            match s.find(super::custom_nodes::WHENEVER_YOU_REVEAL) {
                Some(at) => s.insert_str(at, once),
                None => s.push_str(once),
            }
        }
        match t.limit {
            Some(TriggerLimit::Once) => s.push_str(" This ability triggers only once."),
            Some(TriggerLimit::PerTurn(2)) => {
                s.push_str(" This ability triggers only twice each turn.")
            }
            Some(TriggerLimit::PerTurn(n)) => {
                s.push_str(&format!(" This ability triggers only {n} times each turn."))
            }
            None => {}
        }
        // CR 113.6b (Sahir, Visitor in Darkness).
        if t.zone == FunctionZone::BattlefieldOrCommand {
            let m = self.me();
            s.push_str(&format!(
                " This ability triggers only if {m} is in the command zone or on the battlefield."
            ));
        }
        if t.cant_be_countered {
            s.push_str(" This ability can't be countered.");
        }
        capitalize(&s)
    }

    /// "When ~ enters", "At the beginning of your upkeep", "Whenever you cast a spell".
    pub(crate) fn trigger_text(&mut self, t: &TriggerCond) -> String {
        if let Some(s) = self.into_graveyard_from_anywhere(t) {
            return s;
        }
        // "When the last time counter is removed from ~ while it's exiled" (CR 702.62a's
        // own wording): a time counter removed, none left, the ability working in exile.
        if let TriggerCond::Where { trigger, cond } = t {
            let last_time_counter = matches!(trigger.as_ref(), TriggerCond::CountersRemoved {
                    filter: Filter::Source,
                    kind: Some(k),
                    each: false,
                } if k.as_str() == "time")
                && matches!(cond, Condition::Compare(Value::CountersOn(s, Some(k)), Cmp::Eq, Value::Const(0))
                    if matches!(s.as_ref(), Sel::This) && k.as_str() == "time");
            if last_time_counter && self.zone == FunctionZone::Exile {
                let m = self.me();
                return format!(
                    "whenever the last time counter is removed from {m} while it's exiled"
                );
            }
        }
        // "Whenever you tap an untapped creature an opponent controls"
        // (`trigger_grammar_causes.rs`).
        let you_tapped = |c: &TriggerCond| match c {
            TriggerCond::Where { trigger, cond }
                if matches!(
                    cond,
                    Condition::PlayerMatches(PlayerRef::TriggerPlayer, PlayerFilter::You)
                ) =>
            {
                match trigger.as_ref() {
                    TriggerCond::BecomesTapped(f) => Some(f.clone()),
                    _ => None,
                }
            }
            _ => None,
        };
        if let Some(f) = you_tapped(t) {
            let n = self.noun(&f, Num::One);
            return format!("whenever you tap an untapped {n}");
        }
        // "Whenever a basic land is tapped for mana of the chosen color" (Gauntlet of Power).
        if let TriggerCond::Where {
            trigger,
            cond: Condition::Custom(c),
        } = t
        {
            if let (
                TriggerCond::TappedForMana {
                    who: PlayerRel::Any,
                    filter,
                },
                crate::kw::mana_produced_chosen_color::PRODUCED_CHOSEN_COLOR,
            ) = (trigger.as_ref(), c.as_str())
            {
                let n = self.noun_det(filter, Det::A);
                return format!("whenever {n} is tapped for mana of the chosen color");
            }
        }
        if let TriggerCond::Batched { trigger, .. } = t {
            if let Some(f) = you_tapped(trigger) {
                let n = self.noun(&f, Num::Many);
                return format!("whenever you tap one or more untapped {n}");
            }
        }
        match t {
            // "At the beginning of the upkeep of enchanted creature's controller", "At the
            // beginning of enchanted player's upkeep": each upkeep whose active player
            // controls the object (or is the player) this is attached to.
            TriggerCond::Where { trigger, cond }
                if matches!(
                    cond,
                    Condition::PlayerMatches(PlayerRef::ControllerOf(s), PlayerFilter::Active)
                        if matches!(s.as_ref(), Sel::AttachedTo)
                ) && matches!(
                    trigger.as_ref(),
                    TriggerCond::BeginningOf {
                        whose: PlayerRel::Any,
                        ..
                    }
                ) && self.info.enchant.is_some() =>
            {
                let TriggerCond::BeginningOf { step, .. } = trigger.as_ref() else {
                    return String::new();
                };
                let step = self.step_name(*step);
                let e = self.info.enchant.clone().unwrap_or_default();
                if e == "player" {
                    format!("at the beginning of enchanted player's {step}")
                } else {
                    let n = self.attached_noun();
                    format!("at the beginning of the {step} of {n}'s controller")
                }
            }
            TriggerCond::Where { trigger, .. } | TriggerCond::FirstTimeEachTurn(trigger)
                if matches!(trigger.as_ref(), TriggerCond::BeginningOf { .. }) =>
            {
                let e = self.trigger_event(t, Det::A);
                format!("at {}", e.text())
            }
            TriggerCond::BeginningOf { .. } => {
                let e = self.trigger_event(t, Det::A);
                format!("at {}", e.text())
            }
            // "At the beginning of each of your main phases": each main phase is the
            // precombat main phase or a postcombat main phase (CR 505.1, 505.1a).
            TriggerCond::AnyOf(v)
                if matches!(v.as_slice(), [
                    TriggerCond::BeginningOf { step: TriggerStep::PrecombatMain, whose: a },
                    TriggerCond::BeginningOf { step: TriggerStep::PostcombatMain, whose: b },
                ] if a == b && matches!(a, PlayerRel::You | PlayerRel::Any)) =>
            {
                match v.first() {
                    Some(TriggerCond::BeginningOf {
                        whose: PlayerRel::You,
                        ..
                    }) => "at the beginning of each of your main phases".into(),
                    _ => "at the beginning of each main phase".into(),
                }
            }
            // "At the beginning of your upkeep or whenever ...": the first event's word.
            TriggerCond::AnyOf(v)
                if v.first()
                    .is_some_and(|x| matches!(x, TriggerCond::BeginningOf { .. })) =>
            {
                let e = self.trigger_event(t, Det::A);
                format!("at {}", e.text())
            }
            TriggerCond::ThisTurn(inner) => {
                let s = self.trigger_text(inner);
                format!("{s} this turn")
            }
            TriggerCond::UntilYourNextTurn(inner) => {
                let s = self.trigger_text(inner);
                format!("until your next turn, {}", lower_first(&s))
            }
            TriggerCond::ThisCombat(inner) => {
                let s = self.trigger_text(inner);
                format!("{s} this combat")
            }
            // "at the beginning of each of your upkeeps for the rest of the game".
            TriggerCond::ForRestOfGame(inner) => {
                let s = self.trigger_text(inner);
                let s = s.replace(
                    "at the beginning of your upkeep",
                    "at the beginning of each of your upkeeps",
                );
                format!("{s} for the rest of the game")
            }
            // "Until the end of defending player's next turn, whenever ..." (see
            // `kw/until_end_of_players_next_turn.rs`).
            TriggerCond::ForAsLongAs(inner, Condition::Custom(n))
                if self.until_next_turn_of(n).is_some() =>
            {
                let p = self.until_next_turn_of(n).unwrap_or_default();
                let s = self.trigger_text(inner);
                format!("until the end of {p} next turn, {}", lower_first(&s))
            }
            TriggerCond::ForAsLongAs(inner, Condition::Custom(c))
                if c.starts_with(
                    crate::kw::until_end_of_players_next_turn::UNTIL_END_OF_YOUR_NEXT_TURN,
                ) =>
            {
                let s = self.trigger_text(inner);
                format!("until the end of your next turn, {}", lower_first(&s))
            }
            TriggerCond::ForAsLongAs(inner, cond) => {
                let s = self.trigger_text(inner);
                let c = self.condition(cond);
                format!("for as long as {c}, {}", lower_first(&s))
            }
            TriggerCond::Custom(name) if self.custom_trigger_is_complete(name) => {
                self.custom_trigger(name)
            }
            other => {
                let e = self.trigger_event(other, Det::A);
                format!("whenever {}", e.text())
            }
        }
    }

    /// A trigger event as (subject, verb phrase in the present tense).
    pub(crate) fn trigger_event_parts(&mut self, t: &TriggerCond) -> (String, String) {
        let e = self.trigger_event(t, Det::A);
        (e.subj, e.vp)
    }

    /// `trigger_event_parts` without side effects on target introduction or gaps.
    fn trigger_event_peek(&mut self, t: &TriggerCond) -> (String, String) {
        let saved_i = self.introduced.clone();
        let saved_g = self.gaps.len();
        let r = self.trigger_event_parts(t);
        self.introduced = saved_i;
        self.gaps.truncate(saved_g);
        r
    }

    /// Event with a determiner for its object ("a creature" / "one or more creatures").
    /// "you play a card with two or more card types": casting a spell and playing a
    /// land of the same kind (CR glossary, "Play": to play a card is either).
    fn play_a_card(&mut self, a: &TriggerCond, b: &TriggerCond, det: Det) -> Option<Ev> {
        let (cast, wa, fa, wb, fb) = match (a, b) {
            (
                TriggerCond::CastSpell {
                    who: wa,
                    filter: fa,
                },
                TriggerCond::LandPlayed {
                    who: wb,
                    filter: fb,
                },
            ) => (a, wa, fa, wb, fb),
            (
                TriggerCond::LandPlayed {
                    who: wb,
                    filter: fb,
                },
                TriggerCond::CastSpell {
                    who: wa,
                    filter: fa,
                },
            ) => (b, wa, fa, wb, fb),
            _ => return None,
        };
        // The same quality of the card either way: a spell is a card cast, a land
        // played is a land card (the kinds the events imply aren't qualities).
        let quality = |f: &Filter, implied: &dyn Fn(&Filter) -> bool| -> Filter {
            match f {
                Filter::And(v) => Filter::and(v.iter().filter(|x| !implied(x)).cloned().collect()),
                other if implied(other) => Filter::Any,
                other => other.clone(),
            }
        };
        let qa = quality(fa, &|x| matches!(x, Filter::Card | Filter::Spell));
        let qb = quality(fb, &|x| {
            matches!(x, Filter::Card | Filter::Type(CardType::Land))
        });
        // (Only for a quality implemented in code that cards say of the card played.)
        let same = format!("{qa:?}").contains("Custom(") && format!("{qa:?}") == format!("{qb:?}");
        let card = Filter::and(vec![Filter::Card, fb.clone()]);
        let old_same = format!("{fa:?}") == format!("{card:?}");
        if wa != wb || !(same || old_same) {
            return None;
        }
        let subj = self.trigger_event(cast, det.clone()).subj;
        let n = if old_same {
            self.noun_det(&card, det)
        } else {
            self.noun_det(&Filter::and(vec![Filter::Card, qa]), det)
        };
        Some(Ev::new(subj, format!("play {n}")))
    }

    fn trigger_event(&mut self, t: &TriggerCond, det: Det) -> Ev {
        let obj = |r: &mut Self, f: &Filter| -> String {
            let s = r.noun_det(f, det.clone());
            // "Whenever an equipped creature you control other than ~ attacks".
            match s.strip_prefix("another ") {
                Some(rest) if !rest.contains('{') && matches!(det, Det::A) => {
                    format!("{{alt:{s}|{} other than ~}}", with_article(rest))
                }
                _ => s,
            }
        };
        if let Some((s, vp)) = self.qualified_trigger_event(t, &det) {
            return Ev::new(s, vp);
        }
        if let Some((s, vp)) = self.trigger_event_nodes(t, &det) {
            return Ev::new(s, vp);
        }
        match t {
            // "When ~ enters untapped".
            TriggerCond::EntersBattlefield(Filter::And(v))
                if v.len() == 2
                    && matches!(v[0], Filter::Source)
                    && matches!(v[1], Filter::Untapped | Filter::Tapped) =>
            {
                let how = if matches!(v[1], Filter::Untapped) {
                    "untapped"
                } else {
                    "tapped"
                };
                Ev::new(self.me(), format!("enters {how}"))
            }
            TriggerCond::EntersBattlefield(f) => Ev::new(obj(self, f), "enters"),
            TriggerCond::LeavesBattlefield(f) => Ev::new(obj(self, f), "leaves the battlefield"),
            // "Whenever a creature is put into an opponent's graveyard from the
            // battlefield": a permanent goes to its owner's graveyard (CR 400.3), so it's one
            // that player owns dying.
            TriggerCond::Dies(Filter::And(v))
                if v.iter().any(|x| {
                    matches!(x, Filter::OwnedBy(PlayerRel::Opponent | PlayerRel::You))
                }) =>
            {
                let o = obj(self, &Filter::And(v.clone()));
                let whose = if v
                    .iter()
                    .any(|x| matches!(x, Filter::OwnedBy(PlayerRel::You)))
                {
                    "your"
                } else {
                    "an opponent's"
                };
                let rest: Vec<Filter> = v
                    .iter()
                    .filter(|x| !matches!(x, Filter::OwnedBy(_)))
                    .cloned()
                    .collect();
                let permanent = matches!(rest.as_slice(), [Filter::Permanent]);
                let n = obj(self, &Filter::and(rest));
                // "Whenever a permanent is put into an opponent's graveyard": a permanent
                // is on the battlefield (CR 110.1), so it's put there from the battlefield.
                let bare = if permanent {
                    format!("|{n} is put into {whose} graveyard")
                } else {
                    String::new()
                };
                Ev::new(
                    "",
                    format!(
                        "{{alt:{o} dies|{n} is put into {whose} graveyard from the battlefield{bare}}}"
                    ),
                )
            }
            // "When enchanted artifact is put into a graveyard", "whenever a permanent you
            // control is put into a graveyard": what's enchanted or controlled is on the
            // battlefield, so that's dying (CR 700.4).
            TriggerCond::Dies(f) if on_battlefield_noun(f) && matches!(det, Det::A) => {
                Ev::new(obj(self, f), "{alt:dies|is put into a graveyard}")
            }
            TriggerCond::Dies(f) => Ev::new(obj(self, f), "dies"),
            // "Whenever a spell or ability an opponent controls destroys a land you
            // control" (CR 701.8).
            TriggerCond::DestroyedBy { filter, by } => {
                let s = self.spell_or_ability_of(*by);
                let o = obj(self, filter);
                Ev::new(s, format!("destroys {o}"))
            }
            // "Whenever a spell you control is countered by a spell or ability an opponent
            // controls" (CR 701.6).
            TriggerCond::CounteredBy { filter, by } => {
                let s = self.spell_or_ability_of(*by);
                let o = obj(self, filter);
                // "Whenever a spell or ability you control counters a spell": the same
                // event said from the other side.
                Ev::new("", format!("{{alt:{o} is countered by {s}|{s} counters {o}}}"))
            }
            // "Whenever you get one or more {E}" (energy counters, CR 107.14), from anyone.
            TriggerCond::CountersPutBy {
                who: PlayerRel::Any,
                on_objects: None,
                on_players: Some(PlayerFilter::You),
                kind: Some(k),
                each: false,
            } if k == "energy" => Ev::new("you", "get one or more {E}"),
            // "Whenever you put one or more +1/+1 counters on a creature you control".
            TriggerCond::CountersPutBy {
                who,
                on_objects,
                on_players,
                kind,
                each,
            } => {
                let w = self.rel_subject(*who);
                let c = match kind {
                    Some(k) => counter_name(k),
                    None => "counter".into(),
                };
                let counters = if *each {
                    with_article(&c)
                } else {
                    format!("one or more {}", plural(&c))
                };
                let on = match (on_objects, on_players) {
                    (Some(f), None) => self.noun_det(f, Det::A),
                    (None, Some(pf)) => {
                        let p = self.player_filter_noun(pf, Num::One);
                        if p.contains("player") || p.contains("opponent") {
                            with_article(&p)
                        } else {
                            p
                        }
                    }
                    (Some(f), Some(pf)) => {
                        let o = self.noun_det(f, Det::A);
                        let p = self.player_filter_noun(pf, Num::One);
                        format!("{o} or {p}")
                    }
                    (None, None) => self.gap("counters put on nothing"),
                };
                let verb = if w == "you" { "put" } else { "puts" };
                Ev::new(w, format!("{verb} {counters} on {on}"))
            }
            TriggerCond::ZoneChange { filter, from, to } => {
                // "one or more cards leave your graveyard": the owner is in the zone.
                let whose = |z: &Option<ZoneKind>| {
                    matches!(
                        z,
                        Some(ZoneKind::Graveyard | ZoneKind::Hand | ZoneKind::Library)
                    )
                };
                let shown = match filter {
                    Filter::And(v) if whose(from) || whose(to) => {
                        Filter::and(
                            v.iter()
                                .filter(|x| !matches!(x, Filter::OwnedBy(_)))
                                .cloned()
                                .collect(),
                        )
                    }
                    other => other.clone(),
                };
                let o = obj(self, &shown);
                let vp = match (from, to) {
                    (Some(ZoneKind::Battlefield), Some(ZoneKind::Graveyard)) => "dies".to_string(),
                    (_, Some(ZoneKind::Exile)) => {
                        let f = from
                            .map(|z| format!(" from {}", self.zone_from(z, filter)))
                            .unwrap_or_default();
                        format!("is put into exile{f}")
                    }
                    // "enters from your graveyard".
                    (Some(fz), Some(ZoneKind::Battlefield)) => {
                        // "When ~ enters from a graveyard": it comes from its owner's
                        // graveyard (CR 400.3), and whoever controls it as it enters
                        // controls the ability; "from your graveyard" says the card is
                        // yours (`Filter::OwnedBy`).
                        let fz_s = if matches!(filter, Filter::Source)
                            && matches!(
                                fz,
                                ZoneKind::Graveyard | ZoneKind::Hand | ZoneKind::Library
                            ) {
                            with_article(zone_word(*fz))
                        } else {
                            self.zone_from(*fz, filter)
                        };
                        format!("enters from {fz_s}")
                    }
                    (Some(fz), Some(tz)) => {
                        let tz_s = self.zone_into(*tz, filter);
                        let fz_s = self.zone_from(*fz, filter);
                        // "into an opponent's graveyard from their library": both zones
                        // are the owner's (CR 400.3), the same player's.
                        let opponents = matches!(filter, Filter::And(v)
                            if v.iter().any(|x| matches!(x, Filter::OwnedBy(PlayerRel::Opponent))));
                        let owned = |z: &ZoneKind| {
                            matches!(z, ZoneKind::Library | ZoneKind::Graveyard | ZoneKind::Hand)
                        };
                        if opponents && owned(fz) && owned(tz) {
                            let z = zone_word(*fz);
                            return Ev::new(
                                o,
                                format!("is put into {tz_s} {{alt:from {fz_s}|from their {z}}}"),
                            );
                        }
                        format!("is put into {tz_s} from {fz_s}")
                    }
                    // "Whenever ~ is put into a graveyard from anywhere": its owner's (CR
                    // 400.3).
                    (None, Some(ZoneKind::Graveyard)) if matches!(filter, Filter::Source) => {
                        let tz_s = self.zone_into(ZoneKind::Graveyard, filter);
                        format!("is put into {{alt:{tz_s}|a graveyard}} from anywhere")
                    }
                    (None, Some(tz)) => {
                        let tz_s = self.zone_into(*tz, filter);
                        format!("is put into {tz_s} from anywhere")
                    }
                    (Some(fz), None) => {
                        let fz_s = self.zone_from(*fz, filter);
                        format!("leaves {fz_s}")
                    }
                    (None, None) => "changes zones".into(),
                };
                Ev::new(o, vp)
            }
            TriggerCond::CastSpell { who, filter } => {
                let w = self.rel_subject(*who);
                // "When you cast it this turn": the card the permission just given is for.
                let it = crate::permissions::CAST_FROM_PERMITTED_CARD;
                if matches!(filter, Filter::Custom(n) if n == it) {
                    return Ev::new(w, "cast it".to_string());
                }
                let s = self.spell_noun(filter, det.clone());
                Ev::new(w, format!("cast {s}"))
            }
            TriggerCond::NthSpellCast { who, n } => {
                let w = self.rel_subject(*who);
                let p = if w == "you" { "your" } else { "their" };
                // "your third spell each turn" / "in a turn": the same count of this
                // turn's spells (the first spell's wording is reworded below).
                let turn = if *n >= 2 {
                    "{alt:each turn|in a turn}"
                } else {
                    "each turn"
                };
                Ev::new(w, format!("cast {p} {} spell {turn}", ordinal_word(*n)))
            }
            TriggerCond::AbilityActivated {
                who,
                source,
                include_mana,
            } => {
                let w = self.rel_subject(*who);
                let s = self.noun_det(source, Det::A);
                let kind = if *include_mana {
                    "an ability"
                } else {
                    "an ability that isn't a mana ability"
                };
                let vp = if matches!(source, Filter::Source) {
                    format!("activate {kind} of ~")
                } else if *include_mana && matches!(source, Filter::Any) {
                    // "Whenever an opponent activates an ability": of any object, in any
                    // zone.
                    "activate an ability".to_string()
                } else if !*include_mana && matches!(source, Filter::Any) {
                    // "Whenever you activate an ability that isn't a mana ability" (of any
                    // object; mana abilities have no targets, CR 605.1a, so one with a
                    // target is never one).
                    format!(
                        "{{alt:activate {kind}|activate {kind} of {s}|activate an ability of {s} that isn't a mana ability|activate an ability of {s}, if it isn't a mana ability}}"
                    )
                } else if !*include_mana {
                    // "an ability of an artifact or creature that isn't a mana ability".
                    format!(
                        "{{alt:activate {kind} of {s}|activate an ability of {s} that isn't a mana ability|activate an ability of {s}, if it isn't a mana ability}}"
                    )
                } else {
                    format!("activate {kind} of {s}")
                };
                // "Whenever an ability of equipped creature is activated, if it isn't a
                // mana ability, ...": by any player (CR 602.2).
                if matches!(who, PlayerRel::Any)
                    && !*include_mana
                    && !matches!(source, Filter::Source)
                {
                    return Ev::new(
                        "",
                        format!(
                            "{{alt:{w} {vp}|an ability of {s} is activated, if it isn't a mana ability}}"
                        ),
                    );
                }
                Ev::new(w, vp)
            }
            TriggerCond::Attacks(f) => Ev::new(obj(self, f), "attacks"),
            TriggerCond::PlayerAttacks(r) => Ev::new(self.rel_subject(*r), "attack"),
            TriggerCond::AttacksUnblocked(f) => Ev::new(obj(self, f), "attacks and isn't blocked"),
            TriggerCond::Blocks(f) => Ev::new(obj(self, f), "blocks"),
            TriggerCond::BecomesBlocked(f) => Ev::new(obj(self, f), "becomes blocked"),
            TriggerCond::BlocksOrBecomesBlocked(f) => {
                Ev::new(obj(self, f), "blocks or becomes blocked")
            }
            TriggerCond::AttacksAlone(f) => Ev::new(obj(self, f), "attacks alone"),
            TriggerCond::AttacksPlayerAlone(f) => Ev::new(obj(self, f), "attacks a player alone"),
            // "Whenever ~ and another creature attack different players".
            TriggerCond::AttackDifferentPlayers { what, other } => {
                let w = obj(self, what);
                let o = self.noun(other, Num::One);
                Ev::new(format!("{w} and another {o}"), "attack different players")
            }
            // "Whenever a player puts a nontoken permanent onto the battlefield".
            TriggerCond::PutOntoBattlefield { who, what } => {
                let w = self.rel_subject(*who);
                let n = self.noun_det(what, Det::A);
                let verb = if matches!(who, PlayerRel::You) { "put" } else { "puts" };
                Ev::new(w, format!("{verb} {n} onto the battlefield"))
            }
            TriggerCond::AttacksRecipient {
                attacker,
                recipient,
            } => {
                let r = self.recipient(recipient);
                Ev::new(obj(self, attacker), format!("attacks {r}"))
            }
            // "Whenever one or more of your opponents are attacked": once for the declaration.
            TriggerCond::IsAttacked(DamageRecipient::Player(PlayerRel::Opponent))
                if self.batch_once =>
            {
                Ev::new("one or more of your opponents", "are attacked")
            }
            TriggerCond::IsAttacked(rec) => {
                let r = self.recipient(rec);
                Ev::new(r, "is attacked")
            }
            TriggerCond::PlayerAttacksWith { who, filter, min } => {
                let w = self.rel_subject(*who);
                let n = match min {
                    0 | 1 => self.noun_det(filter, Det::OneOrMore),
                    m => {
                        let n = self.noun(filter, Num::Many);
                        format!("{} or more {n}", number_word(*m as i32))
                    }
                };
                Ev::new(w, format!("attack with {n}"))
            }
            TriggerCond::PlayerAttacksPlayer { attacker, defender } => {
                let a = self.rel_subject(*attacker);
                // Once for the whole attack: "attacks one or more of your opponents".
                let d = if self.batch_once && matches!(defender, PlayerRel::Opponent) {
                    "one or more of your opponents".to_string()
                } else {
                    self.rel_object(*defender)
                };
                Ev::new(a, format!("attack {d}"))
            }
            TriggerCond::PlayerAttacksRecipient {
                attacker,
                recipient,
            } => {
                let a = self.rel_subject(*attacker);
                // Once for each attacking player, whatever they attack ("you and/or one or
                // more planeswalkers you control"), or for each player and planeswalker.
                let once = self.batch_once;
                let r = match recipient {
                    DamageRecipient::PlayerOrPlaneswalker(PlayerRel::You) if once => {
                        "you {alt:and/or one or more|and/or} planeswalkers you control".into()
                    }
                    r => self.recipient(r),
                };
                let with = if once {
                    ""
                } else {
                    " {opt:with one or more creatures}"
                };
                Ev::new(a, format!("attack {r}{with}"))
            }
            // Only creatures attack and block (CR 506.1): a filter with no type is a
            // creature.
            TriggerCond::BlocksCreature { blocker, attacker } => {
                let saved = self.default_head;
                self.default_head = Some("creature");
                let a = self.noun_det(attacker, Det::A);
                self.default_head = saved;
                Ev::new(obj(self, blocker), format!("blocks {a}"))
            }
            TriggerCond::BlockedByCreature { attacker, blocker } => {
                let saved = self.default_head;
                self.default_head = Some("creature");
                let b = self.noun_det(blocker, Det::A);
                self.default_head = saved;
                Ev::new(obj(self, attacker), format!("becomes blocked by {b}"))
            }
            TriggerCond::BlockedByN {
                attacker,
                blocker,
                n,
            } => {
                let o = obj(self, attacker);
                let saved = self.default_head;
                self.default_head = Some("creature");
                let b = self.noun_det(blocker, Det::Plural);
                self.default_head = saved;
                Ev::new(
                    o,
                    format!("becomes blocked by {} or more {b}", number_word(*n as i32)),
                )
            }
            TriggerCond::BlocksN {
                blocker,
                attacker,
                n,
            } => {
                let o = obj(self, blocker);
                let saved = self.default_head;
                self.default_head = Some("creature");
                let a = self.noun_det(attacker, Det::Plural);
                self.default_head = saved;
                Ev::new(o, format!("blocks {} or more {a}", number_word(*n as i32)))
            }
            TriggerCond::DealsDamage {
                source,
                to,
                combat_only,
            } => {
                let c = if *combat_only {
                    "combat damage"
                } else {
                    "damage"
                };
                let saved = self.default_head;
                self.default_head = Some("source");
                let src = obj(self, source);
                self.default_head = saved;
                let to_s = match to {
                    DamageRecipient::Any => String::new(),
                    other => format!(" to {}", self.recipient(other)),
                };
                Ev::new(src, format!("deals {c}{to_s}"))
            }
            TriggerCond::IsDealtDamage {
                filter,
                combat_only,
            } => {
                let c = if *combat_only {
                    "combat damage"
                } else {
                    "damage"
                };
                Ev::new(obj(self, filter), format!("is dealt {c}"))
            }
            TriggerCond::DealtExcessDamage {
                filter,
                noncombat_only,
            } => {
                let c = if *noncombat_only {
                    "excess noncombat damage"
                } else {
                    "excess damage"
                };
                Ev::new(obj(self, filter), format!("is dealt {c}"))
            }
            TriggerCond::PlayerDealtDamage { who, combat_only } => {
                let c = if *combat_only {
                    "combat damage"
                } else {
                    "damage"
                };
                let w = self.rel_subject(*who);
                if w == "you" {
                    // "Whenever you're dealt damage".
                    return Ev::new("", format!("you're dealt {c}"));
                }
                // "Whenever one or more opponents are dealt noncombat damage" (once for
                // the players dealt damage at once).
                if self.batch_once && matches!(det, Det::OneOrMore) && w == "an opponent" {
                    return Ev::new("one or more opponents", format!("are dealt {c}"));
                }
                Ev::new(w, format!("is dealt {c}"))
            }
            TriggerCond::BeginningOf { step, whose } => {
                let s = self.step_name(*step);
                let text = match (step, whose) {
                    (TriggerStep::BeginningOfCombat, PlayerRel::You) => {
                        "the beginning of combat on your turn".to_string()
                    }
                    (TriggerStep::BeginningOfCombat, PlayerRel::Any) => {
                        "{alt:the beginning of each combat|the beginning of combat on each player's turn}".into()
                    }
                    (TriggerStep::BeginningOfCombat, PlayerRel::Opponent) => {
                        "the beginning of combat on each opponent's turn".into()
                    }
                    (TriggerStep::BeginningOfCombat, r) => {
                        let p = self.rel_possessive(*r, Num::One);
                        format!("the beginning of combat on {p} turn")
                    }
                    (TriggerStep::EndOfCombat, PlayerRel::Any) => "end of combat".into(),
                    // "At end of combat on your turn": as the end of combat step begins
                    // (CR 511.2).
                    (TriggerStep::EndOfCombat, PlayerRel::You) => {
                        "{alt:{opt:the} end of combat on your turn|the beginning of your end of combat step}"
                            .into()
                    }
                    (_, PlayerRel::You) => format!("the beginning of your {s}"),
                    // "At the beginning of each player's first main phase".
                    (_, PlayerRel::Any) if s.contains("main phase") => {
                        format!("the beginning of each player's {s}")
                    }
                    (_, PlayerRel::Any) => format!("the beginning of each {s}"),
                    (_, PlayerRel::Opponent) => format!("the beginning of each opponent's {s}"),
                    (_, r) => {
                        let p = self.rel_possessive(*r, Num::One);
                        format!("the beginning of {p} {s}")
                    }
                };
                Ev::new("", text)
            }
            TriggerCond::Draws { who } => Ev::new(self.rel_subject(*who), "draw a card"),
            TriggerCond::Discards { who, filter } => {
                let many = matches!(det, Det::OneOrMore);
                let n = if matches!(filter, Filter::Any | Filter::Card) {
                    if many {
                        "one or more cards".to_string()
                    } else {
                        "a card".to_string()
                    }
                } else {
                    let n = self.noun(
                        &filter.clone().in_zone(ZoneKind::Hand),
                        if many { Num::Many } else { Num::One },
                    );
                    let n = n
                        .trim_end_matches(" in a hand")
                        .trim_end_matches(" in hands");
                    if many {
                        format!("one or more {n}")
                    } else {
                        with_article(n)
                    }
                };
                // "Whenever one or more players discard one or more cards" (once for all).
                let w = self.batch_players(*who);
                Ev::new(w, format!("discard {n}"))
            }
            // "Whenever one or more opponents lose life" (once for all).
            TriggerCond::GainsLife { who } => {
                let w = self.batch_players(*who);
                Ev::new(w, "gain life")
            }
            TriggerCond::LosesLife { who } => {
                let w = self.batch_players(*who);
                Ev::new(w, "lose life")
            }
            TriggerCond::CountersPut { filter, kind, each } => {
                let k = match kind {
                    Some(k) => counter_name(k),
                    None => "counter".into(),
                };
                // "... are put on one or more Humans you control" (once for all).
                let o = if self.batch_once && !matches!(filter, Filter::Source) {
                    self.noun_det(filter, Det::OneOrMore)
                } else {
                    self.noun_det(filter, Det::A)
                };
                // "Whenever a +1/+1 counter is put on ~" triggers for each counter.
                if *each {
                    Ev::new(with_article(&k), format!("is put on {o}"))
                } else {
                    Ev::new(
                        format!("one or more {}", plural(&k)),
                        format!("are put on {o}"),
                    )
                }
            }
            TriggerCond::CountersRemoved { filter, kind, .. } => {
                let k = match kind {
                    Some(k) => counter_name(k),
                    None => "counter".into(),
                };
                let o = self.noun_det(filter, Det::A);
                Ev::new(with_article(&k), format!("is removed from {o}"))
            }
            TriggerCond::CounterThreshold { filter, kind, n } => {
                let o = self.noun_det(filter, Det::A);
                Ev::new(
                    format!("the {} {}", ordinal_word(*n), counter_name(kind)),
                    format!("is put on {o}"),
                )
            }
            TriggerCond::BecomesTapped(f) => Ev::new(obj(self, f), "becomes tapped"),
            TriggerCond::BecomesUntapped(f) => Ev::new(obj(self, f), "becomes untapped"),
            TriggerCond::TappedForManaOfType { filter, mana } => {
                let m = mana_symbol(*mana);
                // "Whenever you tap a permanent for {C}": only its controller can (CR
                // 602.2, as for `TappedForMana`).
                if let Some(n) = self.yours_tapped(filter) {
                    let a = obj(self, filter);
                    return Ev::new(
                        "",
                        format!("{{alt:{a} is tapped for {m}|you tap {n} for {m}}}"),
                    );
                }
                Ev::new(obj(self, filter), format!("is tapped for {m}"))
            }
            TriggerCond::BecomesTarget { filter, by } => {
                let by_s = match by {
                    PlayerRel::Any => String::new(),
                    PlayerRel::Opponent => " an opponent controls".into(),
                    PlayerRel::You => " you control".into(),
                    r => format!(" {}", self.controls_phrase(*r, Num::One)),
                };
                Ev::new(
                    obj(self, filter),
                    format!("becomes the target of a spell or ability{by_s}"),
                )
            }
            TriggerCond::Sacrificed(f) => Ev::new(obj(self, f), "is sacrificed"),
            TriggerCond::TokenCreated(f) => {
                // The player who creates a token owns it (CR 111.2): "you create" is "you
                // own".
                let f = match f {
                    Filter::And(v) => Filter::and(
                        v.iter()
                            .filter(|x| !matches!(x, Filter::OwnedBy(PlayerRel::You)))
                            .cloned()
                            .collect(),
                    ),
                    other => other.clone(),
                };
                // "Whenever you create one or more tokens" (once for all created at once).
                let d = if self.batch_once { Det::OneOrMore } else { Det::A };
                let o = self.noun_det(&f, d);
                Ev::new("you", format!("create {o}"))
            }
            TriggerCond::LandPlayed { who, filter } => {
                let w = self.rel_subject(*who);
                // A land is played (CR 305.1): the filter only narrows which land.
                let saved = self.default_head;
                self.default_head = Some("land");
                let n = if matches!(filter, Filter::Any) {
                    "a land".to_string()
                } else {
                    self.noun_det(filter, Det::A)
                };
                self.default_head = saved;
                Ev::new(w, format!("play {n}"))
            }
            TriggerCond::Cycled { who, filter } => {
                let w = self.rel_subject(*who);
                let n = if matches!(filter, Filter::Source) {
                    self.me()
                } else if matches!(filter, Filter::Any) {
                    "a card".into()
                } else if matches!(filter, Filter::Other) {
                    "another card".into()
                } else {
                    self.noun_det(filter, Det::A)
                };
                Ev::new(w, format!("cycle {n}"))
            }
            TriggerCond::Searched(r) => {
                let w = self.rel_subject(*r);
                let p = if w == "you" { "your" } else { "their" };
                Ev::new(w, format!("search {p} library"))
            }
            TriggerCond::TurnedFaceUp(f) => Ev::new(obj(self, f), "is turned face up"),
            // "When ~ transforms into [this face]": an ability of a face triggers only
            // when the permanent has that face up after it transforms (it has the ability
            // only then; CR 701.27f), so cards say either.
            TriggerCond::Transforms(Filter::Source) => {
                Ev::new(obj(self, &Filter::Source), "transforms {opt:into ~}")
            }
            TriggerCond::Transforms(f) => Ev::new(obj(self, f), "transforms"),
            TriggerCond::YouSacrifice(f) => {
                let n = self.noun_det(f, det.clone());
                Ev::new("you", format!("sacrifice {n}"))
            }
            TriggerCond::State(c) => {
                let c = self.condition(c);
                Ev::new("", c)
            }
            // "Whenever a creature has four or more fuse counters on it" (CR 603.8).
            TriggerCond::StateOf(f) => {
                let (s, vp) = self.state_of_event(f);
                Ev::new(s, vp)
            }
            TriggerCond::ControlChanged(f) => {
                let n = self.noun_det(f, Det::A);
                Ev::new("you", format!("gain control of {n}"))
            }
            TriggerCond::PlayerLoses => Ev::new("a player", "loses the game"),
            TriggerCond::RollDie(r) => Ev::new(self.rel_subject(*r), "roll a die"),
            TriggerCond::FlipCoin(r) => Ev::new(self.rel_subject(*r), "flip a coin"),
            TriggerCond::Mills(r) => Ev::new(self.rel_subject(*r), "mill one or more cards"),
            TriggerCond::CommitCrime(r) => Ev::new(self.rel_subject(*r), "commit a crime"),
            TriggerCond::DayNightChanges => Ev::new("", "day becomes night or night becomes day"),
            TriggerCond::Expend { who, n } => {
                Ev::new(self.rel_subject(*who), format!("expend {n}"))
            }
            TriggerCond::PhasesOut(f) => Ev::new(obj(self, f), "phases out"),
            TriggerCond::BecomesUnattached(f) => {
                Ev::new(obj(self, f), "becomes unattached from a permanent")
            }
            TriggerCond::LoseControl(f) => {
                let n = self.noun_det(f, Det::A);
                Ev::new("you", format!("lose control of {n}"))
            }
            TriggerCond::SpellCountered(f) => {
                let n = self.spell_noun(f, det.clone());
                Ev::new(n, "is countered")
            }
            TriggerCond::AbilityResolved {
                source,
                final_chapter,
            } => {
                if *final_chapter {
                    let n = self.noun_det(source, Det::A);
                    Ev::new(format!("the final chapter ability of {n}"), "resolves")
                } else {
                    let n = self.noun_det(source, Det::A);
                    Ev::new(format!("an ability of {n}"), "resolves")
                }
            }
            TriggerCond::AbilityTriggered { cause, source } => {
                let c = self.trigger_event(cause, Det::A);
                let s = self.noun_det(source, Det::A);
                Ev::new(
                    format!("{} causes a triggered ability of {s}", c.text()),
                    "to trigger",
                )
            }
            // "Whenever another creature you control leaves the battlefield without dying":
            // to any zone but a graveyard (CR 700.4).
            TriggerCond::AnyOf(v)
                if v.len() == 4
                    && v.iter().all(|x| {
                        matches!(
                            x,
                            TriggerCond::ZoneChange {
                                from: Some(ZoneKind::Battlefield),
                                to: Some(_),
                                ..
                            }
                        )
                    })
                    && {
                        let mut zones: Vec<String> = v
                            .iter()
                            .filter_map(|x| match x {
                                TriggerCond::ZoneChange { to: Some(z), .. } => {
                                    Some(format!("{z:?}"))
                                }
                                _ => None,
                            })
                            .collect();
                        zones.sort();
                        zones == ["Command", "Exile", "Hand", "Library"]
                    }
                    && v.windows(2).all(|w| match (&w[0], &w[1]) {
                        (
                            TriggerCond::ZoneChange { filter: a, .. },
                            TriggerCond::ZoneChange { filter: b, .. },
                        ) => format!("{a:?}") == format!("{b:?}"),
                        _ => false,
                    }) =>
            {
                let TriggerCond::ZoneChange { filter, .. } = &v[0] else {
                    return Ev::new("", self.gap("leaves without dying"));
                };
                let o = self.noun_det(filter, det.clone());
                Ev::new(o, "leaves the battlefield without dying")
            }
            // "When enchanted permanent dies or is put into exile", "... dies or is put
            // into the command zone": both from the battlefield.
            TriggerCond::AnyOf(v)
                if matches!(v.as_slice(), [TriggerCond::Dies(a), TriggerCond::ZoneChange {
                    filter: b,
                    from: Some(ZoneKind::Battlefield),
                    to: Some(ZoneKind::Exile | ZoneKind::Command),
                }] if format!("{a:?}") == format!("{b:?}")) =>
            {
                let (TriggerCond::Dies(f), TriggerCond::ZoneChange { to: Some(z), .. }) =
                    (&v[0], &v[1])
                else {
                    return Ev::new("", self.gap("dies or is put into"));
                };
                let e = self.trigger_event(&TriggerCond::Dies(f.clone()), det.clone());
                let into = if *z == ZoneKind::Exile {
                    "exile"
                } else {
                    "the command zone"
                };
                Ev::new(
                    e.subj,
                    format!("{} or is put into {into} {{opt:from the battlefield}}", e.vp),
                )
            }
            TriggerCond::AnyOf(v) => {
                let salient = self.self_salient;
                let evs: Vec<Ev> = v
                    .iter()
                    .map(|x| {
                        self.self_salient = salient;
                        self.trigger_event(x, det.clone())
                    })
                    .collect();
                // "When you play a card this way": casting it as a spell or playing it
                // as a land (CR glossary, "Play": to play a card is either).
                if let [a, b] = v.as_slice() {
                    self.self_salient = salient;
                    if let Some(e) = self.play_a_card(a, b, det.clone()) {
                        return e;
                    }
                }
                if evs.iter().all(|e| e.subj == evs[0].subj) && !evs[0].subj.is_empty() {
                    let vps: Vec<String> = evs.iter().map(|e| e.vp.clone()).collect();
                    // "cast or copy an instant or sorcery spell": one object for both verbs.
                    let split: Vec<Option<(&str, &str)>> =
                        vps.iter().map(|v| v.split_once(' ')).collect();
                    if split.iter().all(|x| x.is_some()) {
                        let objs: Vec<&str> =
                            split.iter().map(|x| x.unwrap_or(("", "")).1).collect();
                        if objs.iter().all(|o| *o == objs[0]) {
                            let verbs: Vec<String> = split
                                .iter()
                                .map(|x| x.unwrap_or(("", "")).0.to_string())
                                .collect();
                            return Ev::new(
                                evs[0].subj.clone(),
                                format!("{} {}", join_list(&verbs, "or"), objs[0]),
                            );
                        }
                    }
                    // "blocks or becomes blocked by a creature": the object said once.
                    if let [a, b] = vps.as_slice() {
                        if let Some((verb, obj)) = a.split_once(' ') {
                            if !verb.is_empty() && b.ends_with(&format!(" {obj}")) {
                                return Ev::new(
                                    evs[0].subj.clone(),
                                    format!("{verb} {{opt:{obj}}} or {b}"),
                                );
                            }
                        }
                    }
                    // "deals combat damage to a player or battle": the shared words said
                    // once.
                    if let [a, b] = vps.as_slice() {
                        let wa: Vec<&str> = a.split(' ').collect();
                        let wb: Vec<&str> = b.split(' ').collect();
                        let k = wa.iter().zip(&wb).take_while(|(x, y)| x == y).count();
                        if k >= 2 && k < wa.len() && k < wb.len() && !a.contains('{') {
                            let merged = format!(
                                "{} {} or {}",
                                wa[..k].join(" "),
                                wa[k..].join(" "),
                                wb[k..].join(" ")
                            );
                            return Ev::new(
                                evs[0].subj.clone(),
                                format!("{{alt:{} or {b}|{merged}}}", a),
                            );
                        }
                    }
                    Ev::new(evs[0].subj.clone(), join_list(&vps, "or"))
                } else {
                    // "Whenever A and whenever B" (each condition keeps its trigger word):
                    // separate clauses, so ~ named in one is "it" in the next ("When ~
                    // enters and when you sacrifice it").
                    self.self_salient = salient;
                    // Each event and whether it's a beginning of a step; casting a spell
                    // and playing a land of the same kind is playing a card (CR
                    // glossary, "Play").
                    let mut items: Vec<(Ev, bool)> = Vec::new();
                    let mut k = 0;
                    while k < v.len() {
                        if let Some(e) = v
                            .get(k + 1)
                            .and_then(|b| self.play_a_card(&v[k], b, det.clone()))
                        {
                            items.push((e, false));
                            k += 2;
                            continue;
                        }
                        let e = self.trigger_event(&v[k], det.clone());
                        items.push((e, matches!(v[k], TriggerCond::BeginningOf { .. })));
                        k += 1;
                    }
                    // Or one trigger word for all: "Whenever you cast a blue spell or an
                    // Island you control enters" (CR 603.2: either event triggers it).
                    let n = items.len();
                    let mut s = String::new();
                    for (i, (e, begins)) in items.iter().enumerate() {
                        let t = e.text();
                        let begins = *begins;
                        if i > 0 {
                            let word = if begins { "at" } else { "whenever" };
                            // "At the beginning of your upkeep or whenever you cast a
                            // black spell".
                            let or = if i + 1 == n { "or" } else { "" };
                            s.push_str(&format!(" {{alt:{or}|and {word}|or {word}}} "));
                        }
                        s.push_str(&t);
                    }
                    Ev::new("", s)
                }
            }
            // "Reveal the first card you draw each turn. Whenever you reveal a creature
            // card this way, ...": the first card you draw (each turn, or on each of your
            // turns), revealed by the static ability next to it
            // (`kw/reveal_first_draw.rs`), if it's that kind of card.
            TriggerCond::Where { trigger, cond }
                if matches!(trigger.as_ref(), TriggerCond::Custom(n)
                    if n == crate::kw::reveal_first_draw::REVEALED_FIRST_DRAW)
                    && super::more_terms::first_draw_revealed(cond).is_some() =>
            {
                let f = super::more_terms::first_draw_revealed(cond)
                    .cloned()
                    .unwrap_or(Filter::Any);
                let n = self.noun_det(&f, Det::A);
                Ev::new("you", format!("reveal {n} this way"))
            }
            // "Whenever one or more creatures attack you": attacking you, not a
            // planeswalker or battle (the attacked permanent, CR 506.3, 508.1b).
            TriggerCond::Where {
                trigger,
                cond: Condition::And(cs),
            } if matches!(trigger.as_ref(), TriggerCond::Attacks(_))
                && matches!(
                    cs.as_slice(),
                    [
                        Condition::PlayerMatches(PlayerRef::TriggerPlayer, PlayerFilter::You),
                        Condition::Not(n),
                    ] if matches!(n.as_ref(), Condition::SelNonEmpty(Sel::TriggerOtherObject))
                ) =>
            {
                let TriggerCond::Attacks(f) = trigger.as_ref() else {
                    return Ev::new("", self.gap("attacks you"));
                };
                let o = self.noun_det(f, det.clone());
                Ev::new(o, "attacks you")
            }
            // "Whenever you draw your second card each turn".
            TriggerCond::Where { trigger, cond }
                if matches!(trigger.as_ref(), TriggerCond::Draws { .. })
                    && matches!(
                        cond,
                        Condition::Compare(Value::EventAmount, Cmp::Eq, Value::Const(_))
                    ) =>
            {
                let (TriggerCond::Draws { who }, Condition::Compare(_, _, Value::Const(n))) =
                    (trigger.as_ref(), cond)
                else {
                    return Ev::new("", self.gap("draws-nth"));
                };
                let w = self.rel_subject(*who);
                let p = if w == "you" { "your" } else { "their" };
                Ev::new(
                    w,
                    format!("draw {p} {} card {{alt:each turn|in a turn}}", ordinal_word(*n as u32)),
                )
            }
            // "Whenever enchanted player is attacked".
            TriggerCond::Where {
                trigger,
                cond: Condition::PlayerMatches(PlayerRef::TriggerPlayer, f),
            } if matches!(
                trigger.as_ref(),
                TriggerCond::IsAttacked(DamageRecipient::Player(PlayerRel::Any))
            ) =>
            {
                Ev::new(self.player_filter_object(f), "is attacked")
            }
            // "Whenever ~ and at least two Zombies attack": the others attacking with it
            // (CR 508.3a).
            TriggerCond::Where {
                trigger,
                cond: Condition::Compare(Value::Count(Filter::And(g)), Cmp::Ge, Value::Const(n)),
            } if matches!(trigger.as_ref(), TriggerCond::Attacks(f) if matches!(f, Filter::Source | Filter::AttachedToSource))
                && g.iter().any(|x| matches!(x, Filter::Attacking))
                && g.iter().any(|x| matches!(x, Filter::Not(y) if matches!(y.as_ref(), Filter::Source | Filter::AttachedToSource))) =>
            {
                let TriggerCond::Attacks(f) = trigger.as_ref() else {
                    return Ev::new("", self.gap("attacks with others"));
                };
                let o = obj(self, f);
                let mut rest: Vec<Filter> = g
                    .iter()
                    .filter(|x| {
                        !matches!(x, Filter::Attacking)
                            && !matches!(x, Filter::Not(y) if matches!(y.as_ref(), Filter::Source | Filter::AttachedToSource))
                    })
                    .cloned()
                    .collect();
                // Only creatures attack: "at least two Zombies".
                if rest.len() > 1 {
                    rest.retain(|x| !matches!(x, Filter::Type(CardType::Creature)));
                }
                let num = if *n == 1 { Num::One } else { Num::Many };
                let noun = self.noun(&Filter::and(rest), num);
                Ev::new(
                    format!("{o} and at least {} {{opt:other}} {noun}", number_word(*n)),
                    "attack",
                )
            }
            // "Whenever a creature you control explores", "... connives": the object that
            // performed the keyword action (CR 701.44, 701.50).
            TriggerCond::Where {
                trigger,
                cond: Condition::SelMatches(Sel::TriggerObject, f),
            } if matches!(trigger.as_ref(), TriggerCond::PlayerAction { name, who: PlayerRel::Any }
                if matches!(name.as_str(), "explore" | "connive")) =>
            {
                let TriggerCond::PlayerAction { name, .. } = trigger.as_ref() else {
                    return Ev::new("", self.gap("an object's keyword action"));
                };
                let o = self.noun_det(f, det.clone());
                Ev::new(o, name.to_string())
            }
            // "When a player doesn't pay ~'s cumulative upkeep" (CR 702.24a; see
            // `kw/cumulative_upkeep.rs`).
            TriggerCond::Where {
                trigger,
                cond: Condition::SelMatches(Sel::TriggerObject, Filter::Source),
            } if matches!(trigger.as_ref(), TriggerCond::PlayerAction { name, .. }
                if name == crate::kw::cumulative_upkeep::CUMULATIVE_UPKEEP_NOT_PAID) =>
            {
                let TriggerCond::PlayerAction { who, .. } = trigger.as_ref() else {
                    return Ev::new("", self.gap("cumulative upkeep not paid"));
                };
                let w = self.rel_subject(*who);
                let me = self.me();
                let verb = if w == "you" { "don't" } else { "doesn't" };
                Ev::new(w, format!("{verb} pay {me}'s cumulative upkeep"))
            }
            // "Whenever you exert a creature" (CR 701.43): the exerted permanent.
            TriggerCond::Where {
                trigger,
                cond: Condition::SelMatches(Sel::TriggerObject, f),
            } if matches!(trigger.as_ref(), TriggerCond::PlayerAction { name, .. }
                if name == crate::kwa::exert::EXERTED_EVENT) =>
            {
                let TriggerCond::PlayerAction { who, .. } = trigger.as_ref() else {
                    return Ev::new("", self.gap("exerted"));
                };
                let w = self.rel_subject(*who);
                let o = self.noun_det(f, det.clone());
                Ev::new(w, format!("exert {o}"))
            }
            // "Whenever ~ becomes crewed", "When ~ becomes plotted": an event about the
            // object itself (`kw/crew.rs`, `kw/plot.rs`).
            TriggerCond::Where {
                trigger,
                cond: Condition::SelMatches(Sel::TriggerObject, Filter::Source),
            } if matches!(trigger.as_ref(), TriggerCond::PlayerAction { name, who: PlayerRel::Any }
                if name == crate::kw::crew::CREWED || name == crate::kw::plot::BECAME_PLOTTED) =>
            {
                let TriggerCond::PlayerAction { name, .. } = trigger.as_ref() else {
                    return Ev::new("", self.gap("an event about the object"));
                };
                let vp = if name == crate::kw::crew::CREWED {
                    "becomes crewed"
                } else {
                    "becomes plotted"
                };
                Ev::new(self.me(), vp)
            }
            // "Whenever you win a clash": the clash's result, 1 for a win (CR 701.30).
            TriggerCond::Where {
                trigger,
                cond: Condition::Compare(Value::EventAmount, Cmp::Eq, Value::Const(1)),
            } if matches!(trigger.as_ref(), TriggerCond::PlayerAction { name, .. } if name == "clash") => {
                let TriggerCond::PlayerAction { who, .. } = trigger.as_ref() else {
                    return Ev::new("", self.gap("clash"));
                };
                Ev::new(self.rel_subject(*who), "win a clash")
            }
            // "Whenever the first noncreature spell of a turn is cast": a spell cast while
            // it's the only such spell any player has cast this turn.
            TriggerCond::Where {
                trigger,
                cond:
                    Condition::Compare(
                        Value::SpellsCastThisTurn(PlayerRef::EachPlayer, counted),
                        Cmp::Eq,
                        Value::Const(1),
                    ),
            } if matches!(trigger.as_ref(), TriggerCond::CastSpell { who: PlayerRel::Any, filter }
                if format!("{filter:?}") == format!("{:?}", Filter::and(vec![counted.clone(), Filter::Spell]))) =>
            {
                let s = self.spell_noun(counted, Det::A);
                let s = s.strip_prefix("a ").or_else(|| s.strip_prefix("an ")).unwrap_or(&s);
                Ev::new(format!("the first {s} of a turn"), "is cast")
            }
            // "Whenever you win a coin flip" / "lose a coin flip": the flip's result, 1 for
            // a win (CR 705.2).
            TriggerCond::Where {
                trigger,
                cond: Condition::Compare(Value::EventAmount, Cmp::Eq, Value::Const(k @ (0 | 1))),
            } if matches!(trigger.as_ref(), TriggerCond::FlipCoin(_)) => {
                let TriggerCond::FlipCoin(r) = trigger.as_ref() else {
                    return Ev::new("", self.gap("coin flip"));
                };
                let w = self.rel_subject(*r);
                let vp = if *k == 1 {
                    "win a coin flip"
                } else {
                    "lose a coin flip"
                };
                Ev::new(w, vp)
            }
            // "Whenever ~ is dealt 3 or more damage", "Whenever ~ deals 4 or more damage":
            // the event's amount (CR 120.1).
            TriggerCond::Where {
                trigger,
                cond: Condition::Compare(Value::EventAmount, Cmp::Ge, Value::Const(n)),
            } if {
                let inner = match trigger.as_ref() {
                    TriggerCond::Batched { trigger, .. } => trigger.as_ref(),
                    t => t,
                };
                matches!(
                    inner,
                    TriggerCond::IsDealtDamage { .. } | TriggerCond::DealsDamage { .. }
                )
            } =>
            {
                let e = self.trigger_event(trigger, det);
                let k = number_word(*n);
                let vp = if e.vp.contains("combat damage") {
                    e.vp.replacen("combat damage", &format!("{k} or more combat damage"), 1)
                } else {
                    e.vp.replacen("damage", &format!("{k} or more damage"), 1)
                };
                Ev::new(e.subj, vp)
            }
            // "Whenever an opponent sacrifices a nontoken permanent": the player who
            // sacrificed it is the trigger's player.
            TriggerCond::Where {
                trigger,
                cond: Condition::PlayerMatches(PlayerRef::TriggerPlayer, pf),
            } if matches!(trigger.as_ref(), TriggerCond::Sacrificed(_))
                && matches!(pf, PlayerFilter::Any | PlayerFilter::Opponent) =>
            {
                let TriggerCond::Sacrificed(f) = trigger.as_ref() else {
                    return Ev::new("", self.gap("sacrifices"));
                };
                let w = if matches!(pf, PlayerFilter::Opponent) {
                    "an opponent"
                } else {
                    "a player"
                };
                let o = self.noun_det(f, det);
                Ev::new(w, format!("sacrifice {o}"))
            }
            // "At the beginning of your second main phase".
            TriggerCond::Where { trigger, cond } if matches!(cond, Condition::Custom(n) if n.starts_with("main_phase:")) =>
            {
                let (TriggerCond::BeginningOf { whose, step }, Condition::Custom(n)) =
                    (trigger.as_ref(), cond)
                else {
                    return Ev::new("", self.gap("main phase trigger"));
                };
                let k: u32 = n["main_phase:".len()..].parse().unwrap_or(1);
                // (CR 505.1a: the first main phase is the precombat one.)
                let main = match k {
                    1 => TriggerStep::PrecombatMain,
                    _ => TriggerStep::PostcombatMain,
                };
                if *step != main {
                    return Ev::new("", self.gap("a main phase that isn't one"));
                }
                // "At the beginning of each player's first main phase".
                let p = if matches!(whose, PlayerRel::Any) {
                    "each player's".to_string()
                } else {
                    self.rel_possessive(*whose, Num::One)
                };
                Ev::new(
                    "",
                    format!("the beginning of {p} {} main phase", ordinal_word(k)),
                )
            }
            // "Whenever one or more Demons you control attack a player": the attacked
            // player is a player (not a planeswalker or battle, CR 508.1b).
            TriggerCond::Where {
                trigger,
                cond: Condition::And(cs),
            } if matches!(trigger.as_ref(), TriggerCond::Attacks(_))
                && matches!(cs.as_slice(), [
                    Condition::PlayerMatches(PlayerRef::TriggerPlayer, PlayerFilter::Any),
                    Condition::Not(n),
                ] if matches!(n.as_ref(), Condition::SelNonEmpty(Sel::TriggerOtherObject))) =>
            {
                let e = self.trigger_event(trigger, det);
                Ev::new(e.subj, format!("{} a player", e.vp))
            }
            // "Whenever ~ and at least two other creatures attack".
            TriggerCond::Where { trigger, cond }
                if matches!(trigger.as_ref(), TriggerCond::Attacks(_))
                    && matches!(
                        cond,
                        Condition::Compare(Value::EventAmount, Cmp::Ge, Value::Const(_))
                    ) =>
            {
                let (TriggerCond::Attacks(f), Condition::Compare(_, _, Value::Const(n))) =
                    (trigger.as_ref(), cond)
                else {
                    return Ev::new("", self.gap("attacks-with"));
                };
                let o = self.noun_det(f, det.clone());
                let others = n - 1;
                let c = if others == 1 {
                    "at least one other creature".to_string()
                } else {
                    format!("at least {} other creatures", number_word(others))
                };
                Ev::new(format!("{o} and {c}"), "attack")
            }
            // "Whenever ~ becomes the target of a spell an opponent controls".
            TriggerCond::Where {
                trigger,
                cond: Condition::SelMatches(_, Filter::Spell | Filter::SpellOnStack),
            } if matches!(trigger.as_ref(), TriggerCond::BecomesTarget { .. }) => {
                let e = self.trigger_event(trigger, det);
                Ev::new(e.subj, e.vp.replacen("a spell or ability", "a spell", 1))
            }
            // "Whenever one or more creatures you control become the target of an
            // activated ability".
            TriggerCond::Where {
                trigger,
                cond: Condition::SelMatches(_, Filter::Custom(n)),
            } if matches!(trigger.as_ref(), TriggerCond::BecomesTarget { .. })
                && n == crate::kw::activated_ability_kind::ACTIVATED_ABILITY =>
            {
                let e = self.trigger_event(trigger, det);
                Ev::new(
                    e.subj,
                    e.vp.replacen("a spell or ability", "an activated ability", 1),
                )
            }
            // "Whenever ~ attacks while saddled".
            TriggerCond::Where {
                trigger,
                cond: Condition::SelMatches(Sel::This, f),
            } => {
                let e = self.trigger_event(trigger, det);
                let p = self.is_predicate(f, false);
                let p = p.strip_prefix("is ").map(|x| x.to_string()).unwrap_or(p);
                // "Whenever a creature you control dies while ~ is in your graveyard": the
                // zone the ability functions from (CR 113.6k), said of the object.
                if f.zone().is_some_and(|z| z != ZoneKind::Battlefield) {
                    let me = self.me();
                    return Ev::new(e.subj, format!("{} while {me} is {p}", e.vp));
                }
                Ev::new(e.subj, format!("{} while {p}", e.vp))
            }
            // "Whenever you cast your first spell during each opponent's turn": the first
            // spell each turn, on an opponent's turn.
            TriggerCond::Where {
                trigger,
                cond: Condition::NotYourTurn,
            } if matches!(trigger.as_ref(), TriggerCond::NthSpellCast { n: 1, .. }) => {
                let e = self.trigger_event(trigger, det);
                let vp = e.vp.replacen(
                    " spell each turn",
                    " spell {alt:each turn during an opponent's turn|during each opponent's turn}",
                    1,
                );
                Ev::new(e.subj, vp)
            }
            // "Whenever you cast a spell during an opponent's turn".
            TriggerCond::Where {
                trigger,
                cond: cond @ (Condition::NotYourTurn | Condition::YourTurn),
            } => {
                let e = self.trigger_event(trigger, det);
                let when = match cond {
                    Condition::NotYourTurn => "during an opponent's turn",
                    _ => "during your turn",
                };
                Ev::new(e.subj, format!("{} {when}", e.vp))
            }
            // "Whenever you roll a 1".
            TriggerCond::Where {
                trigger,
                cond: Condition::Compare(Value::EventAmount, Cmp::Eq, Value::Const(n)),
            } if matches!(trigger.as_ref(), TriggerCond::RollDie(_)) => {
                let e = self.trigger_event(trigger, det);
                Ev::new(e.subj, format!("roll {}", with_article(&n.to_string())))
            }
            // "When ~ becomes monstrous" (CR 701.37b).
            TriggerCond::Where {
                trigger,
                cond: Condition::SelMatches(Sel::TriggerObject, Filter::Source),
            } if matches!(trigger.as_ref(), TriggerCond::PlayerAction { name, .. } if name == "monstrous") => {
                Ev::new(self.me(), "becomes monstrous")
            }
            // "Whenever enchanted player draws a card": a player's event, for one player.
            TriggerCond::Where {
                trigger,
                cond: Condition::PlayerMatches(PlayerRef::TriggerPlayer, PlayerFilter::Ref(p)),
            } if self.trigger_event_peek(trigger).0 == "a player" => {
                let e = self.trigger_event(trigger, det);
                let who = self.player(p, Case::Subj);
                Ev::new(who, e.vp)
            }
            // "Whenever a creature attacks enchanted player": attacking that player (not a
            // planeswalker or battle).
            TriggerCond::Where {
                trigger,
                cond: Condition::And(v),
            } if matches!(trigger.as_ref(), TriggerCond::Attacks(_))
                && matches!(v.as_slice(), [Condition::PlayerMatches(PlayerRef::TriggerPlayer, PlayerFilter::Ref(_)), Condition::Not(n)]
                    if matches!(n.as_ref(), Condition::SelNonEmpty(Sel::TriggerOtherObject))) =>
            {
                let [Condition::PlayerMatches(_, PlayerFilter::Ref(p)), _] = v.as_slice() else {
                    return Ev::new("", self.gap("attacks a player"));
                };
                let e = self.trigger_event(trigger, det);
                let who = self.player(p, Case::Obj);
                Ev::new(e.subj, format!("{} {who}", e.vp))
            }
            // "Whenever you attack with three or more creatures": the event's amount is
            // the number of attacking creatures.
            TriggerCond::Where {
                trigger,
                cond: Condition::Compare(Value::EventAmount, Cmp::Ge, Value::Const(n)),
            } if matches!(trigger.as_ref(), TriggerCond::PlayerAttacks(_)) => {
                let TriggerCond::PlayerAttacks(r) = trigger.as_ref() else {
                    return Ev::new("", self.gap("attack with"));
                };
                let w = self.rel_subject(*r);
                Ev::new(
                    w,
                    format!("attack with {} or more creatures", number_word(*n)),
                )
            }
            // "Whenever ~ attacks while you control two or more artifacts".
            TriggerCond::Where { trigger, cond } => {
                // "Whenever an opponent mills a nonland card", "whenever an opponent draws a
                // card except the first one they draw in each of their draw steps"
                // (`trigger_causes.rs`).
                if let Some((s, vp)) = self.trigger_with_cause(trigger, cond, &det) {
                    return Ev::new(s, vp);
                }
                let e = self.trigger_event(trigger, det);
                let c = self.condition(cond);
                // "Whenever you activate an ability that targets a creature or player": the
                // condition as a relative clause (Ertha Jo).
                match c.strip_prefix("it targets ") {
                    Some(r) => {
                        let vp = e.vp.replace("activate an ability that isn't a mana ability", "activate an ability {opt:that isn't a mana ability}");
                        let r = r.replace(
                            "{alt:a creature or a player|a player or a creature}",
                            "{alt:a creature or a player|a creature or player|a player or a creature}",
                        );
                        Ev::new(e.subj, format!("{{alt:{} {{alt:while|if}} {c}|{vp} that targets {r}}}", e.vp))
                    }
                    None => Ev::new(e.subj, format!("{} {{alt:while|if}} {c}", e.vp)),
                }
            }
            // "Whenever you gain life for the first time during each of your turns": the
            // first time each turn, during your turn.
            TriggerCond::FirstTimeEachTurn(inner)
                if matches!(inner.as_ref(), TriggerCond::Where { cond: Condition::YourTurn, .. }) =>
            {
                let TriggerCond::Where { trigger, .. } = inner.as_ref() else {
                    return Ev::new("", self.gap("first time during your turn"));
                };
                let e = self.trigger_event(trigger, det);
                Ev::new(
                    e.subj,
                    format!("{} for the first time during each of your turns", e.vp),
                )
            }
            TriggerCond::FirstTimeEachTurn(inner) => {
                let e = self.trigger_event(inner, det);
                // "Whenever you cast your first instant or sorcery spell each turn".
                let (verb, rest) = match e.vp.split_once(' ') {
                    Some((v @ ("cast" | "casts"), r)) => (v, r),
                    _ => ("", ""),
                };
                let first = rest
                    .strip_prefix("a ")
                    .or_else(|| rest.strip_prefix("an "))
                    .filter(|r| !verb.is_empty() && r.contains("spell") && !r.contains('|'));
                if let Some(r) = first {
                    let (head, tail) = match r.find("spell") {
                        Some(i) => (&r[..i + 5], &r[i + 5..]),
                        None => (r, ""),
                    };
                    let whose = if e.subj == "you" { "your" } else { "their" };
                    return Ev::new(
                        e.subj.clone(),
                        format!(
                            "{verb} {{alt:{rest} for the first time each turn|{whose} first {head}{tail} each turn}}"
                        ),
                    );
                }
                Ev::new(e.subj, format!("{} for the first time each turn", e.vp))
            }
            // "Whenever you roll one or more dice" (once per roll of several dice).
            TriggerCond::Batched {
                trigger,
                per: BatchPer::Batch,
            } if matches!(trigger.as_ref(), TriggerCond::RollDie(_)) => {
                let e = self.trigger_event(trigger, det);
                match e.vp.strip_suffix("roll a die") {
                    Some(head) => Ev::new(e.subj, format!("{head}roll one or more dice")),
                    None => Ev::new(e.subj, e.vp),
                }
            }
            TriggerCond::Batched { trigger, per } => {
                // "Whenever enchanted player is attacked" (once, whoever attacks them).
                if let (
                    TriggerCond::PlayerAttacked {
                        attacker: PlayerRel::Any,
                        defender,
                        with: Filter::Type(CardType::Creature),
                        min: 1,
                    },
                    BatchPer::Player,
                ) = (trigger.as_ref(), per)
                {
                    let d = self.player_filter_object(defender);
                    return Ev::new("", format!("{d} is attacked"));
                }
                // Once per object (or per source) in a batch is how "whenever a creature is
                // dealt damage" works anyway (CR 603.2c); once per batch or per player is
                // "one or more".
                let d = match (det, per) {
                    (
                        Det::A,
                        BatchPer::Batch
                        | BatchPer::Player
                        | BatchPer::AnyPlayer
                        | BatchPer::Recipient
                        | BatchPer::OtherController
                        | BatchPer::ObjectController
                        | BatchPer::AttackingPlayer,
                    ) => {
                        Det::OneOrMore
                    }
                    (other, _) => other,
                };
                let many = matches!(d, Det::OneOrMore);
                let saved = std::mem::replace(
                    &mut self.batch_once,
                    matches!(per, BatchPer::Batch | BatchPer::AttackingPlayer),
                );
                let saved_source =
                    std::mem::replace(&mut self.batch_per_source, matches!(per, BatchPer::Other));
                let e = self.trigger_event(trigger, d);
                self.batch_once = saved;
                self.batch_per_source = saved_source;
                // "Whenever one or more creatures attack" / "Whenever ~ deals damage".
                if many || e.subj.contains("one or more") {
                    Ev::new(e.subj, plural_verb(&e.vp))
                } else {
                    Ev::new(e.subj, e.vp)
                }
            }
            TriggerCond::SpellCopied { who, filter } => {
                let w = self.rel_subject(*who);
                let s = self.spell_noun(filter, det.clone());
                Ev::new(w, format!("copy {s}"))
            }
            // "Whenever the Ring tempts you" (CR 701.54d): the player is the object.
            TriggerCond::PlayerAction { name, who: PlayerRel::You }
                if name == crate::kwa::ring::RING_TEMPTS =>
            {
                Ev::new("", "the Ring tempts you")
            }
            TriggerCond::PlayerAction {
                name,
                who: PlayerRel::Any,
            } if name == crate::kwa::vote::FINISHED_VOTING => Ev::new("players", "finish voting"),
            TriggerCond::PlayerAction { name, who } => {
                let w = self.rel_subject(*who);
                // The player action named "monarch" is becoming the monarch
                // (`Event::BecameMonarch`, CR 726.1).
                let vp = if name == "monarch" {
                    "become the monarch".to_string()
                } else if name == crate::kw::dilemma::FACED_DILEMMA {
                    // CR 700.17 (`kw/dilemma.rs`).
                    if *who == PlayerRel::You {
                        "face a dilemma".to_string()
                    } else {
                        "faces a dilemma".to_string()
                    }
                } else if name == crate::scry_rules::SCRIED_TO_BOTTOM {
                    // CR 701.22a (`oracle/patterns/scry_bottom.rs`).
                    let lib = if *who == PlayerRel::You { "your" } else { "their" };
                    format!("choose to put one or more cards on the bottom of {lib} library while scrying")
                } else {
                    name.to_string()
                };
                Ev::new(w, vp)
            }
            TriggerCond::PlayerAttacked {
                attacker,
                defender,
                with,
                min,
            } => {
                let a = self.rel_subject(*attacker);
                let d = self.player_filter_object(defender);
                let w = match (with, min) {
                    (Filter::Any, _) | (_, 0) => String::new(),
                    (f, 1) => format!(" with {}", self.noun_det(f, Det::OneOrMore)),
                    (f, m) => {
                        let n = self.noun(f, Num::Many);
                        format!(" with {} or more {n}", number_word(*m as i32))
                    }
                };
                if a == "a player" && w == " with one or more creatures" {
                    return Ev::new(
                        "",
                        format!("a player attacks {d} {{opt:with one or more creatures}}"),
                    );
                }
                // Only creatures attack (CR 508.1a): "whenever you attack a player" is
                // with one or more creatures.
                if w == " with one or more creatures" {
                    return Ev::new(a, format!("attack {d} {{opt:with one or more creatures}}"));
                }
                // "Whenever two or more creatures you control attack a player".
                if a == "you" && *min >= 2 && !w.contains('{') {
                    let n = self.noun(with, Num::Many);
                    return Ev::new(
                        "",
                        format!(
                            "{{alt:you attack {d}{w}|{} or more {n} attack {d}}}",
                            number_word(*min as i32)
                        ),
                    );
                }
                Ev::new(a, format!("attack {d}{w}"))
            }
            TriggerCond::AttachChanged {
                attached,
                obj: o,
                other,
            } => {
                let os = self.noun_det(o, det.clone());
                let other_s = self.noun_det(other, Det::A);
                let vp = if *attached {
                    format!("becomes attached to {other_s}")
                } else {
                    format!("becomes unattached from {other_s}")
                };
                Ev::new(os, vp)
            }
            TriggerCond::Phases { phased_in, filter } => {
                let vp = if *phased_in {
                    "phases in"
                } else {
                    "phases out"
                };
                Ev::new(obj(self, filter), vp)
            }
            TriggerCond::ThisTurn(inner) => {
                let e = self.trigger_event(inner, det);
                Ev::new(e.subj, format!("{} this turn", e.vp))
            }
            TriggerCond::UntilYourNextTurn(inner)
            | TriggerCond::ForRestOfGame(inner)
            | TriggerCond::ThisCombat(inner)
            | TriggerCond::ForAsLongAs(inner, _) => self.trigger_event(inner, det),
            TriggerCond::Noncombat(inner) => {
                let e = self.trigger_event(inner, det);
                Ev::new(e.subj, e.vp.replacen("damage", "noncombat damage", 1))
            }
            // "Whenever a mana ability of ~ resolves" (CR 605.3b).
            TriggerCond::ManaAbilityResolves(f) => {
                let o = self.noun_det(f, Det::A);
                Ev::new(format!("a mana ability of {o}"), "resolves")
            }
            TriggerCond::TappedForMana { who, filter } => {
                // "Whenever you tap a land for mana": only its controller can activate a
                // permanent's mana abilities (CR 602.2), so it's a land you control that's
                // tapped for mana.
                let yours = match filter {
                    Filter::And(v)
                        if v.iter()
                            .any(|x| matches!(x, Filter::ControlledBy(PlayerRel::You))) =>
                    {
                        Some(Filter::and(
                            v.iter()
                                .filter(|x| !matches!(x, Filter::ControlledBy(PlayerRel::You)))
                                .cloned()
                                .collect(),
                        ))
                    }
                    _ => None,
                };
                if let (PlayerRel::Any, Some(rest)) = (who, yours) {
                    let a = obj(self, filter);
                    let n = self.noun_det(&rest, Det::A);
                    return Ev::new(
                        "",
                        format!("{{alt:{a} is tapped for mana|you tap {n} for mana}}"),
                    );
                }
                // "Whenever a player taps a Mountain, Forest, or Plains for mana".
                if matches!(who, PlayerRel::Any)
                    && matches!(filter, Filter::Or(v) if v.iter().all(|x| matches!(x, Filter::Subtype(_))))
                {
                    let a = obj(self, filter);
                    let n = self.noun_det(filter, Det::A);
                    return Ev::new(
                        "",
                        format!("{{alt:{a} is tapped for mana|a player taps {n} for mana}}"),
                    );
                }
                if matches!(who, PlayerRel::Any) {
                    Ev::new(obj(self, filter), "is tapped for mana")
                } else {
                    let w = self.rel_subject(*who);
                    let n = self.noun_det(filter, Det::A);
                    Ev::new(w, format!("tap {n} for mana"))
                }
            }
            TriggerCond::Custom(name) => {
                let s = self.custom_trigger(name);
                Ev::new("", s)
            }
        }
    }

    /// "a spell", "an instant or sorcery spell", "one or more creature spells".
    pub(crate) fn spell_noun(&mut self, f: &Filter, det: Det) -> String {
        let has_spell = filter_mentions_spell(f);
        let f2 = if has_spell {
            f.clone()
        } else {
            Filter::and(vec![f.clone(), Filter::Spell])
        };
        self.noun_det(&f2, det)
    }

    fn recipient(&mut self, r: &DamageRecipient) -> String {
        // Once for all the recipients dealt damage at once (by the whole batch, or by each
        // source): "deals combat damage to one or more players", "~ deals combat damage to
        // one or more blocking creatures".
        if self.batch_once || self.batch_per_source {
            match r {
                DamageRecipient::Player(PlayerRel::Any) => return "one or more players".into(),
                DamageRecipient::Player(PlayerRel::Opponent) => {
                    return "one or more opponents".into()
                }
                DamageRecipient::Object(f) => return self.noun_det(f, Det::OneOrMore),
                _ => {}
            }
        }
        match r {
            DamageRecipient::Any => "any target".into(),
            DamageRecipient::Player(PlayerRel::Any) => "a player".into(),
            DamageRecipient::Player(PlayerRel::Opponent) => "an opponent".into(),
            DamageRecipient::Player(r) => self.rel_object(*r),
            DamageRecipient::Object(f) => self.noun_det(f, Det::A),
            DamageRecipient::PlayerOrPlaneswalker(r) => match r {
                PlayerRel::You => "you or a planeswalker you control".into(),
                PlayerRel::Opponent => "{alt:an opponent or a planeswalker an opponent controls|one of your opponents or a planeswalker they control}".into(),
                PlayerRel::Any => "a player or planeswalker".into(),
                other => {
                    let p = self.rel_object(*other);
                    format!("{p} or a planeswalker {p} controls")
                }
            },
        }
    }

    fn zone_owner(f: &Filter) -> Option<PlayerRel> {
        match f {
            Filter::OwnedBy(r) => Some(*r),
            Filter::And(v) => v.iter().find_map(Self::zone_owner),
            _ => None,
        }
    }

    /// "a graveyard", "your graveyard", "an opponent's graveyard".
    fn zone_into(&mut self, z: ZoneKind, f: &Filter) -> String {
        let zw = zone_word(z);
        // The object itself goes to its owner's zones: "your graveyard".
        if matches!(f, Filter::Source) {
            return format!("your {zw}");
        }
        match Self::zone_owner(f) {
            Some(r) => {
                let p = self.rel_possessive(r, Num::One);
                format!("{p} {zw}")
            }
            None => with_article(zw),
        }
    }

    fn zone_from(&mut self, z: ZoneKind, f: &Filter) -> String {
        match z {
            ZoneKind::Battlefield => "the battlefield".into(),
            ZoneKind::Exile => "exile".into(),
            ZoneKind::Stack => "the stack".into(),
            other => self.zone_into(other, f),
        }
    }
}

/// Whether the event is a spell cast "that targets one or more" objects ([`Filter::Targets`]).
fn targets_one_or_more(t: &TriggerCond) -> bool {
    let targets = |f: &Filter| matches!(f, Filter::Targets(_));
    match t {
        TriggerCond::CastSpell { filter, .. } => match filter {
            Filter::And(v) => v.iter().any(targets),
            f => targets(f),
        },
        TriggerCond::Where { trigger, .. } => targets_one_or_more(trigger),
        _ => false,
    }
}

fn filter_mentions_spell(f: &Filter) -> bool {
    match f {
        Filter::Spell | Filter::SpellOnStack => true,
        Filter::And(v) | Filter::Or(v) => v.iter().any(filter_mentions_spell),
        _ => false,
    }
}

/// Saga chapter numbers in a custom trigger name ("chapter:2").
pub(crate) fn chapter_numbers(name: &str) -> Option<Vec<u32>> {
    let rest = name.strip_prefix("chapter:")?;
    rest.split(',').map(|n| n.trim().parse().ok()).collect()
}

/// Plural verb agreement for "one or more creatures [enter]": the comparison ignores
/// agreement; this only keeps the rendering readable.
fn plural_verb(vp: &str) -> String {
    let (v, rest) = match vp.split_once(' ') {
        Some((v, r)) => (v, format!(" {r}")),
        None => (vp, String::new()),
    };
    let base = match v {
        "is" => "are".to_string(),
        "dies" => "die".into(),
        "becomes" => "become".into(),
        "deals" => "deal".into(),
        "attacks" => "attack".into(),
        "blocks" => "block".into(),
        "enters" => "enter".into(),
        "leaves" => "leave".into(),
        other => other.to_string(),
    };
    format!("{base}{rest}")
}

/// Whether a rendered trigger condition names an object besides the source itself that a
/// later "it" could refer to ("by a creature", "or another Spirit you control", "to a
/// Spider"). Players ("a player", "an opponent"), counters, and spells or abilities
/// ("becomes the target of a spell") don't count, nor does a "while" condition.
fn names_another_object(trig: &str) -> bool {
    let t = trig.to_lowercase();
    let t = t
        .split(" while ")
        .next()
        .and_then(|t| t.split(" {alt:while|if} ").next())
        .unwrap_or(&t);
    let words: Vec<&str> = t
        .split(|c: char| c.is_whitespace() || c == ',' || c == '.')
        .filter(|w| !w.is_empty())
        .collect();
    const DETERMINERS: &[&str] = &["a", "an", "another", "equipped", "enchanted", "fortified"];
    const NOT_OBJECTS: &[&str] = &[
        "player",
        "players",
        "opponent",
        "opponents",
        "spell",
        "spells",
        "ability",
        "abilities",
        "counter",
        "counters",
        "source",
        "sources",
        "time",
        "turn",
        // Zones aren't objects ("Whenever ~ enters from a graveyard").
        "graveyard",
        "graveyards",
        "library",
        "hand",
        // "Whenever a mana ability of ~ resolves".
        "mana",
    ];
    for (i, w) in words.iter().enumerate() {
        let quantity = (*w == "more" && i >= 2 && words[i - 1] == "or")
            && matches!(words[i - 2], "one" | "two" | "three");
        if !DETERMINERS.contains(w) && !quantity {
            continue;
        }
        // What's attacked ("Whenever ~ attacks a battle") isn't what "it" names after.
        if i >= 1 && matches!(words[i - 1], "attacks" | "attack") {
            continue;
        }
        // "Whenever ~ blocks two or more creatures, it gains first strike": what it
        // blocks is plural, never "it".
        if quantity && i >= 3 && words[i - 3] == "blocks" {
            continue;
        }
        // The noun: skip modifiers ("a +1/+1 counter", "a nontoken creature").
        let noun = words[i + 1..]
            .iter()
            .find(|n| !n.starts_with(['+', '-']) && !n.ends_with("/+1"));
        let Some(noun) = noun else {
            continue;
        };
        let next_is_counter = words
            .get(i + 2)
            .is_some_and(|n| matches!(*n, "counter" | "counters"));
        if NOT_OBJECTS.contains(noun) || next_is_counter {
            continue;
        }
        return true;
    }
    false
}

impl Renderer<'_> {
    /// "a spell or ability", "a spell or ability an opponent controls".
    fn spell_or_ability_of(&mut self, by: PlayerRel) -> String {
        match by {
            PlayerRel::Any => "a spell or ability".into(),
            r => {
                let c = self.controls_phrase(r, Num::One);
                format!("a spell or ability {c}")
            }
        }
    }
}

/// Whether a filter names only permanents on the battlefield by what it says (enchanted,
/// controlled, a permanent): "is put into a graveyard" means from the battlefield then.
/// (A spell or card you control isn't a permanent; a type named alone is, CR 109.2.)
fn on_battlefield_noun(f: &Filter) -> bool {
    match f {
        Filter::AttachedToSource | Filter::Permanent | Filter::ControlledBy(_) => true,
        Filter::And(v) => {
            v.iter().any(on_battlefield_noun)
                && !v
                    .iter()
                    .any(|x| matches!(x, Filter::Spell | Filter::Card | Filter::InZone(_)))
        }
        _ => false,
    }
}

impl Renderer<'_> {
    /// The player (possessive) whose next turn a "until end of next turn of" condition
    /// waits for, from the variable the ability stored that player in.
    fn until_next_turn_of(&mut self, name: &str) -> Option<String> {
        let rest = name
            .strip_prefix(crate::kw::until_end_of_players_next_turn::UNTIL_END_OF_NEXT_TURN_OF)?;
        let (pv, _) = rest.split_once(':')?;
        let pv: Var = pv.parse().ok()?;
        let p = self
            .player_vars
            .iter()
            .rev()
            .find(|(v, _)| *v == pv)
            .map(|(_, p)| p.clone())?;
        Some(self.player(&p, super::players::Case::Poss))
    }
}
