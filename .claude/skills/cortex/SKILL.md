---
name: cortex
description: Build and maintain a cortex - a knowledge base kept by agents, in which what many sources say about a subject is fused into pages. It holds sources (raw originals and an extract of each), claims (small units of knowledge, each naming its sources and the place in them), pages (the fused understanding) and open questions, in the spirit of Karpathy's LLM wiki. Use when adding papers, articles, documents, transcripts, experiment records or notes to a knowledge base, answering from compiled knowledge, investigating an open question from outside sources, checking claims against their sources, or reshaping a knowledge base (placing claims, merging, splitting and rewriting pages). Also when the user mentions cortex, llm wiki, wiki-llm, karpathy wiki, information fusion, or a persistent alternative to RAG. One skill for every operation - add, verify, ask, investigate, consolidate - e.g. `/cortex add <source>`. Each cortex states its purpose, research questions, kinds of source and page types in a profile.
argument-hint: "[add <source> | verify | ask <question> | investigate <question> | consolidate | init]"
---

## cortex

A cortex is knowledge that is compiled once and kept. An agent reads a source once, keeps what it found there, and fuses it with everything read before into pages that get better with every addition. **Fusion is the point**: one place where what many sources say about a subject has been brought together, weighed, and written as understanding. A cortex that only collects has failed.

The same form serves very different subjects: the record of a lab's experiments, a technical field ("how to train models"), a subject as large as a country's politics. What differs between them is written in each cortex's profile.

Almost everything here is an agent's judgment: what is worth keeping, whether two sources say the same thing, how strong a basis is, what a page should say. Two things keep that judgment honest. Everything can be traced: a page links to its claims, and a claim names its sources and the place in each. And whoever checks a claim is never whoever wrote it.

Use a cortex for a subject that keeps accumulating material and needs fused understanding. For a handful of documents, or a corpus that is only ever searched, reading the raw files is the better tool.

One skill carries every operation. Invoked with arguments, the first word names it: `/cortex add <source>`, `/cortex verify`, `/cortex ask <question>`, `/cortex investigate <question>`, `/cortex consolidate`, `/cortex init`. A request in plain words ("add this paper", "what do we know about X") maps to the same operations.

- **[The-form]**: sources, claims, pages and questions, and the three rules that hold between them. Read this first.
- **[Profile]**: what each cortex says about itself. This is where one cortex differs from another.
- **[Sources]**: the raw original and its extract; what is ours in an extract and what is the source's.
- **[Claims]**: a small unit of knowledge: one sentence, its basis, its conditions.
- **[Pages]**: the fusion. **[Questions]**: what the cortex wants to know and does not.
- **[Who-does-what]**: which operations get a fresh context, the brief that starts one, and what to do when you cannot start one.
- **[Add]**, **[Verify]**, **[Ask]**, **[Investigate]**, **[Consolidate]**: the operations.
- **[Scripts]**, **[Connecting-Skills]**, **[Common-mistakes]**, **[Example]**, **[References]**.

## The-form

```
pages       the fusion: what is understood about an idea    rewritten freely; link to the claims they rest on
claims      small units of knowledge, one sentence each     kept together by category; name their sources, the place in each, how strong
sources     raw originals, and an extract of each           a stored text is never edited
questions   what the cortex wants to know and does not      open until something answers them
```

Three rules:

1. **Knowledge moves one way**: raw → extract → claim → page. Anything written can be followed one step down to where it came from.
2. **Whoever checks is not whoever wrote.** A writer rereading its own claim or page sees the sentence it meant, not the one it wrote. Claims are checked against their sources ([Verify]), pages against their claims ([Consolidate]).
3. **Judgment is written in words, where the next reader will find it.** How far a source can be trusted is in its notes; how strong a claim's basis is, is in the claim. It is never a count: ten articles that repeat one report are one source.

A claim is not a brick in a proof. It is a small unit worth keeping, which helps to plan pages and to answer questions. The page is where the fusion happens, and a cortex is judged by its pages.

Each half fails alone. Claims without pages pile up: adding one more is always easier than fusing, so [Consolidate] has a number to answer to, the claims that sit in no page. Pages without claims are prose rewritten from prose: they read well, and nobody can say where a sentence came from.

## Profile

The skill fixes the form and the rules. Everything else is this cortex's own, written once in `profile.md` at the root of the cortex. **Read the profile before any operation.** Where it and this skill differ on a name or a place, the profile wins.

