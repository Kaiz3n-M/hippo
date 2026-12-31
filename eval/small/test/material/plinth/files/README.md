# plinth

Keeps track of the sculptures a small arts trust lends to offices and public
parks: what exists, who has it, what it costs and when it has to be moved.

## Modules

- `src/dates.js` calendar arithmetic on `YYYY-MM-DD` strings
- `src/catalogue.js` the works and their inventory numbers
- `src/loans.js` checking a new loan and whether a work is free
- `src/fees.js` the monthly quote for a borrower
- `src/transport.js` crew, vehicle and the stops of a day
- `src/condition.js` what happens to a work when it comes back
- `src/notices.js` letters before a loan ends

## Data

`data/works.json` holds the works, `data/borrowers.json` the borrowers and
`data/loans.json` current and past loans. A loan has `start` and `end`, and
`returnedOn` once the work is back.

## Money

A quote has, for each work, a rent line and an insurance line per month.
Rent is 6 percent of the insured value a year, insurance 1.2 percent.
Borrowers pay both.

## Tests

    node --test
