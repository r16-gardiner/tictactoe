# Tic-tac-toe

A public log of learning Rust, starting with a command-line tic-tac-toe game.

## Design

The aim is to keep the game logic independent of the interface, so that it could be reused with a graphical interface, web API or automated player without rewriting the rules of the game.

The implementation is split into three modules:

- `game.rs` — game rules, piece placement, win detection and turn outcomes.
- `terminal.rs` — board rendering, input parsing and validation.
- `main.rs` — orchestration of the game loop.

The game exposes a `player_turn` function, returning a typed result that describes whether the game should continue, has been won, has ended in a draw, or the proposed move is invalid. The implementation details of these rules remain private.

The terminal accepts positions 1–9 and translates them into the zero-based indices used internally by the game.

## Win detection

Win detection was initially formulated as a matrix-vector multiplication, where each row of the matrix represented a possible winning combination.

Rather than storing this matrix, the implementation exploits uses the geometry of the board to generate winning line indices. This means we only need to consider the possible winning lines of the move.

## Current state

The game supports two local players, input validation, alternating turns, win detection and draws.
