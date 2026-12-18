"""Make the Head plugin's option pictures and color swatches with SolidCraft.

    python3 scripts/pictures.py FOLDER APPROVAL [hair] [beard] [swatches]

FOLDER is the installed plugin folder and APPROVAL its approval hash (as for
design-language/kit/render_options.py); with no set named, all three are made. Run from
plugins/head after scripts/build.sh. The CLI is `solidcraft-cli` on PATH, or SOLIDCRAFT_CLI.

- hair, beard: the Add entry's own result for each option, through render_options.py, one camera
  per set (hair from the side and above, so the back and top show; beard from the front).
- swatches: a sphere in each skin, hair and eye color, as the plugin colors its bodies, rendered by
  SolidCraft at 128 px on a transparent background.
"""
import json
import os
import subprocess
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
KIT = os.path.join(ROOT, '..', '..', 'design-language', 'kit', 'render_options.py')
CLI = os.environ.get('SOLIDCRAFT_CLI', 'solidcraft-cli')

CAMERAS = {
    'hair': {"target": [0, 0.3, 6.0], "yaw": 1.05, "pitch": 0.3, "distance": 15},
    'beard': {"target": [0, -0.6, 5.0], "yaw": 0.55, "pitch": 0.12, "distance": 12.5},
}


def options(field):
    """The option keys of a choice field, from plugin.json."""
    manifest = json.load(open(os.path.join(ROOT, 'plugin.json')))
    add = next(e for e in manifest['entry_points'] if e['name'] == 'add')
    return [o['const'] for o in add['input_schema']['properties'][field]['oneOf']]


def option_pictures(folder, approval, field):
    out = os.path.join(ROOT, 'pictures', field)
    subprocess.run([sys.executable, KIT, folder, 'add', approval, field, out, *options(field),
                    '--camera', json.dumps(CAMERAS[field])], check=True)
    try:  # the same pixels, a quarter smaller
        from PIL import Image
        for key in options(field):
            path = os.path.join(out, f'{key}.png')
            Image.open(path).save(path, optimize=True)
    except ImportError:
        pass


def swatches():
    colors = json.loads(subprocess.run([os.path.join(ROOT, 'target', 'release', 'head-tool'), 'colors'],
                                       capture_output=True, text=True, check=True).stdout)
    for field, by_key in colors.items():
        os.makedirs(os.path.join(ROOT, 'swatches', field), exist_ok=True)
        for key, color in by_key.items():
            steps = [{"command": "solid.sphere", "params": {"radius": 10, "center": [0, 0, 0], "body_name": "Swatch"}},
                     {"command": "appearance.assign", "params": {"bodies": ["Swatch"], "color": color}}]
            with tempfile.NamedTemporaryFile('w', suffix='.json', delete=False) as f:
                json.dump(steps, f)
            png = os.path.join(ROOT, 'swatches', field, f'{key}.png')
            r = subprocess.run([CLI, 'snapshot', f.name, '--out', png, '--transparent', '--no-grid', '--no-axes',
                                '--width', '128', '--height', '128',
                                '--camera', json.dumps({"target": [0, 0, 0], "yaw": 0.6, "pitch": 0.45, "distance": 30})],
                               capture_output=True, text=True)
            os.unlink(f.name)
            print(f'{field}/{key}: {"ok" if r.returncode == 0 else "failed " + r.stderr[-200:]}')


def main():
    if len(sys.argv) < 3:
        sys.exit(__doc__)
    folder, approval, sets = sys.argv[1], sys.argv[2], sys.argv[3:] or ['hair', 'beard', 'swatches']
    for s in sets:
        swatches() if s == 'swatches' else option_pictures(folder, approval, s)


if __name__ == '__main__':
    main()
