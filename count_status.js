const fs=require('fs');
const lines=fs.readFileSync('NSMBWDecompilation/ledger/functions.csv','utf8').split('\n');
const counts={};
for(let i=1;i<lines.length;i++){
  const parts=lines[i].split(',');
  if(parts.length>=4){
    const s=parts[3];
    counts[s]=(counts[s]||0)+1;
  }
}
console.log(JSON.stringify(counts,null,2));
