"""Tiny MCP stdio client for solidcraft-cli mcp --headless. Use as a library or CLI."""
import json, subprocess, sys, os
class MCP:
    def __init__(self, plugins_dir, allow=('/home/user/research',), extra=()):
        args=['/home/user/bin/solidcraft-cli','--plugins-dir',plugins_dir,'--keep-plugin-approvals','mcp','--headless','--structured']
        for a in allow: args+=['--allow-path',a]
        args+=list(extra)
        self.p=subprocess.Popen(args,stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=open('/tmp/mcp.err','a'),text=True,bufsize=1)
        self.i=0
        r=self.rpc('initialize',{'protocolVersion':'2025-06-18','capabilities':{},'clientInfo':{'name':'probe','version':'0'}})
        self.server=r
        self.note('notifications/initialized',{})
    def note(self,m,p): self.p.stdin.write(json.dumps({'jsonrpc':'2.0','method':m,'params':p})+'\n'); self.p.stdin.flush()
    def rpc(self,m,p):
        self.i+=1; self.p.stdin.write(json.dumps({'jsonrpc':'2.0','id':self.i,'method':m,'params':p})+'\n'); self.p.stdin.flush()
        while True:
            line=self.p.stdout.readline()
            if not line: raise RuntimeError('server closed; see /tmp/mcp.err')
            msg=json.loads(line)
            if msg.get('id')==self.i: 
                if 'error' in msg: return {'rpc_error':msg['error']}
                return msg['result']
    def tools(self): return self.rpc('tools/list',{})['tools']
    def call(self,name,args):
        r=self.rpc('tools/call',{'name':name,'arguments':args})
        return r
    def cmd(self,id,params=None): 
        r=self.call('call_command',{'id':id,'params':params or {}})
        sc=r.get('structuredContent')
        if sc is not None: return {'isError':r.get('isError',False),**sc}
        return r
