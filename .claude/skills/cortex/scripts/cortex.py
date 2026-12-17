#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.11"
# dependencies = []
# ///
"""cortex.py - the exact part of keeping a cortex, standard library only.

    uv run cortex.py store  <source-id> [--file PATH] [--more]    # a source's text into its extract, from the file or stdin
    uv run cortex.py store  <source-id> --compare [--file PATH]   # a second copy: which stored passages it lacks
    uv run cortex.py check  [--strict]
    uv run cortex.py claims [--status S] [--grep TEXT] [--from TEXT] [--unplaced]
    uv run cortex.py links  <node>                                # a page, a source, or one claim: claims/<category>#<claim-id>

It does what can be decided exactly: a link leads somewhere, a claim names a source and a place in it,
quoted words are in the stored text, a stored text was not edited. Everything that needs judgment
(what is worth a claim, whether a source carries it, how strong a basis is, what a page should say)
is an agent's work and is not attempted here.
Claims are kept together by category: one file per category under claims/, one "## <claim-id>" block per claim.
Run it from the folder that contains the cortex. Files whose name starts with "_" are templates.
"""

import argparse
import datetime
import os
import re
import subprocess
import sys
import unicodedata
from dataclasses import dataclass, field
from pathlib import Path

STATUS = ("draft", "checked", "withdrawn")
TEXT_HEADING = "## Text"

SOURCE_ID_RE = re.compile(r"^[a-z0-9][a-z0-9.-]*$")
CLAIM_ID_RE = re.compile(r"^[a-z0-9][a-z0-9-]*$")
LINK_RE = re.compile(r"\[\[([^\]|#]+)(?:#([^\]|]*))?(?:\|[^\]]*)?\]\]")
FIELD_RE = re.compile(r"^[-*]\s+\**(status|basis|conditions|withdrawn)\**\s*:\**\s*(.*)$", re.IGNORECASE)
QUOTE_LINE_RE = re.compile(r"^\s*>\s?(.*)$")
OMISSION_RE = re.compile(r"\[\s*(?:\.\.\.|…)\s*\]|…")
TYPOGRAPHY = str.maketrans({"‘": "'", "’": "'", "“": '"', "”": '"', "–": "-", "—": "-", "‐": "-", "‑": "-",
                            "־": "-", "״": '"', "׳": "'"})

EXTRACT_STUB = """---
type: source
kind:
origin:
published:
captured: {today}
location:
version:
read:
route:
---
# {source_id}

## Notes

{heading}
"""


@dataclass
class BasisItem:
    target: str                    # the [[source]] the item names
    place: str                     # the rest of the line: where in the source, and what it says there
    quotes: list = field(default_factory=list)


@dataclass
class Node:
    path: Path
    rel: str                       # path inside the cortex, without ".md"
    meta: dict
    title: str
    text: str                      # body with code removed (for links)
    lines: list                    # body lines, template hints removed

    @property
    def kind(self) -> str:
        return self.meta.get("type", "")


@dataclass
class Claim:
    node: Node                     # the category file the claim is in
    id: str                        # its "## " heading: the name a link uses after "#"
    lines: list                    # the lines of its block
    sentence: str = ""
    fields: dict = field(default_factory=dict)   # status, basis (the words), conditions, withdrawn
    basis: list = field(default_factory=list)

    @property
    def ref(self) -> str:
        return f"{self.node.rel}#{self.id}"

    @property
    def status(self) -> str:
        return (self.fields.get("status", "").split() or [""])[0]

    @property
    def key(self) -> tuple:
        return (self.node.path, self.id)


def read_meta(raw: str) -> tuple:
    meta, body = {}, raw
    if raw.startswith("---\n") and "\n---" in raw[4:]:
        head, body = raw[4:].split("\n---", 1)
        for line in head.splitlines():
            if ":" in line and not line.lstrip().startswith("#"):
                key, value = line.split(":", 1)
                meta[key.strip()] = value.split(" #", 1)[0].strip().strip("\"'")
    return meta, body


def strip_code(text: str) -> str:
    return re.sub(r"`[^`\n]*`", "", re.sub(r"```.*?```", "", text, flags=re.DOTALL))


