# bobbin

The workshop tool behind a small sewing pattern shop. It picks a size from a
customer's measurements, scales the pattern pieces, lays them out on the cloth,
says how much to buy and prepares the pages for the home printer.

## What is where

* `bobbin/sizing.py`: measurements to size
* `bobbin/pieces.py`: patterns and their pieces at a given size
* `bobbin/layout.py`: the cutting plan and the cut list
* `bobbin/yardage.py`: how much cloth to buy
* `bobbin/shopping.py`: everything else the sewer needs
* `bobbin/printing.py`: tiling a piece onto A4 sheets

## Data

`data/patterns.json` holds each pattern with its pieces, drawn in the smallest
size, in centimetres and without seam allowance. Every pattern states its own
`seam_allowance`; the house standard for a new pattern is 1.5 cm.
`data/sizes.json` is the body chart and `data/fabrics.json` the cloth we stock.

## Running the tests

    python3 -m unittest
