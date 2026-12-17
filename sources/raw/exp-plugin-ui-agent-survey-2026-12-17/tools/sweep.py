import sys,json,time,signal; sys.path.insert(0,'/home/user/research/tools'); from run import *
tl=json.load(open('/home/user/research/tools_list.json'))
pj={}
import glob,os
for p in glob.glob('/home/user/research/workshop/pj/*.json'):
    m=json.load(open(p)); pj[m['id']]=m
jobs=set()
for pid,m in pj.items():
    for e in (m.get('runtime') or {}).get('entries') or []:
        if isinstance(e,dict) and e.get('job'): jobs.add(f"{pid}.{e['name']}")
out=open('/home/user/research/runs/09-sweep.jsonl','a')
done=set()
try:
    for l in open('/home/user/research/runs/09-sweep.jsonl'): done.add(json.loads(l)['tool'])
except: pass
m=MCP('/home/user/research/plugins-dir')
cur=None
for t in tl:
    n=t['name']
    if '.' not in n or n in done: continue
    if t['plugin']['kind']!='command': continue
    pid=t['plugin']['id']
    if pid!=cur:
        cur=pid
        try: m.call('call_command',{'id':'file.new','params':{}})
        except Exception as e: pass
    if n in jobs:
        out.write(json.dumps({'tool':n,'outcome':'skipped-job'})+'\n'); out.flush(); continue
    t0=time.time()
    try:
        r=m.call(n,{})
    except Exception as e:
        out.write(json.dumps({'tool':n,'outcome':'crash','text':str(e)})+'\n'); out.flush()
        m=MCP('/home/user/research/plugins-dir'); continue
    dt=time.time()-t0
    if 'rpc_error' in r: rec={'tool':n,'outcome':'schema','text':r['rpc_error']['message']}
    else:
        x=res(r)
        rec={'tool':n,'outcome':'error' if x.get('err') else 'ok','text':json.dumps(x.get('result'),ensure_ascii=False)[:600],'fuel':x.get('fuel'),'s':round(dt,2)}
    out.write(json.dumps(rec,ensure_ascii=False)+'\n'); out.flush()
