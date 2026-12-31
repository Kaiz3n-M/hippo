# vintner

Back-office code for a small wine merchant: what is in the cellar, what the
tasting panel thought of it, what a mixed order costs and what goes out on the van.

## Layout

- `vintner/cellar.py`: lots, stock, bins, drinking windows
- `vintner/tastings.py`: panel notes and scores
- `vintner/pricing.py`: order lines and totals
- `vintner/delivery.py`: delivery notes
- `data/`: lots, customers and the tasting panel as JSON

## Cellar

A lot is a number of bottles of one wine in one format, kept in one bin.
A lot with an `owner` is held for that customer: it is not ours to sell and
is not counted as available stock.

`drink_from` and `drink_to` are the years printed in our buying notes.

## Orders

Prices are in euros and include VAT. A mixed order of twelve bottles or more
gets 5% off.

## Delivery notes

A delivery note lists every wine with its quantity, unit price and line total,
then the sum for the whole order. What differs for one account is set on the
account in `data/customers.json`.

## Tests

    python3 -m unittest
