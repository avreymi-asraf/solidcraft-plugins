# Head plugin and face-from-photo: session write-up

Date of the work: 2026-12-17 to 2026-12-18. Written 2026-12-19.
Thread: "Shape the Figures plugin idea". Code: [PR 18](https://github.com/avreymi-asraf/solidcraft-plugins/pull/18) (open), commits `4aca9d4` and `2fcb651`.
Full experiment record: `sources/extract/exp-head-e2e-2026-12-18.md` in the repo.

## 1. Goal

The owner wants a **Figures** plugin for SolidCraft: small figures, about 5 cm tall, that look as much as possible like the real people they represent.

How the goal narrowed during the conversation:

1. Only a **full 3D figure with arms and legs**. It is a toy for children. Flat cut-outs and peg dolls were rejected.
2. **One piece, fixed standing pose.** No joints, no snap-together parts.
3. **Few colours:** black, white, a skin colour (shades still to be solved), plus one or two clothing colours. Printer: "U1" (read as Snapmaker U1, four toolheads; not confirmed). Must be easy to build.
4. **Realistic proportions**, at the expense of strength. The chunky toy styles were rejected.
5. **Focus on the face.** The face should be richer and closer to a real face. The key question is which adjustable parameters bring a face closest to reality.
6. Owner's instruction for the build: "for start we focus on only head. implement it and try it on cloud. follow the plugin principles. try it (only e2e). ... Filling the parameters from photos ... perform a thorough check to ensure it actually works!! do it by a subagent opus max."

## 2. Exploration before the plugin (CLI sketches)

| Step | What was built | Outcome |
|---|---|---|
| Body styles | Three 50 mm bodies (round, blocky, tapered) from primitives, 25 to 30 commands each | Owner wanted more realism |
| Realistic family | Four figures (50, 46, 43, 32 mm), head 1/7.5 of height, about 40 commands each | Accepted direction; at 50 mm ankles are 2.5 mm, wrists 2 mm, neck 3 mm, head 6.7 mm |
| Faces | Loft through 7 ellipse sections plus domes; nose, brows, eyes, lips, ears as placed shapes; 16 multipliers around an average face | Four clearly different faces; led to the "average face plus differences" model |

Proposals from this stage that shaped the plugin:

- **Average face plus differences.** Every field is 0 (or 1.0) for an average person. A person is described by how they differ, in five groups: head shape, nose, eyes and brows, mouth and chin, ears.
- **Emphasis.** A 7 mm head turns a real difference into a tenth of a millimetre. One control scales every difference, like a caricaturist does.
- **Fill fields from photos.** An agent or tool reads the same fields from a photo, and the person corrects them in the live preview.

Pictures: `screenshots/figures/` (body-styles, realistic-family, faces).

## 3. What was built

### Head 0.1.0 (`plugins/head/`)

- **Entries:** `add` and `edit`, behind one ribbon button **Head** (Model tab) with the menu *Add Head* / *Edit Head*.
- **34 fields in sections:** Face code; Size (Head height, Emphasis 0 to 3); Head shape (6); Nose (3); Eyes and brows (6); Mouth and chin (4); Ears and neck (4, ear fields hide under medium or long hair); Hair and beard (8 hair styles and 6 beards as picture choices, Hairline); Colors (hair, skin swatches, eye kind, eye colour, lips).
- **Face fields** are differences from an average face, in percent of the measure they name (eye tilt in degrees).
- **Face code** (like `H1-dQbfIV-…`): pasting it fills 31 fields. A field you change afterwards keeps your value.
- **Geometry:** MediaPipe's canonical face mesh (468 points, Apache 2.0). Its landmarks are moved so that each measure equals the average times (1 + difference × Emphasis). Rings through the points are lofted through 16 sections from chin to crown and closed with domes. Ears, eyes, brows, hair, beard and lips are cut from shapes placed by the same points. Built at life size (230 mm), then scaled to the head height (default 7 mm, range 2 to 300 mm).
- **What one head leaves in the design** (per the plugin output principles):
  - one History folder **Head N**, with every feature named `Head N …`;
  - one closed body per colour: **Head N skin, hair, brows, eyes** (or **eye whites** and **irises**), plus **beard** and **lips** when chosen. The skin is cut where the other colours sit, so bodies touch without overlapping;
  - one parameter **HeadN_size**. Changing it in the Parameters table resizes the head;
  - its settings in plugin storage, for Edit Head;
  - a reply that names the bodies, the parameter, the settings, the face code and a camera for a picture.
- **Refusals name the fields and the fix**, for example: "the face folds over itself with Nose length at 20 and Chin length at 20 together: make one of them smaller".
- **Live preview** builds the shape and colours without the last tidy booleans (about 10 s for the default head). In Edit Head, when features follow the head in the history, the preview builds the head in full so it shows it in its real place.

### face-from-photo (`tools/face-from-photo/`)

- Runs **locally**: no photo leaves the machine. It uses MediaPipe's face landmarker (478 landmarks) and selfie segmenter.
- It fits the upper face to the canonical mesh and reads each field as the same landmark ratio the plugin builds for, against the average of the test portraits.
- It divides a field by its measured "gain" when the gain is at least 0.45 and lists the rest as weak.
- It prints the fields and a face code to paste into the dialog.
- It refuses no face, two faces, a face under 90 px, and a head turned 30 degrees or more, and says what to do. It turns a tilted photo upright first.
- `check.py all` runs the builder's checks on 25 public-domain portraits.

## 4. Test results

### Plugin e2e (owner's e2e-only policy)

| Route | Result |
|---|---|
| CLI (`e2e.py cli`, 45 cases: 29 must work, 16 must refuse clearly) | 45 / 45 |
| MCP (bridged to the cloud app) | 45 / 45 |
| UI, cloud desktop app 0.67, about 40 steps by hand | Passed after 3 preview fixes |
| `plugin check`, `plugin test --require-cases` (6), `check_icons.py` | Clean |

The cases cover every hair style and beard, both eye kinds, each field at both ends, Emphasis 0, 2 and 3, sizes 2 and 300 mm, several heads, and edits after a person renamed or changed the size parameter, moved the bodies, mirrored the skin or deleted the folder. Refusals cover typos, units as text, choice titles instead of keys, out-of-range values, folding faces, a head named in Add, and Edit with no head.

**Worked in the UI:** install review, ribbon menu with icons, docked dialog with sections and live preview, picture grids for hair and beard, face code filling 31 fields with a hint, fields that appear only when they apply, a red refusal at the top of the dialog, one folder and named bodies, the Parameters table resizing the head, Edit refilled from the head, Update rebuilding in place, one undo step per run, and a head moved with Move/Copy staying moved through Edit.

**Profiling (final build):**

| Measure | Median | Max | Limit |
|---|---|---|---|
| Fuel | 90.6M | 101.7M | 4,000M |
| Host calls | 98 | 128 (edit with hair and beard) | 256 |
| Peak memory | 2.4 MiB | 2.8 MiB | 64 MiB |
| Guest time | 13 ms | 25 ms | 15,000 ms |
| Wall time of a run | 21.3 s | 57.5 s | — |

Host calls are the limit to watch: an edit with hair and beard uses half the budget. About 56% of a run's time is SolidCraft booleans. The plugin's own code runs for tens of milliseconds.

### Builder's photo check (25 portraits, 17 people)

- **Warp test on real photos** (660 warps): a photo gives back 67 to 78% of face length, eye spacing, eye opening, brow height, mouth width and chin length, 48% of eye tilt, but only **6 to 33%** of the widths of cheek, jaw and chin, and of nose width, nose length, eye width and lips. A jaw warped 24% wider reads about 3% wider: MediaPipe pulls faces toward its mean.
- **Repeatability:** two portraits of one person differ less than two people on every field.
- **Robustness:** small faces, tilt and turn cost 0.3 to 4.5 points on average. Glasses were read without trouble.
- **Judgement:** heads take the photo's colours and hair, and proportions move toward the person, but every head keeps one generic adult face. Heads made from women's photos keep a strong brow and square jaw.

### Independent check (second Opus subagent, 34 new portraits of 23 people)

| Test | Result |
|---|---|
| Measured fields identify the person (second photo matched to first) | 10 of 11 |
| Blind match, face shape only | **3 of 21** (chance is about 1) |
| Blind match, with hair, skin colour and beard (beard set by hand) | 11 of 20 |
| Emphasis 3 refused | 14 of 21 heads |
| Heads with hair that fail to build | 2 of 29 |

**Verdict:** the photo step works and captures the person. The loss is in the head model: one masculine base face, women look like men, extreme values barely change the look at 7 mm, and Emphasis gives lumps rather than character.

Pictures: `screenshots/head-e2e/` (UI steps, varied heads, photo sheets) and `screenshots/head-e2e/independent/` (side-by-side, blind sheets, extremes, emphasis). Zip: `plugins/head-0.1.0.zip`.

## 5. Failures and bugs

Fixed during the session:

1. **The default head's preview failed** (`unknown body "Head 1 ear (2)"`). The step that joins split pieces took the mirrored ear for a piece of the first ear. The CLI previews had only used long hair, which has no ears.
2. **The preview left out brows and lips**, so those fields changed nothing in the preview.
3. **The Edit preview of a moved head left the neck and ears at the origin.** It now builds in full when features follow the head.
4. **The entry description took nine lines** at the top of the dialog. It was cut to two sentences, and the details moved to the field descriptions.
5. **The beard was never detected**: the segmenter labels a beard as skin. The tool no longer guesses and asks the person to choose.
6. **Grey or full hair read as an afro** (3 of 22). The threshold was moved (set on portraits with no afro).
7. **Leaning faces read badly.** The tool turns the photo upright first.
8. **Two "different" portraits were one photo cropped twice**, which flattered repeatability. They now measure crop noise.
9. **The robustness check compared turned renders with the photo**, not with the head's own front render.

Still open:

- 2 of 29 heads with hair fail to build: `solid.combine` "Bad CurveCusp" on the skin body. A certain face shape and hairline make the skin/hair cut nearly tangent. Hairline -4 or no hair builds.
- A small face in a large picture is refused as "no face found".
- `check.py all` uses stale calibration in its later steps.
- Skin and hair colour guesses are unstable under different lighting.
- Not tried on the owner's PC (SolidCraft 0.66). The plugin requires host 0.67.
- The "irrational user" cases were written by the designer, not a separate agent.
- SolidCraft's own type refusals do not name the field (`Head: must be of type number`).
- History shows a warning on *eyes together* and *brows together* (Combine keeps two pieces in one body). This is intended: one body per colour.

## 6. Lessons

1. **The UI finds what scripts can't: the preview.** All three bugs left after CLI and MCP passed were in the preview path. Try the quick preview on every option that changes which bodies exist (ears or no ears, a moved head).
2. **A self-check can pass while the result looks wrong.** A round trip through renders with the same landmarker measures the reader as much as the plugin. Judge likeness with a **blind matching test** by a separate checker.
3. **Warping a real photo by the plugin's own landmark motion** isolates how well a photo is read, and the result was stable across people.
4. **Check test photos for duplicates.** Two crops of one sitting look independent and flatter the numbers.
5. **A guess that is never right must go.** A fixed answer shown as a reading is worse than asking the person.
6. **At 7 mm, hair, colours and beard carry more likeness than face shape.**
7. **A single base face caps likeness.** Measurements alone cannot turn one adult male face into a woman, a child or an old person.
8. **Keep entry descriptions to two sentences.** Details go on the fields.
9. **Host calls are the tight budget** (128 of 256). Fuel, memory and time have wide margins.
10. **Tooling facts:** MCP `plugin.install` needs `--allow-path` for the app's plugins folder. Here the stable Rust toolchain has the wasm target and 1.99.1 does not. A loft point section works only with two sections, so use `solid.dome`. Loft `continuity` is a pair.

## 7. Open questions

- Which skin-shade method works on the printer (alternating layers, a thin skin layer over white or black, two skin filaments)? A printed shade card is needed.
- Is "U1" the Snapmaker U1, and what does "mix nozzles" mean exactly?
- How large can the head be? A 7 to 8 cm figure, or a larger head, would help the face a lot.
- How old are the children, and which body look (realistic proportions are chosen, but the details are open)?
- Should a side photo be used for depth fields (nose and chin depth read weakly from the front)?
- Should the head be one piece with the body later, and how will colours split for a four-toolhead print?

## 8. Next steps (recommended order, awaiting owner's go)

1. **Read and build the strongest cues:** beard, glasses, hair style and volume, and skin colour that holds up under different lighting.
2. **Several base faces:** female and male, ideally with age variants (child, adult, older).
3. **Rework the mapping:** damp expression fields (smiles move eye opening, brows, lips), scale outline fields by how much people really vary, and exaggerate without folds.
4. Fix the open bugs: the CurveCusp hair failure, the small-face refusal, the stale calibration in `check.py all`.
5. Try Head on the owner's PC, and merge PR 18 when the owner agrees.
6. Then grow from the head to the full figure (body, clothes, colours per toolhead) and do a test print.
