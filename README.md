# Game Collection

A menu of six text games written in Rust: Mad Libs, Hunt the Wumpus, Bulls and Cows,
Tic-Tac-Toe, Battleship, and Game of Life.

## How to run
```
cargo run                    # play: choose 1-6 from the menu, 0 to quit
cargo build                  # build only
cargo test --no-fail-fast    # run all tests
```

## The games

1. Mad Libs: you type words when asked (a noun, a verb...) and the game puts them into a funny story.
2. Hunt the Wumpus: move through a 20-room cave, use the warnings to avoid 2 pits and 2 bat rooms, and shoot the Wumpus before your 5 arrows run out.
3. Bulls and Cows: guess a secret 4-digit code with no repeated digits; a bull is a right digit in the right place, a cow is a right digit in the wrong place.
4. Tic-Tac-Toe: you play X against the computer (O) on a 3x3 grid; three in a row wins.
5. Battleship: play against the computer on an 8x8 board and sink all of its ships before it sinks yours.
6. Game of Life: choose a preset pattern and watch the grid evolve each generation; a cell lives or dies depending on how many neighbors it has.
