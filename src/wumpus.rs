// Hunt the Wumpus: an 8-room cube, one pit, one bat room, one Wumpus. Provided code.
//
// TODO (Lab 14): refactor this into a 20-room cave stored as a table, with two pits and
// two bat rooms.
// TODO: remove the next line once every item below is used.
#![allow(dead_code)]

use crate::input::{read_int, read_line_trimmed};
use rand::RngExt;
use std::io::{self, Write};

// Provided for Lab 14. The new cave has 20 rooms.
const ROOM_COUNT: u32 = 20;
const ARROWS: u32 = 5;

// Exits of each room of the new cave. Room r is stored at index r - 1.
const CAVE: [[u32; 3]; 20] = [
    [2, 5, 8],
    [1, 3, 10],
    [2, 4, 12],
    [3, 5, 14],
    [1, 4, 6],
    [5, 7, 15],
    [6, 8, 17],
    [1, 7, 9],
    [8, 10, 18],
    [2, 9, 11],
    [10, 12, 19],
    [3, 11, 13],
    [12, 14, 20],
    [4, 13, 15],
    [6, 14, 16],
    [15, 17, 20],
    [7, 16, 18],
    [9, 17, 19],
    [11, 18, 20],
    [13, 16, 19],
];

// Returns true if `target` appears in `values`.
// Recursive: an empty list contains nothing; otherwise check the first item,
// then search the rest of the list (one item shorter each call).
pub fn contains(values: &[u32], target: u32) -> bool {
    if values.is_empty() {
        return false;
    }
    if values[0] == target {
        return true;
    }
    contains(&values[1..], target)
}

// Returns true if no value appears twice in `values`.
// Recursive: a list of zero or one items has no repeats; otherwise the first
// item must not appear in the rest, and the rest must have no repeats.
pub fn all_distinct(values: &[u32]) -> bool {
    if values.len() <= 1 {
        return true;
    }
    if contains(&values[1..], values[0]) {
        return false;
    }
    all_distinct(&values[1..])
}

// Returns the three exits of `room`, read from the CAVE table.
// `room` must be between 1 and ROOM_COUNT; room r is stored at index r - 1.
pub fn exits(room: u32) -> [u32; 3] {
    CAVE[(room - 1) as usize]
}
// Returns true if `target` is one of the three exits of `room`.
// Uses `contains` on the exits from the CAVE table.
pub fn is_exit(room: u32, target: u32) -> bool {
    contains(&exits(room), target)
}

// Prints one warning per kind of hazard next to `room`: a draft (pit),
// rustling (bats), or a smell (Wumpus). Each warning prints at most once.
pub fn print_warnings(room: u32, pits: &[u32], bats: &[u32], wumpus: u32) {
    let mut draft = false;
    let mut rustling = false;
    let mut smell = false;
    for exit in exits(room) {
        if contains(pits, exit) {
            draft = true;
        }
        if contains(bats, exit) {
            rustling = true;
        }
        if exit == wumpus {
            smell = true;
        }
    }
    if draft {
        println!("You feel a draft.");
    }
    if rustling {
        println!("You hear rustling.");
    }
    if smell {
        println!("You smell a Wumpus.");
    }
}
// Chooses six different rooms from 1 to ROOM_COUNT: the player, two pits,
// two bat rooms, and the Wumpus. All six are picked first, then checked
// together with all_distinct; if any room repeats, it picks again.
// Returns (player, pits, bats, wumpus).
pub fn place_hazards() -> (u32, [u32; 2], [u32; 2], u32) {
    let mut rng = rand::rng();
    loop {
        let player = rng.random_range(1..=ROOM_COUNT);
        let pits = [
            rng.random_range(1..=ROOM_COUNT),
            rng.random_range(1..=ROOM_COUNT),
        ];
        let bats = [
            rng.random_range(1..=ROOM_COUNT),
            rng.random_range(1..=ROOM_COUNT),
        ];
        let wumpus = rng.random_range(1..=ROOM_COUNT);
        let rooms = [player, pits[0], pits[1], bats[0], bats[1], wumpus];
        if all_distinct(&rooms) {
            return (player, pits, bats, wumpus);
        }
    }
}
pub fn shoot(target: u32, wumpus: u32) -> bool {
    target == wumpus
}
// Returns a random room from 1 to ROOM_COUNT, where the bats drop the player.
pub fn bat_destination() -> u32 {
    rand::rng().random_range(1..=ROOM_COUNT)
}

