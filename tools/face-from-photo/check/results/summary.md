# face-from-photo check: results

Made by `python tools/face-from-photo/check.py all`. Numbers are field values: percent differences from the average face (degrees for eye tilt).

## Which fields a photo determines

*Gain*: the median share of a change the plugin would make that MediaPipe reads back off a real portrait warped by that change (from the warp check; 1 is all). face_from_photo divides a field by its gain where the gain is at least 0.45; the others are listed as weak. *Within / between*: from (c). *Verdict*: **good** when the gain is at least the threshold and within / between is at most 0.5; **rough** when one of them holds; **weak** when neither does. Depth fields have no warp gain (a front photo cannot be warped in depth).

| field | gain | within / between | verdict |
|---|---|---|---|
| face_length | 0.76 | 0.22 | good |
| forehead_width | 0.16 | 0.59 | weak |
| cheek_width | 0.13 | 0.21 | rough |
| jaw_width | 0.12 | 0.41 | rough |
| chin_width | 0.06 | 0.19 | rough |
| nose_length | 0.32 | 0.52 | weak |
| nose_width | 0.20 | 0.39 | rough |
| nose_out | - | 0.83 | weak |
| eye_gap | 0.71 | 0.48 | good |
| eye_size | 0.33 | 0.39 | rough |
| eye_open | 0.71 | 0.22 | good |
| eye_tilt | 0.48 | 0.27 | good |
| brow_height | 0.77 | 0.14 | good |
| mouth_width | 0.78 | 0.09 | good |
| lips | 0.26 | 0.31 | rough |
| chin_length | 0.67 | 0.38 | good |
| chin_out | - | 0.64 | weak |

## (a, on photos) Warp: each portrait warped as the plugin moves its landmarks for one field

22 portraits, each field set to 60% of its range end both ways. *Asked*: the change the warp makes (field units). *Gain*: median got / asked, with the middle half of the portraits. *Halves*: the median gain on two halves of the people (does one half predict the other?). *Error*: mean |got - asked|. Example pictures (photo, warped): `check/results/warp/`.

| field | asked | gain | middle half | halves | error |
|---|---|---|---|---|---|
| face_length | 18.9 | 0.76 | 0.70 to 0.80 | 0.77 / 0.76 | 5.0 |
| forehead_width | 18.6 | 0.16 | 0.12 to 0.18 | 0.14 / 0.17 | 15.8 |
| cheek_width | 15.4 | 0.13 | 0.10 to 0.17 | 0.13 / 0.13 | 13.4 |
| jaw_width | 23.8 | 0.12 | 0.06 to 0.20 | 0.13 / 0.10 | 20.9 |
| chin_width | 23.0 | 0.06 | 0.04 to 0.08 | 0.07 / 0.04 | 21.7 |
| nose_length | 16.0 | 0.32 | 0.28 to 0.37 | 0.33 / 0.29 | 10.8 |
| nose_width | 18.3 | 0.20 | 0.16 to 0.23 | 0.21 / 0.19 | 14.6 |
| eye_gap | 13.6 | 0.71 | 0.65 to 0.77 | 0.71 / 0.73 | 4.2 |
| eye_size | 17.4 | 0.33 | 0.27 to 0.39 | 0.31 / 0.34 | 11.8 |
| eye_open | 30.4 | 0.71 | 0.64 to 0.90 | 0.70 / 0.73 | 7.9 |
| eye_tilt | 8.7 | 0.48 | 0.41 to 0.54 | 0.49 / 0.48 | 4.5 |
| brow_height | 24.2 | 0.77 | 0.63 to 0.81 | 0.71 / 0.77 | 6.6 |
| mouth_width | 13.1 | 0.78 | 0.68 to 0.86 | 0.79 / 0.75 | 2.9 |
| lips | 30.3 | 0.26 | 0.15 to 0.64 | 0.21 / 0.30 | 19.4 |
| chin_length | 15.0 | 0.67 | 0.56 to 0.73 | 0.68 / 0.66 | 5.2 |

## (a) Synthetic round trip: fields in, head built and rendered, fields measured

Each field set alone to 60% of its range end (both ways), plus random mixes of every field at up to 40%. *Gain*: how much of the asked difference the render gives back (1 is all). *Error*: mean |measured - asked|. *Leak*: median |measured| of this field on heads where only another field was set.

