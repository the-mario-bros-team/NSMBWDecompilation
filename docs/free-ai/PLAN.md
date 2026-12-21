# Free-AI worker

A loop that lets free AI models work on this repo without anyone watching.
Written so a weak model can follow it. **Do the steps in order. Do not skip one.
Do not do anything that is not written here.**

Status (2026-12-19): router and editor installed on Jett's PC, script dry-run tested.
**Not yet run with a model:** the provider keys (step 2.1) are still missing.

---

## 0. The idea in five lines

1. A **router** (FreeLLMAPI, `E:\FreeAI\freellmapi`) gives one local address that talks to many free AI providers and switches when one runs out.
2. An **editor** (Aider, `E:\FreeAI\aider-venv`) lets a model change one Rust file.
3. A **script** (`tools/free-ai/run.ps1`) does everything else: picks the task, checks the diff, builds, runs lockstep, commits or throws the change away.
4. The model only ever does one thing to one function: fix it to match its listing, or make it easier to read without changing what it does.
5. Work goes to the branch `free-ai` (worktree `E:\FreeAI\wt`), never straight to `rust-guest-memory`. A full gate decides what gets pushed, and a person or a stronger AI merges it.

The model never runs git, never pushes, never edits `CONTEXT.md`, and never picks its own task.

---

## 1. Rules (the script enforces them; a model must obey them too)

- Change **only** the one function in the task (its body and doc comment).
- Never touch folders claimed in `CONTEXT.md` → `## Holding`. The script drops those tasks.
- Never edit `crates/native-hooks/src/generated*.rs`, `CONTEXT.md`, `docs/RUST_PLAN.md`, `scripts/` or `tools/`.
- Not sure? **Change nothing** and answer `SKIP: <reason>`. A skip is a good result; a wrong change is a bad one.
- CPU: the script pins itself and every child to cores 6–11 at BelowNormal (6 build jobs). Every step has a timeout.
- Keys live only in the router's dashboard and the `FREEAI_KEY` user variable. Never in a file in the repo.

---

## 2. Setup

Steps 2.2, 2.3 and 2.5 are **done** on Jett's PC. Do the others once.

### 2.1 Free accounts and keys (a person does this, not an AI)
Sign up yourself and copy each API key: Google AI Studio (Gemini), Groq, Cerebras, OpenRouter. More are optional.
- OpenRouter free models: **50 requests a day**, or **1,000 a day** after a one-time $10 credit purchase (20 a minute either way).
- OpenRouter → Settings → Privacy: decide whether providers that log or train on prompts may be used. Off is safer.

**Check:** at least 3 keys, kept somewhere private.

### 2.2 Router: done
Installed from source at `E:\FreeAI\freellmapi` (MIT, `npm ci`). Start it with:
```powershell
powershell -ExecutionPolicy Bypass -File E:\FreeAI\start-router.ps1
```
This sets `HOST=127.0.0.1`, so it is reachable from this PC only (its default is every network interface).
Then:
1. Open http://localhost:5173 and finish first-run setup (make the dashboard account).
2. Keys page: add the keys from 2.1.
3. Fallback Chain page: make a profile named `coding`, strongest coding models first.
4. Copy the unified `freellmapi-...` key.

Note: it fetches a signed model list from `api.freellmapi.co` every 12 hours. Set `CATALOG_SYNC_DISABLED=1` in `start-router.ps1` to stop that.

**Check:**
```powershell
curl.exe -s http://127.0.0.1:3001/v1/chat/completions -H "Authorization: Bearer $env:FREEAI_KEY" -H "Content-Type: application/json" -d '{\"model\":\"auto:coding\",\"messages\":[{\"role\":\"user\",\"content\":\"say OK\"}]}'
```
prints a reply that contains `OK`.

### 2.3 Editor: done
Aider 0.86.2 in a Python 3.12 venv: `E:\FreeAI\aider-venv\Scripts\aider.exe` (Aider does not support 3.14).

### 2.4 Store the key
```powershell
[Environment]::SetEnvironmentVariable('FREEAI_KEY', '<the freellmapi- key>', 'User')
```
**Check:** in a new PowerShell window, `$env:FREEAI_KEY` is not empty.

### 2.5 Worktree: done
`E:\FreeAI\wt` on branch `free-ai`. The script rebases it onto `origin/rust-guest-memory` at every start.

---

## 3. Tasks

The script builds `docs/free-ai/queue.tsv` once (`address file function kind reason`). Delete the file to rebuild it.

