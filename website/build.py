"""Build the public project site with Python 3 and the repository's Git history."""
import csv
import io
import json
import re
import shutil
import subprocess
from datetime import date, datetime
from html import escape
from pathlib import Path
from urllib.parse import quote

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
OUT = ROOT / "out/website"
REPO = "https://github.com/the-mario-bros-team/NSMBWDecompilation"
BASE = "https://the-mario-bros-team.github.io/NSMBWDecompilation/"
README = (ROOT / "README.md").read_text(encoding="utf-8")
SECTION = README.split("## Progress\n", 1)[1].split("## New here?", 1)[0]
REFS = dict(re.findall(r"^\[([\w-]+)\]: (https://\S+)$", SECTION, re.M))
SNAPSHOT = REFS["snapshot"].rsplit("/", 1)[1]
if not re.fullmatch("[0-9a-f]{40}", SNAPSHOT):
    raise ValueError("Pin [snapshot] to a full Rust checkpoint SHA in README.md")
STAMP = re.search(r"\[(\w+ \d+, \d{4}) · .*?\]\[snapshot\]", SECTION)[1]
DAY = datetime.strptime(STAMP, "%B %d, %Y").date()
DATE = f'<time datetime="{DAY}">{DAY:%b} {DAY.day}, {DAY.year}</time>'


def git(*args):
    return subprocess.check_output(["git", *args], cwd=ROOT, encoding="utf-8")


def write(path, content):
    file = OUT / path
    file.parent.mkdir(parents=True, exist_ok=True)
    file.write_text(content, encoding="utf-8")


def write_json(name, data):
    write(name + ".json", json.dumps(data, ensure_ascii=False, separators=(",", ":")) + "\n")


def plain(text):
    return re.sub(r"\[([^]]+)\]\[[\w-]+\]", r"\1", text).replace("**", "").replace(chr(96), "")


def rows(header):
    # Parse only the named tables in the README progress section.
    block = SECTION.split("| " + header + " |", 1)[1].split("\n\n", 1)[0]
    for row in block.splitlines()[2:]:
        yield [plain(col.strip()) for col in row.strip("|").split("|")]


def percent(text):
    value = float(re.search(r"([\d.]+)%", text)[1])
    if not 0 <= value <= 100:
        raise ValueError(text)
    return value


def history(overall):
    # Last published estimate per day, including the original text-format README.
    checkpoints = {}
    for entry in git("log", "--first-parent", "--format=%H %cs", "--", "README.md").splitlines():
        sha, day = entry.split()
        if day in checkpoints:
            continue
        readme = git("show", sha + ":README.md")
        match = re.search(r"Overall Decompilation & Native Rust Port[^\n]*\n[^%]*?(\d+)%", readme)
        if match:
            checkpoints[day] = (int(match[1]), f"{REPO}/commit/{sha}")
        elif "][snapshot]" in readme:
            stamp = re.search(r"\[(\w+ \d+, \d{4}) · .*?\]\[snapshot\]", readme)
            if stamp:
                reported = datetime.strptime(stamp[1], "%B %d, %Y").date().isoformat()
                checkpoints.setdefault(reported, (percent(readme.split("## Progress\n")[1]), f"{REPO}/commit/{sha}"))
    checkpoints[str(DAY)] = (overall, REFS["snapshot"])
    return [dict(date=day, percent=value, source=url)
            for day, (value, url) in sorted(checkpoints.items())]