def read_node(path: Path, root: Path) -> Node:
    meta, body = read_meta(path.read_text(encoding="utf-8"))
    body = re.sub(r"<!--.*?-->", "", body, flags=re.DOTALL)  # template hints left in a node are not content
    lines = body.splitlines()
    title = next((l[2:].strip() for l in lines if l.startswith("# ")), "")
    return Node(path, path.relative_to(root).with_suffix("").as_posix(), meta, title, strip_code(body), lines)


def read_claims(node: Node) -> list:
    """The claims of one category file. A claim is a "## <claim-id>" block: its sentence, then its fields as a list."""
    claims, claim = [], None
    for line in node.lines:
        if line.startswith("## "):
            claim = Claim(node, line[3:].strip(), [])
            claims.append(claim)
        elif claim is not None:
            claim.lines.append(line)
    for claim in claims:
        name, current, in_quote, sentence = None, None, False, []
        for line in claim.lines:
            found = FIELD_RE.match(line)
            if found:
                name, current = found.group(1).lower(), None
                claim.fields[name] = found.group(2).strip()
            elif name is None:
                sentence.append(line.strip())
            elif name == "basis":
                quoted = QUOTE_LINE_RE.match(line)
                if quoted and current is not None:
                    if not in_quote:
                        current.quotes.append("")  # each blockquote under a source is checked as one quote
                    current.quotes[-1] += " " + quoted.group(1)
                    in_quote = True
                    continue
                in_quote = False
                link = LINK_RE.search(line)
                if re.match(r"^\s+[-*]\s", line) and link:
                    current = BasisItem(link.group(1).strip(), (line[:link.start()] + line[link.end():]).strip())
                    claim.basis.append(current)
                elif line.strip():
                    claim.fields["basis"] += " " + line.strip()
                    current = None
            elif line.strip():
                claim.fields[name] += " " + line.strip()
        claim.sentence = " ".join(part for part in sentence if part).strip("* ")
        for item in claim.basis:
            item.quotes = [q.strip() for q in item.quotes if q.strip()]
    return claims


def split_extract(raw: str) -> tuple:
    """An extract in its two parts: (header and notes, which are ours; the source's text, or None when none is stored)."""
    lines = raw.split("\n")
    for i, line in enumerate(lines):
        if line.strip() == TEXT_HEADING:
            return "\n".join(lines[:i]), "\n".join(lines[i + 1:])
    return raw, None


class Cortex:
    def __init__(self, cortex: Path, sources: Path | None):
        self.root = cortex.resolve()
        if not self.root.is_dir():
            sys.exit(f"[ERROR] No cortex folder at {cortex}. Run from the folder that contains it, or pass --cortex.")
        inside, beside = self.root / "sources", self.root.parent / "sources"
        self.sources = sources.resolve() if sources else (inside if inside.is_dir() else beside)
        self.extracts = self.sources / "extract"
        files = sorted(p for p in self.root.rglob("*.md")
                       if not any(part.startswith(("_", ".")) for part in p.relative_to(self.root).parts)
                       and not p.is_relative_to(self.sources))
        self.nodes = [read_node(p, self.root) for p in files]
        self.by_path = {n.path: n for n in self.nodes}
        self.claims = [c for n in self.nodes if n.kind == "claims" for c in read_claims(n)]
        self.claim_at = {c.key: c for c in self.claims}

    def extract_files(self) -> list:
        if not self.extracts.is_dir():
            return []
        return sorted(p for p in self.extracts.glob("*.md") if not p.name.startswith("_"))

    def resolve(self, target: str) -> Path | None:
        """Where a [[target]] leads: a source's extract, or a file or folder in the cortex or beside it."""
        target = target.strip().removesuffix(".md")
        if target.startswith("sources/"):
            extract = self.extracts / (target.split("/", 1)[1].removeprefix("extract/") + ".md")
            if extract.exists():
                return extract.resolve()
        for base in (self.root, self.root.parent, self.sources.parent):
            for candidate in (base / f"{target}.md", base / target):
                if candidate.exists():
                    return candidate.resolve()
        matches = [n.path for n in self.nodes if n.rel == target or n.rel.endswith("/" + target)]
        return matches[0] if len(matches) == 1 else None

    def links_in(self, text: str) -> list:
        """(the link as written, the file it leads to or None, the claim it names or None) for every link, placeholders skipped."""
        found = []
        for target, anchor in LINK_RE.findall(text):
            if any(mark in target + anchor for mark in ("<", ">", "...")):
                continue
            path, anchor = self.resolve(target), anchor.strip()
            shown = f"{target.strip()}#{anchor}" if anchor else target.strip()
            found.append((shown, path, self.claim_at.get((path, anchor))))
        return found

    def placed(self) -> set:
        """Claims that something other than a claims file links to: a page, a question, a row of a table."""
        return {claim.key for node in self.nodes if node.kind != "claims"
                for _, _, claim in self.links_in(node.text) if claim is not None}


