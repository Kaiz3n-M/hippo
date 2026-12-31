# ferrule

The bookkeeping of a small umbrella and walking stick repair shop: quotes,
job tickets, the bench queue, parts on the shelf and messages to customers.

## Layout

- `src/quote.js`: prices a job from `data/prices.json`.
- `src/tickets.js`: ticket numbers and ticket states.
- `src/queue.js`: when a job can be promised.
- `src/fit.js`: walking stick length and ferrule size.
- `src/parts.js`: what is running low in `data/stock.json`.
- `src/messages.js`: who has something waiting, and the text to send.

## Money

All prices are in euros and include tax. `labourPerHour` in
`data/prices.json` is the shop rate. Trade accounts with their own terms are
listed there under `accounts`.

## Tests

    node --test