def progress():
    overall = percent(SECTION)
    phases = []
    for label, bar, note in rows("Phase"):
        number, name = label.split(" · ")
        phases.append(dict(phase=int(number), name=name, percent=percent(bar),
                           estimated="≈" in bar, checkpoint=note))
    if [p["phase"] for p in phases] != list(range(5)):
        raise ValueError("Expected phases 0–4 in README.md")
    verification = []
    for name, bar, counts, change in rows("Verification"):
        done, total = map(int, counts.replace(",", "").split("/"))
        value = percent(bar)
        if not total or not 0 <= done <= total or round(100 * done / total, 2) != value:
            raise ValueError(f"Inconsistent verification counts for {name}")
        verification.append(
            {
                "name": name,
                "completed": done,
                "total": total,
                "percent": value,
                "change": change,
            }
        )
    engine = [dict(system=name, offline=offline, next=todo)
              for name, offline, todo in rows("System | Verified offline")]
    hooks = []
    for name, bar, counts, gap in rows("System | Hook coverage"):
        matched, total = map(int, counts.replace(",", "").split("/"))
        if total - matched != int(gap) or round(100 * matched / total, 2) != percent(bar):
            raise ValueError(f"Inconsistent hook counts for {name}")
        hooks.append(dict(system=name, matched=matched, translated=total, percent=percent(bar)))
    totals = hooks.pop()
    if not engine or not hooks or any(sum(row[k] for row in hooks) != totals[k] for k in ("matched", "translated")):
        raise ValueError("Missing engine data or incorrect hook totals")
    people = [dict(name=name, percent=percent(bar), commits=int(commits.replace(",", "")), lines=lines)
              for name, bar, commits, lines in rows("Contributor")]
    total = sum(p["commits"] for p in people)
    if any(round(100 * p["commits"] / total, 1) != p["percent"] for p in people):
        raise ValueError("Contributor shares don't match their commit counts")
    replay = plain(next(block for block in SECTION.split("\n\n") if "[gate]" in block)).replace("\n", " ")
    next_step = plain(SECTION.split("**Next milestone** — ")[1].split("\n\n")[0]).replace("\n", " ")
    recent_block = next((block for block in SECTION.split("\n\n") if block.startswith("Since ")), "")
    recent_update = plain(recent_block).replace("\n", " ") if recent_block else ""
    return dict(as_of=str(DAY), rust_commit=SNAPSHOT, overall_estimate_percent=overall,
                phases=phases, verification=verification, engine=engine, hooks=hooks, hook_totals=totals,
                replay=replay, next=next_step, recent_update=recent_update,
                contributors=people, history=history(overall), sources=REFS)


def findings():
    """Read proposed names separately so untabled addresses never inflate coverage."""
    reports = {}
    with (ROOT / "docs/findings/functions.csv").open(encoding="utf-8", newline="") as file:
        for row in csv.DictReader(file):
            address = f'0x{int(row["address"], 16):08x}'
            if address in reports or row["confidence"] not in {"high", "medium", "low"}:
                raise ValueError(f"Invalid or duplicate finding at {address}")
            reports[address] = dict(
                address=address, p1_address=f'0x{int(row["p1_address"], 16):08x}',
                module=row["module"], name=row["name"], description=row["what_it_does"],
                confidence=row["confidence"], rust=row["repo_name"], file=row["repo_file"],
                also_named_in_nsmbw_decomp=row["also_named_in_nsmbw_decomp"] == "yes",
                in_ledger=False,
            )
    # The contributor CSV predates the untabled Rust work. Only attach a new
    # source link when a unique address-named declaration identifies the file.
    missing = {addr for addr, report in reports.items() if not report["file"]}
    matches = {}
    declaration = re.compile(r"\bfn\s+fn_([0-9a-f]{8})\s*\(")
    for file in (ROOT / "src").rglob("*.rs"):
        for suffix in declaration.findall(file.read_text(encoding="utf-8")):
            address = "0x" + suffix
            if address in missing:
                matches.setdefault(address, set()).add(file.relative_to(ROOT).as_posix())
    for address, paths in matches.items():
        if len(paths) == 1:
            reports[address].update(rust="fn_" + address[2:], file=next(iter(paths)))
    return reports


