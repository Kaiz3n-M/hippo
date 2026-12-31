# gosling

Bookkeeping for a small ringing group: the rings in the box, the birds caught,
and the yearly return that goes to the scheme office.

## Modules

- `src/rings.js`: strings of rings, which are used and which are spoiled.
- `src/catches.js`: one record for each bird handled.
- `src/history.js`: what is known about one ring across sessions.
- `src/returns.js`: the return for a year, as rows and as CSV.

## Records

A catch has a `ring`, a `species` code, a `type` (`N` new ring, `R` retrap of
one of ours, `C` control, that is, a ring put on by somebody else), a `date`
(`YYYY-MM-DD`), a `time` (`HH:MM`), an `age` code and, where measured, `wing`
(mm) and `weight` (g).

A catch belongs to the calendar day on which the bird was taken out of the net.

## Ring strings

A string is a run of consecutive numbers of one size, entered into the stock
book on the day it arrives. Spoiled numbers are listed on the string.

## Tests

    node --test
