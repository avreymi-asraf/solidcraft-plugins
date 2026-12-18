# Data notice

`canonical_face_model.obj` is MediaPipe's canonical face model, from
`mediapipe/modules/face_geometry/data/canonical_face_model.obj` in
https://github.com/google-ai-edge/mediapipe (master, fetched 2026-12-18),
Copyright 2020 The MediaPipe Authors, licensed under the Apache License 2.0
(see `../LICENSE-APACHE`). Changed: texture coordinates removed; vertices and faces as published.

The Head plugin builds every face from this mesh: its 468 points are the same landmarks
MediaPipe's Face Landmarker finds in a photo, which is what lets `tools/face-from-photo`
turn a photo into the plugin's fields.
