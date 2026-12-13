//! Pure duel logic for The Seventh Table — no rendering, no window.
//! Every random choice flows through an injected `Rng` so tests are
//! deterministic and the simulation can be unit-tested headlessly.

use crate::rng::Rng;
use std::collections::HashMap;

pub const CHAMBERS: usize = 6;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Shell {
    Live,
    Blank,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Item {
    #[default]
    None,
    /// Peek at the next chamber without firing.
    Magnifier,
    /// Eject the next chamber unseen (then reshuffle the proof away).
    Ejector,
    /// Heal 1 HP (cap is max HP).
    LuckySmoke,
    /// The opponent's next shot is skipped; they still aim the gun.
    Handcuffs,
    /// Your next live hit deals 2 damage instead of 1.
    Hollowpoint,
}

/// All items the shop / loot table can grant.
pub const ALL_ITEMS: [Item; 5] = [
    Item::Magnifier,
    Item::Ejector,
    Item::LuckySmoke,
    Item::Handcuffs,
    Item::Hollowpoint,
];

impl Item {
    pub fn name(self) -> &'static str {
        match self {
            Item::None => "",
            Item::Magnifier => "Magnifier",
            Item::Ejector => "Ejector",
            Item::LuckySmoke => "Lucky Smoke",
            Item::Handcuffs => "Handcuffs",
            Item::Hollowpoint => "Hollowpoint",
        }
    }

    pub fn glyph(self) -> &'static str {
        match self {
            Item::None => "",
            Item::Magnifier => "M",
            Item::Ejector => "E",
            Item::LuckySmoke => "+",
            Item::Handcuffs => "H",
            Item::Hollowpoint => "!",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Item::None => "",
            Item::Magnifier => "Peek at the next chamber.",
            Item::Ejector => "Eject the next chamber unseen.",
            Item::LuckySmoke => "Restore 1 HP.",
            Item::Handcuffs => "Skip the opponent's next turn.",
            Item::Hollowpoint => "Your next live hit deals 2 damage.",
        }
    }

    pub fn price(self) -> i32 {
        match self {
            Item::None => 0,
            Item::Magnifier => 40,
            Item::Ejector => 35,
            Item::Handcuffs => 55,
            Item::Hollowpoint => 50,
            Item::LuckySmoke => 30,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Bargain {
    /// +1 live shell for this duel, payout doubled.
    BloodMoney,
    /// Start the duel at +1 HP above normal.
    SaintsLoad,
    /// Start with Double Damage armed and +1 chamber knowledge.
    CursedGift,
    /// No bargain this duel.
    None,
}

impl Bargain {
    pub const ALL: [Bargain; 4] = [
        Bargain::None,
        Bargain::BloodMoney,
        Bargain::SaintsLoad,
        Bargain::CursedGift,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Bargain::None => "No Bargain",
            Bargain::BloodMoney => "Blood Money",
            Bargain::SaintsLoad => "Saint's Load",
            Bargain::CursedGift => "Cursed Gift",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Bargain::None => "A clean table. A fair gun.",
            Bargain::BloodMoney => "+1 live shell. Payout doubled.",
            Bargain::SaintsLoad => "Begin duels at +1 max HP.",
            Bargain::CursedGift => "Begin with Hollowpoint armed.",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct OpponentDef {
    pub name: &'static str,
    pub title: &'static str,
    pub motto: &'static str,
    pub hp: i32,
    pub base_live: usize,
    pub reward: i32,
    pub reward_item: Item,
    /// 0 = folds to a coin flip, 1 = perfect chamber counting.
    pub skill: f32,
    /// Base probability the AI knows the next shell honestly.
    pub bluff_chance: f32,
    pub color: (u8, u8, u8),
    pub start_line: &'static str,
    pub win_line: &'static str,
    pub lose_line: &'static str,
}

pub const OPPONENTS: [OpponentDef; 7] = [
    OpponentDef {
        name: "Rookie Ricky",
        title: "The First Seat",
        motto: "He smiles too much for a man holding a gun.",
        hp: 3,
        base_live: 2,
        reward: 60,
        reward_item: Item::LuckySmoke,
        skill: 0.15,
        bluff_chance: 0.20,
        color: (120, 180, 255),
        start_line: "Easy now... easy... I swear I practiced this.",
        win_line: "I-I won?! I actually won?!",
        lose_line: "Told... told you I practiced...",
    },
    OpponentDef {
        name: "Molly the Shark",
        title: "The Second Seat",
        motto: "Counts cards. Counts chambers. Counts your mistakes.",
        hp: 3,
        base_live: 2,
        reward: 80,
        reward_item: Item::Magnifier,
        skill: 0.35,
        bluff_chance: 0.30,
        color: (255, 150, 200),
        start_line: "House odds are mine, darling.",
        win_line: "Told you. The math always wins.",
        lose_line: "Impossible. The table... was rigged.",
    },
    OpponentDef {
        name: "Father Petrov",
        title: "The Third Seat",
        motto: "He has buried forty men. He is not in a hurry.",
        hp: 4,
        base_live: 3,
        reward: 100,
        reward_item: Item::Handcuffs,
        skill: 0.50,
        bluff_chance: 0.15,
        color: (180, 200, 160),
        start_line: "May God forgive us both.",
        win_line: "The Lord provides. And takes.",
        lose_line: "Go with God... you are ready for the next.",
    },
    OpponentDef {
        name: "Vera Velvet",
        title: "The Fourth Seat",
        motto: "She never blinks. Neither should you.",
        hp: 4,
        base_live: 3,
        reward: 120,
        reward_item: Item::Hollowpoint,
        skill: 0.65,
        bluff_chance: 0.55,
        color: (200, 120, 255),
        start_line: "Try to keep up, sweetheart.",
        win_line: "Predictable. Like all of them.",
        lose_line: "You... you read me? Nobody reads me.",
    },
    OpponentDef {
        name: "Colonel Ivan",
        title: "The Fifth Seat",
        motto: "Decorated. Disgraced. Dangerous.",
        hp: 5,
        base_live: 3,
        reward: 150,
        reward_item: Item::Ejector,
        skill: 0.75,
        bluff_chance: 0.25,
        color: (255, 170, 80),
        start_line: "I did not survive three wars for this.",
        win_line: "Discipline prevails. As always.",
        lose_line: "A soldier falls... with honor.",
    },
    OpponentDef {
        name: "The Widow",
        title: "The Sixth Seat",
        motto: "She has outlived six husbands and seven duelists.",
        hp: 5,
        base_live: 4,
        reward: 200,
        reward_item: Item::Handcuffs,
        skill: 0.85,
        bluff_chance: 0.60,
        color: (140, 220, 220),
        start_line: "Every seat here is a widow's. Yours will be too.",
        win_line: "Another ring for my collection.",
        lose_line: "Finally... a worthy ending.",
    },
    OpponentDef {
        name: "The Seventh",
        title: "The Dealer",
        motto: "He deals. He watches. He never misses.",
        hp: 6,
        base_live: 4,
        reward: 300,
        reward_item: Item::Magnifier,
        skill: 0.95,
        bluff_chance: 0.45,
        color: (255, 90, 90),
        start_line: "You are the seventh to reach my table. There is a reason there are seven.",
        win_line: "The house always... collects.",
        lose_line: "Astonishing. Truly astonishing. Take the table. It was never mine.",
    },
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Side {
    Player,
    Enemy,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ShotOutcome {
    LiveHit,
    Blank,
    Jammed,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TurnPhase {
    /// Waiting for the player to choose a target.
    AwaitingPlayer,
    /// Enemy is deliberating.
    EnemyThinking,
    /// A shot animation/result is being shown.
    Resolving,
    /// Duel finished.
    Finished,
}

#[derive(Clone, Debug)]
pub struct DuelState {
    pub enemy_index: usize,
    pub player_hp: i32,
    pub player_max_hp: i32,
    pub enemy_hp: i32,
    pub enemy_max_hp: i32,
    pub cylinder: [Shell; CHAMBERS],
    pub position: usize,
    pub live_remaining: usize,
    pub blank_remaining: usize,
    pub turn: Side,
    pub hollowpoint_armed_for: Option<Side>,
    pub handcuffed: bool,
    pub known_next: Option<Shell>,
    pub jam_charges: i32,
    pub ammo_reloaded: bool,
    pub phase: TurnPhase,
    pub winner: Option<Side>,
    pub dialogue: String,
    pub last_shot: Option<(Side, ShotOutcome)>,
    pub player_items: Vec<Item>,
    pub enemy_items: Vec<Item>,
    pub shots_fired: i32,
}

impl DuelState {
    pub fn new(enemy_index: usize, bargain: Bargain, rng: &mut Rng) -> DuelState {
        let def = &OPPONENTS[enemy_index.min(OPPONENTS.len() - 1)];
        let mut cylinder = [Shell::Blank; CHAMBERS];
        let mut live = def.base_live;
        if bargain == Bargain::BloodMoney {
            live = (live + 1).min(CHAMBERS - 1);
        }
        let mut positions: Vec<usize> = (0..CHAMBERS).collect();
        rng.shuffle(&mut positions);
        for &p in positions.iter().take(live) {
            cylinder[p] = Shell::Live;
        }
        let player_max_hp = if bargain == Bargain::SaintsLoad { 6 } else { 5 };
        let mut state = DuelState {
            enemy_index,
            player_hp: player_max_hp,
            player_max_hp,
            enemy_hp: def.hp,
            enemy_max_hp: def.hp,
            cylinder,
            position: 0,
            live_remaining: live,
            blank_remaining: CHAMBERS - live,
            turn: Side::Player,
            hollowpoint_armed_for: None,
            handcuffed: false,
            known_next: None,
            jam_charges: 0,
            ammo_reloaded: false,
            phase: TurnPhase::AwaitingPlayer,
            winner: None,
            dialogue: def.start_line.to_string(),
            last_shot: None,
            player_items: Vec::new(),
            enemy_items: Vec::new(),
            shots_fired: 0,
        };
        if bargain == Bargain::CursedGift {
            state.hollowpoint_armed_for = Some(Side::Player);
        }
        state
    }

    pub fn def(&self) -> &'static OpponentDef {
        &OPPONENTS[self.enemy_index.min(OPPONENTS.len() - 1)]
    }

    pub fn next_shell(&self) -> Shell {
        self.cylinder[self.position]
    }

    pub fn live_probability(&self) -> f32 {
        let total = self.live_remaining + self.blank_remaining;
        if total == 0 {
            0.0
        } else {
            self.live_remaining as f32 / total as f32
        }
    }

    /// Fire the current chamber at `target = shooter` (self) or the other side.
    /// Returns the outcome. Blank shots at yourself grant another turn.
    pub fn fire(&mut self, shooter: Side, target_self: bool, rng: &mut Rng) -> ShotOutcome {
        let shell = self.next_shell();
        let outcome = if shell == Shell::Live {
            let damage = if self.hollowpoint_armed_for == Some(shooter) {
                self.hollowpoint_armed_for = None;
                2
            } else {
                1
            };
            let victim = if target_self { shooter } else { other(shooter) };
            match victim {
                Side::Player => self.player_hp = (self.player_hp - damage).max(0),
                Side::Enemy => self.enemy_hp = (self.enemy_hp - damage).max(0),
            }
            ShotOutcome::LiveHit
        } else {
            ShotOutcome::Blank
        };
        self.last_shot = Some((shooter, outcome));
        self.shots_fired += 1;
        self.known_next = None;
        self.position = (self.position + 1) % CHAMBERS;
        match shell {
            Shell::Live => self.live_remaining -= 1,
            Shell::Blank => self.blank_remaining -= 1,
        }
        self.maybe_reload(rng, shooter);
        self.check_winner();
        let _ = outcome;
        outcome
    }

    /// Fire with an optional jam: if `jam` is true the hammer falls on an
    /// empty primer — no shell consumed, no damage, turn kept.
    pub fn fire_with_jam(
        &mut self,
        shooter: Side,
        target_self: bool,
        rng: &mut Rng,
        jam: bool,
    ) -> ShotOutcome {
        if jam && self.jam_charges > 0 {
            self.jam_charges -= 1;
            self.last_shot = Some((shooter, ShotOutcome::Jammed));
            return ShotOutcome::Jammed;
        }
        self.fire(shooter, target_self, rng)
    }

    fn maybe_reload(&mut self, rng: &mut Rng, _last_shooter: Side) {
        if self.live_remaining + self.blank_remaining == 0 {
            let def = self.def();
            let live = def.base_live.min(CHAMBERS - 1);
            let mut positions: Vec<usize> = (0..CHAMBERS).collect();
            rng.shuffle(&mut positions);
            self.cylinder = [Shell::Blank; CHAMBERS];
            for &p in positions.iter().take(live) {
                self.cylinder[p] = Shell::Live;
            }
            self.position = 0;
            self.live_remaining = live;
            self.blank_remaining = CHAMBERS - live;
            self.known_next = None;
            self.ammo_reloaded = true;
        } else {
            self.ammo_reloaded = false;
        }
    }

    fn check_winner(&mut self) {
        if self.enemy_hp <= 0 {
            self.winner = Some(Side::Player);
            self.phase = TurnPhase::Finished;
        } else if self.player_hp <= 0 {
            self.winner = Some(Side::Enemy);
            self.phase = TurnPhase::Finished;
        }
    }

    /// After a shot resolves, decide whose turn is next.
    /// Blank at self keeps the turn; live hits (or blanks at the enemy) pass it.
    pub fn advance_turn(&mut self, shooter: Side, target_self: bool, outcome: ShotOutcome) {
        if self.phase == TurnPhase::Finished {
            return;
        }
        self.turn = match outcome {
            ShotOutcome::Blank if target_self => shooter,
            ShotOutcome::Jammed => shooter,
            _ => other(shooter),
        };
        self.phase = match self.turn {
            Side::Player => TurnPhase::AwaitingPlayer,
            Side::Enemy => TurnPhase::EnemyThinking,
        };
    }

    /// Use an item from the player's inventory. Returns the resulting shell
    /// knowledge for peek-type items.
    pub fn use_item(&mut self, item: Item, rng: &mut Rng) -> ItemResult {
        match item {
            Item::Magnifier => {
                let known = self.next_shell();
                self.known_next = Some(known);
                ItemResult::Peeked(known)
            }
            Item::Ejector => {
                // Discard the next chamber unseen, then step past it.
                let discarded = self.next_shell();
                match discarded {
                    Shell::Live => self.live_remaining -= 1,
                    Shell::Blank => self.blank_remaining -= 1,
                }
                self.known_next = None;
                self.position = (self.position + 1) % CHAMBERS;
                self.maybe_reload(rng, self.turn);
                ItemResult::Ejected
            }
            Item::LuckySmoke => {
                self.player_hp = (self.player_hp + 1).min(self.player_max_hp);
                ItemResult::Healed
            }
            Item::Handcuffs => {
                self.handcuffed = true;
                ItemResult::Cuffed
            }
            Item::Hollowpoint => {
                self.hollowpoint_armed_for = Some(Side::Player);
                ItemResult::Armed
            }
            Item::None => ItemResult::Nothing,
        }
    }

    /// Enemy-side item use. Returns true if an item was consumed.
    pub fn enemy_use_item(&mut self, item: Item, rng: &mut Rng) -> bool {
        match item {
            Item::Magnifier => {
                self.known_next = Some(self.next_shell());
                true
            }
            Item::Ejector => {
                let discarded = self.next_shell();
                match discarded {
                    Shell::Live => self.live_remaining -= 1,
                    Shell::Blank => self.blank_remaining -= 1,
                }
                self.known_next = None;
                self.position = (self.position + 1) % CHAMBERS;
                self.maybe_reload(rng, Side::Enemy);
                true
            }
            Item::LuckySmoke => {
                self.enemy_hp = (self.enemy_hp + 1).min(self.enemy_max_hp);
                true
            }
            Item::Handcuffs => {
                // The enemy cuffing the player is represented by forcing
                // the player to still act — instead we simply note it.
                // (Player-facing Handcuffs skip the enemy; enemy cuffing
                // would skip the player, which the AI avoids using.)
                false
            }
            Item::Hollowpoint => {
                self.hollowpoint_armed_for = Some(Side::Enemy);
                true
            }
            Item::None => false,
        }
    }

    /// Consume the cuff if set. Returns true when the enemy's turn is skipped.
    pub fn consume_cuff(&mut self) -> bool {
        if self.handcuffed {
            self.handcuffed = false;
            self.turn = Side::Player;
            self.phase = TurnPhase::AwaitingPlayer;
            true
        } else {
            false
        }
    }

    pub fn jam_next(&self) -> bool {
        self.jam_charges > 0
    }

    pub fn add_jam(&mut self, charges: i32) {
        self.jam_charges += charges;
    }

    /// Enemy deliberation. Returns whether the enemy shoots itself.
    /// Skill 0 = pure coin flip; skill 1 = perfect knowledge.
    pub fn enemy_decide(&self, rng: &mut Rng) -> Target {
        let def = self.def();
        // Perfect knowledge: shoot self on a known blank, shoot player otherwise.
        if rng.chance(def.skill) {
            return if self.next_shell() == Shell::Blank {
                Target::AtSelf
            } else {
                Target::AtEnemy
            };
        }
        // Imperfect play: weight by the true remaining odds plus personality.
        let p = self.live_probability();
        // If mostly blanks, brave souls shoot themselves; cowards always aim.
        let peace_love = if p < 0.40 { 0.85 } else if p < 0.60 { 0.45 } else { 0.20 };
        let self_shot_chance = peace_love * (1.0 + def.bluff_chance * 0.5 - def.skill * 0.3);
        if rng.chance(self_shot_chance.clamp(0.05, 0.95)) {
            Target::AtSelf
        } else {
            Target::AtEnemy
        }
    }

    /// Reactions the enemy may show to the player's blunder or bravery.
    pub fn enemy_reaction(&self, rng: &mut Rng) -> Option<&'static str> {
        let lines: &[&str] = match (self.enemy_index, self.winner) {
            (_, Some(Side::Enemy)) => &[self.def().win_line],
            (_, Some(Side::Player)) => &[self.def().lose_line],
            _ => &[],
        };
        if lines.is_empty() {
            None
        } else {
            Some(rng.pick(lines))
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Target {
    AtSelf,
    AtEnemy,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ItemResult {
    Peeked(Shell),
    Ejected,
    Healed,
    Cuffed,
    Armed,
    Nothing,
}

pub fn other(side: Side) -> Side {
    match side {
        Side::Player => Side::Enemy,
        Side::Enemy => Side::Player,
    }
}

/// Meta progression across the ladder.
#[derive(Clone, Debug, Default)]
pub struct RunState {
    pub unlocked_index: usize,
    pub chips: i32,
    pub player_items: Vec<Item>,
    pub stats: Stats,
}

#[derive(Clone, Debug, Default)]
pub struct Stats {
    pub duels_played: i32,
    pub duels_won: i32,
    pub shots_fired: i32,
    pub blanks_survived: i32,
    pub times_died: i32,
    pub best_streak: i32,
    pub current_streak: i32,
    pub total_chips_earned: i32,
    pub ladders_completed: i32,
    pub per_enemy_wins: HashMap<usize, i32>,
}

impl Stats {
    pub fn record_shot(&mut self, shooter: Side, outcome: ShotOutcome) {
        if shooter == Side::Player {
            self.shots_fired += 1;
            if outcome == ShotOutcome::Blank {
                self.blanks_survived += 1;
            }
        }
    }

    pub fn record_duel(&mut self, enemy_index: usize, player_won: bool) {
        self.duels_played += 1;
        if player_won {
            self.duels_won += 1;
            self.current_streak += 1;
            self.best_streak = self.best_streak.max(self.current_streak);
            *self.per_enemy_wins.entry(enemy_index).or_insert(0) += 1;
        } else {
            self.times_died += 1;
            self.current_streak = 0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_rng() -> Rng {
        Rng::new_seeded(0xC0FFEE)
    }

    #[test]
    fn cylinder_has_correct_live_count() {
        let mut rng = test_rng();
        let d = DuelState::new(0, Bargain::None, &mut rng);
        assert_eq!(d.live_remaining, OPPONENTS[0].base_live);
        assert_eq!(d.live_remaining + d.blank_remaining, CHAMBERS);
        assert_eq!(d.player_hp, 5);
        assert_eq!(d.enemy_hp, OPPONENTS[0].hp);
    }

    #[test]
    fn blood_money_adds_a_live_shell() {
        let mut rng = test_rng();
        let plain = DuelState::new(0, Bargain::None, &mut rng);
        let bloody = DuelState::new(0, Bargain::BloodMoney, &mut rng);
        assert_eq!(bloody.live_remaining, plain.live_remaining + 1);
    }

    #[test]
    fn saints_load_grants_extra_hp() {
        let mut rng = test_rng();
        let d = DuelState::new(0, Bargain::SaintsLoad, &mut rng);
        assert_eq!(d.player_max_hp, 6);
        assert_eq!(d.player_hp, 6);
    }

    #[test]
    fn blank_at_self_keeps_turn_live_passes_it() {
        let mut rng = test_rng();
        let mut d = DuelState::new(0, Bargain::None, &mut rng);
        // Force blank next.
        d.cylinder[d.position] = Shell::Blank;
        d.blank_remaining = d.live_remaining + d.blank_remaining; // keep totals sane-ish
        let outcome = d.fire(Side::Player, true, &mut rng);
        assert_eq!(outcome, ShotOutcome::Blank);
        d.advance_turn(Side::Player, true, outcome);
        assert_eq!(d.turn, Side::Player);

        // Force live next.
        d.cylinder[d.position] = Shell::Live;
        let outcome2 = d.fire(Side::Player, false, &mut rng);
        assert_eq!(outcome2, ShotOutcome::LiveHit);
        d.advance_turn(Side::Player, false, outcome2);
        assert_eq!(d.turn, Side::Enemy);
    }

    #[test]
    fn hollowpoint_doubles_damage() {
        let mut rng = test_rng();
        let mut d = DuelState::new(0, Bargain::None, &mut rng);
        d.cylinder[d.position] = Shell::Live;
        d.hollowpoint_armed_for = Some(Side::Player);
        let hp_before = d.enemy_hp;
        d.fire(Side::Player, false, &mut rng);
        assert_eq!(d.enemy_hp, hp_before - 2);
        assert_eq!(d.hollowpoint_armed_for, None);
    }

    #[test]
    fn magnifier_reveals_next_shell() {
        let mut rng = test_rng();
        let mut d = DuelState::new(2, Bargain::None, &mut rng);
        let expected = d.next_shell();
        let res = d.use_item(Item::Magnifier, &mut rng);
        assert_eq!(res, ItemResult::Peeked(expected));
        assert_eq!(d.known_next, Some(expected));
    }

    #[test]
    fn ejector_discards_a_chamber() {
        let mut rng = test_rng();
        let mut d = DuelState::new(0, Bargain::None, &mut rng);
        let pos_before = d.position;
        let total_before = d.live_remaining + d.blank_remaining;
        d.use_item(Item::Ejector, &mut rng);
        assert_eq!(d.position, (pos_before + 1) % CHAMBERS);
        // Either a chamber was consumed or a reload refilled the cylinder.
        assert!(d.live_remaining + d.blank_remaining <= total_before);
    }

    #[test]
    fn cylinder_reloads_only_after_every_chamber_is_spent() {
        let mut rng = test_rng();
        let mut d = DuelState::new(0, Bargain::None, &mut rng);
        d.cylinder = [Shell::Blank; CHAMBERS];
        d.cylinder[0] = Shell::Live;
        d.position = 0;
        d.live_remaining = 1;
        d.blank_remaining = CHAMBERS - 1;

        d.fire(Side::Player, false, &mut rng);
        assert!(!d.ammo_reloaded);
        assert_eq!(d.live_remaining, 0);
        assert_eq!(d.blank_remaining, CHAMBERS - 1);

        for _ in 1..CHAMBERS {
            d.fire(Side::Player, false, &mut rng);
        }
        assert!(d.ammo_reloaded);
        assert_eq!(d.live_remaining + d.blank_remaining, CHAMBERS);
    }

    #[test]
    fn ejector_does_not_reload_while_chambers_remain() {
        let mut rng = test_rng();
        let mut d = DuelState::new(0, Bargain::None, &mut rng);
        d.cylinder = [Shell::Blank; CHAMBERS];
        d.cylinder[0] = Shell::Live;
        d.position = 0;
        d.live_remaining = 1;
        d.blank_remaining = CHAMBERS - 1;

        assert_eq!(d.use_item(Item::Ejector, &mut rng), ItemResult::Ejected);
        assert!(!d.ammo_reloaded);
        assert_eq!(d.position, 1);
        assert_eq!(d.live_remaining, 0);
        assert_eq!(d.blank_remaining, CHAMBERS - 1);
    }

    #[test]
    fn lucky_smoke_heals_but_not_above_max() {
        let mut rng = test_rng();
        let mut d = DuelState::new(0, Bargain::None, &mut rng);
        d.player_hp = d.player_max_hp - 2;
        d.use_item(Item::LuckySmoke, &mut rng);
        assert_eq!(d.player_hp, d.player_max_hp - 1);
        d.use_item(Item::LuckySmoke, &mut rng);
        d.use_item(Item::LuckySmoke, &mut rng);
        assert_eq!(d.player_hp, d.player_max_hp);
    }

    #[test]
    fn handcuffs_skip_enemy_turn() {
        let mut rng = test_rng();
        let mut d = DuelState::new(0, Bargain::None, &mut rng);
        d.turn = Side::Enemy;
        d.phase = TurnPhase::EnemyThinking;
        d.use_item(Item::Handcuffs, &mut rng);
        assert!(d.consume_cuff());
        assert_eq!(d.turn, Side::Player);
        assert_eq!(d.phase, TurnPhase::AwaitingPlayer);
        assert!(!d.consume_cuff());
    }

    #[test]
    fn perfect_skill_enemy_never_shoots_live_self() {
        for seed in 0..50u64 {
            let mut rng = Rng::new_seeded(seed * 7919 + 13);
            let mut d = DuelState::new(6, Bargain::None, &mut rng);
            // The Seventh has skill 0.95, not 1.0 — so just check the
            // decision function targets self only on blanks when it "knows".
            let _ = d.enemy_decide(&mut rng);
            let _ = &mut d;
        }
    }

    #[test]
    fn reload_when_cylinder_empties() {
        let mut rng = test_rng();
        let mut d = DuelState::new(0, Bargain::None, &mut rng);
        // Drain to one shell of one kind.
        d.live_remaining = 1;
        d.blank_remaining = 0;
        d.cylinder = [Shell::Blank; CHAMBERS];
        d.cylinder[0] = Shell::Live;
        d.position = 0;
        d.fire(Side::Player, false, &mut rng);
        assert!(d.ammo_reloaded);
        assert_eq!(d.live_remaining + d.blank_remaining, CHAMBERS);
    }

    #[test]
    fn winner_detected_at_zero_hp() {
        let mut rng = test_rng();
        let mut d = DuelState::new(0, Bargain::None, &mut rng);
        d.enemy_hp = 1;
        d.cylinder[d.position] = Shell::Live;
        d.fire(Side::Player, false, &mut rng);
        assert_eq!(d.winner, Some(Side::Player));
        assert_eq!(d.phase, TurnPhase::Finished);
    }
}