def symbols(reports):
    table = git("show", f"{SNAPSHOT}:docs/rust-plan/phase1-name-table.tsv")
    names = {row["address"].lower(): row for row in csv.DictReader(io.StringIO(table), delimiter="\t")}
    entries = []
    with (ROOT / "ledger/functions.csv").open(encoding="utf-8", newline="") as file:
        for row in csv.DictReader(file):
            address = f'0x{int(row["address"], 16):08x}'
            name = names.get(address, {})
            entries.append(dict(address=address, module=row["module"], rust=row["name"],
                                candidate=name.get("chosenDisplay", ""), file=row["rust_file"],
                                assessment=name.get("assessment", "noName")))
            if address in reports:
                report = reports[address]
                report.update(in_ledger=True, rust=row["name"], file=row["rust_file"])
                entries[-1].update(mod_name=report["name"], mod_confidence=report["confidence"],
                                   p1_address=report["p1_address"])
    return sorted(entries, key=lambda row: row["address"])


def documents():
    guides = ["READING_GUIDE", "ARCHITECTURE", "BOOT_CHAIN", "ENGINE_STARTUP", "GLOSSARY",
              "COVERAGE_FINAL", "PROGRESS", "FUNCTION_INDEX", "SYMBOLS", "ORGANIZATION",
              "PIPELINE", "RUST_STYLE", "PORT_WINDOWS"]
    catalog = [dict(title="Rust checkpoint and handoff", file="CONTEXT.md", url=f"{REPO}/blob/main/CONTEXT.md")]
    for file in sorted((ROOT / "docs").rglob("*.md")):
        path = file.relative_to(ROOT).as_posix()
        with file.open(encoding="utf-8-sig", errors="replace") as doc:
            title = doc.readline().strip()
        if not title.startswith("# "):
            title = file.stem.replace("_", " ").title()
        catalog.append(dict(title=plain(title.lstrip("# "))[:160], file=path,
                            url=f"{REPO}/blob/main/{quote(path)}"))
    ranks = {f"docs/{name}.md": index for index, name in enumerate(guides)}
    return sorted(catalog, key=lambda item: ranks.get(item["file"], len(guides)))


ICONS = {
    "arrow": "M4 12h16m-7-7 7 7-7 7",
    "book": "M12 6C9 3 5 3 2 4v15c3-1 7-1 10 2 3-3 7-3 10-2V4c-3-1-7-1-10 2v15",
    "calendar": "M5 5h14q2 0 2 2v12q0 2-2 2H5q-2 0-2-2V7q0-2 2-2M7 3v4m10-4v4M3 10h18",
    "code": "m7 6-6 6 6 6m10-12 6 6-6 6M14 3l-4 18",
    "shield": "M12 2q4 3 9 3v6q0 7-9 11-9-4-9-11V5q5 0 9-3Zm-4 10 3 3 5-6",
    "layers": "m2 7 10-5 10 5-10 5Zm0 5 10 5 10-5M2 17l10 5 10-5",
    "search": "M18 10.5a7.5 7.5 0 1 1-15 0 7.5 7.5 0 0 1 15 0Zm-2 5.5 5 5",
    "external": "M6 18 18 6M7 6h11v11",
}


def icon(name):
    return (f'<svg class="icon" width="24" height="24" viewBox="0 0 24 24" aria-hidden="true">'
            f'<path d="{ICONS[name]}"/></svg>')


