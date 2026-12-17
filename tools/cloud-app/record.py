"""Record what a plugin looks like in use: frames from the cloud app, then a GIF or a still.

    import sys; sys.path.insert(0, 'tools/cloud-app'); from record import *
    rec('sprockets')                 # start a recording (a fresh frame folder)
    click(1316, 145); snap(1500)     # act through ui.sh, then keep a frame for 1.5 s
    ...
    gif('sprockets', crop=(0, 60, 1600, 870), width=960)   # -> OUT/sprockets.gif
    still('sprockets', idx=2, crop=(1200, 120, 368, 516))   # -> OUT/sprockets.png

Frames go to FRAMES/<name>/NNN-<ms>.png; the current recording's name is kept in FRAMES/.cur, so
the steps can run from separate python processes. FRAMES defaults to /tmp/record/frames and OUT
to /tmp/record/out (env RECORD_FRAMES, RECORD_OUT). Needs the app started by start.sh, ffmpeg and
Pillow.

What we learned recording eight plugins (2026-12-17):
- Previews take 8 to 20 s on the software renderer; wait before snapping, and keep the pointer on
  the dialog header: a pointer resting in the viewport left previews looking blank.
- Build the GIF palette from all frames (ffmpeg palettegen stats_mode=full) with no dithering, or
  small colours that appear late (yellow previews, the view cube, icons) turn grey.
- Look at a fresh screenshot before every click: menus and grids move as items are added.
"""
import glob
import os
import subprocess

from PIL import Image

HERE = os.path.dirname(os.path.abspath(__file__))
UI = os.path.join(HERE, 'ui.sh')
FRAMES = os.environ.get('RECORD_FRAMES', '/tmp/record/frames')
OUT = os.environ.get('RECORD_OUT', '/tmp/record/out')


def ui(*a):
    subprocess.run([UI, *map(str, a)], check=True)


def click(x, y): ui('click', x, y)
def dclick(x, y): ui('dclick', x, y)
def key(*k): ui('key', *k)
def typ(t): ui('type', t)
def wait(s=1): ui('wait', s)


def shot(path, crop=None):
    """Screenshot after a repaint; crop is ui.sh's WxH+X+Y."""
    ui('shot', path, *([crop] if crop else []))


def look(path='/tmp/record/look.png', box=None, w=800):
    """A screenshot to read: optionally cropped to box=(x, y, w, h), shrunk only if wider than w."""
    os.makedirs(os.path.dirname(path), exist_ok=True)
    full = '/tmp/record/_full.png'
    shot(full)
    im = Image.open(full)
    if box:
        im = im.crop((box[0], box[1], box[0] + box[2], box[1] + box[3]))
    if im.width > w:
        im = im.resize((w, round(im.height * w / im.width)))
    im.save(path)
    return path


def move(x, y):
    subprocess.run(['bash', '-c', f'DISPLAY=:99 xdotool mousemove {x} {y}'], check=True)


def drag(x1, y1, x2, y2, steps=12):
    """Press, move in steps, release: resizes floating panels and drags sliders."""
    moves = ''.join(f'xdotool mousemove {round(x1 + (x2 - x1) * i / steps)} {round(y1 + (y2 - y1) * i / steps)}; '
                    f'sleep 0.05; ' for i in range(1, steps + 1))
    subprocess.run(['bash', '-c', 'export DISPLAY=:99; w=$(xdotool search --name SolidCraft | head -1); '
                    f'xdotool windowfocus --sync $w; xdotool mousemove {x1} {y1}; sleep 0.2; xdotool mousedown 1; '
                    f'sleep 0.2; {moves}sleep 0.2; xdotool mouseup 1'], check=True)


def scroll(x, y, n=3, down=True):
    """Mouse wheel at x, y (down usually zooms the view out)."""
    subprocess.run(['bash', '-c', 'export DISPLAY=:99; w=$(xdotool search --name SolidCraft | head -1); '
                    f'xdotool windowfocus --sync $w; xdotool mousemove {x} {y}; '
                    f'for i in $(seq {n}); do xdotool click {5 if down else 4}; sleep 0.15; done'], check=True)


def rec(name):
    """Start a recording: an empty frame folder, remembered as the current one."""
    d = os.path.join(FRAMES, name)
    os.makedirs(d, exist_ok=True)
    for f in glob.glob(d + '/*.png'):
        os.remove(f)
    with open(os.path.join(FRAMES, '.cur'), 'w') as f:
        f.write(name)


def snap(hold=900):
    """Keep one frame of the current recording; hold is how long it shows, in ms."""
    name = open(os.path.join(FRAMES, '.cur')).read().strip()
    d = os.path.join(FRAMES, name)
    n = len(glob.glob(d + '/*.png')) + 1
    shot(f'{d}/{n:03d}-{hold}.png')


def _frames(name, crop, width):
    for f in sorted(glob.glob(os.path.join(FRAMES, name, '*.png'))):
        im = Image.open(f).convert('RGB')
        if crop:
            im = im.crop((crop[0], crop[1], crop[0] + crop[2], crop[1] + crop[3]))
        if im.width > width:
            im = im.resize((width, round(im.height * width / im.width)), Image.LANCZOS)
        yield f, im


def gif(name, crop=None, width=960, out=None):
    """The recording as a GIF; one palette from all frames, no dithering."""
    tmp = os.path.join(FRAMES, f'_{name}')
    os.makedirs(tmp, exist_ok=True)
    for f in glob.glob(tmp + '/*'):
        os.remove(f)
    lines = []
    for i, (f, im) in enumerate(_frames(name, crop, width)):
        p = f'{tmp}/{i:03d}.png'
        im.save(p)
        ms = int(os.path.basename(f).split('-')[1][:-4])
        lines += [f"file '{p}'", f'duration {ms / 1000:.2f}']
    lines.append(f"file '{p}'")  # the concat demuxer needs the last file again for its duration to count
    with open(f'{tmp}/list.txt', 'w') as fh:
        fh.write('\n'.join(lines) + '\n')
    out = out or os.path.join(OUT, f'{name}.gif')
    os.makedirs(os.path.dirname(out), exist_ok=True)
    subprocess.run(['ffmpeg', '-y', '-loglevel', 'error', '-f', 'concat', '-safe', '0', '-i', f'{tmp}/list.txt',
                    '-vf', 'split[a][b];[a]palettegen=stats_mode=full:max_colors=256[p];[b][p]paletteuse=dither=none',
                    '-fps_mode', 'vfr', out], check=True)
    return out, os.path.getsize(out)


def still(name, idx=-1, crop=None, width=1600, out=None):
    """One frame of a recording as a PNG (a close-up: crop it and keep it at 1:1)."""
    frames = list(_frames(name, crop, width))
    out = out or os.path.join(OUT, f'{name}.png')
    os.makedirs(os.path.dirname(out), exist_ok=True)
    frames[idx][1].save(out)
    return out
