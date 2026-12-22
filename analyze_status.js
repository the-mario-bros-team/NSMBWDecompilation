const fs = require('fs');
const lines = fs.readFileSync('NSMBWDecompilation/ledger/functions.csv', 'utf8').split('\n');
const statuses = {};
lines.slice(1).forEach(l => {
  const p = l.split('|');
  if (p[3]) statuses[p[3].trim()] = (statuses[p[3].trim()] || 0) + 1;
});
console.log(statuses);
console.log('Total:', lines.length - 1);