| kind | Where from | What the model does | Prompt |
|---|---|---|---|
| `fix` | rows in `main-bodies-left-out.tsv` / `phase15-left-out.tsv` whose reason says `mismatch` (none on 2026-12-19; `excluded-*`, `registered-*` and `uncalled-*` rows are checker limits, not bugs) | makes the body match its listing | `tools/free-ai/prompt-fix.md` |
| `type` | every `pub unsafe fn fn_<addr>` in `src/subsystems/r*.rs` (2,609; the folder is unclaimed) | renames locals, names repeated offsets, fixes the doc comment; **no change in behaviour** | `tools/free-ai/prompt-type.md` |

Tasks in claimed folders are dropped. `docs/free-ai/results.tsv` records every attempt (`pass`, `skip`, `fail`, `router-limit`), so nothing is tried twice.

---

## 4. One task, step by step (what `run.ps1` does)

On any **fail**, the script throws the edit away (`git checkout -- .`), writes the reason to `results.tsv`, and goes on.

1. `git fetch` + `git rebase origin/rust-guest-memory`. Conflict → **stop** (a person fixes it).
2. Take the next queue row with no line in `results.tsv`.
3. Listing: `tools/disasm-ppc.js` on `E:\NSMBWRecomp\rust-work\disasm\main.elf`, cut at the next known function start → `E:\FreeAI\runs\<addr>\listing.txt`.
4. Prompt: the template for its kind, filled in → `task.md`.
5. Aider, one shot, no auto-commit, 10-minute cap, model `openai/auto:coding` at `http://127.0.0.1:3001/v1`.
6. No change → `skip`. Router limit (`RateLimitError`, `No provider available`) → **stop for today**.
7. Only that file changed, and only inside that function (body or doc comment). Otherwise → fail.
8. `cargo check --lib`. Error → fail.
9. Gate with only this body switched in (`-Set <addr>`, builds first, 60-minute cap). It passes only if the run says `PASS`, and this body has `validated` > 0 and `failed=0`. A body that was never called proves nothing, so it fails.
10. Pass → commit to `free-ai`: `free-ai: <kind> <function> (<addr>)`.
11. 5 fails in a row → **stop**.

At the end it commits `results.tsv` and `queue.tsv` to `free-ai`.

**`-FullGate`:** after the tasks, it runs the full gate (3.5-hour cap). PASS → `git push origin free-ai`. FAIL → nothing is pushed; revert the newest `free-ai` commits one at a time (`git revert`) and run again with `-FullGate`.

**Merging (a person or a stronger AI):** merge `origin/free-ai` into `rust-guest-memory`, run the full gate, update `CONTEXT.md` and `docs/RUST_PLAN.md`, push.

---

## 5. Running it

Start the router first (2.2). Then:
```powershell
powershell -ExecutionPolicy Bypass -File E:\FreeAI\wt\tools\free-ai\run.ps1 -MaxTasks 5
```
Plumbing test, no AI call (listings and prompts only):
```powershell
powershell -ExecutionPolicy Bypass -File E:\FreeAI\wt\tools\free-ai\run.ps1 -MaxTasks 2 -NoModel
```
Nightly, after a manual run has worked: a Windows scheduled task at 01:00 that runs
`run.ps1 -MaxTasks 20 -FullGate`. Each task takes up to ~70 minutes (mostly the build and lockstep run), so 20 tasks is a long night.

**Check after the first real run:** `results.tsv` has a line for every task tried, and `git -C E:\FreeAI\wt log --oneline origin/rust-guest-memory..` shows only `free-ai: ...` commits.

---

## 6. Decided against, and why

- **Restaurant support bots ("the McDonald's AI").** The McDonald's story appears to be fake: McDonald's has no AI assistant in its app. The real case was Chipotle's support bot. Using a company's support bot as a free coding model is against its terms, can be shut off at any time, and sends this repo's code to a company that never agreed to get it.
- **OpenRouter alone.** 50 free requests a day is too few. It is one provider inside FreeLLMAPI instead.
- **Letting the model run git or the gate.** Weak models get these wrong. The script does it.
- **Pushing straight to `rust-guest-memory`.** Free models are weaker than the other contributors, so their work waits on `free-ai` until a full gate passes and someone merges it.
- **FreeLLMAPI's `curl | bash` installer.** It runs a script nobody read. Installed from source instead.

## 7. If FreeLLMAPI stops working

Swap only `-Router` and `-Model` on `run.ps1`:
- RobinLLM (`akumaburn/RobinLLM`): OpenRouter free models only, picks the fastest. OpenAI-compatible.
- free-coding-models (`vava-nessa/free-coding-models`): local OpenAI-compatible daemon with fail-over.
- OpenRouter direct: `-Router https://openrouter.ai/api/v1 -Model openai/openrouter/free` with an OpenRouter key in `FREEAI_KEY` (same 50 or 1,000 a day limit).
