"""Print the numbers of the plugin-UI survey from the saved data (workshop/pj, tools_list.json, runs/09-sweep.jsonl)."""
import json, glob, os, re, statistics, collections
C = collections.Counter
pjs = {}
for p in sorted(glob.glob('workshop/pj/*.json')):
    pjs[os.path.basename(p)[:-5]] = json.load(open(p))
print('plugins', len(pjs))
cmd = {k: m for k, m in pjs.items() if any(c.startswith('commands@') for c in m.get('capabilities', []))}
print('plugins declaring commands@', len(cmd))
root_desc = sorted(m['id'] for m in cmd.values()
                   if any((e.get('input_schema') or {}).get('description') for e in (m.get('runtime') or {}).get('entries') or [] if isinstance(e, dict)))
print('command plugins with a root input_schema description on at least one entry', len(root_desc), root_desc)
dl = [len(m.get('description', '')) for m in pjs.values()]
print('plugin description length: median', statistics.median(dl), 'max', max(dl))
reads = C()
for m in pjs.values():
    for e in (m.get('runtime') or {}).get('entries') or []:
        if isinstance(e, dict) and e.get('effect') == 'read': reads[m['id']] += 1
print('entries with effect read', sum(reads.values()), 'in plugins', len(reads))
forms = sorted(m['id'] for m in pjs.values() if any(c.startswith('forms@') for c in m.get('capabilities', [])))
print('plugins declaring forms@', len(forms))
# tools/list
tl = json.load(open('tools_list.json'))
plug = [t for t in tl if t.get('plugin')]
print('tools/list tools', len(tl), 'plugin tools', len(plug))
total = len(json.dumps(tl))
print('tools/list JSON chars', total)
def ui_bytes(o):
    n = 0
    if isinstance(o, dict):
        for k, v in o.items():
            if isinstance(k, str) and k.startswith('x-solidcraft'): n += len(json.dumps({k: v}))
            else: n += ui_bytes(v)
    elif isinstance(o, list):
        for v in o: n += ui_bytes(v)
    return n
schema = sum(len(json.dumps(t.get('inputSchema', {}))) for t in plug)
ui = sum(ui_bytes(t.get('inputSchema', {})) for t in plug)
print('plugin inputSchema chars', schema, 'of which x-solidcraft-* key/value chars', ui, f'({ui/schema:.0%})')
sizes = sorted(((len(json.dumps(t)), t['name']) for t in plug), reverse=True)
print('median plugin tool definition chars', statistics.median(s for s, _ in sizes))
print('largest tool definitions', sizes[:3])
byp = C(); nbyp = C()
for t in plug:
    byp[t['plugin']['id']] += len(json.dumps(t)); nbyp[t['plugin']['id']] += 1
print('largest plugins (chars, tools)', [(k, v, nbyp[k]) for k, v in byp.most_common(6)])
descs = C(t['plugin']['id'] for t in plug)
same = [pid for pid in descs if len({re.sub(r'Runs the entry `[^`]+`', '', t['description']) for t in plug if t['plugin']['id'] == pid}) == 1]
print('plugins whose tool descriptions differ only in the entry name', len(same), 'of', len(descs))
boiler = sum(len(t['description'].split('<plugin-text>')[0]) for t in plug)
print('description text before <plugin-text>, summed over plugin tools', boiler)
# sweep
rs = [json.loads(l) for l in open('runs/09-sweep.jsonl')]
print('sweep calls', len(rs), C(r['outcome'] for r in rs))