def page(slug, title, description, content):
    base = "../" if slug else "./"
    links = []
    for path, label in [("", "Overview"), ("progress/", "Progress"), ("docs/", "Docs"), ("symbols/", "Symbols")]:
        current = ' aria-current="page"' if path == slug else ""
        if path == "symbols/" and slug == "findings/":
            current = ' aria-current="location"'
        links.append(f'<a href="{base}{path}"{current}>{label}</a>')
    write(slug + "index.html", f"""<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{title} · NSMBW Rust</title>
<meta name="description" content="{escape(description)}">
<link rel="canonical" href="{BASE}{slug}">
<link rel="icon" href="{base}logo.svg">
<link rel="preload" href="{base}Outfit.ttf" as="font" type="font/ttf" crossorigin>
<link rel="stylesheet" href="{base}site.css">
<link rel="alternate" type="application/json" href="{base}progress.json" title="Project progress">
<link rel="alternate" type="text/plain" href="{base}llms.txt" title="AI index">
<script src="{base}site.js" defer></script>
</head>
<body>
<a class="skip" href="#main">Skip to content</a>
<header><div class="wrap mast">
<a class="brand" href="{base}"><img src="{base}logo.svg" width="46" height="46" alt="">NSMBW <span>Rust</span></a>
<nav aria-label="Main">{''.join(links)}</nav>
<a class="github" href="{REPO}"><svg viewBox="0 0 24 24" width="23" height="23" aria-hidden="true">
<path fill="currentColor" d="M12 .5a11.8 11.8 0 0 0-3.7 23c.6.1.8-.3.8-.6v-2.2c-3.3.7-4-1.4-4-1.4-.5-1.4-1.3-1.7-1.3-1.7-1.1-.8.1-.8.1-.8 1.2.1 1.8 1.3 1.8 1.3 1.1 1.8 2.8 1.3 3.5 1 .1-.8.4-1.3.7-1.6-2.6-.3-5.4-1.3-5.4-5.9 0-1.3.5-2.4 1.3-3.2-.2-.3-.6-1.5.1-3.2 0 0 1-.4 3.3 1.2a11.5 11.5 0 0 1 6 0C17.5 4.8 18.5 5.2 18.5 5.2c.7 1.7.3 2.9.1 3.2.8.8 1.3 1.9 1.3 3.2 0 4.6-2.8 5.6-5.4 5.9.4.4.8 1.1.8 2.2v3.2c0 .3.2.7.8.6A11.8 11.8 0 0 0 12 .5Z"/>
</svg>GitHub {icon('external')}</a>
</div></header>
<main id="main">{content}</main>
<footer class="wrap"><a href="{REPO}/blob/main/LICENSE">Project license</a>
<a href="{base}progress.json">Progress JSON</a><a href="{base}progress.csv">History CSV</a>
<a href="{base}llms.txt">AI index</a><a href="{base}OFL.txt">Font license</a></footer>
</body>
</html>
""")


def meter(value, estimated=False, color="blue", precision=None):
    number = f"{value:g}" if precision is None else f"{value:.{precision}f}"
    return (f'<div class="meter {color}"><span aria-hidden="true" style="--percent:{value}%"></span>'
            f'<strong>{"≈" if estimated else ""}{number}%</strong></div>')


def phase_table(info, compact=False):
    colors = ["blue", "purple", "teal", "blue", "purple"]
    body = [f'<tr class="overall"><th scope="row">Overall progress</th><td colspan="2">'
            f'{meter(info["overall_estimate_percent"], True, "orange")}</td></tr>']
    for i in ([3, 2, 4] if compact else range(5)):
        p = info["phases"][i]
        name = (icon({3: "code", 2: "shield", 4: "layers"}[i]) if compact else f"{i} · ") + escape(p["name"])
        bar = meter(p["percent"], p["estimated"], colors[i])
        note = p["checkpoint"]
        if compact:
            note = re.split(r"\.\s|;\s|\sacross\s", note, maxsplit=1)[0].rstrip(".") + "."
        body.append(f'<tr><th scope="row"><span class="rowname">{name}</span></th>'
                    f'<td>{bar}</td><td>{escape(note)}</td></tr>')
    return ('<div class="frame"><table class="phases" aria-label="Port milestones">'
            '<colgroup><col><col><col></colgroup><tbody>' + "".join(body) + '</tbody></table></div>')