A profile says:

1. **What the cortex is for**: its purpose, and the research questions it has to serve, in the owner's words. They are the test for what is worth writing, and this is the one place they are written.
2. **Sources**: the kinds of source this cortex takes and what each is worth here (a paper reports; an experiment of ours was observed; a witness testified; the user told us). Whether a claim must quote its source: yes where the wording is the substance (law, halakha, testimony).
3. **Claims**: what counts as new here, and the conditions every claim must carry (a date; a model and a dataset; who said it).
4. **Pages**: the page types (concept, method, comparison; or person, institution, affair; or component, finding) and the areas the index is divided into, which are also the categories the claims are kept by.
5. **Moments**: when `verify` runs, and what calls for a `consolidate`.

`/cortex init` creates this layout and a profile from [Templates](references/templates.md). Section 1 is the owner's: ask them. A guess there steers every later write.

```
<root>/
├── sources/
│   ├── raw/                    # the originals (nothing, for a source that is stable where it was published)
│   └── extract/<source-id>.md  # one per source: our notes, then the source's text
└── cortex/
    ├── profile.md
    ├── index.md                # the map: one line per page, claims file and open question, by area
    ├── claims/<category>.md    # the claims, kept together by category
    ├── pages/
    └── questions/
```

A folder that already holds compiled knowledge and has no profile is not migrated. Write a profile that describes it as it is, and use this form from the next operation on.

## Sources

A source is anything the cortex takes knowledge from: a paper, an article, a ruling, a transcript, a dataset, code, an experiment, something the user said. Each has one **extract**, `sources/extract/<source-id>.md`, in two parts under two headings. Template in [Templates](references/templates.md).

- **`## Text` is the source's.** Its content as a tool delivered it: never typed out from memory, never reworded, and never edited once stored. More of the same source may be added below what is there. For an experiment, the text is its record: what was run, on what, with which settings, what came out, written by whoever ran it. For something the user said, their words and the date. For a source that is not text (a video, a photograph, a map), a transcript or a description.
- **`## Notes` and the header are ours.** What the source is, what it can establish and what it cannot, how much of it was read, what was left out. And **where it got its information**: first-hand, or repeating which other source. The judgment about independence in [Claims] is made from this line.

Getting the text, by the first route this session has:

1. *The original as a file* (local, or downloadable): keep it in `sources/raw/` when it exists nowhere stable, convert it to text with whatever converter the session has, and `cortex.py store <source-id> --file <text file>`.
2. *A tool that writes what it fetched to a file*: store that file the same way.
3. *A tool that returns the text into the conversation*: the text has to pass through you. Pipe each passage to `cortex.py store <source-id>` on standard input, copied whole from the tool's result, with `[...]` between passages that are not adjacent. Then fetch the source again and pipe the second copy to `cortex.py store <source-id> --compare`: it names every stored passage the second copy lacks.

A long copyrighted text stays out of a public repo: store the passages the claims rest on, with the sentences around them that carry their conditions.

**A source that changes** (code, a regulation, a draft of your own) is stored per version: the extract is of one version, named in its header, and a new version is a new source id. **A source whose text could not be obtained** is a lead: an extract with `read: not obtained` and the routes tried, with their dates. No claim comes from a lead.

## Claims

A claim is one sentence that can be true or false. Claims are kept together by category: one file per category under `claims/`, one short block per claim, so that reading what the cortex holds on a subject means opening one file. A category is usually an area of the index.

```md
---
type: claims
---
# RL algorithms for search agents

## grpo-reward-collapses
In Search-R1's training runs, GRPO's reward collapsed after many training steps, while PPO stayed stable.
- status: checked
- basis: One paper, reporting its own runs. Nobody independent has repeated it.
  - [[sources/search-r1]], section 5.1
    > GRPO leads to reward collapse after training for many steps, whereas PPO remains stable.
- conditions: Qwen2.5 3B and 7B; NQ and HotpotQA; training reward, not evaluation EM. Published 2025-03.
```

The heading is the claim's id: a few words, not changed once something links to it. A page links to one claim as `[[claims/rl-algorithms#grpo-reward-collapses]]`.

