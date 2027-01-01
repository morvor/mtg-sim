//! Tests that ask the game for values, in the form XMage's take, written for this test.

use super::tests::{sample, DUEL};

const VALUES: &str = r#"
    package org.mage.test.sample;
    public class ValuesTest extends CardTestPlayerBase {
        private int creatures(Player player) {
            int n = 0;
            for (Permanent p : currentGame.getBattlefield().getAllActivePermanents(player.getId())) {
                if (!p.isCreature(currentGame)) {
                    continue;
                }
                n++;
            }
            return n;
        }
        private boolean strong(String name) {
            Permanent p = getPermanent(name, playerA);
            if (p.getPower().getValue() > 3) {
                return true;
            }
            return false;
        }
        private void setup() {
            addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears", 2);
            addCard(Zone.BATTLEFIELD, playerA, "Hill Giant");
            addCard(Zone.BATTLEFIELD, playerA, "Glorious Anthem");
            setStopAt(1, PhaseStep.BEGIN_COMBAT);
            execute();
        }
        @Test
        public void right() {
            setup();
            Permanent bear = getPermanent("Grizzly Bears", playerA);
            Assert.assertTrue("it's a bear", bear.hasSubtype(SubType.BEAR, currentGame));
            Assert.assertEquals(3, bear.getPower().getValue());
            Assert.assertFalse(bear.isTapped() || bear.getColor(currentGame).isBlue());
            Assert.assertEquals("creatures of " + playerA.getName(), 3, creatures(playerA));
            Assert.assertEquals(0, creatures(playerB));
            Assert.assertTrue(strong("Hill Giant"));
            Assert.assertFalse(strong("Grizzly Bears"));
            Assert.assertEquals(playerA.getId(), currentGame.getActivePlayerId());
            Assert.assertEquals(2, currentGame.getBattlefield().getAllActivePermanents().stream()
                .filter(p -> p.getName().equals("Grizzly Bears"))
                .count());
        }
        @Test
        public void wrong_count() {
            setup();
            Assert.assertEquals(2, creatures(playerA));
        }
        @Test
        public void wrong_if() {
            setup();
            Assert.assertTrue(strong("Grizzly Bears"));
        }
        @Test
        public void at_a_step() {
            addCard(Zone.BATTLEFIELD, playerA, "Hill Giant");
            attack(1, playerA, "Hill Giant", playerB);
            runCode("attacking", 1, PhaseStep.DECLARE_ATTACKERS, playerA, (info, player, game) -> {
                Permanent giant = getPermanent("Hill Giant", player.getId());
                Assert.assertTrue(info, giant.isAttacking());
                Assert.assertEquals(info, 20, playerB.getLife());
                Assert.assertEquals(info, 1, game.getCombat().getAttackers().size());
            });
            setStopAt(1, PhaseStep.END_COMBAT);
            execute();
            assertLife(playerB, 17);
        }
        @Test
        public void at_a_step_wrong() {
            addCard(Zone.BATTLEFIELD, playerA, "Hill Giant");
            runCode("attacking", 1, PhaseStep.UPKEEP, playerA, (info, player, game) -> {
                Assert.assertTrue(info, getPermanent("Hill Giant").isTapped());
            });
            setStopAt(1, PhaseStep.END_COMBAT);
            execute();
        }
        private void each_of(int giant) {
            setup();
            for (Permanent p : currentGame.getBattlefield().getAllActivePermanents()) {
                switch (p.getName()) {
                    case "Hill Giant":
                        Assert.assertEquals(giant, p.getPower().getValue());
                        Assert.assertFalse(currentGame.getState().isExtraTurn());
                        Assert.assertNull(p.getPairedMOR());
                        break;
                    case "Grizzly Bears":
                        Assert.assertEquals(3, p.getPower().getValue());
                        break;
                }
            }
        }
        @Test
        public void one_of_them() { each_of(4); }
        @Test
        public void one_of_them_wrong() { each_of(3); }
        @Test
        public void one_and_the_next() {
            setup();
            switch (getPermanent("Hill Giant").getName()) {
                case "Hill Giant":
                    Assert.assertEquals(20, playerA.getLife());
                case "Grizzly Bears":
                    Assert.assertEquals(20, playerB.getLife());
            }
        }
        @Test
        public void not_understood() {
            setup();
            Assert.assertTrue(getPermanent("Hill Giant").somethingElse());
        }
        @Test
        public void not_understood_too() {
            runCode("damage", 1, PhaseStep.UPKEEP, playerA, (info, player, game) -> {
                playerB.damage(3, null, game);
            });
            setStopAt(1, PhaseStep.END_COMBAT);
            execute();
        }
    }"#;

#[test]
fn values_of_the_game() {
    let files = [
        ("CardTestPlayerBase.java", DUEL),
        ("ValuesTest.java", VALUES),
    ];
    let src = sample("values", &files);
    let played = |name: &str| {
        let t = src.tests.iter().find(|t| t.id.ends_with(name)).unwrap();
        let s = src.translate(t)?;
        let s = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
        let o = crate::scenario::run::play(&s, Default::default()).unwrap();
        assert_eq!(o.loose, vec![], "{name}");
        Ok::<_, String>(o.failures)
    };
    let none = Ok(Vec::new());
    assert_eq!(played("#right"), none);
    assert_eq!(played("#at_a_step"), none);
    assert_eq!(played("#one_of_them"), none);
    assert_eq!(played("#one_of_them_wrong").unwrap().len(), 1);
    assert!(played("#one_and_the_next").is_err());
    assert_eq!(
        played("#wrong_count"),
        Ok(vec!["expected 2, got 3".to_string()])
    );
    assert_eq!(played("#wrong_if").unwrap().len(), 1);
    assert_eq!(played("#at_a_step_wrong").unwrap().len(), 1);
    assert!(played("#not_understood").is_err());
    assert!(played("#not_understood_too").is_err());
}
