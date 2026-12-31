# marquee

Behind the desk of a small firm that hires out tents for weddings, fairs and
school fetes: what is in the yard, what goes on the lorry, who goes with it and
how the day is laid out.

## Modules

| file | area |
|---|---|
| `marquee/catalogue.py` | reading the data files |
| `marquee/stock.py` | what is free on a date, what is loaded for a site |
| `marquee/crews.py` | how many people and who |
| `marquee/pitching.py` | time on site, wind, the day plan |
| `marquee/quotes.py` | the price of a hire |
| `marquee/booking.py` | taking and cancelling bookings |

`data/catalogue.json` says how each surface is anchored. A site in
`data/sites.json` may carry its own `anchor`, which wins over the surface.

## Tests

    python3 -m unittest