def squash(text: str) -> str:
    """Text reduced to what must match: no whitespace, hyphens, emphasis marks, case, typography, accents or niqqud."""
    text = unicodedata.normalize("NFKD", text).translate(TYPOGRAPHY)
    text = "".join(ch for ch in text if not unicodedata.combining(ch))
    return re.sub(r"[\s\-*_`]+", "", text.lower())


def quote_found(quote: str, source: str) -> bool:
    haystack, position = squash(source), 0
    for segment in OMISSION_RE.split(quote):
        needle = squash(segment)
        if not needle:
            continue
        position = haystack.find(needle, position)
        if position < 0:
            return False
        position += len(needle)
    return True


def text_edits(cx: Cortex) -> list:
    """Extracts whose stored text is no longer what was first committed plus what was appended. Git is the record."""
    if not cx.extracts.is_dir():
        return []
    git = lambda *args: subprocess.run(["git", *args], cwd=cx.extracts, capture_output=True, text=True, check=False)
    if git("rev-parse", "--is-inside-work-tree").returncode != 0:
        return []
    prefix = git("rev-parse", "--show-prefix").stdout.strip()
    touched = set(git("log", "--diff-filter=MD", "--format=", "--name-only", "--relative", "--", ".").stdout.split())
    touched |= set(git("diff", "--name-only", "--relative", "HEAD", "--", ".").stdout.split())
    edited = []
    for name in sorted(touched):
        added = git("log", "--diff-filter=A", "--format=%H", "--", name).stdout.split()
        if not added:
            continue  # not committed yet
        first = split_extract(git("show", f"{added[-1]}:{prefix}{name}").stdout)[1]
        if first is None or not first.strip():
            continue  # no text was stored when it was first committed (a lead)
        path = cx.extracts / name
        now = split_extract(path.read_text(encoding="utf-8"))[1] if path.exists() else None
        if now is None or not now.startswith(first.rstrip("\n")):
            edited.append(name)
    return edited


def check_claim(cx: Cortex, claim: Claim, errors: list) -> None:
    ref = claim.ref
    if not CLAIM_ID_RE.match(claim.id):
        errors.append(f"{ref}: a claim's heading is its id, short lowercase kebab-case; the sentence goes on the line below")
    if claim.status not in STATUS:
        errors.append(f"{ref}: status '{claim.status}' is not one of {', '.join(STATUS)}")
    if not claim.sentence:
        errors.append(f"{ref}: no sentence under the heading")
    if not claim.basis:
        errors.append(f"{ref}: its basis names no source (an indented list item with a [[source]] and the place in it)")
    elif not claim.fields.get("basis", "").strip():
        errors.append(f"{ref}: its basis lists sources and does not say, in words, how strong they are together")
    if not claim.fields.get("conditions", "").strip():
        errors.append(f"{ref}: no conditions (what it was true under, and when; \"none stated\" is an answer)")
    for item in claim.basis:
        if len(re.sub(r"[\W_]+", "", item.place)) < 2:
            errors.append(f"{ref}: names [[{item.target}]] and no place in it (section, page, minute, record)")
        path = cx.resolve(item.target)
        if path is None or not path.is_file():
            continue  # a link that leads nowhere is reported once, with the links
        raw = path.read_text(encoding="utf-8", errors="replace")
        if path.is_relative_to(cx.extracts):
            if read_meta(raw)[0].get("read", "").startswith("not obtained"):
                errors.append(f"{ref}: rests on [[{item.target}]], whose text was not obtained; a lead yields no claims")
                continue
            raw = split_extract(raw)[1]
            if raw is None and item.quotes:
                errors.append(f"{ref}: quotes [[{item.target}]], which has no stored text (`cortex.py store`)")
                continue
        for quote in item.quotes:
            if not quote_found(quote, raw or ""):
                errors.append(f"{ref}: quoted words are not in [[{item.target}]]: \"{quote[:70]}...\"")
    explained = bool(claim.fields.get("withdrawn", "").strip())
    if claim.status == "withdrawn" and not explained:
        errors.append(f"{ref}: withdrawn, with no 'withdrawn:' line saying when and why")
    if claim.status != "withdrawn" and explained:
        errors.append(f"{ref}: has a 'withdrawn:' line but status is '{claim.status}'")


