import sys,json,glob,os,zipfile,shutil
sys.path.insert(0,'tools'); from mcpc import MCP
m=MCP('/home/user/research/plugins-dir')
sel=sys.argv[1:] or [os.path.basename(z)[:-4] for z in sorted(glob.glob('workshop/pkg/*.zip'))]
res={}
for key in sel:
    z=f'workshop/pkg/{key}.zip'
    # normalise: extract to folder named after id
    tmp=f'/home/user/research/unz/{key}'; shutil.rmtree(tmp,ignore_errors=True); os.makedirs(tmp)
    zipfile.ZipFile(z).extractall(tmp)
    pj=[p for p in glob.glob(tmp+'/**/plugin.json',recursive=True)]; pj=min(pj,key=len); root=os.path.dirname(pj)
    pid=json.load(open(pj))['id']
    pkg=f'/home/user/research/pkgs/{pid}'; shutil.rmtree(pkg,ignore_errors=True); shutil.copytree(root,pkg)
    zp=f'/home/user/research/rezip/{pid}.zip'; os.makedirs('/home/user/research/rezip',exist_ok=True)
    if os.path.exists(zp): os.remove(zp)
    shutil.make_archive(zp[:-4],'zip',pkg)
    pkg=zp
    d=m.cmd('plugin.install',{'path':pkg,'dry_run':True})
    if d.get('isError'): res[key]=('dry-err',str(d)[:300]); continue
    r=d['result']; perm=r.get('permissions',{})
    approve={}
    if perm.get('command_groups'): approve['command_groups']=perm['command_groups']
    fol=[]
    for f in perm.get('files',[]) or []:
        nm=f.get('name') if isinstance(f,dict) else f
        p=f'/home/user/research/grants/{pid}/{nm}'; os.makedirs(p,exist_ok=True)
        fol.append({'name':nm,'path':p,'read':bool(f.get('read',True)) if isinstance(f,dict) else True,'write':bool(f.get('write',False)) if isinstance(f,dict) else False})
    if fol: approve['folders']=fol
    lim=r.get('limits',{}); hl=r.get('host_limits',{})
    if lim.get('fuel',0)>10_000_000: approve['fuel']=lim['fuel']
    if lim.get('memory_mib',0)>64: approve['memory_mib']=lim['memory_mib']
    if perm.get('input_folder'): approve['input_folder']=True
    params={'path':pkg,'approval':r['approval'],'replace':True}
    if approve: params['approve']=approve
    i=m.cmd('plugin.install',params)
    res[key]=('ok' if not i.get('isError') else 'err', str(i.get('result',i))[:200] if i.get('isError') else perm)
for k,v in res.items(): print(k,v[0],v[1] if v[0]!='ok' else json.dumps(v[1])[:150])
