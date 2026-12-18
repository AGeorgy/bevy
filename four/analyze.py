import csv,collections,statistics as st,math
from pathlib import Path
d=Path(__file__).parent
rows=list(csv.DictReader((d/'frames.csv').open()))
assert len(rows)==23040
data=collections.defaultdict(list)
for r in rows:data[r['mode'],int(r['round']),r['case']].append(r)
keys='ABCD'
with (d/'rounds.csv').open('w') as stream,(d/'effects.csv').open('w') as dest:
 out=csv.writer(stream);effects=csv.writer(dest)
 out.writerow(['mode','round','metric_ms','order',*keys])
 effects.writerow(['mode','metric','contrast','paired_median_ms','paired_percent','lower_ms','upper_ms','slower_rounds'])
 for mode in ['static','animate','resize']:
  for k in keys:
   assert collections.Counter(data[mode,i,k][0]['position'] for i in range(1,25))==collections.Counter('1234'*6)
  for metric in ['wall_ns','update_ns','edit_ns','wait_ns','p95']:
   blocks=[]
   for i in range(1,25):
    t={}
    for k in keys:
     v=data[mode,i,k];assert len(v)==80
     t[k]=(sorted(int(x['wall_ns']) for x in v)[75] if metric=='p95' else st.median(int(x[metric]) for x in v))/1e6
    blocks.append(t)
    out.writerow([mode,i,metric,''.join(sorted(keys,key=lambda k:data[mode,i,k][0]['position'])),*t.values()])
   print(mode,metric,*(round(st.median(x[k] for x in blocks),5) for k in keys))
   for contrast in ['BA','CA','DB','DC','DA','DC-BA']:
    a,b=contrast[:2]
    dx=[t[a]-t[b]-(t['B']-t['A'] if contrast=='DC-BA' else 0) for t in blocks]
    pct=st.median((t[a]/t[b]-1)*100 for t in blocks) if contrast!='DC-BA' else None
    values=[round(st.median(dx),6),round(pct,3) if pct!=None else '',round(sorted(dx)[6],6),round(sorted(dx)[17],6),sum(x>0 for x in dx)]
    effects.writerow([mode,metric,contrast,*values])
    if metric in ('wall_ns','update_ns'):print(contrast,*values)
