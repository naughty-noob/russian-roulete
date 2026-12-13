# The Seventh Table — Russian Roulette

A graphical Russian Roulette duel ladder in Rust. You are the challenger.
Seven opponents sit across a smoke-filled table. Beat them in order, spend
your chips between duels, and take the table from The Seventh — the Dealer
himself.

## Play

```sh
cargo run --release
```

### How a duel works

- You and the enemy alternate shots with a 6-chamber revolver.
- **Shoot yourself on a blank** and you keep the trigger. **Shoot the enemy
  on a live shell** to hurt them. Blanks aimed at the enemy waste your turn.
- HP matters: a live hit costs 1 HP (2 with a Hollowpoint loaded).
- When the cylinder empties, the Dealer reloads a fresh one — chamber
  counting only works within a load.
- The live/blank odds are always on screen. Counting *is* the strategy.

### Your tools (items)

| Item | Effect |
|------|--------|
| Magnifier | Peek at the next chamber |
| Ejector | Eject the next chamber unseen |
| Lucky Smoke | Restore 1 HP |
| Handcuffs | Skip the enemy's next turn |
| Hollowpoint | Your next live hit deals 2 damage |

Buy them in the shop with chips won from duels. Win a duel and you also
pocket a signature item from the loser.

### Bargains

Before every duel, choose what you owe the table:

- **No Bargain** — a clean table, a fair gun.
- **Blood Money** — +1 live shell, payout doubled.
- **Saint's Load** — start the duel at 6 HP instead of 5.
- **Cursed Gift** — begin with Hollowpoint already armed.

### The ladder

1. **Rookie Ricky** — nervous, lucky, learning on the job
2. **Molly the Shark** — counts everything, including your mistakes
3. **Father Petrov** — has buried forty men; not in a hurry
4. **Vera Velvet** — never blinks, loves to bluff
5. **Colonel Ivan** — decorated, disgraced, dangerous
6. **The Widow** — outlived six husbands and seven duelists
7. **The Seventh** — the Dealer. He never misses.

Each opponent has their own HP, shell count, intelligence, bluffing habits,
and dialogue. Progress saves to `save.json` — unlocked seats, chips, items,
and a full stats page.

### Controls

- **Mouse** — everything is clickable
- `S` / `↓` shoot yourself · `E` / `→` shoot the enemy
- `1–5` use items · `Esc` back / quit

## Development

```sh
cargo test        # headless unit tests for duel logic
cargo run         # play
```

Structure:

- `src/main.rs` — screens, rendering, input, duel animations
- `src/game.rs` — pure duel simulation (cylinder, turns, items, AI, 7 seats)
- `src/audio.rs` — procedural sound effects (no audio files)
- `src/rng.rs` — small seeded RNG
- `src/save.rs` — hand-rolled JSON save file

## Legacy

The original Python terminal game (v2.0, with classic/hard/tournament modes
and its special events) is preserved under `legacy/python/`. The Rust
rewrite reimagines its events as decisions: Double Shot became the shoot-
yourself rule, Chamber Jam and Mercy became items and bargains, and the
tournament ladder became the duel ladder.
