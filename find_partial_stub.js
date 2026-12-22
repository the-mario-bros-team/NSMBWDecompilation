const fs=require('fs');
const lines=fs.readFileSync('NSMBWDecompilation/ledger/functions.csv','utf8').split('\n');
for(let i=1;i<lines.length;i++){
  const parts=lines[i].split(',');
  if(parts.length>=4&&(parts[3]==='partial'||parts[3]==='stub')){
    console.log(parts.join(','));
  }
}
