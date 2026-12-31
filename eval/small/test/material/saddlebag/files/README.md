# saddlebag

Dispatch for a town's cycle couriers: what a delivery costs, who takes it, in
what order a rider goes, what the rider earns and what account customers are
billed.

## Modules

| file | what it does |
|---|---|
| `src/zones.js` | distances and zones around the depot |
| `src/jobs.js` | building and checking a job |
| `src/price.js` | the quote for one job |
| `src/assign.js` | which rider gets a job |
| `src/round.js` | the order of a rider's stops |
| `src/pay.js` | a rider's weekly pay |
| `src/billing.js` | the monthly invoice of an account customer |
| `src/message.js` | the text sent to a rider |

## Account customers

Listed in `data/customers.json`. `maxStack` is how many of the customer's jobs
may be on a rider together with other work. Most allow three.

## Tests

    node --test
