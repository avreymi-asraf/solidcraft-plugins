import json,glob,os,re
out=[]
for p in sorted(glob.glob('pj/*.json')):
    key=os.path.basename(p)[:-5]; s=open(p).read(); m=json.loads(s); rt=m.get('runtime') or {}
    ents=rt.get('entries') or []
    if isinstance(ents,dict): ents=list(ents.values())
    cmd=[e for e in ents if e.get('kind','command')=='command']
    if not cmd: continue
    props=[];reads=0;entry_desc=0
    for e in cmd:
        sc=e.get('input_schema') or {}
        if e.get('effect')=='read': reads+=1
        if sc.get('description') or e.get('description'): entry_desc+=1
        for k,v in (sc.get('properties') or {}).items():
            if isinstance(v,dict): props.append(v)
    n=len(props) or 1
    desc=sum(1 for v in props if v.get('description'))/n
    units=sum(1 for v in props if v.get('unit'))
    numeric=sum(1 for v in props if v.get('type') in ('number','integer'))
    bounded=sum(1 for v in props if v.get('type') in ('number','integer') and ('minimum' in v or 'maximum' in v))/(numeric or 1)
    choices=sum(1 for v in props if 'oneOf' in v or 'enum' in v)
    titled_choices=sum(1 for v in props if 'oneOf' in v)
    agent = round(100*(0.5*desc+0.25*bounded+0.25*(entry_desc/len(cmd))) ) if props else None
    human=sum(len(re.findall(x,s)) for x in ['x-solidcraft-image','x-solidcraft-swatch','x-solidcraft-section"','x-solidcraft-visible-when','x-solidcraft-help','x-solidcraft-icon','"dialog_hook": *true','x-solidcraft-selection'])
    out.append(dict(key=key,name=m['name'],entries=len(cmd),props=len(props),desc=round(desc,2),bounded=round(bounded,2),entry_desc=entry_desc,reads=reads,agent=agent,human=human,panels=len((rt.get('ui') or {}).get('panels') or []),hu0=sum(1 for e in cmd if e.get('host_ui') is False),jobs=sum(1 for e in cmd if e.get('job'))))
json.dump(out,open('/home/user/research/scores.json','w'),indent=1)
for r in sorted(out,key=lambda r:-(r['agent'] or 0)): print(f"{r['key'][:34]:34} ent{r['entries']:3} props{r['props']:4} desc{r['desc']:5} bnd{r['bounded']:5} edesc{r['entry_desc']:3} reads{r['reads']:3} agent{r['agent']} human{r['human']} pan{r['panels']} hu0{r['hu0']} jobs{r['jobs']}")
