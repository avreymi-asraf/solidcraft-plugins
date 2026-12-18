"""After a plugin ran: can the result be moved with SolidCraft's own tools, and does the plugin's Edit keep that move?"""
import sys, json
sys.path.insert(0, '/home/user/research/tools')
from mcpc import MCP

def bodies(m):
    bs = m.call('inspect_design', {})['structuredContent']['result']['bodies']
    return [(b['name'], round(b['volume_mm3'], 1), [round(x, 3) for x in b['center_of_mass']]) for b in bs]

def names(m):
    d = m.cmd('document.inspect', {})['result']
    return {'bodies': [b['name'] for b in d['bodies']], 'timeline': [(f['name'], f['type'], f['error']) for f in d['timeline']],
            'folders': [(f['name'], f['features']) for f in d['timeline_folders']]}

out = {}
# 1. First Gear Maker: its own body; Move/Copy; then the plugin's edit (the same entry with `gear`).
m = MCP('/tmp/mv2/plugins', allow=('/tmp', '/mnt/project-files/plugins'))
res = m.call('first-gear-maker.spur', {})['structuredContent']['result']['result']
g = {'made': bodies(m)}
g['move'] = m.cmd('solid.move', {'bodies': [res['body']], 'translate': [40, 10, 0]})['result']['name']
g['after_move'] = bodies(m)
m.call('first-gear-maker.spur', {'gear': res['gear'], 'teeth': 14})
g['after_plugin_edit'] = bodies(m); g['names'] = names(m)
out['first-gear-maker'] = g; m.p.kill()

# 2. Lettering: words joined to the user's body; the sketch tool; then the plugin's Edit.
m = MCP('/tmp/mv2/plugins', allow=('/tmp', '/mnt/project-files/plugins'))
m.cmd('solid.box', {'length': 100, 'width': 60, 'height': 10})
m.call('lettering.add', {"text": "Text", "place": [{"type": "face", "body": "Body1", "point": [50, 30, 10]}], "edge": []})
l = {'made': bodies(m), 'names': names(m)}
m.cmd('sketch.edit', {'sketch': 'Lettering 1 sketch'})
si = m.cmd('sketch.inspect', {})['result']
l['sketch'] = {'curves': len(si['curves']), 'dof': si['dof'], 'constraints': len(si['constraints']),
               'guide_line': [c for c in si['curves'] if c['id'] == 'l1'], 'text_link': si['links']}
l['edit_text_at'] = m.cmd('sketch.edit_text', {'link': 'j1', 'at': [20, 15]}).get('isError')
m.cmd('sketch.finish', {})
l['after_edit_text_at'] = bodies(m)
m.cmd('sketch.edit', {'sketch': 'Lettering 1 sketch'})
m.cmd('sketch.move', {'entities': ['l1'], 'translate': [-25, 12]})
m.cmd('sketch.finish', {})
l['after_moving_guide_line'] = bodies(m)
r = m.call('lettering.edit', {"lettering": "Lettering 1", "size": 8})['structuredContent']['result']['result']
l['plugin_edit_place'] = r['settings']['place']; l['plugin_edit_warnings'] = r['warnings']
l['after_plugin_edit'] = bodies(m)
out['lettering'] = l; m.p.kill()
print(json.dumps(out, indent=1))
json.dump(out, open('/tmp/survey/moves.json', 'w'), indent=1)
