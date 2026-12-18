# Head

A human head and neck for a small figure, with a face that can be made to resemble a real person:
set how the face differs from an average face, or paste a face code that
[`tools/face-from-photo`](../../tools/face-from-photo/) makes from a photo. The head is 7 mm high
by default (a 5 cm figure, printed in one piece), and any height from 2 to 300 mm. It ends as one
closed body per color, ready for printing with several toolheads, and stays editable.

| Entry | Ribbon button (Head group) | What it does |
|---|---|---|
| `add` | Add Head | Every field has a default; the preview shows the head as you change them. One click on **Add head** makes it. |
| `edit` | Edit Head | Choose a head: every field fills with its settings. Change only what you want; it is rebuilt in its own place in the history, so later features stay after it. |

## The fields

The face fields are **differences from an average face**, in percent of the measure each one names
(eye tilt in degrees): 0 is average, 20 is 20% more. They are grouped as the dialog shows them.

| Section | Fields |
|---|---|
| Face code | **Face code**: a code such as `H1-dQbfIV-…` from face-from-photo. Pasting it fills every field below; a field you change afterwards keeps your value. |
| Size | **Head height** (mm, chin to the top of the skull without hair), **Emphasis** (multiplies every difference: 1 true to life, 2 a caricature, 0 the average face). |
| Head shape | Face length, Forehead width, Cheek width, Jaw width, Chin width, Back of head. |
| Nose | Nose length, Nose width, Nose sticks out. |
| Eyes and brows | Eye spacing, Eye width, Eye opening, Eye tilt, Brow height, Brow thickness. |
| Mouth and chin | Mouth width, Lip fullness, Chin length, Chin sticks out. |
| Ears and neck | Ear size and Ears stick out (shown only when the hair leaves the ears bare), Neck length, Neck width. |
| Hair and beard | **Hair** (None, Buzz cut, Short, Bald on top, Medium, Long, Bun, Afro), **Hairline** (not for None or Bald on top), **Beard** (None, Stubble, Mustache, Goatee, Short beard, Full beard): pictures of each in the dropdown. |
| Colors | Hair color, Skin (swatches), **Eyes** (Dark: one dark shape each, best on a small head; Whites and iris, for 20 mm and up), Eye color (with whites), **Lips** (Same as skin, Natural, Red). |

What it refuses, naming the fields to change: differences that together fold the face over itself
or push one feature through another (the lower lip into the chin, the brows into the eyes), with the
fields that cause it and "make one of them smaller, or lower Emphasis"; a face code with a typo; an
Edit of a head the design does not hold. At Emphasis above 1 a difference that would go past what the
face can take stops at its limit, and the hint under Emphasis names those fields.

## What a head leaves in the design

Only native SolidCraft features, so the design opens and rebuilds without the plugin:

- a History folder **Head N** with its sketches, lofts, domes and booleans, named `Head N …`;
- the bodies **Head N skin**, **Head N hair**, **Head N brows** and **Head N eyes** (or **Head N eye
  whites** and **Head N irises**), plus **Head N beard** and **Head N lips** when chosen: each a
  closed solid in its own color. The skin is cut where the other colors sit, so they touch it
  without overlapping (`inspect.interference` on the default head found none; SolidCraft could
  not check the skin and brows pair, its boolean failed on it);
- the parameter **HeadN_size**: change it in the Parameters table and the whole head follows;
- its settings, kept in the design for Edit Head.

The reply names the bodies, the parameter, the settings and the face code, and gives a camera for a
picture of the head (MCP `screenshot`, or `solidcraft-cli snapshot --camera`).

The History shows a warning on **Head N eyes together** and **Head N brows together**: Combine
keeps the two eyes (and the two brows) as separate pieces of one body. That is intended: one body
per color.

The dialog's preview builds the same shape and colors without the last booleans that tidy the
colors (the neck, ears, eyes and beard show as bodies of their own over the skin), in about half the
time: about 10 s for the default head on the build machine. In Edit Head, when features follow the
head in the history (a person moved its bodies, say), the preview builds the head in full, so it
shows the head where the result will be.

## For agents

The same entries and field names as the dialog. With the CLI, `plugin.run {path, entry, approval,
params}`; with MCP, `call_command head.add` (or `plugin.run` where that is unknown). Examples:

```json
{"entry": "add", "params": {"face_code": "H1-dQbfIV-bifQdL-bfVdkP-aVVVVV-201201-0S", "hair": "long"}}
{"entry": "edit", "params": {"head": "Head 1", "nose_width": 12, "beard": "goatee"}}
```

In Edit every field but `head` is optional: a field left out keeps the head's value.

## Building and testing

```sh
./scripts/build.sh                      # plugin.json (from src/settings.rs), the component, dist/head.zip
solidcraft-cli plugin check dist/head
solidcraft-cli plugin test dist/head --require-cases      # tests/*.json
HOME=/tmp/clihome SCCLI=solidcraft-cli ../../tools/e2e/e2e.py cli dist/head e2e/cases.json --profile
python3 scripts/pictures.py <installed folder> <approval>  # option pictures and swatches, rendered by SolidCraft
```

`target/release/head-tool` (built by `build.sh`) runs the plugin's geometry on the build machine:
`script` writes a `solidcraft-cli run` script for a head, `landmarks` prints the face's landmarks and
measures, `code`/`decode` turn settings into face codes and back, `colors` and `averages` print the
tables the photo tool reads.

## How it works

The face is MediaPipe's canonical face mesh (468 points, `data/`, Apache 2.0), moved so that each
measure (say, nose width over face width) is the average's times (1 + difference × Emphasis). Rings
through the moved points become a loft from the chin to the crown, closed with domes; ears, eyes,
brows, hair, beard and lips are cut from shapes placed by the same points. Everything is built at
life size (230 mm) and scaled to the head height, so a head of any size has the same shape.

Known limits: at 7 mm the differences are fractions of a millimeter, so a resemblance shows in the
proportions, the hair and the colors more than in detail. The face is one generic adult face whose
proportions move: the fields do not change its sex or age (a head made from a woman's photo keeps a
strong brow and a square jaw), and expressions are not modelled. Medium and long hair fall at the
sides and end in flat cuts; the eyes are shapes, not sculpted lids. Where the colors meet, the
skin's edges show as lines when the view draws edges.
