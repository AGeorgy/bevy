from pathlib import Path
import csv, subprocess, random, json, os, statistics as stats
d=Path(__file__).parent.resolve()
os.environ.update(WGPU_BACKEND="metal")
for key in ["BIG","OFFSET"]: os.environ.pop(key,None)
procs={}
probes={}
def read(p,prefix):
 for line in p.stdout:
  if prefix in line: return line.split(prefix,1)[1]
 raise RuntimeError(p.wait())
try:
 for key in 'ACBD':
  p=subprocess.Popen([d/key,'centered_performance','--exact','--ignored','--nocapture'],text=True,stdin=subprocess.PIPE,stdout=subprocess.PIPE)
  procs[key]=p
  msg=read(p,'READY ')
  if key in 'AC':probes[key]=msg
  assert 'Apple M1 Pro' in msg and msg==probes['A' if key in 'AB' else 'C'],msg
  print(key,msg.strip(),flush=True)
 rng=random.Random(26993)
 modes=['static','animate','resize']
 sequences={mode:[''.join('ABCD'[(j+k)%4] for j in (0,1,3,2)) for k in range(4)]*6 for mode in modes}
 for seq in sequences.values():rng.shuffle(seq)
 with (d/'frames.csv').open('x') as out:
  w=csv.writer(out)
  w.writerow(['round','mode','position','case','frame','wall_ns','edit_ns','update_ns','wait_ns'])
  for i in range(24):
   rng.shuffle(modes)
   for mode in modes:
    result={}
    for pos,key in enumerate(sequences[mode][i]):
     p=procs[key]
     p.stdin.write(mode+'\n');p.stdin.flush()
     rows=json.loads(read(p,'SAMPLES '));assert len(rows)==80
     for j,(t,e,u) in enumerate(rows):
      assert t>=e+u and u>0
      w.writerow([i+1,mode,pos+1,key,j+1,t,e,u,t-e-u])
     out.flush()
     result[key]=round(stats.median(r[0] for r in rows)/1e6,4)
    print(i+1,mode,result,flush=True)
finally:
 for p in procs.values():
  if p.poll() is None:p.stdin.write('quit\n');p.stdin.flush()
 for p in procs.values():assert p.wait()==0
