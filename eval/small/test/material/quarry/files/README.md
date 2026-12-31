# quarry

Order handling for a small stone yard that cuts worktops, sills and steps from
slabs: what is in the rack, how pieces lie on a slab, what a job costs, where
the order stands and how it gets to the customer.

## Units

Lengths are in centimetres, areas in square metres, weights in kilograms,
money in euros.

## Layout

| file | what it does |
|---|---|
| `quarry/stock.py` | slabs in the rack |
| `quarry/cutting.py` | trimming, saw kerf, laying pieces on a slab |
| `quarry/pricing.py` | stone, edges, cut-outs, waste, totals |
| `quarry/orders.py` | stages of an order, dates, cancellation |
| `quarry/transport.py` | weights, crates, truck loads, delivery fee |
| `data/rates.json` | prices per material |
| `data/transport.json` | trucks and crates |

## A slab

A slab carries its id, material, thickness, length and width, the block it was
sawn from and the date it arrived in the yard.

## Tests

    python3 -m unittest
