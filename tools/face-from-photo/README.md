# face-from-photo

Fills the [Head plugin](../../plugins/head/)'s face fields from a photo of a face, on this machine.
A front photo goes in (and, if you have one, a photo with the head turned); a **face code** and the
fields come out. Paste the code into the **Face code** field of Add Head or Edit Head, or pass
`{"face_code": CODE}` to `head.add` / `head.edit`. Every field the code fills can still be changed
by hand; a field you change keeps your value.

```sh
python3 -m venv .venv && .venv/bin/pip install -r requirements.txt
.venv/bin/python face_from_photo.py front.jpg                 # the face code and the fields
.venv/bin/python face_from_photo.py front.jpg --side side.jpg # the nose and chin depth from the side photo
.venv/bin/python face_from_photo.py front.jpg --json          # everything, for a program
.venv/bin/python face_from_photo.py front.jpg --debug out.png # the photo with its landmarks and hair marked
```

## Nothing leaves the machine

The photo is read here and never sent anywhere. MediaPipe's face landmarker and its hair and skin
segmenter run locally; their two model files are downloaded once from Google's MediaPipe model
storage, checked against the SHA-256 sums pinned in `face_from_photo.py`, and kept in
`~/.cache/face-from-photo/` (or `$FACE_FROM_PHOTO_MODELS`).

## How it measures a face

1. MediaPipe finds 478 landmarks on the face.
2. The upper face's landmarks are fitted to MediaPipe's canonical face mesh, which turns the face
   to look at the camera and gives its pose. A face that leans in the picture is first turned
   upright.
3. Each field is one ratio of landmarks, the same ratio the plugin builds its face for
   (`plugins/head/src/face.rs`), read against the average of the test portraits.
4. MediaPipe gives back only part of a face's real difference from the average: its face model
   pulls every face toward its own mean. Where the check measured that share (the *gain*) as at
   least 0.45, the field is divided by it. The other fields stay near the average and are listed as
   **weak**: set them by eye if they matter.
5. Skin, hair color, hair style, hairline and eye color are **guessed** from the photo's colors and
   a hair segmentation: check them. The **beard is not read** (the segmenter counts a beard as
   skin): choose it in the dialog.

## How well it works

From `check.py all` on 22 public-domain portraits of 17 people (`check/results/summary.md`; the
photos and their sources are in `check/photos/`):

| A photo gives | Fields | Evidence |
|---|---|---|
| **Well** | face length, eye spacing, eye opening, eye tilt, brow height, mouth width, chin length | MediaPipe gives back 48 to 78% of a known change to a real photo, and two photos of one person agree 2 to 11 times better than two people's |
| **Roughly** | cheek, jaw and chin width, nose width, eye width, lip fullness | two photos of one person agree (within / between 0.2 to 0.4), but MediaPipe gives back only 6 to 33% of a real difference, so the value stays near the average |
| **Weakly** | forehead width, nose length, nose and chin depth | neither test holds well (the side photo for the depth was not tested on real photos: the test set has none) |
| **A guess** | skin, hair color, hair style, hairline, eye color | by eye on the side-by-side pictures: a fitting hair style on all 22 (its afro threshold was set on these portraits, none of which has an afro), hair color right but for one blond read as brown, skin plausible on all; eye color not judged |
| **Nothing** | beard, back of head, ears, neck | not read: choose them |

A smile changes eye opening, brow height, lip fullness and mouth width: use a photo with a neutral
face. What to expect of the head: its proportions move toward the person's, and its hair and
colors follow the photo, but the face is one generic adult face, so it does not become a
recognizable likeness. At 7 mm high, hair, colors and beard do more for a resemblance than the face.

## What it refuses

Exit status 2 and a message saying what to change, for: no face in the picture; two or more faces
(crop to one); a face under 90 pixels wide; a head turned more than 25 degrees (use it as `--side`).
A face that leans in the picture is turned upright and measured, with a note.

## The check

```sh
SCCLI=/path/to/solidcraft-cli .venv/bin/python check.py all     # 40 to 60 minutes on 4 cores
.venv/bin/python check.py summary                               # the tables again, from the reports
```

It writes `check/results/`: `summary.md` (every table), `report-*.json`, `side-by-side/` (each
photo next to the head built from it, front and three-quarter) and `warp/` (a photo warped the way
the plugin moves its landmarks for one field). The checks:

- **warp**: each portrait warped as the plugin would change one field, read again: the gain.
- **calibrate**: the average portrait and the gains, written to `average_photo.json`.
- **synthetic** (a): heads built from known fields, rendered by SolidCraft, read again.
- **photos** (b): each portrait to fields to a head to a render, read again; the side-by-side
  pictures.
- **repeat** (c): two portraits of one person against two people, field by field.
- **robust** (d): a tilted photo, small photos, a turned head, a picture with no face, two faces,
  glasses.