| field | from | asked → measured | gain | error | error in mixes | leak |
|---|---|---|---|---|---|---|
| face_length | front | -18→-6.8, +18→+10.4 | 0.48 | 9.41 | 2.77 | 1.10 |
| forehead_width | front | -18→-5.4, +18→+4.9 | 0.29 | 12.85 | 2.16 | 0.53 |
| cheek_width | front | -12→-3.6, +18→+3.2 | 0.24 | 11.62 | 4.64 | 0.29 |
| jaw_width | front | -24→-5.0, +24→+1.7 | 0.14 | 20.65 | 10.19 | 0.54 |
| chin_width | front | -24→-0.1, +24→+2.1 | 0.05 | 22.92 | 4.40 | 1.23 |
| nose_length | front | -18→-4.9, +12→+4.8 | 0.34 | 10.15 | 3.55 | 1.40 |
| nose_width | front | -24→-4.0, +24→+2.6 | 0.14 | 20.69 | 9.02 | 1.67 |
| nose_out | side | -24→-3.9, +30→+1.2 | 0.10 | 24.41 | 9.75 | 1.73 |
| eye_gap | front | -12→-3.8, +15→+11.4 | 0.54 | 5.89 | 3.37 | 0.92 |
| eye_size | front | -18→-1.6, +18→+2.3 | 0.11 | 16.09 | 4.11 | 1.73 |
| eye_open | front | -30→-43.4, +36→+28.2 | 1.12 | 10.62 | 31.32 | 5.97 |
| eye_tilt | front | -9→-1.6, +9→+2.1 | 0.21 | 7.13 | 3.67 | 0.50 |
| brow_height | front | -18→-13.2, +24→+12.4 | 0.63 | 8.17 | 4.14 | 1.76 |
| mouth_width | front | -18→-4.8, +18→-2.3 | 0.07 | 16.76 | 8.49 | 1.93 |
| lips | front | -30→-6.1, +30→+1.6 | 0.13 | 26.15 | 12.98 | 3.09 |
| chin_length | front | -18→-6.1, +12→+14.3 | 0.77 | 7.11 | 4.60 | 2.07 |
| chin_out | side | -12→-1.7, +12→+3.1 | 0.20 | 9.61 | 5.67 | 1.04 |

## (b) Real portraits: photo → fields → head → render → fields

22 portraits, 22 built and measured. *Error*: mean |render's difference from the average head - photo's difference from the average portrait|. *Photo spread*: standard deviation of the field over the portraits (how much faces differ). A field whose error is well below its spread is carried over; one whose error is near it is not. The render is read by MediaPipe as well, and on these flat-shaded renders it gives back only the gains of (a), so this error counts the render's reading too: it is an upper bound on what the head loses.

| field | error | photo spread | error / spread | photos at the range's end |
|---|---|---|---|---|
| face_length | 2.5 | 6.0 | 0.42 | 0 |
| forehead_width | 1.3 | 1.3 | 0.99 | 0 |
| cheek_width | 0.9 | 1.4 | 0.65 | 0 |
| jaw_width | 1.4 | 2.2 | 0.62 | 0 |
| chin_width | 3.1 | 4.4 | 0.70 | 0 |
| nose_length | 2.6 | 3.8 | 0.69 | 0 |
| nose_width | 4.5 | 5.6 | 0.80 | 0 |
| nose_out | 2.3 | 2.7 | 0.86 | 0 |
| eye_gap | 2.8 | 5.6 | 0.50 | 0 |
| eye_size | 3.3 | 4.6 | 0.70 | 0 |
| eye_open | 17.4 | 23.3 | 0.75 | 0 |
| eye_tilt | 2.4 | 4.3 | 0.57 | 0 |
| brow_height | 11.8 | 21.7 | 0.54 | 4 |
| mouth_width | 6.4 | 11.1 | 0.58 | 0 |
| lips | 14.5 | 19.3 | 0.75 | 1 |
| chin_length | 2.7 | 5.8 | 0.46 | 0 |
| chin_out | 4.6 | 4.9 | 0.94 | 0 |

Side-by-side pictures: `check/results/side-by-side/`.


## (c) Repeatability: two portraits of one person against two people

