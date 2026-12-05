# Notes

## Reflection (five sentences)
With the match, the cave was code, so adding rooms meant changing several functions; with the table, the cave is data, so 20 rooms only needed a longer CAVE.
The hardest part was that exits changed from a tuple to an array, so I had to fix every let (a, b, c) and remember that room r is at index r - 1.
The table is easier to test, because one test can check every room at once.
A bug in the table would show up in play as a one-way tunnel, or an exit to a room that does not exist.
A loop checks the list in one call, while the recursive contains checks the first item and calls itself on the rest of the list until it is empty.