- **Atomic.** One thing that can be wrong. If "and" joins two things that could be false separately, write two claims.
- **Worth keeping.** Not trivial, and new to this cortex. The test: would it change how a page is written, or how one of the profile's questions is answered? What every source in the field repeats and its reader already knows is not a claim.
- **Drawn from the sources, by reading.** A claim may be something a source states, or something that follows from a whole source or from several: what a paper never tests; "7 of 12 interviewees left at sign-up". These are often the claims most worth having.
- **Basis.** Each source the claim rests on, with **the place in it** (section, page, minute, record), exact enough that a checker goes straight there. A quote is added when the wording matters, and always where the profile requires one. Then, in words, how strong the basis is: which sources are first-hand, which repeat another, what kind each is. Never count them.
- **Many sources for one claim is the normal case.** When a new source carries a claim the cortex already holds, the source joins that claim's basis and the words about its strength are rewritten. A source that says it under other conditions gets a claim of its own; the generalization across them is written in a page.
- **Conditions, with a date.** What the claim was true under: model, data, metric, population, and when. Where the thing itself changes (who holds an office, what a team decided), the date goes in the sentence, so a later claim stands beside the earlier one and both are true.
- **Status**: `draft` until an agent other than its writer has checked it against its sources ([Verify]); then `checked`. `withdrawn` when it turned out not to hold.

**Changing a claim.** While it is a draft, it is corrected in place, or deleted. Once checked, pages rest on its wording, so any change to its sentence, conditions or basis makes it a draft again, and whoever changes it reads the pages that link to it (`cortex.py links`). Three cases come up:

- *It did not hold* (an error, an artifact, a retraction): set `status: withdrawn`, add a `withdrawn:` line with the date and the reason, and leave the claim where it is, so that what did not hold is not written again.
- *Another claim says the same thing*, or says it more exactly: keep the better one, move the other's sources into its basis, delete the other, and point every link at the one kept.
- *Two claims cannot both be true under the same conditions, and nothing says which*: both stay, and a question is written ([Questions]).

## Pages

A page is the fusion: what the cortex understands about one idea, entity or question, written from every source that bears on it. Its form is free, and the profile names the page types. No template says what a good page contains; these say what it does:

- **It is about an idea, never about a source.** A page that follows one source is that source's claims in worse form.
- **It explains, weighs and concludes.** It says what is known, on what, where sources differ and why, what follows, and what nobody knows. Reasoning beyond the claims is wanted; word it as reasoning.
- **It links to the claims it rests on**, wherever a reader would ask "says who?": `... collapses after many steps ([[claims/rl-algorithms#grpo-reward-collapses]])`. The links are how a withdrawn claim finds the pages it affected, and how an answer reaches its sources.
- **It carries the weight of its basis, and the date.** "Two papers report" and "we saw" are different sentences. What was true of a moment is written with that moment.
- **It is rewritten**, not appended to, whenever understanding changes. Create a page when several claims meet on an idea no page holds; merge pages that say one thing; split a page that answers independent questions.

A suggested skeleton and the test a page should pass are in [Templates](references/templates.md) and [Quality gate](references/quality-gate.md).

## Questions

A question is something the cortex wants to know and does not, in a file under `questions/`: what is asked, the claims that bear on it, what would answer it, and what was already searched. It comes from an `add` (two claims that cannot both hold), from an `ask` the cortex could not answer, or from a `consolidate` that found an area thin.

The research questions the cortex serves are not kept here: they are in the profile. In the rare subject where what each side holds is itself the knowledge (who ruled what), each position is a claim that names its holder, and nothing is open. A cortex may keep its questions as rows of one table instead of files; the profile says.

## Who-does-what

Some operations read a great deal and return little, and their work should not be colored by what the conversation was about. Those run in a fresh context: a subagent, a forked skill, or a session of their own. The agent that received the request writes the brief and reads the report.

| Operation | Runs | Why |
|---|---|---|
| `add` | Fresh context | A whole source is read. The claims should come from the source, not from what the caller hopes it says. |
| `verify` | Its own fresh context, never the one that wrote the claims | Rule 2. |
| `consolidate` | Fresh context, one area at a time | It reads a whole area of the cortex. |
| The page check inside `consolidate` | Its own fresh context, never the one that wrote or rewrote the pages | Rule 2. |
| `investigate` | Fresh context for the search and each `add`; the caller keeps the question | The reading is heavy, the judgment about the question is the caller's. |
| `ask` | In the conversation | The answer is for the conversation. |

The brief is the worker's whole picture:

```
Load the `cortex` skill and carry out `add` on <source path or URL>, in the cortex at <path>.
You are the worker: do every step yourself, except a step the skill gives a fresh context of its own;
for that, follow "When you cannot start one" in [Who-does-what]. Read `profile.md` first.
Why this source: <the question or request it was brought for, or "no question behind it">.
Return the "Cortex update" report and nothing else.
```

**When you cannot start one.** A step that has a fresh context of its own is never done in your context instead: that is how a writer ends up checking its own claims. If you can start an agent, start it with the brief. If you cannot (you are yourself a delegated agent, or the session has no way to start one), do the rest of your work, leave that step undone, and list it under **Pending** in your hand-back with its brief written out. The session that delegated your work starts it; at the top it goes to the user. A claim waiting for its check stays `draft`.

## Add

`/cortex add <source>`: one source in. With no argument, take the next source no claim rests on yet (`cortex.py check` lists them). **`add` is local**: it touches what this source touches, and reorganizes nothing. That keeps it cheap, and lets several run at once.

1. **Orient.** Read `profile.md`, then `index.md`, then the claims files of the categories this source will touch, and their pages. `cortex.py claims --grep <term>` and a plain search over `claims/` find more. Knowing what the cortex already holds is your work, and it is most of the work in a cortex that has grown.
2. **Store** the raw original and the text ([Sources]), and write the extract's header and Notes. If no route gives the text, write the lead and stop.
3. **Draw the claims.** Read the whole text, then decide what in it is worth keeping, as [Claims] defines it. For each:
   - *The cortex already holds it*: add this source, with its place, to that claim's basis, and rewrite the words about its strength. The claim becomes a `draft`.
   - *It is new*: a block at the end of its category's file, `status: draft`. Where no category fits, a new file, with its line in the index. Several `add`s may write to one file; a merge conflict there is settled by keeping both blocks.
   - *It cannot hold together with a claim the cortex has*: write it, then follow the three cases in [Claims].
4. **Fuse, locally.** Where a claim changes what an existing page says, change that part of the page and link the claim. Create no page and move nothing: a claim that fits no page yet waits, and `consolidate` will place it.
5. **Check.** `cortex.py check` must pass. Then [Verify] for the drafts: start the verifier if you can, list it under Pending if you cannot.
6. **Close.** Update `index.md` for a question that was added. Commit the whole operation as one commit (`add: <source-id>`).

Report what was kept, what it changed, the questions it opened and what is pending: the "Cortex update" form in [Quality gate](references/quality-gate.md).

## Verify

`/cortex verify`: every draft claim is checked against its sources by an agent that did not write it. `cortex.py check` says how many wait.

1. Start a fresh agent whose whole brief is:

   ```
   Load the `cortex` skill and carry out `verify` in the cortex at <path>. You wrote none of these claims.
   `uv run <this-skill>/scripts/cortex.py claims --status draft` lists them. For each, open the claim and
   each source it names, at the place it names, and nothing else. Return one line per claim: claim, verdict, reason.
   ```

   The verifier judges two things. Do the sources, at those places, carry the sentence under its conditions? `holds`; `narrower` (they carry less: weaker, another scope, fewer conditions; say what they do carry); or `not there`. And do the words of the basis say fairly how strong it is: is a source called first-hand really so, are two sources called independent really so (the Notes of each extract say where it got its information)? For a source that is not text, the verifier opens the raw original, not only its description.
2. The session that started it records the verdicts. `holds`: `status: checked`. `narrower`, or a basis that says too much: rewrite the sentence, the conditions or the words to what the verifier found, leave it `draft`, and verify again with a new agent. `not there`: take that source out of the basis, and delete the claim if nothing carries it. Before narrowing or deleting, run `cortex.py links claims/<claim>` and correct the pages that link to it in the same change.

## Ask

`/cortex ask <question>`: answer from what the cortex holds.

1. Read `profile.md` and `index.md`; open the smallest set of pages that covers the question.
2. For each point the answer leans on, open the claim behind it: its status, its basis in words, its conditions and its date.
3. Answer, linking the claims. Say plainly where the cortex has nothing, where a point rests on one source or on a draft, where sources disagree, and where a question is open.
4. If the pages do not cover it and the claims do, answer from the claims. That answer is a candidate page.

Do not grow the cortex silently: when the task was only a question, answer it and propose the page. A question the cortex could not answer is written as a question.

## Investigate

`/cortex investigate <question>`: reading as an active step. It starts from a question of the cortex, and its job is to change that question. One asked now is written down first.

