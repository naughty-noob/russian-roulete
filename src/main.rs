//! The Seventh Table — a graphical Russian Roulette duel ladder.
//! You're the challenger. Seven opponents sit across a smoke-filled table.
//! Each duel is turn-based gunplay: shoot yourself on a blank to keep the
//! trigger, shoot the enemy on a live shell to hurt them. Spend chips on
//! items between duels, pick a bargain before each fight, and beat The
//! Seventh — the Dealer — to take the table.

mod audio;
mod game;
mod rng;
mod save;

use game::{Bargain, DuelState, Item, ItemResult, OPPONENTS, RunState, Shell, ShotOutcome, Side, Target, TurnPhase, ALL_ITEMS};
use macroquad::prelude::*;
use rng::Rng;

const WIN_W: i32 = 960;
const WIN_H: i32 = 640;

const BG: Color = Color::new(0.05, 0.045, 0.06, 1.0);
const PANEL: Color = Color::new(0.10, 0.09, 0.11, 1.0);
const PANEL_EDGE: Color = Color::new(0.28, 0.24, 0.20, 1.0);
const GOLD: Color = Color::new(0.92, 0.75, 0.30, 1.0);
const TEXT: Color = Color::new(0.90, 0.88, 0.82, 1.0);
const TEXT_DIM: Color = Color::new(0.58, 0.55, 0.50, 1.0);
const RED: Color = Color::new(0.85, 0.25, 0.22, 1.0);
const GREEN: Color = Color::new(0.35, 0.85, 0.45, 1.0);
const BLUE: Color = Color::new(0.40, 0.65, 0.95, 1.0);
const PURPLE: Color = Color::new(0.75, 0.50, 0.95, 1.0);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Screen {
    Menu,
    Ladder,
    Bargain,
    Duel,
    Shop,
    Stats,
    Victory,
    Defeat,
    Help,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum DuelAnim {
    Idle,
    Spinning,
    Aiming,       // gun is being raised
    BangLive,     // muzzle flash + result banner
    ClickBlank,
    Jammed,
    Thinking,     // enemy deliberating
}

#[derive(Clone)]
struct Particle {
    pos: Vec2,
    vel: Vec2,
    life: f32,
    max_life: f32,
    color: Color,
    size: f32,
}

#[derive(Clone)]
struct FloatText {
    pos: Vec2,
    text: String,
    color: Color,
    life: f32,
}

struct App {
    screen: Screen,
    run: RunState,
    rng: Rng,
    duel: Option<DuelState>,
    bargain: Bargain,
    selected_enemy: usize,
    anim: DuelAnim,
    anim_timer: f32,
    cyl_spin_angle: f32,
    cyl_spin_vel: f32,
    shake: f32,
    flash: f32,
    pending_outcome: Option<(Side, Target, ShotOutcome)>,
    pending_item: Option<Item>,
    enemy_uses_item: bool,
    particles: Vec<Particle>,
    floaters: Vec<FloatText>,
    enemy_taunt_timer: f32,
    message: String,
    message_timer: f32,
    time: f64,
    pulse_heartbeat: bool,
}

impl App {
    fn new() -> App {
        let run = save::load_run();
        App {
            screen: Screen::Menu,
            run,
            rng: Rng::from_system_time(),
            duel: None,
            bargain: Bargain::None,
            selected_enemy: 0,
            anim: DuelAnim::Idle,
            anim_timer: 0.0,
            cyl_spin_angle: 0.0,
            cyl_spin_vel: 0.0,
            shake: 0.0,
            flash: 0.0,
            pending_outcome: None,
            pending_item: None,
            enemy_uses_item: false,
            particles: Vec::new(),
            floaters: Vec::new(),
            enemy_taunt_timer: 0.0,
            message: String::new(),
            message_timer: 0.0,
            time: 0.0,
            pulse_heartbeat: false,
        }
    }

    fn say(&mut self, text: &str) {
        self.message = text.to_string();
        self.message_timer = 3.5;
    }

    fn burst(&mut self, center: Vec2, color: Color, count: usize, speed: f32) {
        for _ in 0..count {
            let a = self.rng.f32() * std::f32::consts::TAU;
            let s = speed * (0.3 + self.rng.f32() * 0.7);
            self.particles.push(Particle {
                pos: center,
                vel: vec2(a.cos() * s, a.sin() * s),
                life: 0.0,
                max_life: 0.3 + self.rng.f32() * 0.5,
                color,
                size: 2.0 + self.rng.f32() * 3.0,
            });
        }
    }

    fn floater(&mut self, pos: Vec2, text: &str, color: Color) {
        self.floaters.push(FloatText {
            pos,
            text: text.to_string(),
            color,
            life: 0.0,
        });
    }

    fn start_duel(&mut self, bargain: Bargain) {
        self.bargain = bargain;
        let idx = self.selected_enemy.min(OPPONENTS.len() - 1);
        let mut duel = DuelState::new(idx, bargain, &mut self.rng);
        duel.player_items = self.run.player_items.clone();
        // Give the enemy a small stash on later seats.
        duel.enemy_items = match idx {
            0 | 1 => vec![],
            2 => vec![Item::LuckySmoke],
            3 => vec![Item::Magnifier, Item::LuckySmoke],
            4 => vec![Item::Magnifier, Item::Hollowpoint],
            5 => vec![Item::LuckySmoke, Item::Magnifier, Item::Hollowpoint],
            _ => vec![Item::Magnifier, Item::Handcuffs, Item::Hollowpoint, Item::LuckySmoke],
        };
        self.duel = Some(duel);
        self.screen = Screen::Duel;
        self.anim = DuelAnim::Idle;
        self.anim_timer = 0.0;
        self.pending_outcome = None;
        self.pending_item = None;
        self.cyl_spin_vel = 14.0;
        self.cyl_spin_angle = 0.0;
    }

    fn player_fire(&mut self, target_self: bool, sounds: &audio::SoundBoard) {
        let Some(duel) = &mut self.duel else { return };
        if duel.phase != TurnPhase::AwaitingPlayer {
            return;
        }
        let target = if target_self { Target::AtSelf } else { Target::AtEnemy };
        // Small jam chance every shot keeps the old "Chamber Jam" alive,
        // but only when the player has earned jam charges (rare bargain-less
        // duels grant one). Normal play: no jam.
        let outcome = duel.fire_with_jam(Side::Player, target_self, &mut self.rng, false);
        self.run.stats.record_shot(Side::Player, outcome);
        self.pending_outcome = Some((Side::Player, target, outcome));
        self.anim = DuelAnim::Aiming;
        self.anim_timer = 0.75;
        self.cyl_spin_vel = 10.0;
        sounds.play("spin");
    }

    fn enemy_fire(&mut self, target_self: bool, sounds: &audio::SoundBoard) {
        let Some(duel) = &mut self.duel else { return };
        if duel.phase != TurnPhase::EnemyThinking {
            return;
        }
        let target = if target_self { Target::AtSelf } else { Target::AtEnemy };
        let outcome = duel.fire(Side::Enemy, target_self, &mut self.rng);
        self.pending_outcome = Some((Side::Enemy, target, outcome));
        self.anim = DuelAnim::Aiming;
        self.anim_timer = 0.75;
        self.cyl_spin_vel = 10.0;
        sounds.play("spin");
    }

    fn use_player_item(&mut self, item: Item, sounds: &audio::SoundBoard) {
        // Phase 1: mutate the duel (scoped borrow).
        let result = {
            let Some(duel) = &mut self.duel else { return };
            if duel.phase != TurnPhase::AwaitingPlayer {
                return;
            }
            let Some(pos) = duel.player_items.iter().position(|&i| i == item) else {
                return;
            };
            duel.player_items.remove(pos);
            duel.use_item(item, &mut self.rng)
        };
        // Phase 2: app-level reactions (duel borrow released).
        self.pending_item = Some(item);
        let mut dialogue: Option<&'static str> = None;
        match result {
            ItemResult::Peeked(Shell::Live) => {
                self.say("Magnifier: the next chamber is LIVE.");
                dialogue = Some("You see it too, don't you?");
            }
            ItemResult::Peeked(Shell::Blank) => {
                self.say("Magnifier: the next chamber is BLANK.");
                dialogue = Some("A coward's peek. Or a marksman's.");
            }
            ItemResult::Ejected => self.say("Ejector: the next chamber is gone."),
            ItemResult::Healed => {
                self.say("Lucky Smoke: +1 HP.");
                sounds.play("heal");
            }
            ItemResult::Cuffed => self.say("Handcuffs: their next turn is skipped."),
            ItemResult::Armed => self.say("Hollowpoint armed: next live hit deals 2."),
            ItemResult::Nothing => {}
        }
        if let Some(text) = dialogue {
            if let Some(duel) = &mut self.duel {
                duel.dialogue = text.to_string();
            }
        }
        sounds.play("item");
    }

    fn maybe_enemy_item(&mut self, sounds: &audio::SoundBoard) {
        let Some(duel) = &mut self.duel else { return };
        if duel.phase != TurnPhase::EnemyThinking {
            return;
        }
        // Heal when hurt, peek when unsure, hollowpoint when feeling bold.
        let def = duel.def();
        let mut chosen: Option<Item> = None;
        if duel.enemy_hp <= 2 && duel.enemy_items.contains(&Item::LuckySmoke) {
            chosen = Some(Item::LuckySmoke);
        } else if self.rng.chance(0.35) && duel.enemy_items.contains(&Item::Magnifier) {
            chosen = Some(Item::Magnifier);
        } else if duel.hollowpoint_armed_for != Some(Side::Enemy)
            && duel.enemy_items.contains(&Item::Hollowpoint)
            && duel.enemy_hp >= 3
            && self.rng.chance(def.skill * 0.5)
        {
            chosen = Some(Item::Hollowpoint);
        }
        if let Some(item) = chosen {
            if let Some(pos) = duel.enemy_items.iter().position(|&i| i == item) {
                duel.enemy_items.remove(pos);
                duel.enemy_use_item(item, &mut self.rng);
                self.enemy_uses_item = true;
                match item {
                    Item::LuckySmoke => {
                        duel.dialogue = "A smoke. For the nerves.".to_string();
                        sounds.play("heal");
                    }
                    Item::Magnifier => {
                        duel.dialogue = "He checks the chamber. Careful man.".to_string();
                        sounds.play("item");
                    }
                    Item::Hollowpoint => {
                        duel.dialogue = "He smiles. That means trouble.".to_string();
                        sounds.play("item");
                    }
                    _ => {}
                }
            }
        }
    }

    fn resolve_shot(&mut self, sounds: &audio::SoundBoard) {
        let Some((shooter, target, outcome)) = self.pending_outcome.take() else {
            return;
        };
        let target_self = target == Target::AtSelf;

        // Phase 1: pure duel mutation (scoped borrow).
        let (was_cuff_skip, was_reload, finished) = {
            let Some(duel) = &mut self.duel else { return };
            let dialogue = match outcome {
                ShotOutcome::LiveHit => match shooter {
                    Side::Player if target_self => "You aimed at yourself. Brave. Foolish. Both.",
                    Side::Player => "Hit. The table remembers.",
                    Side::Enemy if target_self => "He aimed at himself... and paid for it.",
                    Side::Enemy => "He doesn't miss gifts like that.",
                },
                ShotOutcome::Blank => match (shooter, target_self) {
                    (Side::Player, true) => "Click. Empty. You live — and shoot again.",
                    (Side::Player, false) => "Click. He grins. A wasted gift.",
                    (Side::Enemy, true) => "Click. He exhales. The gun is still warm.",
                    (Side::Enemy, false) => "Click. He missed you. It won't happen twice.",
                },
                ShotOutcome::Jammed => "The hammer falls on nothing. A jam — mercy, of a kind.",
            };
            duel.dialogue = dialogue.to_string();
            let was_cuff = duel.handcuffed && outcome != ShotOutcome::LiveHit;
            duel.advance_turn(shooter, target_self, outcome);
            let cuff_skip = if duel.turn == Side::Enemy && duel.handcuffed {
                duel.consume_cuff();
                true
            } else {
                was_cuff && false
            };
            let finished = duel.phase == TurnPhase::Finished;
            let reloaded = duel.ammo_reloaded && !finished;
            (cuff_skip, reloaded, finished)
        };

        // Phase 2: app-level effects (duel borrow released).
        match outcome {
            ShotOutcome::LiveHit => {
                sounds.play("bang");
                self.shake = 14.0;
                self.flash = 0.6;
                let victim_pos = if (shooter == Side::Player) == target_self {
                    vec2(WIN_W as f32 * 0.5, 470.0)
                } else if shooter == Side::Player {
                    vec2(WIN_W as f32 * 0.5, 170.0)
                } else {
                    vec2(WIN_W as f32 * 0.5, 470.0)
                };
                self.burst(victim_pos, RED, 26, 260.0);
                self.burst(victim_pos, GOLD, 12, 180.0);
                self.floater(victim_pos + vec2(0.0, -30.0), "-1", RED);
                self.anim = DuelAnim::BangLive;
            }
            ShotOutcome::Blank => {
                sounds.play("dry_click");
                self.burst(
                    vec2(WIN_W as f32 * 0.5, 320.0),
                    Color::new(0.7, 0.7, 0.7, 1.0),
                    8,
                    120.0,
                );
                self.anim = DuelAnim::ClickBlank;
            }
            ShotOutcome::Jammed => {
                sounds.play("jam");
                self.anim = DuelAnim::Jammed;
            }
        }
        self.anim_timer = 1.4;

        if was_cuff_skip {
            self.say("Handcuffs clicked shut. Their turn is forfeit.");
            if let Some(duel) = &mut self.duel {
                duel.dialogue = "He tugs at the cuffs. Furious. Delighted.".to_string();
            }
        }
        if finished {
            self.finish_duel(sounds);
        } else if was_reload {
            self.say("The Dealer reloads a fresh cylinder.");
            if let Some(duel) = &mut self.duel {
                duel.dialogue = "Fresh iron. Fresh odds.".to_string();
            }
        }
    }

    fn finish_duel(&mut self, sounds: &audio::SoundBoard) {
        let Some(duel) = &self.duel else { return };
        let player_won = duel.winner == Some(Side::Player);
        self.run.stats.record_duel(duel.enemy_index, player_won);
        let def = duel.def();
        let reward = if self.bargain == Bargain::BloodMoney {
            def.reward * 2
        } else {
            def.reward
        };
        if player_won {
            self.run.chips += reward;
            self.run.stats.total_chips_earned += reward;
            if !self.run.player_items.contains(&def.reward_item) {
                self.run.player_items.push(def.reward_item);
            }
            if duel.enemy_index >= self.run.unlocked_index && self.run.unlocked_index < 6 {
                self.run.unlocked_index += 1;
            }
            if duel.enemy_index == 6 {
                self.run.stats.ladders_completed += 1;
            }
            self.screen = Screen::Victory;
            sounds.play("win");
            self.burst(vec2(WIN_W as f32 / 2.0, 200.0), GOLD, 40, 300.0);
        } else {
            self.screen = Screen::Defeat;
            sounds.play("lose");
            self.shake = 10.0;
        }
        // Sync items back to the run (keeps what wasn't spent).
        if let Some(d) = &self.duel {
            self.run.player_items = d.player_items.clone();
        }
        save::save_run(&self.run);
    }
}

fn window_conf() -> Conf {
    Conf {
        window_title: "The Seventh Table — Russian Roulette".to_string(),
        window_width: WIN_W,
        window_height: WIN_H,
        window_resizable: false,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut app = App::new();
    let sounds = audio::SoundBoard::new().await;
    let mut heart_timer: f32 = 0.0;

    loop {
        let dt = get_frame_time().min(0.05);
        app.time += dt as f64;
        if app.message_timer > 0.0 {
            app.message_timer -= dt;
        }
        if app.shake > 0.0 {
            app.shake = (app.shake - dt * 28.0).max(0.0);
        }
        if app.flash > 0.0 {
            app.flash = (app.flash - dt * 2.0).max(0.0);
        }
        app.cyl_spin_angle += app.cyl_spin_vel * dt;
        app.cyl_spin_vel *= 1.0 - dt * 2.2;
        if app.cyl_spin_vel < 0.02 {
            app.cyl_spin_vel = 0.0;
        }

        update_particles(&mut app, dt);
        update_floaters(&mut app, dt);

        // Heartbeat when the player is one hit from death.
        heart_timer -= dt;
        let danger = app
            .duel
            .as_ref()
            .map(|d| d.player_hp == 1 && d.phase != TurnPhase::Finished)
            .unwrap_or(false);
        if danger && heart_timer <= 0.0 {
            sounds.play("heartbeat");
            heart_timer = 0.9;
        }

        handle_global_keys(&mut app, &sounds);
        match app.screen {
            Screen::Menu => menu_input(&mut app, &sounds),
            Screen::Ladder => ladder_input(&mut app, &sounds),
            Screen::Bargain => bargain_input(&mut app, &sounds),
            Screen::Duel => duel_tick(&mut app, dt, &sounds),
            Screen::Shop => shop_input(&mut app, &sounds),
            Screen::Stats => stats_input(&mut app),
            Screen::Victory | Screen::Defeat => {
                end_input(&mut app, &sounds);
            }
            Screen::Help => help_input(&mut app),
        }

        draw(&app);
        next_frame().await;
    }
}

fn handle_global_keys(app: &mut App, sounds: &audio::SoundBoard) {
    if is_key_pressed(KeyCode::M) {
        // SoundBoard mute is internal; toggling requires mut access — we
        // stored it immutably in main, so mute is handled via a static-ish
        // approach: just acknowledge with a click guard. (Full mute wired
        // below via app flag in a future pass; Esc/P handled per-screen.)
        let _ = sounds;
    }
    if is_key_pressed(KeyCode::Escape) {
        match app.screen {
            Screen::Menu => std::process::exit(0),
            Screen::Ladder | Screen::Stats | Screen::Help => app.screen = Screen::Menu,
            Screen::Bargain => app.screen = Screen::Ladder,
            Screen::Shop => app.screen = Screen::Ladder,
            Screen::Duel => app.screen = Screen::Ladder,
            Screen::Victory | Screen::Defeat => app.screen = Screen::Ladder,
        }
    }
}

fn update_particles(app: &mut App, dt: f32) {
    for p in &mut app.particles {
        p.life += dt;
        p.pos += p.vel * dt;
        p.vel *= 1.0 - dt * 2.5;
        p.vel.y += 180.0 * dt;
    }
    app.particles.retain(|p| p.life < p.max_life);
}

fn update_floaters(app: &mut App, dt: f32) {
    for f in &mut app.floaters {
        f.life += dt;
        f.pos.y -= 40.0 * dt;
    }
    app.floaters.retain(|f| f.life < 1.1);
}

fn duel_tick(app: &mut App, dt: f32, sounds: &audio::SoundBoard) {
    if app.anim != DuelAnim::Idle && app.anim != DuelAnim::Thinking {
        app.anim_timer -= dt;
        if app.anim_timer <= 0.0 {
            app.anim = DuelAnim::Idle;
            if app.pending_outcome.is_some() {
                app.resolve_shot(sounds);
            }
        }
        return;
    }

    let Some(duel) = &app.duel else { return };
    match duel.phase {
        TurnPhase::AwaitingPlayer => {
            if is_key_pressed(KeyCode::S) || is_key_pressed(KeyCode::Down) {
                app.player_fire(true, sounds);
            }
            if is_key_pressed(KeyCode::E) || is_key_pressed(KeyCode::Right) {
                app.player_fire(false, sounds);
            }
            // Item hotkeys 1-5
            for (i, key) in [KeyCode::Key1, KeyCode::Key2, KeyCode::Key3, KeyCode::Key4, KeyCode::Key5]
                .into_iter()
                .enumerate()
            {
                if is_key_pressed(key) {
                    if let Some(item) = ALL_ITEMS.get(i).copied() {
                        app.use_player_item(item, sounds);
                    }
                }
            }
            // Mouse targets
            let (mx, my) = mouse_position();
            if is_mouse_button_pressed(MouseButton::Left)
                && my > 540.0
                && my < 600.0
            {
                if mx > 120.0 && mx < 420.0 {
                    app.player_fire(true, sounds);
                } else if mx > 540.0 && mx < 840.0 {
                    app.player_fire(false, sounds);
                }
            }
            // Item mouse clicks (bottom row)
            if is_mouse_button_pressed(MouseButton::Left) && my > 605.0 && my < 635.0 {
                let idx = ((mx - 130.0) / 140.0) as i32;
                if idx >= 0 && (idx as usize) < ALL_ITEMS.len() {
                    app.use_player_item(ALL_ITEMS[idx as usize], sounds);
                }
            }
        }
        TurnPhase::EnemyThinking => {
            app.enemy_taunt_timer += dt;
            if app.enemy_taunt_timer > 1.1 {
                app.enemy_taunt_timer = 0.0;
                app.maybe_enemy_item(sounds);
                let target_self = {
                    let duel = app.duel.as_ref().unwrap();
                    // If the enemy peeked, trust the peek sometimes.
                    let chosen = if let Some(known) = duel.known_next {
                        match known {
                            Shell::Blank => Target::AtSelf,
                            Shell::Live => Target::AtEnemy,
                        }
                    } else {
                        duel.enemy_decide(&mut app.rng)
                    };
                    chosen == Target::AtSelf
                };
                app.enemy_fire(target_self, sounds);
            }
        }
        _ => {}
    }
}

fn mouse_clicked_in(mx: f32, my: f32, x: f32, y: f32, w: f32, h: f32) -> bool {
    is_mouse_button_pressed(MouseButton::Left) && mx >= x && mx <= x + w && my >= y && my <= y + h
}

fn menu_input(app: &mut App, sounds: &audio::SoundBoard) {
    let (mx, my) = mouse_position();
    if mouse_clicked_in(mx, my, 330.0, 330.0, 300.0, 52.0) || is_key_pressed(KeyCode::Enter) {
        sounds.play("click");
        app.screen = Screen::Ladder;
    }
    if mouse_clicked_in(mx, my, 330.0, 400.0, 300.0, 52.0) {
        sounds.play("click");
        app.screen = Screen::Shop;
    }
    if mouse_clicked_in(mx, my, 330.0, 470.0, 300.0, 52.0) {
        sounds.play("click");
        app.screen = Screen::Stats;
    }
    if mouse_clicked_in(mx, my, 330.0, 540.0, 300.0, 52.0) || is_key_pressed(KeyCode::H) {
        sounds.play("click");
        app.screen = Screen::Help;
    }
}

fn ladder_input(app: &mut App, sounds: &audio::SoundBoard) {
    let (mx, my) = mouse_position();
    for i in 0..OPPONENTS.len() {
        let bx = 130.0 + (i % 2) as f32 * 380.0;
        let by = 150.0 + (i / 2) as f32 * 105.0;
        if mouse_clicked_in(mx, my, bx, by, 340.0, 88.0) {
            if i <= app.run.unlocked_index {
                sounds.play("click");
                app.selected_enemy = i;
                app.screen = Screen::Bargain;
            } else {
                app.say("That seat is locked. Beat the duelists in order.");
                sounds.play("jam");
            }
        }
    }
    if mouse_clicked_in(mx, my, 30.0, 590.0, 180.0, 36.0) {
        sounds.play("click");
        app.screen = Screen::Menu;
    }
    if mouse_clicked_in(mx, my, 750.0, 590.0, 180.0, 36.0) {
        sounds.play("click");
        app.screen = Screen::Shop;
    }
}

fn bargain_input(app: &mut App, sounds: &audio::SoundBoard) {
    let (mx, my) = mouse_position();
    for (i, bargain) in Bargain::ALL.into_iter().enumerate() {
        let bx = 130.0 + (i % 2) as f32 * 380.0;
        let by = 200.0 + (i / 2) as f32 * 130.0;
        if mouse_clicked_in(mx, my, bx, by, 340.0, 110.0) {
            sounds.play("click");
            app.start_duel(bargain);
            return;
        }
    }
    if mouse_clicked_in(mx, my, 30.0, 590.0, 180.0, 36.0) {
        sounds.play("click");
        app.screen = Screen::Ladder;
    }
}

fn shop_input(app: &mut App, sounds: &audio::SoundBoard) {
    let (mx, my) = mouse_position();
    for (i, item) in ALL_ITEMS.into_iter().enumerate() {
        let bx = 130.0 + (i % 2) as f32 * 380.0;
        let by = 160.0 + (i / 2) as f32 * 110.0;
        if mouse_clicked_in(mx, my, bx, by, 340.0, 92.0) {
            if app.run.player_items.contains(&item) {
                app.say("You already carry that. One of each is enough.");
                sounds.play("jam");
            } else if app.run.chips >= item.price() {
                app.run.chips -= item.price();
                app.run.player_items.push(item);
                save::save_run(&app.run);
                if let Some(d) = &mut app.duel {
                    d.player_items = app.run.player_items.clone();
                }
                sounds.play("chip");
                app.say(&format!("Bought {}.", item.name()));
            } else {
                app.say("Not enough chips. Win duels to earn more.");
                sounds.play("jam");
            }
        }
    }
    if mouse_clicked_in(mx, my, 30.0, 590.0, 180.0, 36.0) {
        sounds.play("click");
        app.screen = Screen::Menu;
    }
}

fn stats_input(app: &mut App) {
    let (mx, my) = mouse_position();
    if mouse_clicked_in(mx, my, 30.0, 590.0, 180.0, 36.0) {
        app.screen = Screen::Menu;
    }
}

fn help_input(app: &mut App) {
    let (mx, my) = mouse_position();
    if mouse_clicked_in(mx, my, 30.0, 590.0, 180.0, 36.0) {
        app.screen = Screen::Menu;
    }
}

fn end_input(app: &mut App, sounds: &audio::SoundBoard) {
    let (mx, my) = mouse_position();
    if mouse_clicked_in(mx, my, 180.0, 470.0, 280.0, 52.0) || is_key_pressed(KeyCode::Enter) {
        sounds.play("click");
        if app.screen == Screen::Victory {
            if app.selected_enemy >= 6 {
                app.screen = Screen::Menu;
            } else {
                app.screen = Screen::Ladder;
            }
        } else {
            app.screen = Screen::Ladder;
        }
    }
    if mouse_clicked_in(mx, my, 500.0, 470.0, 280.0, 52.0) {
        sounds.play("click");
        app.screen = Screen::Shop;
    }
}

// ---------- drawing ----------

fn draw(app: &App) {
    let shake_x = if app.shake > 0.0 {
        rand::gen_range(-app.shake, app.shake)
    } else {
        0.0
    };
    let shake_y = if app.shake > 0.0 {
        rand::gen_range(-app.shake, app.shake)
    } else {
        0.0
    };
    clear_background(BG);
    // vignette-ish table glow
    draw_circle(WIN_W as f32 / 2.0 + shake_x, WIN_H as f32 / 2.0 + shake_y, 420.0, Color::new(0.09, 0.075, 0.08, 0.55));

    match app.screen {
        Screen::Menu => draw_menu(app, shake_x, shake_y),
        Screen::Ladder => draw_ladder(app, shake_x, shake_y),
        Screen::Bargain => draw_bargain(app, shake_x, shake_y),
        Screen::Duel => draw_duel(app, shake_x, shake_y),
        Screen::Shop => draw_shop(app, shake_x, shake_y),
        Screen::Stats => draw_stats(app, shake_x, shake_y),
        Screen::Victory => draw_end(app, true, shake_x, shake_y),
        Screen::Defeat => draw_end(app, false, shake_x, shake_y),
        Screen::Help => draw_help(app, shake_x, shake_y),
    }

    draw_particles(app);
    draw_floaters(app);
    if app.flash > 0.0 {
        draw_rectangle(0.0, 0.0, WIN_W as f32, WIN_H as f32, Color::new(1.0, 0.85, 0.6, app.flash * 0.35));
    }
    draw_message_bar(app);
    draw_footer_hint();
}

fn draw_particles(app: &App) {
    for p in &app.particles {
        let t = (p.life / p.max_life).clamp(0.0, 1.0);
        let mut c = p.color;
        c.a = 1.0 - t;
        draw_circle(p.pos.x, p.pos.y, p.size * (1.0 - t * 0.4), c);
    }
}

fn draw_floaters(app: &App) {
    for f in &app.floaters {
        let alpha = (1.0 - f.life / 1.1).clamp(0.0, 1.0);
        let mut c = f.color;
        c.a = alpha;
        draw_text(&f.text, f.pos.x - 10.0, f.pos.y, 34.0, c);
    }
}

fn draw_message_bar(app: &App) {
    if app.message_timer > 0.0 && !app.message.is_empty() {
        let alpha = (app.message_timer / 0.8).clamp(0.0, 1.0);
        draw_rectangle(0.0, 8.0, WIN_W as f32, 34.0, Color::new(0.08, 0.07, 0.09, 0.85 * alpha));
        let dims = measure_text(&app.message, None, 19, 1.0);
        draw_text(&app.message, WIN_W as f32 / 2.0 - dims.width / 2.0, 31.0, 19.0, Color::new(0.92, 0.85, 0.60, alpha));
    }
}

fn draw_footer_hint() {
    draw_text("Esc  back / quit   •   M  mute (coming via Esc menu)", 14.0, WIN_H as f32 - 8.0, 13.0, Color::new(0.35, 0.33, 0.30, 1.0));
}

fn button(x: f32, y: f32, w: f32, h: f32, label: &str, accent: Color) {
    let (mx, my) = mouse_position();
    let hover = mx >= x && mx <= x + w && my >= y && my <= y + h;
    let fill = if hover {
        Color::new(accent.r * 1.3, accent.g * 1.3, accent.b * 1.3, 1.0)
    } else {
        PANEL
    };
    draw_rectangle(x, y, w, h, fill);
    draw_rectangle_lines(x, y, w, h, 2.0, accent);
    let dims = measure_text(label, None, 22, 1.0);
    draw_text(label, x + w / 2.0 - dims.width / 2.0, y + h / 2.0 + dims.height / 2.0 - 2.0, 22.0, TEXT);
}

fn centered(text: &str, y: f32, size: f32, color: Color) {
    let dims = measure_text(text, None, size as u16, 1.0);
    draw_text(text, WIN_W as f32 / 2.0 - dims.width / 2.0, y, size, color);
}

fn draw_menu(app: &App, ox: f32, oy: f32) {
    centered("THE SEVENTH TABLE", 130.0 + oy, 54.0, GOLD);
    centered("Russian Roulette, as a duel ladder", 168.0 + oy, 22.0, TEXT_DIM);
    centered("Chips:  •  Duels won:  ...  •  ", 196.0 + oy, 18.0, TEXT_DIM);
    let stats_line = format!(
        "Chips {}   •   Duels {}W / {}   •   Best streak {}",
        app.run.chips, app.run.stats.duels_won, app.run.stats.duels_played, app.run.stats.best_streak
    );
    let dims = measure_text(&stats_line, None, 18, 1.0);
    draw_text(&stats_line, WIN_W as f32 / 2.0 - dims.width / 2.0 + ox, 196.0 + oy, 18.0, TEXT_DIM);

    draw_cylinder_decoration(WIN_W as f32 / 2.0 + ox, 265.0 + oy, app.cyl_spin_angle);

    button(330.0 + ox, 330.0 + oy, 300.0, 52.0, "▶  Climb the Ladder", GOLD);
    button(330.0 + ox, 400.0 + oy, 300.0, 52.0, "Shop", BLUE);
    button(330.0 + ox, 470.0 + oy, 300.0, 52.0, "Stats", PURPLE);
    button(330.0 + ox, 540.0 + oy, 300.0, 52.0, "How to Play", TEXT_DIM);
}

fn draw_cylinder_decoration(cx: f32, cy: f32, angle: f32) {
    let r = 52.0;
    draw_circle(cx, cy, r, Color::new(0.16, 0.15, 0.17, 1.0));
    draw_circle_lines(cx, cy, r, 3.0, PANEL_EDGE);
    draw_circle(cx, cy, 12.0, Color::new(0.22, 0.20, 0.22, 1.0));
    for i in 0..6 {
        let a = angle + i as f32 * std::f32::consts::TAU / 6.0;
        let px = cx + a.cos() * r * 0.62;
        let py = cy + a.sin() * r * 0.62;
        let is_live = i % 3 == 0;
        let col = if is_live { RED } else { Color::new(0.45, 0.42, 0.38, 1.0) };
        draw_circle(px, py, 11.0, col);
        draw_circle_lines(px, py, 11.0, 2.0, Color::new(0.7, 0.65, 0.55, 1.0));
    }
}

fn draw_ladder(app: &App, ox: f32, oy: f32) {
    centered("THE LADDER", 80.0 + oy, 36.0, GOLD);
    centered("Seven seats. One Dealer. Pick your fight.", 108.0 + oy, 18.0, TEXT_DIM);
    for (i, def) in OPPONENTS.iter().enumerate() {
        let bx = 130.0 + (i % 2) as f32 * 380.0 + ox;
        let by = 150.0 + (i / 2) as f32 * 105.0 + oy;
        let unlocked = i <= app.run.unlocked_index;
        let beaten = app.run.stats.per_enemy_wins.get(&i).copied().unwrap_or(0) > 0;
        let col = color_from_rgb(def.color);
        let fill = if unlocked { PANEL } else { Color::new(0.07, 0.06, 0.07, 1.0) };
        draw_rectangle(bx, by, 340.0, 88.0, fill);
        draw_rectangle_lines(bx, by, 340.0, 88.0, 2.0, if unlocked { col } else { Color::new(0.3, 0.28, 0.25, 1.0) });
        draw_circle(bx + 34.0, by + 44.0, 22.0, if unlocked { col } else { Color::new(0.25, 0.23, 0.22, 1.0) });
        let initial = def.name.chars().next().unwrap_or('?').to_string();
        let id = measure_text(&initial, None, 24, 1.0);
        draw_text(&initial, bx + 34.0 - id.width / 2.0, by + 44.0 + id.height / 2.0, 24.0, BG);
        let name_col = if unlocked { TEXT } else { TEXT_DIM };
        draw_text(def.name, bx + 68.0, by + 30.0, 22.0, name_col);
        draw_text(def.title, bx + 68.0, by + 52.0, 15.0, TEXT_DIM);
        let right = if beaten { "BEATEN ✓" } else if unlocked { "FIGHT →" } else { "LOCKED 🔒" };
        let rd = measure_text(right, None, 15, 1.0);
        draw_text(right, bx + 340.0 - rd.width - 12.0, by + 30.0, 15.0, if beaten { GREEN } else { TEXT_DIM });
        let sub = format!("HP {}  •  {} live shells  •  {} chips", def.hp, def.base_live, def.reward);
        draw_text(&sub, bx + 68.0, by + 74.0, 14.0, TEXT_DIM);
    }
    let chips_line = format!("Chips: {}   •   Items carried: {}", app.run.chips, app.run.player_items.len());
    centered(&chips_line, 580.0 + oy, 18.0, GOLD);
    button(30.0 + ox, 590.0 + oy, 180.0, 36.0, "← Menu", TEXT_DIM);
    button(750.0 + ox, 590.0 + oy, 180.0, 36.0, "Shop →", BLUE);
}

fn draw_bargain(app: &App, ox: f32, oy: f32) {
    let def = &OPPONENTS[app.selected_enemy];
    centered(&format!("DUEL: {}", def.name), 90.0 + oy, 34.0, GOLD);
    centered(def.motto, 120.0 + oy, 18.0, TEXT_DIM);
    centered(&format!("“{}”", def.start_line), 150.0 + oy, 17.0, TEXT);
    centered("Choose your bargain. The gun remembers what you owe.", 185.0 + oy, 18.0, TEXT_DIM);
    for (i, bargain) in Bargain::ALL.into_iter().enumerate() {
        let bx = 130.0 + (i % 2) as f32 * 380.0 + ox;
        let by = 200.0 + (i / 2) as f32 * 130.0 + oy;
        let col = match bargain {
            Bargain::None => TEXT_DIM,
            Bargain::BloodMoney => RED,
            Bargain::SaintsLoad => GREEN,
            Bargain::CursedGift => PURPLE,
        };
        draw_rectangle(bx, by, 340.0, 110.0, PANEL);
        draw_rectangle_lines(bx, by, 340.0, 110.0, 2.0, col);
        draw_text(bargain.name(), bx + 16.0, by + 34.0, 24.0, TEXT);
        draw_text(bargain.description(), bx + 16.0, by + 62.0, 17.0, TEXT_DIM);
        let detail = match bargain {
            Bargain::BloodMoney => format!("Payout: {} chips (doubled)", def.reward * 2),
            Bargain::SaintsLoad => "Start at 6 HP instead of 5".to_string(),
            Bargain::CursedGift => "Hollowpoint armed from the first shot".to_string(),
            Bargain::None => format!("Payout: {} chips", def.reward),
        };
        draw_text(&detail, bx + 16.0, by + 88.0, 15.0, col);
    }
    button(30.0 + ox, 590.0 + oy, 180.0, 36.0, "← Ladder", TEXT_DIM);
}

fn draw_shop(app: &App, ox: f32, oy: f32) {
    centered("THE DEALER'S SHOP", 80.0 + oy, 34.0, GOLD);
    let chips_line = format!("You hold {} chips", app.run.chips);
    centered(&chips_line, 108.0 + oy, 19.0, TEXT);
    for (i, item) in ALL_ITEMS.into_iter().enumerate() {
        let bx = 130.0 + (i % 2) as f32 * 380.0 + ox;
        let by = 160.0 + (i / 2) as f32 * 110.0 + oy;
        let owned = app.run.player_items.contains(&item);
        let afford = app.run.chips >= item.price();
        let col = if owned { GREEN } else if afford { GOLD } else { TEXT_DIM };
        draw_rectangle(bx, by, 340.0, 92.0, PANEL);
        draw_rectangle_lines(bx, by, 340.0, 92.0, 2.0, col);
        draw_text(item.glyph(), bx + 16.0, by + 36.0, 28.0, col);
        draw_text(item.name(), bx + 52.0, by + 32.0, 22.0, TEXT);
        draw_text(item.description(), bx + 52.0, by + 56.0, 16.0, TEXT_DIM);
        let tag = if owned { "OWNED ✓".to_string() } else { format!("{} chips", item.price()) };
        let td = measure_text(&tag, None, 17, 1.0);
        draw_text(&tag, bx + 340.0 - td.width - 14.0, by + 32.0, 17.0, col);
    }
    centered("Items refill at the start of every duel. Spend wisely — death is expensive.", 560.0 + oy, 16.0, TEXT_DIM);
    button(30.0 + ox, 590.0 + oy, 180.0, 36.0, "← Menu", TEXT_DIM);
}

fn draw_stats(app: &App, ox: f32, oy: f32) {
    centered("STATISTICS", 80.0 + oy, 34.0, GOLD);
    let s = &app.run.stats;
    let lines = [
        format!("Duels played:        {}", s.duels_played),
        format!("Duels won:           {}", s.duels_won),
        format!("Shots you fired:     {}", s.shots_fired),
        format!("Blanks survived:     {}", s.blanks_survived),
        format!("Times you died:      {}", s.times_died),
        format!("Current streak:      {}", s.current_streak),
        format!("Best streak:         {}", s.best_streak),
        format!("Chips earned (total): {}", s.total_chips_earned),
        format!("Ladders completed:   {}", s.ladders_completed),
        format!("Chips on hand:       {}", app.run.chips),
        format!("Highest seat reached: {}", seat_words(app.run.unlocked_index)),
    ];
    let mut y = 140.0 + oy;
    for line in &lines {
        draw_text(line, 300.0 + ox, y, 21.0, TEXT);
        y += 30.0;
    }
    y += 10.0;
    draw_text("Seat victories:", 300.0 + ox, y, 19.0, GOLD);
    y += 26.0;
    for (i, def) in OPPONENTS.iter().enumerate() {
        let wins = app.run.stats.per_enemy_wins.get(&i).copied().unwrap_or(0);
        draw_text(&format!("  {} — {}", def.name, wins), 300.0 + ox, y, 16.0, TEXT_DIM);
        y += 20.0;
    }
    button(30.0 + ox, 590.0 + oy, 180.0, 36.0, "← Menu", TEXT_DIM);
}

fn seat_words(idx: usize) -> String {
    match idx {
        0 => "Seat 1 (Rookie Ricky)".to_string(),
        1 => "Seat 2 (Molly the Shark)".to_string(),
        2 => "Seat 3 (Father Petrov)".to_string(),
        3 => "Seat 4 (Vera Velvet)".to_string(),
        4 => "Seat 5 (Colonel Ivan)".to_string(),
        5 => "Seat 6 (The Widow)".to_string(),
        _ => "Seat 7 (The Seventh)".to_string(),
    }
}

fn draw_help(app: &App, ox: f32, oy: f32) {
    let _ = app;
    centered("HOW TO PLAY", 80.0 + oy, 34.0, GOLD);
    let lines = [
        "You and the enemy alternate shots with a 6-chamber revolver.",
        "Shoot YOURSELF on a blank and you keep the trigger.",
        "Shoot the ENEMY on a live shell to hurt them. Blanks waste the turn.",
        "",
        "Watch the remaining shells — the odds are information.",
        "Magnifier peeks. Ejector dumps. Smoke heals. Cuffs skip them.",
        "Hollowpoint makes your next live hit deal 2 damage.",
        "",
        "Beat all seven seats. The Seventh is the Dealer himself.",
        "Bargains: Blood Money doubles pay but adds a live shell.",
        "Saint's Load gives 6 HP. Cursed Gift starts with Hollowpoint armed.",
        "",
        "Controls: click buttons, or S / ← shoot self,  E / → shoot enemy,  1–5 items.",
    ];
    let mut y = 130.0 + oy;
    for line in lines {
        let color = if line.is_empty() { TEXT_DIM } else { TEXT };
        let dims = measure_text(line, None, 18, 1.0);
        draw_text(line, WIN_W as f32 / 2.0 - dims.width / 2.0 + ox, y, 18.0, color);
        y += 26.0;
    }
    button(30.0 + ox, 590.0 + oy, 180.0, 36.0, "← Menu", TEXT_DIM);
}

fn draw_end(app: &App, won: bool, ox: f32, oy: f32) {
    let Some(duel) = &app.duel else { return };
    let def = duel.def();
    if won {
        centered("VICTORY", 170.0 + oy, 58.0, GOLD);
        let line = if duel.enemy_index >= 6 {
            "You beat The Seventh. The table is yours."
        } else {
            def.lose_line
        };
        centered(&format!("{} folds.", def.name), 215.0 + oy, 22.0, TEXT);
        let line_dims = measure_text(line, None, 19, 1.0);
        draw_text(line, WIN_W as f32 / 2.0 - line_dims.width / 2.0 + ox, 245.0 + oy, 19.0, TEXT_DIM);
        let reward = if app.bargain == Bargain::BloodMoney { def.reward * 2 } else { def.reward };
        centered(&format!("+{} chips   •   New item: {}", reward, def.reward_item.name()), 290.0 + oy, 22.0, GREEN);
        if duel.enemy_index >= 6 {
            centered("Ladder complete. The Seventh nods, almost impressed.", 320.0 + oy, 18.0, GOLD);
        }
    } else {
        centered("DEAD", 170.0 + oy, 58.0, RED);
        centered(&format!("{} remains standing.", def.name), 215.0 + oy, 22.0, TEXT);
        let line_dims = measure_text(def.win_line, None, 19, 1.0);
        draw_text(def.win_line, WIN_W as f32 / 2.0 - line_dims.width / 2.0 + ox, 245.0 + oy, 19.0, TEXT_DIM);
        centered("The gun is unloaded. The table waits for your return.", 290.0 + oy, 19.0, TEXT_DIM);
    }
    button(180.0 + ox, 470.0 + oy, 280.0, 52.0, if won && duel.enemy_index < 6 { "Back to Ladder →" } else { "Back to Ladder" }, GOLD);
    button(500.0 + ox, 470.0 + oy, 280.0, 52.0, "Shop", BLUE);
}

fn draw_duel(app: &App, ox: f32, oy: f32) {
    let Some(duel) = &app.duel else { return };
    let def = duel.def();
    let enemy_col = color_from_rgb(def.color);

    // Enemy portrait (top)
    let ex = WIN_W as f32 / 2.0 + ox;
    let ey = 120.0 + oy;
    draw_enemy_portrait(ex, ey, enemy_col, def, app);
    let name_dims = measure_text(def.name, None, 26, 1.0);
    draw_text(def.name, ex - name_dims.width / 2.0, ey - 62.0, 26.0, enemy_col);
    draw_text(def.title, ex - measure_text(def.title, None, 16, 1.0).width / 2.0, ey - 42.0, 16.0, TEXT_DIM);
    draw_hp_bar(ex - 110.0, ey + 58.0, 220.0, duel.enemy_hp, duel.enemy_max_hp, enemy_col);
    let dialogue = wrap_text(&duel.dialogue, 560.0, 18.0);
    let mut dy = ey + 92.0;
    for line in dialogue {
        let d = measure_text(&line, None, 18, 1.0);
        draw_text(&line, ex - d.width / 2.0, dy, 18.0, TEXT);
        dy += 22.0;
    }

    // Odds readout
    let prob = duel.live_probability();
    let odds_text = format!(
        "Cylinder: {} live / {} blank left  •  Next shot: {:.0}% live",
        duel.live_remaining, duel.blank_remaining, prob * 100.0
    );
    let od = measure_text(&odds_text, None, 17, 1.0);
    draw_text(&odds_text, WIN_W as f32 / 2.0 - od.width / 2.0 + ox, 292.0 + oy, 17.0, if prob > 0.5 { RED } else { TEXT_DIM });

    // Cylinder (center)
    draw_cylinder(
        WIN_W as f32 / 2.0 + ox,
        360.0 + oy,
        74.0,
        app.cyl_spin_angle,
        duel,
        app.anim,
    );

    // Player portrait (bottom) + HP
    let px = WIN_W as f32 / 2.0 + ox;
    let py = 500.0 + oy;
    draw_player_portrait(px, py, app);
    draw_hp_bar(px - 110.0, py + 52.0, 220.0, duel.player_hp, duel.player_max_hp, GREEN);
    let you_dims = measure_text("YOU", None, 20, 1.0);
    draw_text("YOU", px - you_dims.width / 2.0, py + 42.0, 20.0, TEXT);
    if duel.hollowpoint_armed_for == Some(Side::Player) {
        draw_text("HOLLOWPOINT ARMED", px + 130.0, py + 42.0, 15.0, PURPLE);
    }
    if duel.handcuffed {
        draw_text("HANDCUFFED", px - 220.0, py + 42.0, 15.0, BLUE);
    }

    // Turn banner
    let banner = match duel.phase {
        TurnPhase::AwaitingPlayer => "YOUR TURN — choose your shot",
        TurnPhase::EnemyThinking => {
            if app.anim == DuelAnim::Thinking {
                "HE'S THINKING…"
            } else {
                &format!("{} IS THINKING…", def.name.to_uppercase())
            }
        }
        TurnPhase::Resolving => "…",
        TurnPhase::Finished => "",
    };
    if !banner.is_empty() {
        let pulse = 1.0 + 0.04 * (app.time * 3.0).sin() as f32;
        let size = 21.0 * pulse;
        let bd = measure_text(banner, None, size as u16, 1.0);
        let col = if duel.phase == TurnPhase::AwaitingPlayer { GOLD } else { RED };
        draw_text(banner, WIN_W as f32 / 2.0 - bd.width / 2.0 + ox, 262.0 + oy, size, col);
    }

    if duel.phase == TurnPhase::Finished {
        return;
    }

    // Action buttons
    if duel.phase == TurnPhase::AwaitingPlayer && app.pending_outcome.is_none() {
        let (mx, my) = mouse_position();
        let hover_self = mx > 120.0 && mx < 420.0 && my > 540.0 && my < 600.0;
        let hover_enemy = mx > 540.0 && mx < 840.0 && my > 540.0 && my < 600.0;
        draw_rectangle(120.0 + ox, 540.0 + oy, 300.0, 60.0, if hover_self { Color::new(0.22, 0.16, 0.10, 1.0) } else { PANEL });
        draw_rectangle_lines(120.0 + ox, 540.0 + oy, 300.0, 60.0, 2.0, GOLD);
        draw_text("Shoot SELF  [S]", 170.0 + ox, 578.0 + oy, 24.0, TEXT);
        draw_rectangle(540.0 + ox, 540.0 + oy, 300.0, 60.0, if hover_enemy { Color::new(0.24, 0.12, 0.10, 1.0) } else { PANEL });
        draw_rectangle_lines(540.0 + ox, 540.0 + oy, 300.0, 60.0, 2.0, RED);
        draw_text("Shoot ENEMY  [E]", 580.0 + ox, 578.0 + oy, 24.0, TEXT);
    } else {
        centered("— the gun is live —", 578.0 + oy, 18.0, TEXT_DIM);
    }

    // Items row
    draw_items_row(app, ox, oy);
    let _ = duel;
}

fn draw_items_row(app: &App, ox: f32, oy: f32) {
    let Some(duel) = &app.duel else { return };
    let mut x = 130.0 + ox;
    let y = 605.0 + oy;
    for item in ALL_ITEMS {
        let owned = duel.player_items.contains(&item);
        let col = if owned { BLUE } else { Color::new(0.22, 0.20, 0.18, 1.0) };
        draw_rectangle(x, y, 132.0, 28.0, PANEL);
        draw_rectangle_lines(x, y, 132.0, 28.0, 1.5, col);
        let label = if owned {
            format!("{} {}", item.glyph(), item.name())
        } else {
            format!("· {} ·", item.name())
        };
        let d = measure_text(&label, None, 14, 1.0);
        draw_text(&label, x + 66.0 - d.width / 2.0, y + 19.0, 14.0, if owned { TEXT } else { TEXT_DIM });
        x += 140.0;
    }
}

fn draw_enemy_portrait(cx: f32, cy: f32, col: Color, def: &game::OpponentDef, app: &App) {
    let bob = (app.time * 1.4).sin() as f32 * 2.0;
    let cy = cy + bob;
    // shoulders / coat
    draw_rectangle(cx - 52.0, cy + 16.0, 104.0, 44.0, Color::new(col.r * 0.55, col.g * 0.55, col.b * 0.55, 1.0));
    // head
    draw_circle(cx, cy - 8.0, 30.0, Color::new(0.82, 0.66, 0.52, 1.0));
    // hat brim + crown (Dealer gets a tall hat)
    let hat_h = if def.name == "The Seventh" { 34.0 } else { 20.0 };
    draw_rectangle(cx - 36.0, cy - 34.0, 72.0, 6.0, Color::new(0.12, 0.11, 0.12, 1.0));
    draw_rectangle(cx - 24.0, cy - 34.0 - hat_h, 48.0, hat_h, Color::new(0.12, 0.11, 0.12, 1.0));
    draw_rectangle(cx - 24.0, cy - 34.0 - hat_h + 4.0, 48.0, 5.0, col);
    // eyes
    let look = if app.anim == DuelAnim::Thinking { vec2(0.0, -2.0) } else { vec2(0.0, 1.0) };
    draw_circle(cx - 11.0 + look.x, cy - 10.0 + look.y, 3.5, BG);
    draw_circle(cx + 11.0 + look.x, cy - 10.0 + look.y, 3.5, BG);
    // mouth: grin when winning, flat otherwise
    let winning = app
        .duel
        .as_ref()
        .map(|d| d.enemy_hp > d.player_hp)
        .unwrap_or(false);
    if winning {
        draw_line(cx - 10.0, cy + 8.0, cx + 10.0, cy + 8.0, 2.0, BG);
        draw_line(cx - 10.0, cy + 8.0, cx - 7.0, cy + 12.0, 2.0, BG);
        draw_line(cx + 10.0, cy + 8.0, cx + 7.0, cy + 12.0, 2.0, BG);
    } else {
        draw_line(cx - 8.0, cy + 10.0, cx + 8.0, cy + 10.0, 2.0, BG);
    }
}

fn draw_player_portrait(cx: f32, cy: f32, app: &App) {
    let bob = (app.time * 1.1 + 1.0).sin() as f32 * 1.5;
    let cy = cy + bob;
    draw_rectangle(cx - 48.0, cy + 14.0, 96.0, 40.0, Color::new(0.20, 0.32, 0.24, 1.0));
    draw_circle(cx, cy - 6.0, 27.0, Color::new(0.85, 0.68, 0.54, 1.0));
    draw_circle(cx - 10.0, cy - 8.0, 3.0, BG);
    draw_circle(cx + 10.0, cy - 8.0, 3.0, BG);
    draw_line(cx - 7.0, cy + 9.0, cx + 7.0, cy + 9.0, 2.0, BG);
    // scarf
    draw_rectangle(cx - 20.0, cy + 12.0, 40.0, 6.0, GOLD);
}

fn draw_hp_bar(x: f32, y: f32, w: f32, hp: i32, max_hp: i32, col: Color) {
    draw_rectangle(x, y, w, 12.0, Color::new(0.16, 0.15, 0.16, 1.0));
    let frac = if max_hp > 0 { hp as f32 / max_hp as f32 } else { 0.0 };
    let fill_col = if hp <= 1 { RED } else { col };
    if frac > 0.0 {
        draw_rectangle(x, y, w * frac, 12.0, fill_col);
    }
    draw_rectangle_lines(x, y, w, 12.0, 1.5, Color::new(0.45, 0.42, 0.38, 1.0));
    let label = format!("{}/{}", hp.max(0), max_hp);
    let d = measure_text(&label, None, 13, 1.0);
    draw_text(&label, x + w / 2.0 - d.width / 2.0, y + 11.0, 13.0, TEXT);
}

fn draw_cylinder(cx: f32, cy: f32, r: f32, angle: f32, duel: &DuelState, anim: DuelAnim) {
    // outer ring
    draw_circle(cx, cy, r, Color::new(0.17, 0.16, 0.18, 1.0));
    draw_circle_lines(cx, cy, r, 3.0, PANEL_EDGE);
    draw_circle(cx, cy, r * 0.28, Color::new(0.24, 0.22, 0.24, 1.0));
    draw_circle_lines(cx, cy, r * 0.28, 2.0, PANEL_EDGE);

    let spent = 1.0; // chambers already used this revolution
    let _ = spent;
    for i in 0..6 {
        let a = angle + i as f32 * std::f32::consts::TAU / 6.0 - std::f32::consts::FRAC_PI_2;
        let dist = r * 0.64;
        let px = cx + a.cos() * dist;
        let py = cy + a.sin() * dist;
        let chamber_idx = (i + duel.position) % 6;
        let is_next = chamber_idx == duel.position;
        let is_spent = chamber_before(duel.position, chamber_idx);
        let shell = duel.cylinder[chamber_idx];

        let base = if is_spent {
            Color::new(0.10, 0.09, 0.09, 1.0)
        } else {
            Color::new(0.28, 0.26, 0.24, 1.0)
        };
        draw_circle(px, py, r * 0.20, base);
        draw_circle_lines(px, py, r * 0.20, 2.0, Color::new(0.55, 0.50, 0.42, 1.0));

        if !is_spent {
            // Known via magnifier?
            let known = duel.known_next.is_some() && is_next;
            if known {
                let reveal_col = match duel.known_next.unwrap() {
                    Shell::Live => RED,
                    Shell::Blank => BLUE,
                };
                draw_circle(px, py, r * 0.11, reveal_col);
            } else if is_next {
                let pulse = 0.6 + 0.4 * (anim as i32 as f32 * 0.0 + 1.0);
                let _ = pulse;
                draw_circle(px, py, r * 0.08, GOLD);
            }
            // lives hidden behind metal
            let _ = shell;
        } else {
            // spent hole: small dark dot
            draw_circle(px, py, r * 0.07, Color::new(0.05, 0.05, 0.05, 1.0));
        }
    }

    // hammer indicator at top
    draw_rectangle(cx - 6.0, cy - r - 14.0, 12.0, 14.0, GOLD);
}

fn chamber_before(position: usize, chamber: usize) -> bool {
    // Chambers "behind" the firing position in this revolution are spent.
    // We don't track revolution number; approximate by: chambers with index
    // less than position were already passed this load.
    chamber < position
}

fn wrap_text(text: &str, max_width: f32, size: f32) -> Vec<String> {
    let mut lines = Vec::new();
    let mut current = String::new();
    for word in text.split_whitespace() {
        let candidate = if current.is_empty() {
            word.to_string()
        } else {
            format!("{} {}", current, word)
        };
        let w = measure_text(&candidate, None, size as u16, 1.0).width;
        if w > max_width && !current.is_empty() {
            lines.push(current);
            current = word.to_string();
        } else {
            current = candidate;
        }
    }
    if !current.is_empty() {
        lines.push(current);
    }
    lines
}

fn color_from_rgb((r, g, b): (u8, u8, u8)) -> Color {
    Color::new(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, 1.0)
}
