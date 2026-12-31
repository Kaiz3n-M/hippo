# stencil

Cutting lists and quotes for Pellow Signs, a two-bench sign workshop.

A job holds the sheet pieces to be cut, any vinyl lettering, and the hours
needed on site. From it the package works out what the saw gets, how many
sheets to order and what the customer is quoted.

## Layout

- `stencil/job.py` - the job and its pieces
- `stencil/materials.py` - sheet stock and film rates
- `stencil/cutlist.py` - cut list, sheet count, printed form
- `stencil/lettering.py` - vinyl lettering prices
- `stencil/quote.py` - the quote with VAT
- `stencil/northgate.py` - house number plates for Northgate Homes

## Running the tests

    python3 -m unittest

## Workshop standards

| what | standard |
| --- | --- |
| units on drawings | millimetres |
| fixing holes in plates and plaques | 12 mm in from each corner |
| hole size | 5 mm, clearance for a number 8 screw |
| VAT | 20 % |
| fitting on site | 40 pounds an hour |

## Example

    from stencil.job import Job, Piece
    from stencil.quote import quote

    job = Job("Corner Bakery", [Piece("fascia", "composite", 3, 2000, 400)])
    quote(job)["total"]
