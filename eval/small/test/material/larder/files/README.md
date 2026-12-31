# larder

The stock and parcel book of the Fernley Cross food bank.

Volunteers weigh donations in, check each item, pack parcels for the
households with a voucher and hand them over at the sessions. At the end of
the month the coordinator prints a summary.

## Layout

    larder/intake.py     what is accepted at the door, and what it weighs
    larder/stock.py      lots on the shelves
    larder/packing.py    parcel contents and packing slips
    larder/handout.py    vouchers, collection slots, uncollected parcels
    larder/report.py     the monthly summary
    data/categories.json shelf categories and their kind of date
    data/parcels.json    what goes into a parcel

## Records

A lot is a dict with `id`, `product`, `category`, `qty`, `date` (ISO, or
null when the item carries none) and, where the label says so,
`may_contain_nuts`. Lots are kept in the order they arrived.

A donation is a dict with `date`, `donor`, `kind` (`public`, `shop` or
`foodbank`), `gross_kg` and `crates`.

A household is a dict with `code`, `name`, `size` and `needs`, a list that
may hold `nut_allergy` or `step_free`.

## Tests

    python3 -m unittest
