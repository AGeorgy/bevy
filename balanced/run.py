from pathlib import Path
import itertools,random,subprocess as sp,statistics as st,os,csv,json,sys
d=Path(__file__).parent.resolve()
rng=random.Random(451)
codes='ABCDST'
orders=[''.join(codes[(j+k)%6] for j in (0,1,5,2,4,3)) for k in range(6)]*(2 if os.getenv('BIG') else 4)
rng.shuffle(orders)
ps={}
def read(p,prefix):
 for line in p.stdout:
  if prefix in line: return line.split(prefix,1)[1]
  print(line.strip(),flush=True)
 raise RuntimeError(p.wait())
try:
 for key,exe in [('A','main'),('C','old'),('S','compensated'),('B','main')]:
  p=sp.Popen([d/exe,'centered_performance','--exact','--ignored','--nocapture'],env=dict(os.environ,WGPU_BACKEND='metal'),text=True,stdin=sp.PIPE,stdout=sp.PIPE)
  ps[key]=p
  read(p,'READY')
  print('ready',key,flush=True)
 with (d/('large-frames.csv' if os.getenv('BIG') else 'frames.csv')).open('w') as f:
  w=csv.writer(f)
  w.writerow(['round','position','case','process','frame','wall_ns','update_ns','wait_ns'])
  for i,order in enumerate(orders):
   times={}
   for pos,key in enumerate(order):
    worker={'D':'C','T':'S'}.get(key,key)
    p=ps[worker]
    p.stdin.write(('D' if key in 'DT' else 'C')+'\n');p.stdin.flush()
    ns=json.loads(read(p,'SAMPLES '));assert len(ns)==80
    for j,(t,u) in enumerate(ns):w.writerow([i+1,pos+1,key,worker,j+1,t,u,t-u])
    times[key]=round(st.median(x[0] for x in ns)/1e6,4)
    f.flush()
   print(i+1,times,flush=True)
finally:
 for p in ps.values():
  if p.poll() is None:p.stdin.write('quit\n');p.stdin.flush()
 for p in ps.values():assert p.wait()==0
