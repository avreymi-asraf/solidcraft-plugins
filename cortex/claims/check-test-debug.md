---
type: claims
---
# Check, test and debug

How a plugin is checked and tested before install, and what fails along the way.

## solidcraft-cli-ships-with-app
`solidcraft-cli`, the tool that checks and tests plugins, comes with SolidCraft.
- status: draft
- basis: The template author's README, second-hand on what the app ships.
  - [[sources/alpdmr-plugin-template-8eda628]], README.md, "What you need"
    > SolidCraft 0.50.0 or later. It comes with `solidcraft-cli`, which checks and tests plugins.
- conditions: SolidCraft 0.50.0 or later, as the README states it at 8eda628.

## solidcraft-cli-linux-release-tarball
For headless use, the template's CI downloads `solidcraft-cli` from the `tangency-labs/solidcraft` GitHub release `v<version>` as `solidcraft-cli-<version>-linux-x86_64.tar.gz` and extracts the `solidcraft-cli` binary from it.
- status: draft
- basis: The template's own workflow, first-hand for what it is set up to do; we have not seen it run, so the asset name is not confirmed to exist.
  - [[sources/alpdmr-plugin-template-8eda628]], .github/workflows/ci.yml, step "Get solidcraft-cli"
    > name="solidcraft-cli-$SOLIDCRAFT_VERSION-linux-x86_64"
    > gh release download "v$SOLIDCRAFT_VERSION" --repo tangency-labs/solidcraft --pattern "$name.tar.gz"
    > tar -xzf "$name.tar.gz" --strip-components=1 "$name/solidcraft-cli"
- conditions: SolidCraft 0.55.0, linux x86_64, GitHub Actions; template at 8eda628.

## plugin-check-on-package-folder
`solidcraft-cli plugin check <package folder>` reports problems in a built package, each with how to fix it.
- status: draft
- basis: The template author's README, second-hand on the CLI's behaviour; no output shown.
  - [[sources/alpdmr-plugin-template-8eda628]], README.md, "Check and test"
    > `plugin check` reports problems in the package, each with how to fix it.
- conditions: solidcraft-cli 0.55.0 (CI) / SolidCraft 0.50.0 or later (README); template at 8eda628.

## plugin-test-runs-cases-on-real-design
`solidcraft-cli plugin test <package folder>` runs every case in the package's `tests/` against a real SolidCraft design, and an entry with no case runs once with its form's defaults.
- status: draft
- basis: The template author's README, second-hand on the CLI's behaviour; not observed.
  - [[sources/alpdmr-plugin-template-8eda628]], README.md, "Check and test"
    > `plugin test` runs every
    > case in `tests/` against a real SolidCraft design. An entry with no case runs once with its form's
    > defaults, when they are enough
- conditions: As the README states it at 8eda628 (SolidCraft 0.50.0-0.55.0).

## require-cases-flag
With `--require-cases`, `plugin test` fails an entry that has neither a test case nor form defaults enough to run it.
- status: draft
- basis: The template author's README and the comment in its CI, the same author twice; second-hand on the CLI.
  - [[sources/alpdmr-plugin-template-8eda628]], README.md, "Check and test"
    > `--require-cases` fails an entry that has neither, so a new entry
    > cannot go untested.
  - [[sources/alpdmr-plugin-template-8eda628]], .github/workflows/ci.yml, comment before step "Test"
    > An entry without a case runs with its defaults; one whose
    > # defaults are not enough fails the run.
- conditions: solidcraft-cli 0.55.0 in CI; template at 8eda628.

## test-case-file-format
A `plugin test` case is one JSON file in `tests/` naming an `entry`, a `description`, its `params`, and under `expect` either a `reply` and a `model` (such as `body_count` and `total.volume_mm3`) or an `error` code and its `message`.
- status: draft
- basis: The template's two test cases, first-hand as files; that the CLI accepts exactly these keys rests on the template's CI, which we have not seen pass.
  - [[sources/alpdmr-plugin-template-8eda628]], tests/default-block.json
    > "reply": {"result": {"block": [40, 20, 10]}},
    > "model": {"body_count": 1, "total": {"volume_mm3": 8000}}
  - [[sources/alpdmr-plugin-template-8eda628]], tests/negative-length.json
    > "error": "invalid_input",
    > "message": "must be a number above 0"
- conditions: Template at 8eda628, solidcraft-cli 0.55.0.

## test-reply-wraps-result
In a test case, the expected `reply` puts the JSON that `execute` returns under a `result` key: the template's entry returns `{"block": [...]}` and its case expects `{"result": {"block": [...]}}`.
- status: draft
- basis: Read from the template's code and its test case together; an inference about the CLI's reply shape, not observed in a run.
  - [[sources/alpdmr-plugin-template-8eda628]], src/lib.rs, `block` arm
    > Ok(json!({"block": [length, width, height]}).to_string())
  - [[sources/alpdmr-plugin-template-8eda628]], tests/default-block.json
    > "reply": {"result": {"block": [40, 20, 10]}},
- conditions: Template at 8eda628, solidcraft-cli 0.55.0.

## invalid-input-error-code
A plugin's `PluginError::InvalidInput(FieldFailure { field, reason })` is matched in a test case as `"error": "invalid_input"` with the `reason` as `"message"`.
- status: draft
- basis: Read from the template's code and its test case together; an inference about how the CLI names the error, not observed in a run.
  - [[sources/alpdmr-plugin-template-8eda628]], src/lib.rs, `number` and `invalid`
    > _ => Err(invalid(field, "must be a number above 0")),
    > [...] PluginError::InvalidInput(FieldFailure { field: field.into(), reason: reason.to_string() })
  - [[sources/alpdmr-plugin-template-8eda628]], tests/negative-length.json
    > "error": "invalid_input",
- conditions: Template at 8eda628, WIT `craft:plugin@0.2.0`, solidcraft-cli 0.55.0.

## schema-minimum-not-enforced-before-execute
The template's negative-length case expects a length of -5, below the `input_schema`'s `minimum` of 0.1, to reach the plugin's code and be refused with the plugin's own message, so its author expects `plugin test` not to enforce the schema's `minimum` before calling `execute`; the plugin validates its inputs itself.
- status: draft
- basis: Read from three of the template's files together; an inference from what the test expects, not observed, and the host app may behave differently from the CLI.
  - [[sources/alpdmr-plugin-template-8eda628]], plugin.json, entry `block`
    > "length": {"type": "number", "title": "Length", "default": 40, "minimum": 0.1, "unit": "mm"},
  - [[sources/alpdmr-plugin-template-8eda628]], tests/negative-length.json
    > "params": {"length": -5, "width": 20, "height": 10},
    > [...] "message": "must be a number above 0"
  - [[sources/alpdmr-plugin-template-8eda628]], src/lib.rs, `number`
    > _ => Err(invalid(field, "must be a number above 0")),
- conditions: Template at 8eda628, solidcraft-cli 0.55.0; the interactive form in the app was not considered.