def cmd_check(cx: Cortex, args: argparse.Namespace) -> None:
    errors, review = [], []
    indexes = [n for n in cx.nodes if n.rel == "index" or n.kind == "index"]
    indexed = {path for index in indexes for _, path, _ in cx.links_in(index.text)}
    used_sources, seen = set(), set()

    for node in cx.nodes:
        links = cx.links_in(node.text)
        for shown, path, claim in links:
            if path is None:
                errors.append(f"{node.rel}: [[{shown}]] leads nowhere")
            elif "#" in shown and claim is None and cx.by_path.get(path) is not None and cx.by_path[path].kind == "claims":
                errors.append(f"{node.rel}: [[{shown}]] names no claim in {cx.by_path[path].rel}")
        if node.kind == "claim":
            errors.append(f"{node.rel}: one claim per file is the old form; claims are blocks of a category file (type: claims)")
        if not node.kind:
            continue  # the profile, the root index, a log, a table: they route, and are not listed anywhere
        if node.kind != "claims" and node.meta.get("status") != "answered":  # an answered question keeps its claims
            for shown, _, claim in links:
                if claim is not None and claim.status == "withdrawn":
                    review.append(f"{node.rel}: rests on withdrawn claim {claim.ref}")
        if indexes and node.path not in indexed:
            review.append(f"{node.rel}: in no index")

    for claim in cx.claims:
        if claim.key in seen:
            errors.append(f"{claim.ref}: two claims in this file have this id")
        seen.add(claim.key)
        check_claim(cx, claim, errors)
        used_sources |= {cx.resolve(item.target) for item in claim.basis}

    errors += [f"sources/extract/{name}: its stored text was changed or removed; a stored text is only added to"
               for name in text_edits(cx)]
    for path in cx.extract_files():
        if path.resolve() in used_sources:
            continue
        meta = read_meta(path.read_text(encoding="utf-8", errors="replace"))[0]
        if meta.get("read", "").startswith("not obtained"):
            review.append(f"sources/{path.stem}: text not obtained; a lead, to `add` when a route to its text works")
        else:
            review.append(f"sources/{path.stem}: no claim rests on it yet")

    live = [c for c in cx.claims if c.status != "withdrawn"]
    placed = cx.placed()
    unplaced = [c for c in live if c.key not in placed]
    drafts = [c for c in live if c.status == "draft"]

    for line in errors:
        print(f"ERROR   {line}")
    for line in review:
        print(f"REVIEW  {line}")
    counts = {}
    for claim in cx.claims:
        counts[claim.status or "?"] = counts.get(claim.status or "?", 0) + 1
    by_status = ", ".join(f"{n} {s}" for s, n in sorted(counts.items())) or "none"
    files = sum(1 for n in cx.nodes if n.kind == "claims")
    typed = sum(1 for n in cx.nodes if n.kind and n.kind not in ("claims", "index"))
    print(f"{len(cx.claims)} claim(s) ({by_status}) in {files} category file(s), {typed} page(s) and question(s), "
          f"{len(cx.extract_files())} source(s): {len(errors)} error(s), {len(review)} to review.")
    print(f"{len(drafts)} draft claim(s) wait for a second agent (cortex skill, Verify).")
    print(f"{len(unplaced)} claim(s) are in no page or question yet (`claims --unplaced`); `consolidate` places them.")
    if errors or (args.strict and review):
        sys.exit(1)


