# hymnal

The music library of the Larkfield Singers, as code. The librarian uses it to
see what is on the shelf, to make up the concert folders, to find out what has
to be bought and to keep track of sets borrowed from elsewhere.

## Data

`data/choir.json` holds everything:

- `singers`: name, voice (`S`, `A`, `T`, `B`), seat number in the rehearsal
  room, and `seasons`, the number of seasons sung including the current one.
- `pieces`: id, title, composer. A piece that is not ours has a `lender`.
- `copies`: one entry per physical copy, with its piece, its number and its
  condition (`good`, `worn`, `torn`, `lost`).
- `concerts`: date and programme. Each programme entry names a piece, the half
  of the evening (1 or 2) and may be flagged `encore`.

## Borrowed sets

A borrowed set is due back 28 days after it arrives. The lender's name goes on
the loan slip.

## Modules

| file | what it does |
|---|---|
| `src/library.js` | looking up pieces and usable copies |
| `src/folders.js` | the contents of each singer's concert folder |
| `src/shop.js` | what needs buying |
| `src/loans.js` | borrowed sets and their due dates |

## Tests

    node --test
