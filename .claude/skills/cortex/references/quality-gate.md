# Quality gate, consolidate checklist, page check and reports

Read this before finishing a substantial `add`, and during a `consolidate`. The tests are questions for an agent's judgment; none of them is run by the script.

## A claim

A reader who sees only the claim and its sources would agree with each line:

| Test | Passes when |
|---|---|
| One thing | The sentence can be true or false as a whole. No "and" that joins two separable statements. |
| Worth keeping | It is not trivial, it is new to this cortex, and it would change a page or an answer. |
| No wider than its sources | The sentence says what the sources carry and stops there: same scope, same strength, same conditions. |
| Findable basis | Each source is named with a place a checker can go straight to. |
| Honest basis | The words say which sources are first-hand and which repeat another. They do not count. |
| Conditions and date | What it was true under is written, with when. |
| Not a second copy | No claim already says this under the same conditions. |

"No wider than its sources" is the one that fails most. Narrow the sentence; do not look for stronger words in the source.

## A page

| Test | Passes when |
|---|---|
| Purpose | It answers something a reader with the profile's questions really asks. |
| One idea | It is about one idea, entity or question. It is not one source's summary, and not a fragment of a wider page. |
| Fusion | It explains, weighs or concludes. It does not list what each source said in turn. |
| Traceable | Wherever a reader would ask "says who?", a claim is linked, and the claim says that. |
| Weight | It says what its points rest on: reported, observed, told; one source or several that are really separate. |
| Time | What was true of a moment is written with that moment. |
| Difference | Where sources differ, it says who holds what and under which conditions. Unknowns point to a question. |
| Findable | Its title, its aliases and its line in the index let a future reader reach it. |

Revise a page that fails; do not only record that it failed.

## Consolidate checklist

Mechanical state first: `cortex.py check`, `cortex.py claims --unplaced`, `cortex.py claims --status draft`. Then, for the area chosen:

**Do** (what the cortex holds settles it):

- place each claim that sits in no page; create a page where several meet on an idea no page holds;
- merge two pages for one idea, keeping an alias; split a page that answers independent questions; dissolve a page that follows one source;
- rewrite a page that its claims have moved past, or that states an old moment as the present;
- join two claims that say the same thing under the same conditions: keep the better one, move the other's sources into its basis, delete the other, point every link at the one kept;
- correct a page that rests on a withdrawn claim;
- write a question between two claims that cannot both hold and have none; mark a question the claims now answer, and fold the answer into its page;
- divide a claims file that is too long to read in one go, and fix the links to the claims that moved;
- fix broken links; give every page, claims file and open question its line in the index; move an area that has grown too long to an index page of its own.

**Look into before changing** (the page check below looks for the first two as well, with eyes that did not write the page):

- a point a page's conclusion depends on, with no claim behind it;
- a claim that a page applies beyond its conditions (another model, another year, another population);
- a basis whose words no longer fit its sources (a source since found to repeat another);
- two pages in different areas that bear on each other and do not say so.

**Report and leave** (it needs a decision the cortex does not hold):

- two claims that cannot both hold, with no clear loser;
- a source whose raw original or text can no longer be found;
- anything about what the cortex is for, or how its areas are divided.

## The page check

The last step of a `consolidate`, before the area is committed. Whoever wrote or rewrote the pages does not run it. The brief:

```
Load the `cortex` skill. In the cortex at <path>, check the pages of the area "<area>": <the page files>.
You wrote none of them. For each page, read the page and every claim it links (sentence, basis, conditions,
status), and nothing else: no sources, no other pages. Return one line per finding: page, the sentence,
the kind of finding, the claim, and what the claim does carry. A page with no finding: "follows".
```

| Finding | The page's sentence |
|---|---|
| `says more` | goes beyond the claim it links: wider scope, other conditions, a stronger word. |
| `weight` | gives more weight than the basis has: one source written as agreement, a draft or withdrawn claim written as settled, "reported" written as "seen". |
| `no claim` | states a fact a reader would ask "says who?" about, with no claim linked, and is not worded as reasoning. |
| `does not follow` | concludes something the claims it draws on do not support, or leaves out a linked claim that speaks against it. |
| `time` | states as the present what its claim dates to a moment. |

The session that started the check records what it did with each finding. A sentence is narrowed to what the claim carries, given its true weight, worded as reasoning, or linked to a claim the cortex already holds that carries it. A fact no claim carries leaves the page; if the page needs it, it becomes a question, because a `consolidate` reads no source. A page that had to be rewritten, beyond narrowing sentences, is checked again by a new agent. Many findings of one kind are a fault that repeats.

**A fault that repeats matters more than its cases.** The same thing in several places (claims with no date, pages that follow one source, bases that count) means something in how agents write to this cortex should change: usually a line of the profile or a field of a template. Say so in the report, and do not patch each case as if it stood alone.

## Reports

After `add` or `investigate`:

```md
## Cortex update
- Source: <id>, read: <full | partial | not obtained>, route: <file | tool file | conversation, compared | written here | none>
- Claims: <n> new, <m> existing claims this source joined
- Verified: <h> hold, <k> narrowed and verified again, <d> deleted, <u> waiting
- Pages changed: <files, or none>
- Questions opened or changed: <files, or none>
- In no page yet: <n>, for `consolidate`
- Best next step: <one question to investigate, or none>
- Pending: <each fresh-context step this session could not start, with its brief written out; or none>
```

After `consolidate`, in the user's language:

- **Area:** which one, and why it was chosen.
- **Changed:** pages created, merged, split and rewritten; claims joined; questions answered or written; with file names.
- **Page check:** how many pages were read by the second agent, what it found, and what was done with each finding; or that it is pending.
- **Needs you:** each open item as a question, with the two readings and what speaks for each.
- **Repeats:** a fault that recurs, and what it suggests changing.
- **Not reached:** the areas this pass did not touch, and how many claims still sit in no page.
- **Pending:** fresh-context steps the pass could not start, with their briefs.
