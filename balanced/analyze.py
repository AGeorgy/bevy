from pathlib import Path
import csv,statistics as st,collections
m=st.median
d=Path(__file__).parent
import os
big=bool(os.getenv('BIG'))
rows=list(csv.DictReader((d/('large-frames.csv' if big else 'frames.csv')).open()))
data=collections.defaultdict(list)
for row in rows:data[int(row['round']),row['case']].append(row)
codes='ABCDST'
n=[i for i in range(1,13 if big else 25) if all(len(data[i,k])==80 for k in codes)]
print(len(n),'rounds')
if len(n)==(12 if big else 24):
 assert len(rows)==(5760 if big else 11520)
 assert all(collections.Counter(data[i,k][0]['position'] for i in n)==collections.Counter('123456'*(2 if big else 4)) for k in codes)
def bounds(v):
 if len(v)==24:return [round(x,4) for x in (m(v),sorted(v)[6],sorted(v)[-7])]
 return round(m(v),4)
with (d/('large-rounds.csv' if big else 'rounds.csv')).open('w') as f:
 w=csv.writer(f,lineterminator='\n')
 w.writerow(['round','section_ms','order','main_A','main_B','previous_center','previous_displaced','compensated_center','compensated_displaced'])
 for field in ['wall_ns','update_ns','wait_ns','p95']:
  vals=[]
  for i in n:
   t={k:(sorted(int(row['wall_ns']) for row in data[i,k])[75] if field=='p95' else m(int(row[field]) for row in data[i,k]))/1e6 for k in codes}
   t['M']=(t['A']+t['B'])/2
   vals.append(t)
   w.writerow([i,field.replace('_ns',''),''.join(sorted(codes,key=lambda k:data[i,k][0]['position']))]+[round(t[k],6) for k in codes])
  if n:
   print(field,{k:round(m(t[k] for t in vals),4) for k in codes+'M'})
   for a,b in ['AB','CM','DM','SM','TM','SC','TD']:
    v=[t[a]-t[b] for t in vals]
    pct=[(t[a]/t[b]-1)*100 for t in vals]
    print(a+'-'+b,bounds(v),'pct',bounds(pct),'faster',sum(x<0 for x in v),'median abs',round(m(map(abs,v)),4))
