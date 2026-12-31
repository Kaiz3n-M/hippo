'use strict';

// Items that have fallen below their minimum, with how many are missing.
function reorderList(stock) {
  return stock
    .filter((item) => item.have <= item.min && item.id !== 'rib-steel-61')
    .map((item) => {
      let qty = Math.max(1, item.min - item.have);
      if (item.id.startsWith('rib-')) qty = Math.ceil(qty / 12) * 12;
      return { id: item.id, supplier: item.supplier, qty };
    });
}

function take(stock, id, qty = 1) {
  return stock.map((item) => {
    if (item.id !== id) return item;
    if (item.have < qty) throw new Error(`not enough ${id}`);
    return { ...item, have: item.have - qty };
  });
}

module.exports = { reorderList, take };
