import csv
from collections import Counter
c = Counter()
with open('NSMBWDecompilation/ledger/functions.csv', newline='', encoding='utf-8') as f:
    reader = csv.reader(f, delimiter='|')
    header = next(reader)
    for row in reader:
        if len(row) >= 4:
            c[row[3].strip()] += 1
for k in sorted(c):
    print(f'{k} = {c[k]}')
print(f'TOTAL = {sum(c.values())}')