def people_table(info):
    body = "".join(f'<tr><th scope="row">{escape(p["name"])}</th><td>{meter(p["percent"], precision=1, color="purple")}</td>'
                   f'<td><strong>{p["commits"]:,} commits</strong><br>{escape(p["lines"])} lines added</td></tr>'
                   for p in info["contributors"])
    return ('<div class="frame"><table class="phases" aria-label="Contributions">'
            '<colgroup><col><col><col></colgroup><tbody>' + body + '</tbody></table></div>')


def home(info):
    description = "Rebuilding New Super Mario Bros. Wii in Rust, one PowerPC function at a time."
    page("", "NSMBW Rust reconstruction", description, f"""
<section class="hero"><div class="wrap">
<h1>NSMBW <span><em>Rust</em> reconstruction</span></h1>
<p>{description}</p>
<div class="actions"><a class="button primary" href="progress/">View progress {icon('arrow')}</a>
<a class="button" href="docs/">{icon('book')} Documentation</a></div>
</div></section>
<section class="wrap overview" id="progress">
<div class="heading"><h2>Project progress</h2><span>{icon('calendar')}{DATE}</span></div>
{phase_table(info, True)}
<a class="more" href="progress/">All milestones {icon('arrow')}</a>
<div class="heading"><h2>Contributions</h2></div>
{people_table(info)}
</section>""")


def chart(points):
    first = date.fromisoformat(points[0]["date"])
    days = max(1, (DAY - first).days)
    line, markers, records = [], [], []
    for point in points:
        when = date.fromisoformat(point["date"])
        x = 100 * (when - first).days / days
        y = 100 - point["percent"]
        line.append(f"{x:.3f},{y}")
        label = f'{when:%b} {when.day}, {when.year} · {point["percent"]:g}%'
        markers.append(f'<a class="point" style="left:{x:.3f}%;top:{y}%" href="{point["source"]}" '
                       f'aria-label="{label}" data-label="{label}"></a>')
        records.append(f'<li><a href="{point["source"]}">{label}</a></li>')
    return f"""<figure class="frame history"><figcaption>Overall estimate by checkpoint</figcaption>
<div class="chart"><span>100%</span><span>50%</span><span>0%</span>
<svg viewBox="0 0 100 100" preserveAspectRatio="none" aria-hidden="true">
<polyline points="{' '.join(line)}" fill="none" stroke="currentColor" stroke-width="3" vector-effect="non-scaling-stroke"/>
</svg>{''.join(markers)}</div>
<div class="dates"><time>{first:%b} {first.day}</time>{DATE}</div>
<details><summary>Checkpoint history</summary><ul>{''.join(records)}</ul></details></figure>"""


