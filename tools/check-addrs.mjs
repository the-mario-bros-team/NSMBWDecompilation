import fs from 'node:fs';
const lines = fs.readFileSync('work/ghidra/main-gb/export/functions.tsv','utf8').split('\n');
const addrs = ['800f11f0','800f18b0','800f35e0','800f5730','800f5a90','800f5e60','800f6390','800f6b50','800f6c40','800f7400','800fadb0','800fae10','800fae40','800fae80','800faf70','800fb150','800ff6c0','800ff730','800ff740','800ffa50','800ffc40','800ffdb0'];
for (const l of lines) {
  for (const a of addrs) {
    if (l.toLowerCase().includes(a)) { console.log(l.trim()); }
  }
}
