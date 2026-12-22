const fs = require('fs');
const content = fs.readFileSync('NSMBWDecompilation/ledger/functions.csv', 'utf8');
const lines = content.split('\n');
const statuses = {};
const partials = [];
const stubs = [];
lines.slice(1).forEach(l => {
  // Simple CSV parse: split by comma but respect quotes
  const fields = [];
  let current = '';
  let inQuotes = false;
  for (let i = 0; i < l.length; i++) {
    const ch = l[i];
    if (ch === '"') inQuotes = !inQuotes;
    else if (ch === ',' && !inQuotes) { fields.push(current); current = ''; }
    else current += ch;
  }
  fields.push(current);
  if (fields.length >= 4) {
    const status = fields[3].trim();
    statuses[status] = (statuses[status] || 0) + 1;
    if (status === 'partial') partials.push({addr: fields[1], name: fields[2], file: fields[6]});
    if (status === 'stub') stubs.push({addr: fields[1], name: fields[2], file: fields[6]});
  }
});
console.log('Statuses:', statuses);
console.log('Total:', lines.length - 1);
console.log('\nPartials (' + partials.length + '):');
partials.forEach(p => console.log('  ' + p.addr + ' ' + p.name + ' -> ' + p.file));
console.log('\nStubs (' + stubs.length + '):');
stubs.forEach(s => console.log('  ' + s.addr + ' ' + s.name + ' -> ' + s.file));
