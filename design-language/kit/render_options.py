"""Make one option picture per choice by letting SolidCraft render the option's real result.

    python3 render_options.py FOLDER ENTRY APPROVAL FIELD OUT_DIR OPTION [OPTION ...]
        [--view iso] [--size 512] [--camera JSON]

FOLDER is the installed plugin folder and APPROVAL its approval hash (from `plugin.install` with
`dry_run: true`, or `plugin.inspect`); HOME must be the one the plugin is installed under. Each
OPTION is run once through `plugin.run` with {FIELD: OPTION} and the result is snapshotted on a
transparent background, without grid or axes, so the picture is drawn in SolidCraft's own look.
Pictures land in OUT_DIR/<option>.png; point each option's `x-solidcraft-image` at them.

The CLI is `solidcraft-cli` on PATH, or the path in SOLIDCRAFT_CLI.
"""
import argparse
import json
import os
import subprocess
import tempfile


def render(cli, folder, entry, approval, field, option, out, view, size, camera=None):
    steps = [{"command": "plugin.run", "params": {"path": folder, "entry": entry, "approval": approval,
                                                   "params": {field: option}}}]
    with tempfile.NamedTemporaryFile('w', suffix='.json', delete=False) as f:
        json.dump(steps, f)
    args = [cli, 'snapshot', f.name, '--out', out, '--transparent', '--no-grid', '--no-axes',
            '--width', str(size), '--height', str(size)]
    args += ['--camera', camera] if camera else ['--view', view]
    r = subprocess.run(args, capture_output=True, text=True, timeout=300)
    os.unlink(f.name)
    return r.returncode, (r.stdout + r.stderr).strip()


def main():
    ap = argparse.ArgumentParser(description=__doc__.split('\n')[0])
    for a in ('folder', 'entry', 'approval', 'field', 'out_dir'):
        ap.add_argument(a)
    ap.add_argument('options', nargs='+')
    ap.add_argument('--view', default='iso', help='a named view, as solidcraft-cli snapshot takes it')
    ap.add_argument('--size', type=int, default=512, help='pixels; the host accepts up to 1024')
    ap.add_argument('--camera', help='a camera JSON for snapshot, instead of --view (one camera for the whole set)')
    a = ap.parse_args()
    os.makedirs(a.out_dir, exist_ok=True)
    cli = os.environ.get('SOLIDCRAFT_CLI', 'solidcraft-cli')
    for opt in a.options:
        code, log = render(cli, a.folder, a.entry, a.approval, a.field, opt,
                           os.path.join(a.out_dir, f'{opt}.png'), a.view, a.size, a.camera)
        print(f'{opt}: {"ok" if code == 0 else "failed"}', log[-200:].replace('\n', ' ') if code else '')


if __name__ == '__main__':
    main()