def progress_page(info):
    verification = "".join(
        f'<tr><th scope="row">{escape(row["name"])}</th>'
        f"<td>{meter(row['percent'], color='teal', precision=2)}</td>"
        f"<td><strong>{row['completed']:,} / {row['total']:,}</strong><br>{escape(row['change'])}</td></tr>"
        for row in info["verification"]
    )
    systems = "".join(f'<tr><th scope="row">{escape(row["system"])}</th>'
                      f'<td>{escape(row["offline"])}</td><td>{escape(row["next"])}</td></tr>'
                      for row in info["engine"])
    hooks = "".join(f'<tr><th scope="row">{escape(row["system"])}</th>'
                    f'<td>{meter(row["percent"], precision=2)}</td>'
                    f'<td>{row["matched"]:,} / {row["translated"]:,}</td></tr>'
                    for row in info["hooks"] + [info["hook_totals"]])
    recent = f'<p class="note">{escape(info["recent_update"])}</p>\n' if info.get("recent_update") else ""
    page("progress/", "Project progress", "Phase estimates, engine tests, Rust hooks and checkpoint history.", f"""
<div class="wrap inner">
<div class="heading"><h1>Project progress</h1><span>{icon('calendar')}{DATE}</span></div>
<p class="intro">{escape(info['replay'])} <a href="{REFS['gate']}">Replay results</a></p>
{phase_table(info)}
<p class="note">≈ marks an estimate. The overall figure weights phases by
<a href="{REFS['plan']}">planned sessions</a>. Phase 2 measures functions reached in its own sweep.</p>
{recent}<h2>Verification checkpoints</h2>
<div class="frame"><table class="phases" aria-label="Verification checkpoints">
<colgroup><col><col><col></colgroup><tbody>{verification}</tbody></table></div>
<p class="note">Changes are relative to the <a href="{REFS['previous']}">previous replay</a>.
Compare the <a href="{REFS['baseline']}">original main-program list</a> with the
<a href="{REFS['main-left']}">remaining cases</a>.</p>
<h2>Engine systems</h2>
<p class="intro"><strong>Next milestone:</strong> {escape(info['next'])} <a href="{REFS['engine']}">Integration plan</a></p>
<div class="frame"><table class="systems"><thead><tr><th>System</th><th>Verified offline</th>
<th>Next gameplay check</th></tr></thead><tbody>{systems}</tbody></table></div>
<h2>Rust hooks by system</h2>
<p class="intro">These bars count translated functions with an <a href="{REFS['hooks']}">available Rust hook</a>.
A replay may only call some of them.</p>
<div class="frame"><table class="hooks"><thead><tr><th>System</th><th>Hook coverage</th>
<th>Matched / translated</th></tr></thead><tbody>{hooks}</tbody></table></div>
<h2>Contributions</h2>
{people_table(info)}
<p class="note">Non-merge commits on the Rust branch. Lines added include generated Rust.</p>
<h2>Progress over time</h2>
{chart(info['history'])}
<p class="note">Select a point to open the source. Estimates come from the final README update on each recorded day.
<a href="../progress.csv">Download history</a></p>
</div>""")


def finder(kind, catalog):
    docs = kind == "docs"
    research = kind == "findings"
    heading = "Documentation" if docs else "Symbol list"
    title = "Search documentation" if docs else "Search by Rust name, candidate name or address"
    data = kind + ".json"
    if docs:
        description = "Find guides, architecture notes and coverage reports in the repository."
        intro = (f'This project reconstructs New Super Mario Bros. Wii (SMNE01, build r37675) in Rust. '
                 f'The port is still in development. Start with the <a href="{catalog[0]["url"]}">reading guide</a> '
                 f'or explore the <a href="{REFS["plan"].split("#")[0]}">Rust port plan</a>.')
        choices = ""
        fallback = '<ul>' + ''.join(f'<li><a href="{escape(d["url"])}">{escape(d["title"])}</a></li>'
                                    for d in catalog[:15]) + '</ul>'
        headers = '<th>Document</th><th>Repository path</th>'
    elif research:
        heading = "Modding findings"
        title = "Search names, roles or addresses"
        description = "Search contributed function names and observations by US, REL or European address."
        intro = (f'<a href="{REPO}/tree/main/docs/findings">{len(catalog)} contributor reports</a> '
                 'with provisional names and confidence ratings. The second address is European revision 1. '
                 '<a href="../symbols/">Back to the symbol list</a>.')
        fallback = f'<p><a href="{REPO}/blob/main/docs/findings/functions.csv">Read all reports</a></p>'
        headers = '<th>Address / P1</th><th>Proposed name and role</th><th>Module / confidence</th><th>Rust source</th>'
    else:
        named = sum(bool(row["candidate"]) for row in catalog)
        description = "Look up Rust functions by address, module or candidate name."
        intro = (f'<a href="{REPO}/blob/main/ledger/functions.csv">{len(catalog):,} translated functions</a> '
                 f'with {named:,} <a href="{REFS["snapshot"].replace("/tree/", "/blob/")}/docs/rust-plan/phase1-name-table.tsv">'
                 'candidate names</a>. Names are provisional. REL addresses use the analysis map. '
                 '<a href="../findings/">Browse modding findings</a>, including addresses outside the ledger.')
        fallback = f'<p><a href="{REPO}/blob/main/docs/FUNCTION_INDEX.md">Read the function index</a></p>'
        headers = '<th>Address</th><th>Rust function / candidate</th><th>Module</th><th>Source file</th>'
    if not docs:
        modules = sorted({row["module"] for row in catalog})
        choices = ('<select name="module" aria-label="Module"><option value="">All modules</option>'
                   + ''.join(f'<option>{escape(m)}</option>' for m in modules) + '</select>')
    page(kind + "/", heading, description, f"""
<div class="wrap inner">
<h1>{heading}</h1><p class="intro">{intro}</p>
<form class="filters" role="search" data-index="{data}" hidden>
<label>{icon('search')}<input aria-label="{title}" type="search" name="q" placeholder="{title}"></label>
{choices}<button type="reset">Reset</button></form>
<div class="results"><span role="status" id="status">{len(catalog):,} entries</span>
<a href="../{data}">Download JSON</a></div>
<div id="fallback">{fallback}</div>
<div class="frame" id="results" hidden><table class="{'docs' if docs else 'symbols'}"><thead><tr>{headers}</tr></thead><tbody></tbody></table></div>
<div id="pager" hidden><button id="prev">Previous</button><span id="number"></span><button id="next">Next</button></div>
</div>""")


