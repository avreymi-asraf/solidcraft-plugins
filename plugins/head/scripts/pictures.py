"""Make the Head plugin's color swatches with SolidCraft.

    python3 scripts/pictures.py [skin] [hair_color] [glasses_color] [eye_color]

Run from plugins/head after scripts/build.sh. With no field named, renders all swatches.
Uses `solidcraft-cli` on PATH, or SOLIDCRAFT_CLI.
"""
import json
import os
import subprocess
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
CLI = os.environ.get('SOLIDCRAFT_CLI', 'solidcraft-cli')


def swatches(only=None):
    colors = json.loads(subprocess.run(
        [os.path.join(ROOT, 'target', 'release', 'head-tool'), 'colors'],
        capture_output=True, text=True, check=True
    ).stdout)
    for field, by_key in colors.items():
        if only and field not in only:
            continue
        os.makedirs(os.path.join(ROOT, 'swatches', field), exist_ok=True)
        for key, color in by_key.items():
            steps = [
                {"command": "solid.sphere", "params": {"radius": 10, "center": [0, 0, 0], "body_name": "Swatch"}},
                {"command": "appearance.assign", "params": {"bodies": ["Swatch"], "color": color}},
            ]
            with tempfile.NamedTemporaryFile('w', suffix='.json', delete=False) as f:
                json.dump(steps, f)
                tmp_path = f.name
            png = os.path.join(ROOT, 'swatches', field, f'{key}.png')
            r = subprocess.run(
                [CLI, 'snapshot', tmp_path, '--out', png, '--transparent', '--no-grid', '--no-axes',
                 '--width', '128', '--height', '128',
                 '--camera', json.dumps({"target": [0, 0, 0], "yaw": 0.6, "pitch": 0.45, "distance": 30})],
                capture_output=True, text=True
            )
            os.unlink(tmp_path)
            print(f'{field}/{key}: {"ok" if r.returncode == 0 else "failed " + r.stderr[-200:]}')


if __name__ == '__main__':
    swatches(set(sys.argv[1:]) or None)
