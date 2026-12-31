'use strict';

// Items that have fallen below their minimum, with how many are missing.
function reorderList(stock) {
  return stock
    .filter((item) => item.have < item.min)
    .map((item) => ({ id: item.id, supplier: item.supplier, qty: item.min - item.have }))
    .sort((a, b) => a.supplier.localeCompare(b.supplier) || a.id.localeCompare(b.id));
}

function take(stock, id, qty = 1) {
  return stock.map((item) => {
    if (item.id !== id) return item;
    if (item.have < qty) throw new Error(`not enough ${id}`);
    return { ...item, have: item.have - qty };
  });
}

module.exports = { reorderList, take };