def cmd_claims(cx: Cortex, args: argparse.Namespace) -> None:
    placed = cx.placed() if args.unplaced else set()
    rows = []
    for claim in cx.claims:  # in the order of the files, and of the claims in each
        origin = "; ".join(f"{item.target} {item.place}" for item in claim.basis)
        if args.status and claim.status != args.status:
            continue
        if args.unplaced and (claim.key in placed or claim.status == "withdrawn"):
            continue
        if args.origin and args.origin.lower() not in origin.lower():
            continue
        haystack = f"{claim.ref} {claim.sentence} {claim.fields.get('conditions', '')}".lower()
        if args.grep and args.grep.lower() not in haystack:
            continue
        rows.append((claim.status or "?", str(len(claim.basis)), claim.ref, claim.sentence))
    if not rows:
        print("No claims match.")
        return
    print("| status | sources | claim | sentence |")
    print("|---|---|---|---|")
    for row in rows:
        print("| " + " | ".join(row) + " |")
    print(f"\n{len(rows)} claim(s).")


def cmd_links(cx: Cortex, args: argparse.Namespace) -> None:
    target, _, anchor = args.node.partition("#")
    path = cx.resolve(target)
    if path is None:
        sys.exit(f"[ERROR] '{target}' is not a node or a source of this cortex.")
    node, claim = cx.by_path.get(path), None
    if anchor:
        claim = cx.claim_at.get((path, anchor.strip()))
        if claim is None:
            sys.exit(f"[ERROR] No claim '{anchor}' in {target}. `cortex.py claims --grep` finds a claim's id.")
    if claim is not None:
        print(f"{claim.ref} [{claim.status}]: {claim.sentence}\n\nPoints to:")
        outgoing = cx.links_in(strip_code("\n".join(claim.lines)))
    elif node is not None:
        status = f" [{node.meta['status']}]" if node.meta.get("status") else ""
        print(f"{node.rel}{status}: {node.title}\n\nPoints to:")
        outgoing = cx.links_in(node.text)
    else:
        print(f"{args.node} (not a node of the cortex: a source, or a file beside it)")
        outgoing = []
    for shown, resolved, other in outgoing:
        note = f" [{other.status}]" if other is not None else ""
        print(f"  [[{shown}]]{note}" + ("" if resolved else "  (leads nowhere)"))
    print("\nPointed to by:")
    for other in cx.nodes:
        owner = other.rel
        for line in other.lines:
            if other.kind == "claims" and line.startswith("## "):
                owner = f"{other.rel}#{line[3:].strip()}"
            if owner == (claim.ref if claim is not None else None) or (claim is None and other is node):
                continue
            for _, resolved, named in cx.links_in(strip_code(line)):
                if resolved == path and (claim is None or named is claim):
                    print(f"  {owner}: {line.strip()[:140]}")
                    break


def read_input(path: Path | None) -> str:
    text = path.read_text(encoding="utf-8") if path else sys.stdin.read()
    return text.replace("\r\n", "\n").replace("\r", "\n")


def passages(text: str) -> list:
    """A text in passages: blank-line separated blocks, each heading a passage of its own, omissions dropped."""
    found, block = [], []
    for line in text.splitlines() + [""]:
        heading = re.match(r"^\s*#+\s*(.*)$", line)
        if heading or not line.strip():
            if block:
                found.append(" ".join(block))
            block = []
            if heading and heading.group(1).strip():
                found.append(heading.group(1).strip())
        else:
            block.append(line.strip())
    return [p for p in found if not OMISSION_RE.fullmatch(p)]


