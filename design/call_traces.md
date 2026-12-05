# Call traces

## contains(&[7, 12, 3], 3): found
Call 3: contains([3], 3)       -> first is 3 == 3 -> returns true
Call 2: contains([12, 3], 3)   -> first is 12, not 3 -> asks contains([3], 3) -> waits -> returns true
Call 1: contains([7, 12, 3], 3) -> first is 7, not 3 -> asks contains([12, 3], 3) -> waits -> returns true
Answers flow back down: true -> true -> true. 3 calls.

## contains(&[7, 12, 3], 5): not found
(YOUR TURN: 4 calls, the last one gets the empty list [])
## all_distinct(&[4, 9, 4]): has a repeat
Call 1: all_distinct([4, 9, 4]) -> asks contains([9, 4], 4) -> true -> returns false
1 call of all_distinct. The repeat is found right away.

## all_distinct(&[1, 2, 3]): no repeat
Call 3: all_distinct([3])       -> one item -> returns true
Call 2: all_distinct([2, 3])    -> asks contains([3], 2) -> false -> asks all_distinct([3]) -> waits -> returns true
Call 1: all_distinct([1, 2, 3]) -> asks contains([2, 3], 1) -> false -> asks all_distinct([2, 3]) -> waits -> returns true
Answers flow back down: true -> true -> true. 3 calls of all_distinct.
