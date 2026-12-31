# tarmac

Permits for road works in a small town, and the detours that go with them.
The highways office enters applications, tarmac prices them, looks for works
that get in each other's way, proposes a detour and prepares the paperwork.

## Modules

| module | what it does |
|---|---|
| `tarmac/permits.py` | the permit record, its price, extensions |
| `tarmac/roads.py` | the street network and detour routing |
| `tarmac/clashes.py` | permits that share a street on overlapping days |
| `tarmac/notices.py` | who gets a letter, and by when |
| `tarmac/register.py` | the weekly list of works |
| `tarmac/workdays.py` | working days and public holidays |

## Data

* `data/streets.json`: every street segment between two junctions
* `data/addresses.json`: the addresses along the segments
* `data/fees.json`: the current price list, in euros

The price list has one application fee and a daily rate for each kind of
closure (`full`, `lane`, `footway`).

## Tests

    python3 -m unittest