1. State what would count as an answer, and what kind of source could give it: a primary paper, an official record, a dataset, an independent measurement.
2. Search for those sources. On a disputed point, look deliberately for what speaks against the side the cortex leans to. Use `gemini-deep-research` for a long search.
3. Run each source that is worth it through [Add].
4. Return to the question and write what changed: answered (by which claims), narrowed (what is now known, what remains), or still open (what was searched and not found, and the leads whose text could not be obtained, so the next agent does not repeat the search).

## Consolidate

`/cortex consolidate`: the cortex is reshaped. No source is read; what the cortex already holds is fused better. This is where structure changes, and it is the only place: pages are created, merged, split and rewritten, and the index is rebuilt. Run it when the claims in no page pile up (`cortex.py check` counts them), after a batch of additions, and before a decision that will lean on the cortex.

**Work one area at a time, and commit each area by itself.** No agent holds a large cortex in view, and a commit that rewrites everything can be neither read nor reverted.

1. **Take stock.** `cortex.py check` and `cortex.py claims --unplaced`; then the index, to choose the area.
2. **Place.** Each claim that sits in no page: which page does it change? Revise that page. Where several claims meet on an idea no page holds, create the page.
3. **Reshape.** Merge pages that say one thing under two names. Split a page that answers independent questions. Dissolve a page that follows one source into the pages of its ideas. Rewrite a page its claims have moved past, or one that states an old moment as the present.
4. **Tidy the claims.** Two that say the same thing become one ([Claims]). A category whose file is too long to read in one go is divided, and the links follow. Two that cannot both hold, with no question between them, get one. A page that rests on a withdrawn claim is corrected. A claim you changed becomes a draft.
5. **Questions.** Mark the ones the claims now answer and fold the answer into its page. Write the ones an area's thinness raises.
6. **Index.** One line per page, claims file and open question, by area. An area whose list has grown too long to read gets an index page of its own, linked from `index.md`.
7. **Across areas.** Look for the connection nobody asked about: two pages in different areas that bear on each other. That is the fusion a single `add` cannot see.
8. **Have the pages checked.** A page is checked like a claim: by an agent that did not write it. Before the area is committed, start a fresh agent with the page-check brief in [Quality gate](references/quality-gate.md). It reads every page of the area against the claims the page links, and nothing else, and returns each sentence that does not follow from them: it says more than its claim, gives it more weight than its basis has, states a fact no claim carries, or concludes what the claims do not support. Correct each page to what its claims carry. A fact the page needs and no claim carries leaves the page and becomes a question. If you cannot start the agent, the check is Pending ([Who-does-what]).

Consolidate adds nothing that no claim carries. A new understanding it reaches is written as reasoning in a page, or as a question. It reports what it changed, what the page check found, what needs the owner (anything about what the cortex is for; two claims with no clear loser), and any fault that repeats, which usually means a line of the profile should change: the form is in [Quality gate](references/quality-gate.md).

## Scripts

`scripts/cortex.py`, standard library only, run with `uv` from the folder that contains the cortex. It does what can be decided exactly and nothing that needs judgment.

```bash
uv run <this-skill>/scripts/cortex.py store  <source-id> [--file PATH] [--more]   # text from the file, or stdin
uv run <this-skill>/scripts/cortex.py store  <source-id> --compare [--file PATH]  # check the stored text against a second fetch
uv run <this-skill>/scripts/cortex.py check  [--strict]
uv run <this-skill>/scripts/cortex.py claims [--status S] [--grep TEXT] [--from TEXT] [--unplaced]
uv run <this-skill>/scripts/cortex.py links  <node>
```

- `store` puts a source's text under `## Text` of its extract exactly as it was given, creating the extract with an empty header when there is none. It refuses to replace stored text; `--more` adds to it. `--compare` reads a second copy and names each stored passage the copy lacks.
- `check` fails on: a `[[link]]` that leads nowhere or names no claim; a claim with no valid status, no sentence, no source in its basis, no place named in a source, no words about the basis, or no conditions; quoted words that are not in the source's stored text (whitespace, hyphens, typography, accents and niqqud are ignored, `[...]` marks an omission); a claim that rests on a lead; a `withdrawn` claim with no `withdrawn:` line; a stored text that was changed or removed after it was first committed (git is the record). It lists, without failing: pages that rest on a withdrawn claim, pages, claims files and questions in no index, sources no claim rests on (the backlog of `add`), and leads. Its last lines count the drafts that wait for `verify` and the claims in no page that wait for `consolidate`. `--strict` fails on the listed items too.
- `claims` prints the claims as a table: by status, by a word in the sentence, by source, or only those in no page. `links claims/<category>#<claim-id>` shows what rests on one claim.
- `links <node>` prints what a node points to and what points to it. A source works too: `links sources/<source-id>` lists the claims that rest on it.

