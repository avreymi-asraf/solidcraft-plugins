import json,glob,os,re,collections
rows=[]
C=collections.Counter
ext=C(); caps=C(); worlds=C()
def walk(o,f):
    if isinstance(o,dict):
        f(o)
        for v in o.values(): walk(v,f)
    elif isinstance(o,list):
        for v in o: walk(v,f)
for p in sorted(glob.glob('pj/*.json')):
    key=os.path.basename(p)[:-5]
    m=json.load(open(p))
    rt=m.get('runtime',{}) or {}
    ents=rt.get('entries',{}) or {}
    if isinstance(ents,list): ents={e.get('name',str(i)):e for i,e in enumerate(ents)}
    cap=m.get('capabilities',[])
    for c in cap: caps[c.split('@')[0]]+=1
    kinds=C(e.get('kind','command') for e in ents.values())
    nprops=0; ndesc=0; ntitle=0; hostui_false=0; noslot=0; dialog_false=0
    keys=C()
    for e in ents.values():
        if e.get('host_ui') is False: hostui_false+=1
        s=e.get('input_schema') or {}
        if s.get('x-solidcraft-dialog') is False: dialog_false+=1
        props=s.get('properties',{}) or {}
        for k,v in props.items():
            nprops+=1
            if isinstance(v,dict):
                if v.get('description'): ndesc+=1
                if v.get('title'): ntitle+=1
        def f(d):
            for k in d:
                if isinstance(k,str) and k.startswith('x-solidcraft'): keys[k]+=1; ext[k]+=1
            if 'unit' in d: keys['unit']+=1; ext['unit']+=1
        walk(s,f)
    ui=rt.get('ui',{}) or {}
    panels=len(ui.get('panels',[]) or []); wss=len(ui.get('workspaces',[]) or [])
    rg=rt.get('ribbon_groups') or m.get('ribbon_groups') or []
    rows.append(dict(key=key,name=m.get('name'),ver=m.get('version'),caps=[c for c in cap],nent=len(ents),kinds=dict(kinds),
        nprops=nprops,desc=ndesc,title=ntitle,hostui_false=hostui_false,dialog_false=dialog_false,panels=panels,workspaces=wss,
        ribbon_groups=len(rg) if isinstance(rg,list) else len(rg), ext=dict(keys), shaders='shaders' in json.dumps(m)[:5000] and not rt.get('module'),
        module=rt.get('module')))
json.dump(rows,open('/home/user/research/survey.json','w'),indent=1)
print('plugins',len(rows))
print('caps',caps.most_common())
print('ext',ext.most_common(60))
tp=sum(r['nprops'] for r in rows); print('props',tp,'with description',sum(r['desc'] for r in rows),'with title',sum(r['title'] for r in rows))
print('host_ui false plugins',sum(1 for r in rows if r['hostui_false']), 'entries',sum(r['hostui_false'] for r in rows))
print('dialog false',sum(1 for r in rows if r['dialog_false']))
print('with panels',sum(1 for r in rows if r['panels']),'workspaces',sum(1 for r in rows if r['workspaces']), 'ribbon_groups',sum(1 for r in rows if r['ribbon_groups']))
print('no module',[r['key'] for r in rows if not r['module']])
print('entries total',sum(r['nent'] for r in rows))
for r in sorted(rows,key=lambda r:-r['nent'])[:25]: print(r['key'],r['nent'],r['kinds'],'props',r['nprops'],'desc',r['desc'],'pan',r['panels'],'ws',r['workspaces'],'rg',r['ribbon_groups'],'hu0',r['hostui_false'],r['caps'])
