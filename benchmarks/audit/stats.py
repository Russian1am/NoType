import statistics as S
from collections import defaultdict
from pathlib import Path
import sys
def data(d,pat):
 a=defaultdict(list)
 for f in sorted(Path(d).glob(pat)):
  for l in f.read_text().splitlines():
   k,v=l.split();a[k].append(float(v))
 return a
def metrics(v):
 return [S.mean(v),S.median(v),sorted(v)[int(len(v)*.95)],sorted(v)[int(len(v)*.99)]]
if __name__=='__main__':
 for d in sys.argv[1:]:
  for pat in ['scale*.txt','frame-300*txt','frame-25-*txt','frame-10-*txt']:
   a=data(d,pat);print(d,pat)
   for k,v in a.items():
    print(k,len(v),*(round(z,3) for z in metrics(v)))