def cmd_store(cx: Cortex, args: argparse.Namespace) -> None:
    """Put a source's text into its extract exactly as a route delivered it, or compare it with a second copy."""
    if not SOURCE_ID_RE.match(args.source_id):
        sys.exit(f"[ERROR] '{args.source_id}' is not a source id: lowercase kebab-case, as in [[sources/<source-id>]].")
    target = cx.extracts / f"{args.source_id}.md"
    existing = target.read_text(encoding="utf-8") if target.exists() else None
    stored = split_extract(existing)[1] if existing is not None else None
    if args.compare:
        if not stored or not stored.strip():
            sys.exit(f"[ERROR] No text is stored for {args.source_id} in {target}.")
        second, parts = read_input(args.file), passages(stored)
        missing = [p for p in parts if not quote_found(p, second)]
        for passage in missing:
            print(f"NOT IN THE SECOND COPY  \"{passage[:90]}...\"")
        print(f"{len(parts) - len(missing)} of {len(parts)} stored passage(s) found in the second copy.")
        if missing:
            sys.exit(1)
        return
    text = read_input(args.file)
    if not text.strip():
        sys.exit("[ERROR] No text came in. Give --file, or pipe the text on standard input.")
    text = text if text.endswith("\n") else text + "\n"
    if stored is not None and stored.strip() and not args.more:
        sys.exit(f"[ERROR] {target} already holds text, and a stored text is never edited. "
                 "Add more of the same source with --more; a new version of the source gets its own source id.")
    target.parent.mkdir(parents=True, exist_ok=True)
    if existing is None:
        stub = EXTRACT_STUB.format(today=datetime.date.today().isoformat(), source_id=args.source_id, heading=TEXT_HEADING)
        target.write_text(stub + text, encoding="utf-8")
    elif stored is None:
        target.write_text(existing.rstrip("\n") + f"\n\n{TEXT_HEADING}\n" + text, encoding="utf-8")
    else:
        target.write_text(existing.rstrip("\n") + "\n\n" + text, encoding="utf-8")
    print(f"Stored {len(text)} characters in {os.path.relpath(target)} ({len(passages(text))} passage(s)), under '{TEXT_HEADING}'. "
          "The header and the Notes above it are yours to write.")


def main() -> None:
    common = argparse.ArgumentParser(add_help=False)
    common.add_argument("--cortex", type=Path, default=Path("cortex"), help="The cortex folder (default: ./cortex)")
    common.add_argument("--sources", type=Path, help="The sources folder (default: <cortex>/sources, else beside the cortex)")
    parser = argparse.ArgumentParser(description="The exact part of keeping a cortex (stdlib only)")
    sub = parser.add_subparsers(dest="cmd", required=True)

    p_store = sub.add_parser("store", parents=[common], help="Put a source's text into its extract unchanged (from --file or stdin)")
    p_store.add_argument("source_id", help="The source id, as in [[sources/<source-id>]]")
    p_store.add_argument("--file", type=Path, help="Read the text from this file instead of standard input")
    p_store.add_argument("--more", action="store_true", help="Append more text of a source whose extract already holds text")
    p_store.add_argument("--compare", action="store_true",
                         help="Read a second copy instead, and list the stored passages it does not contain")

    p_check = sub.add_parser("check", parents=[common], help="Links, the form of claims, quoted words, stored texts; and what waits")
    p_check.add_argument("--strict", action="store_true", help="Fail on the review items too")

    p_claims = sub.add_parser("claims", parents=[common], help="List claims, filtered")
    p_claims.add_argument("--status", choices=STATUS)
    p_claims.add_argument("--grep", metavar="TEXT", help="A word in the claim, its conditions, its id or its category")
    p_claims.add_argument("--from", dest="origin", metavar="TEXT", help="A source id, or a word in the place a claim names")
    p_claims.add_argument("--unplaced", action="store_true", help="Only live claims that no page or question links to")

    p_links = sub.add_parser("links", parents=[common], help="What a node points to and what points to it")
    p_links.add_argument("node", help="As in a link: pages/<name>, sources/<source-id>, claims/<category>, or one claim: claims/<category>#<claim-id>")

    args = parser.parse_args()
    cx = Cortex(args.cortex, args.sources)
    {"store": cmd_store, "check": cmd_check, "claims": cmd_claims, "links": cmd_links}[args.cmd](cx, args)


if __name__ == "__main__":
    main()
