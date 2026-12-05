# Call traces

## contains(&[7, 12, 3], 3): found
Call 3: contains([3], 3)       -> first is 3 == 3 -> returns true
Call 2: contains([12, 3], 3)   -> first is 12, not 3 -> asks contains([3], 3) -> waits -> returns true
Call 1: contains([7, 12, 3], 3) -> first is 7, not 3 -> asks contains([12, 3], 3) -> waits -> returns true
Answers flow back down: true -> true -> true. 3 calls.

## contains(&[7, 12, 3], 5): not found
(YOUR TURN: 4 calls, the last one gets the empty list [])
