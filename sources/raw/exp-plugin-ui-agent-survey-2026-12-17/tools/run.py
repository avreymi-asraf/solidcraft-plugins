"""Run probe steps against one headless MCP session. Steps in a python file defining steps(m, out)."""
import sys,json; sys.path.insert(0,'/home/user/research/tools'); from mcpc import MCP
def res(r):
    sc=r.get('structuredContent')
    if sc is None: return r
    x=sc.get('result',sc)
    if isinstance(x,dict) and 'result' in x: 
        u=x.get('usage',{}); return {'err':r.get('isError',False),'result':x['result'],'fuel':u.get('fuel_consumed'),'calls':u.get('host_calls'),'ms':u.get('running_ms')}
    return {'err':r.get('isError',False),'result':x}
def show(label,r,n=2500):
    print('###',label); print(json.dumps(res(r),indent=1,ensure_ascii=False)[:n]); sys.stdout.flush()
