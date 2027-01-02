//! Tests that make up cards, or pay by hand, or ask for the mana a player could have, in the
//! form XMage's take, written for this test.

use super::tests::{sample, DUEL};

const MADE_UP: &str = r#"
    package org.mage.test.sample;
    public class MadeUpTest extends CardTestPlayerBase {
        public interface Setup {
            void prepare(MadeUpTest test);
        }
        private void prepared(Setup setup, int n) {
            if (setup != null) {
                setup.prepare(this);
            }
            setStopAt(1, PhaseStep.BEGIN_COMBAT);
            execute();
            assertPermanentCount(playerA, "Mountain", n);
        }
        private static void lands(MadeUpTest test) {
            test.addCard(Zone.BATTLEFIELD, test.playerA, "Mountain", 2);
        }
        private void exile(int n) {
            Ability ability = new SimpleActivatedAbility(
                new ExileTargetEffect().setText("exile"), new ManaCostsImpl<>(""));
            ability.addTarget(new TargetCardInHand(0, 3, StaticFilters.FILTER_CARD).withNotTarget(false));
            addCustomCardWithAbility("exiler", playerA, ability);
            addCard(Zone.HAND, playerA, "Swamp", 3);
            activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "exile");
            List<String> cards = new ArrayList<>();
            IntStream.rangeClosed(1, n).forEach(x -> {
                cards.add("Swamp");
            });
            addTarget(playerA, String.join("^", cards));
            setStopAt(1, PhaseStep.BEGIN_COMBAT);
            execute();
            assertExileCount(playerA, "Swamp", 3);
        }
        @Test
        public void right() {
            addCustomEffect_TargetDamage(playerA, 2);
            activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "target damage 2", playerB);
            setStopAt(1, PhaseStep.BEGIN_COMBAT);
            execute();
            assertLife(playerB, 18);
        }
        @Test
        public void wrong() {
            addCustomEffect_TargetDamage(playerA, 2);
            activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "target damage 2", playerB);
            setStopAt(1, PhaseStep.BEGIN_COMBAT);
            execute();
            assertLife(playerB, 17);
        }
        @Test
        public void made_right() { exile(3); }
        @Test
        public void made_wrong() { exile(2); }
        @Test
        public void not_understood_effect() {
            addCustomCardWithAbility("other", playerA,
                new SimpleActivatedAbility(new SomeOtherEffect(), new ManaCostsImpl<>("")));
            setStopAt(1, PhaseStep.BEGIN_COMBAT);
            execute();
            assertLife(playerB, 20);
        }
        @Test
        public void not_understood_duration() {
            addCustomCardWithAbility("other", playerA,
                new SimpleStaticAbility(new PreventAllDamageToPlayersEffect(Duration.EndOfTurn, false)));
            setStopAt(1, PhaseStep.BEGIN_COMBAT);
            execute();
            assertLife(playerB, 20);
        }
        @Test
        public void not_a_target() {
            Ability ability = new SimpleActivatedAbility(
                new ExileTargetEffect().setText("exile"), new ManaCostsImpl<>(""));
            ability.addTarget(new TargetCardInHand(0, 3, StaticFilters.FILTER_CARD));
            addCustomCardWithAbility("exiler", playerA, ability);
            setStopAt(1, PhaseStep.BEGIN_COMBAT);
            execute();
            assertLife(playerB, 20);
        }
        private void tap(boolean theirs) {
            addCustomCardWithAbility("tapper", playerA, new SimpleActivatedAbility(
                new TapAllEffect(StaticFilters.FILTER_CONTROLLED_A_CREATURE).setText("tap yours"),
                new ManaCostsImpl<>("")));
            addCard(Zone.BATTLEFIELD, playerA, "Hill Giant");
            addCard(Zone.BATTLEFIELD, playerB, "Goblin Piker");
            activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "tap yours");
            setStopAt(1, PhaseStep.BEGIN_COMBAT);
            execute();
            assertTapped("Hill Giant", true);
            assertTapped("Goblin Piker", theirs);
        }
        @Test
        public void tapped_right() { tap(false); }
        @Test
        public void tapped_wrong() { tap(true); }
        @Test
        public void prepared_right() { prepared(test -> lands(test), 2); }
        @Test
        public void prepared_wrong() { prepared(test -> lands(test), 1); }
        @Test
        public void prepared_not() { prepared(null, 0); }
        @Test
        public void nothing() {
            addCard(Zone.BATTLEFIELD, playerA, "Hill Giant");
            setStopAt(1, PhaseStep.BEGIN_COMBAT);
            execute();
        }
        @Test
        public void mana() {
            addCard(Zone.BATTLEFIELD, playerA, "Mountain", 2);
            setStopAt(1, PhaseStep.PRECOMBAT_MAIN);
            execute();
            ManaOptions options = playerA.getAvailableManaTest(currentGame);
            Assert.assertEquals("as many", 1, options.size());
            Assert.assertEquals("mana", "{R}{R}", options.getAtIndex(0).toString());
        }
        @Test
        public void mana_wrong() {
            addCard(Zone.BATTLEFIELD, playerA, "Mountain", 2);
            setStopAt(1, PhaseStep.PRECOMBAT_MAIN);
            execute();
            ManaOptions options = playerA.getAvailableManaTest(currentGame);
            Assert.assertEquals("mana", "{R}{G}", options.getAtIndex(0).toString());
        }
        private void piker(String second) {
            addCard(Zone.BATTLEFIELD, playerA, "Mountain", 1);
            addCard(Zone.BATTLEFIELD, playerA, "Island", 2);
            addCard(Zone.HAND, playerA, "Goblin Piker");
            disableManaAutoPayment(playerA);
            activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {R}");
            activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {U}", 2);
            castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Goblin Piker");
            setChoice(playerA, "Red");
            setChoice(playerA, second);
            setStrictChooseMode(true);
            setStopAt(1, PhaseStep.BEGIN_COMBAT);
            execute();
            assertPermanentCount(playerA, "Goblin Piker", 1);
        }
        @Test
        public void by_hand() { piker("Blue"); }
        @Test
        public void by_hand_wrong() { piker("Green"); }
    }"#;