5 people with two different portraits, 17 people in all, 2 photographs listed twice in different crops. *Within*: mean |photo 1 - photo 2| of one person. *Between*: mean |difference| between two people. Below 1, the photos tell people apart on this field. *Same photo*: mean |difference| between two crops of one photograph (the reading's own noise).

| field | within | between | within / between | same photo, other crop |
|---|---|---|---|---|
| face_length | 1.5 | 6.7 | 0.22 | 1.2 |
| forehead_width | 0.9 | 1.5 | 0.59 | 0.3 |
| cheek_width | 0.4 | 1.8 | 0.21 | 0.5 |
| jaw_width | 1.2 | 2.9 | 0.41 | 0.5 |
| chin_width | 1.1 | 5.7 | 0.19 | 0.2 |
| nose_length | 2.4 | 4.6 | 0.52 | 1.1 |
| nose_width | 2.5 | 6.5 | 0.39 | 1.1 |
| nose_out | 2.4 | 2.9 | 0.83 | 0.5 |
| eye_gap | 2.8 | 5.8 | 0.48 | 0.8 |
| eye_size | 2.0 | 5.0 | 0.39 | 0.6 |
| eye_open | 5.9 | 27.2 | 0.22 | 3.2 |
| eye_tilt | 1.5 | 5.3 | 0.27 | 0.5 |
| brow_height | 3.4 | 24.9 | 0.14 | 2.0 |
| mouth_width | 1.1 | 12.4 | 0.09 | 0.0 |
| lips | 6.5 | 20.8 | 0.31 | 2.6 |
| chin_length | 2.6 | 6.9 | 0.38 | 0.4 |
| chin_out | 3.2 | 5.0 | 0.64 | 0.2 |

## (d) Robustness

Changes are field values against `auchincloss-1.jpg` as it is; the turned heads against the same head's render from the front. For scale: two crops of one photograph differ by about 1 on average (c).

| case | result |
|---|---|
| photo tilted 15 degrees in the picture | measured; fields change by 1.5 on average, 3.3 at most (nose_length); pose yaw 5.2, pitch -1.8, roll -0.0; turned upright by 16.8 degrees first |
| photo tilted 30 degrees in the picture | measured; fields change by 1.2 on average, 10.3 at most (eye_open); pose yaw 5.1, pitch -2.4, roll -0.4; turned upright by 31.8 degrees first |
| photo tilted 45 degrees in the picture | measured; fields change by 1.4 on average, 4.3 at most (lips); pose yaw 5.2, pitch -1.8, roll -0.3; turned upright by 46.8 degrees first |
| photo tilted 30 degrees, measured without turning it upright first | measured; fields change by 4.8 on average, 23.9 at most (eye_open); pose yaw 6.6, pitch -0.1, roll 31.4 |
| photo scaled so the face is 160 px wide | measured; fields change by 0.4 on average, 1.4 at most (nose_length); pose yaw 5.3, pitch -1.9, roll 1.5 |
| photo scaled so the face is 120 px wide | measured; fields change by 0.3 on average, 1.2 at most (lips); pose yaw 5.4, pitch -2.0, roll 1.5 |
| photo scaled so the face is 100 px wide | measured; fields change by 1.0 on average, 2.6 at most (lips); pose yaw 5.4, pitch -2.4, roll 1.4 |
| photo scaled so the face is 90 px wide | measured; fields change by 0.8 on average, 2.6 at most (eye_open); pose yaw 5.4, pitch -2.4, roll 1.5 |
| photo scaled so the face is 80 px wide | refused: the face is 80 pixels wide, too small to measure: use a photo where it is at least 90 pixels wide (a closer or larger photo) |
| photo scaled so the face is 60 px wide | refused: the face is 60 pixels wide, too small to measure: use a photo where it is at least 90 pixels wide (a closer or larger photo) |
| head turned 10 degrees (render, against its front render) | measured; fields change by 3.7 on average, 27.8 at most (lips); pose yaw 12.6, pitch -7.0, roll -0.9 |
| head turned 20 degrees (render, against its front render) | measured; fields change by 4.5 on average, 13.3 at most (lips); pose yaw 22.6, pitch -5.4, roll -1.9 |
| head turned 30 degrees (render, against its front render) | refused: the head is turned 32 degrees sideways and 8 up or down: use a photo looking straight at the camera (give a turned one as --side) |
| head turned 45 degrees (render, against its front render) | refused: the head is turned 44 degrees sideways and 8 up or down: use a photo looking straight at the camera (give a turned one as --side) |
| a picture with no face (a block) | refused: no face found in the photo: use a photo where the face is clear, lit and not covered |
| two portraits side by side | refused: 2 faces in the photo: crop it to the one person whose face you want |
| glasses: bilirakis-1.jpg | measured; pose {'yaw': 2.1, 'pitch': -1.8, 'roll': -3.7} |
| glasses: bilirakis-2.jpg | refused: the face is 79 pixels wide, too small to measure: use a photo where it is at least 90 pixels wide (a closer or larger photo) |
| glasses: clyburn-1.jpg | measured; pose {'yaw': 0.9, 'pitch': -7.9, 'roll': -0.8} |