def build():
    reports = findings()
    info, docs, entries = progress(), documents(), symbols(reports)
    if len(entries) != info["hook_totals"]["translated"]:
        raise ValueError("Refresh README hook coverage to match the ledger before publishing")
    home(info)
    progress_page(info)
    finder("docs", docs)
    finder("symbols", entries)
    finder("findings", list(reports.values()))
    write_json("findings", list(reports.values()))
    for asset in ["site.css", "site.js", "logo.svg", "landscape.png", "Outfit.ttf", "OFL.txt"]:
        shutil.copyfile(HERE / asset, OUT / asset)
    for name, data in [("progress", info), ("docs", docs), ("symbols", entries)]:
        write_json(name, data)
    with (OUT / "progress.csv").open("w", newline="", encoding="utf-8") as file:
        writer = csv.DictWriter(file, fieldnames=["date", "percent", "source"])
        writer.writeheader()
        writer.writerows(info["history"])
    write("llms.txt", f"""# NSMBW Rust reconstruction

> Source-level Rust reconstruction of New Super Mario Bros. Wii, SMNE01 r37675.
> This is a work in progress. No game assets are included.

## Project
- [Repository]({REPO}): main branch source, ledger and license
- [Rust checkpoint]({REFS['snapshot']}): {DAY} implementation snapshot
- [Progress]({BASE}progress/): phase estimates, engine checks, hook counts and history
- [Documentation]({BASE}docs/): searchable guide and report index
- [Reading guide]({docs[0]['url']})
- [Symbol list]({BASE}symbols/): lookup by analysis address, Rust name or module
- [Modding findings]({BASE}findings/): contributor observations and proposed names

## Data
- [Progress JSON]({BASE}progress.json): percentages use 0–100. Hook availability does not imply gameplay verification.
- [History CSV]({BASE}progress.csv): date, estimated percent and source URL
- [Symbols JSON]({BASE}symbols.json): {len(entries)} translated functions. Candidate names are provisional. Paths are relative to {REPO}/blob/main/.
- [Findings JSON]({BASE}findings.json): {len(reports)} reports. Join on address. Use in_ledger to distinguish translated entries. Confidence is contributor-supplied.
- [Documents JSON]({BASE}docs.json): titles, repository paths and source URLs
""")
    print(f"Built {OUT} with {len(docs)} documents, {len(entries)} symbols and {len(info['history'])} checkpoints")


if __name__ == "__main__":
    build()