#[test]
fn cards_made_up_and_mana() {
    let files = [
        ("CardTestPlayerBase.java", DUEL),
        ("MadeUpTest.java", MADE_UP),
    ];
    let src = sample("made-up", &files);
    let played = |name: &str| {
        let t = src.tests.iter().find(|t| t.id.ends_with(name)).unwrap();
        let s = src.translate(t)?;
        let s = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
        let o = crate::scenario::run::play(&s, Default::default()).unwrap();
        let open = o.loose.iter().map(|l| format!("{l:?}"));
        Ok::<_, String>(o.failures.into_iter().chain(open).collect::<Vec<_>>())
    };
    for name in [
        "right",
        "made_right",
        "tapped_right",
        "prepared_right",
        "prepared_not",
        "mana",
        "by_hand",
    ] {
        assert_eq!(played(&format!("#{name}")), Ok(vec![]), "{name}");
    }
    for name in [
        "wrong",
        "made_wrong",
        "tapped_wrong",
        "prepared_wrong",
        "mana_wrong",
        "by_hand_wrong",
    ] {
        assert!(!played(&format!("#{name}")).unwrap().is_empty(), "{name}");
    }
    let refused = |name: &str| played(name).unwrap_err();
    assert!(refused("#not_understood_effect").contains("SomeOtherEffect"));
    assert!(refused("#not_understood_duration").contains("PreventAllDamageToPlayersEffect"));
    assert!(refused("#not_a_target").contains("isn't a target"));
    assert!(refused("#nothing").contains("does and checks nothing"));
}
