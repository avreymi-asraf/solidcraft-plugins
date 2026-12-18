"""What does each plugin leave in the design? Run one entry per plugin headless and list names."""
import sys, json
sys.path.insert(0, '/home/user/research/tools')
from mcpc import MCP

RUNS = [
    ('voronoi-cutouts.panel', {}, None),
    ('lettering.add', {"text": "Text", "place": [{"type": "face", "body": "Body1", "point": [50, 30, 10]}], "edge": []}, 'box'),
    ('first-gear-maker.spur', {}, None),
    ('solidcraft-sprockets.make-sprocket', {"teeth": 20, "face_width": 7.1}, None),
    ('opengrid.board', {}, None),
    ('for-scale.add', {}, None),
    ('curve-generator.hammered', {}, None),
]
only = sys.argv[1:]
out = {}
for tool, args, setup in RUNS:
    if only and tool not in only: continue
    m = MCP('/tmp/mv2/plugins', allow=('/tmp', '/mnt/project-files/plugins'))
    try:
        if setup == 'box':
            m.cmd('solid.box', {'length': 100, 'width': 60, 'height': 10})
        before = m.cmd('document.inspect', {})['result']
        r = m.call(tool, args)
        sc = r.get('structuredContent') or r
        err = r.get('isError') or 'rpc_error' in r
        d = m.cmd('document.inspect', {})['result']
        b0 = {f['id'] for f in before['timeline']}
        tl = [f for f in d['timeline'] if f['id'] not in b0]
        params = m.cmd('parameters.list', {'filter': 'user'})['result']['parameters']
        rec = {
            'error': json.dumps(sc)[:300] if err else None,
            'reply_keys': list((sc.get('result') or {}).get('result', {}).keys()) if not err and isinstance((sc.get('result') or {}).get('result'), dict) else None,
            'bodies': [b['name'] for b in d['bodies']],
            'sketches': [s['name'] for s in d['sketches']],
            'timeline': [(f['name'], f['type']) for f in tl],
            'folders': d['timeline_folders'],
            'user_params': [(p['name'], p.get('expression'), p.get('comment')) for p in params],
            'model_params': len([p for p in d['params'] if p.get('model')]),
            'metadata': d.get('metadata'),
        }
        out[tool] = rec
        print('==', tool); print(json.dumps(rec, indent=1)[:2500])
    finally:
        m.p.kill()
json.dump(out, open('/tmp/survey/leaves.json', 'w'), indent=1)