## Connecting-Skills

- **Prerequisites:** a way to read sources: a download in the shell, or a fetch or reader tool. A converter such as `pdf-to-markdown-mcp`, where it is installed, turns a PDF into text that can be stored.
- **Companions:** `gemini-deep-research` for the search inside [Investigate]. `experiment-lab`: a lab built with it keeps its knowledge of its field as a cortex, with its own profile; there each experiment is a source, and the experiment loop decides when its claims are written.
- **Successors:** `manage-skills` when this skill itself has to change. `grow-autonomy` when agents keep writing to a cortex in a way the user rejects: the cause is in what they understood, usually in the profile, not in the pages.

## Common-mistakes

- **A claim per sentence.** A claim has to be new and to matter. Most of what a source says is neither.
- **Counting sources.** "Five sources say" means nothing until the basis says which of them saw it and which repeat.
- **A claim wider than its sources.** The source reports a result on one benchmark; the sentence says "is better". Narrow the sentence.
- **A source with no place.** "See the paper" sends a checker to read forty pages, so nobody checks.
- **A text typed from memory.** The stored text is what a tool delivered. A retyped passage is the agent's memory of the source.
- **Checking your own claim.** List it as pending.
- **A page about one source**, or a page that lists what each source said in turn. Fuse by idea.
- **Averaging a disagreement.** "Results are mixed" hides the one thing worth knowing: who found what, under which conditions.
- **An `add` that reorganizes; a `consolidate` that invents.** The first makes parallel work collide; the second puts into pages what no source carries.
- **The present tense with no date**, for something that changes.

## Example

A cortex on training search agents. The profile's question: which training recipe to choose.

1. `/cortex add sources/raw/search-r1.pdf`. The PDF is converted and stored with `cortex.py store`; the Notes say it is a preprint reporting its own runs. The worker draws five claims, among them the GRPO claim shown in [Claims], and changes one paragraph of `pages/rl-algorithms-for-search-agents.md`. `check` passes, and a fresh agent verifies the five.
2. `/cortex add sources/raw/research.pdf`. Two of its findings are already claims: the paper joins their bases, and the words change from "one paper" to "two papers, separate groups, different model sizes". One finding is new and says that starting from an instruction-tuned model gives a better final result, where a claim from Search-R1 says the final reward is similar. Nothing says which holds, so both stay and `questions/does-instruct-initialization-beat-base.md` is written, with what differs between them (algorithm, model size, evaluation metric against training reward).
3. `/cortex ask "should we start from the instruct model?"`. The answer links both claims and the open question, and says that each side rests on one paper's own runs.
4. `/cortex investigate questions/does-instruct-initialization-beat-base`. A third paper measures both starts with one metric. Its claim is added, and the question is rewritten as narrowed: the gap appears on evaluation metrics and not on training reward.
5. After twenty sources, `check` counts 31 claims in no page. `/cortex consolidate` takes the area "reward design": it places nine claims, merges two pages that described one design under two names, creates `pages/reward-shaping-for-multi-hop.md` where six claims met, and reports one pair of claims with no clear loser. A second agent reads the area's pages against their claims and returns one sentence: the new page says the shaping "works for multi-hop questions", and the claim it links reports one benchmark. The sentence is narrowed.

**A mistake, and what it looked like:** in step 2 the worker wrote "confirmed by two independent papers" in a basis. The verifier opened both extracts: the second paper's Notes say it reuses the first paper's released checkpoints. It returned `holds`, with the basis overstated. The words became "two papers; the second builds on the first's checkpoints, so one line of evidence", and the claim was verified again.

## References

- [Templates](references/templates.md): the profile, the extract, the claim, a page skeleton, the question, the index. Read when starting a cortex or writing a node of a kind for the first time.
- [Quality gate](references/quality-gate.md): the tests a claim and a page should pass, the checklist of a `consolidate` with its page check, and the report forms. Read before finishing a substantial `add` and during a `consolidate`.