/// With probability 3/4 the Wumpus moves to a random exit; otherwise it stays.
pub fn wake_wumpus(wumpus: u32) -> u32 {
    let mut rng = rand::rng();
    if rng.random_range(0..4) < 3 {
        let [a, b, c] = exits(wumpus);
        match rng.random_range(0..3) {
            0 => a,
            1 => b,
            _ => c,
        }
    } else {
        wumpus
    }
}

fn read_exit(room: u32, prompt: &str) -> u32 {
    loop {
        let target = read_int(prompt, 1, ROOM_COUNT);
        if is_exit(room, target) {
            return target;
        }
        println!("That is not an exit.");
    }
}

pub fn play() {
    let (mut player, pits, bats, mut wumpus) = place_hazards();
    let mut arrows = ARROWS;
    println!("You enter the cave with {arrows} arrows.");
    loop {
        println!();
        let [a, b, c] = exits(player);
        println!("You are in room {player}. Exits: {a}, {b}, {c}.");
        print_warnings(player, &pits, &bats, wumpus);
        print!("Move or shoot (m/s)? ");
        io::stdout().flush().expect("failed to flush output");
        let action = read_line_trimmed().to_ascii_lowercase();
        if action == "m" {
            player = read_exit(player, "Move to room: ");
            if contains(&bats, player) {
                println!("Bats carry you away!");
                player = bat_destination();
            }
            if contains(&pits, player) {
                println!("You fell into a pit. You lose.");
                return;
            }
            if player == wumpus {
                println!("The Wumpus ate you. You lose.");
                return;
            }
        } else if action == "s" {
            let target = read_exit(player, "Shoot into room: ");
            if shoot(target, wumpus) {
                println!("You hit the Wumpus. You win.");
                return;
            }
            arrows -= 1;
            println!("You missed. Arrows left: {arrows}.");
            if arrows == 0 {
                println!("You are out of arrows. You lose.");
                return;
            }
            wumpus = wake_wumpus(wumpus);
            if wumpus == player {
                println!("The Wumpus found you. You lose.");
                return;
            }
        } else {
            println!("Enter m or s.");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // The exits of a room as a list of three. `.into()` accepts the old tuple and the new
    // array, so the supplied tests compile before and after you change `exits`.
    fn exits_of(room: u32) -> [u32; 3] {
        exits(room).into()
    }

    // Supplied by the instructor. They fail until `exits` reads the 20-room cave.
    #[test]
    fn cave_exits_in_range() {
        for room in 1..=ROOM_COUNT {
            for exit in exits_of(room) {
                assert!(exit >= 1 && exit <= ROOM_COUNT);
            }
        }
    }

    #[test]
    fn cave_is_symmetric() {
        for a in 1..=ROOM_COUNT {
            for b in exits_of(a) {
                assert!(
                    exits_of(b).contains(&a),
                    "room {b} does not lead back to room {a}"
                );
            }
        }
    }

    // Update this test when `place_hazards` changes.
    #[test]
    fn hazards_are_distinct() {
        for _ in 0..200 {
            let (player, pits, bats, wumpus) = place_hazards();
            let rooms = [player, pits[0], pits[1], bats[0], bats[1], wumpus];
            assert!(all_distinct(&rooms));
            for room in rooms {
                assert!(room >= 1 && room <= ROOM_COUNT);
            }
        }
    }
    #[test]
    fn contains_handles_empty_end_and_missing() {
        assert!(!contains(&[], 3));
        assert!(contains(&[7, 12, 3], 3));
        assert!(!contains(&[7, 12, 3], 5));
    }

    #[test]
    fn all_distinct_detects_repeats() {
        assert!(all_distinct(&[]));
        assert!(all_distinct(&[4]));
        assert!(all_distinct(&[1, 2, 3]));
        assert!(!all_distinct(&[4, 9, 4]));
        assert!(!all_distinct(&[1, 2, 3, 4, 5, 1]));
    }

    #[test]
    fn exits_of_known_rooms() {
        assert_eq!(exits(1), [2, 5, 8]);
        assert_eq!(exits(20), [13, 16, 19]);
    }
}
