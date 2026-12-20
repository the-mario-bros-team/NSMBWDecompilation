# Free-AI worker: plan

A loop that lets free AI models fix bodies in this repo without anyone watching.
Written so a weak model can follow it. **Do the steps in order. Do not skip one.
Do not do anything that is not written here.**

Status: plan only (2026-12-19). Nothing below is installed yet.

---

## 0. The idea in five lines

1. A **router** (FreeLLMAPI) gives one local address that talks to many free AI providers and switches when one runs out.
2. An **editor** (Aider) lets a model change one Rust file.
3. A **script** (`tools/free-ai/run.ps1`) does everything else: picks the task, runs the checks, commits or throws the change away.
4. The model only ever does one thing: **edit one function so it matches its PowerPC listing.**
5. Work goes to the branch `free-ai`, never straight to `rust-guest-memory`. A full gate decides what gets merged.

The model never runs git, never pushes, never edits `CONTEXT.md`, never picks its own task.
The script does those.

---

## 1. Rules (the script enforces these; the model must obey them too)

- Edit **only** the one function named in the task. Nothing else in the file.
- Never edit files under folders listed in `CONTEXT.md` → `## Holding`. The script skips those tasks.
- Never edit `crates/native-hooks/src/generated*.rs`, `CONTEXT.md`, `docs/RUST_PLAN.md`, `scripts/`, `tools/`.
- Every changed line must be backed by the listing. Add a comment `// observed <addr>: <instruction>` above the change.
- If you are not sure, **change nothing** and answer `SKIP: <reason>`. A skip is a good result. A wrong fix is a bad one.
- CPU: at most 6 of 12 cores, pinned to cores 6–11 (`0xFC0`), BelowNormal priority. Every run has a timeout.
- No secrets in the repo. Router keys live only in the router's own settings, never in a committed file.

---

## 2. One-time setup (a human does this; about 30 minutes)

Do each step, then do its **Check**. If the Check fails, stop and fix it before going on.

### Step 2.1: make free accounts and get keys
Sign up at each one yourself and copy the API key. Do not let an AI type passwords.
- Google AI Studio (Gemini), Groq, Cerebras, OpenRouter. More are optional.
- OpenRouter: free models allow **50 requests a day**. A one-time **$10** credit purchase raises it to **1,000 a day** (20 a minute either way). That is optional.
- OpenRouter → Settings → Privacy: decide whether providers that log or train on prompts may be used. Off is safer.

**Check:** you have at least 3 keys written down somewhere private.

### Step 2.2: install the router (FreeLLMAPI)
- Repo: https://github.com/tashfeenahmed/freellmapi (MIT).
- Install from source with Node 20+:
  ```powershell
  git clone https://github.com/tashfeenahmed/freellmapi E:\FreeAI\freellmapi
  cd E:\FreeAI\freellmapi
  npm install
  npm run dev
  ```
- Do **not** use the `curl ... | bash` installer. It runs a script you have not read.
- Open the dashboard (http://localhost:5173), add the keys from 2.1 on the Keys page, and copy the unified `freellmapi-...` key.
- On the Fallback Chain page, make a profile named `coding` with the strongest coding models first.

**Check:**
```powershell
curl.exe -s http://localhost:3001/v1/chat/completions -H "Authorization: Bearer $env:FREEAI_KEY" -H "Content-Type: application/json" -d '{\"model\":\"auto:coding\",\"messages\":[{\"role\":\"user\",\"content\":\"say OK\"}]}'
```
prints a reply that contains `OK`.

### Step 2.3: install the editor (Aider)
```powershell
py -m pip install --user aider-chat
```
**Check:** `aider --version` prints a version.

### Step 2.4: store the key for the script
Set a user environment variable. Do not put it in a file in the repo:
```powershell
[Environment]::SetEnvironmentVariable('FREEAI_KEY', '<the freellmapi- key>', 'User')
```
**Check:** in a new PowerShell window, `$env:FREEAI_KEY` is not empty.

### Step 2.5: make the worker's own worktree
```powershell
cd C:\Users\Wither\.codex\worktrees\rust-guest-memory\decomp
git fetch origin
git worktree add E:\FreeAI\wt -b free-ai origin/rust-guest-memory
```
**Check:** `git -C E:\FreeAI\wt branch --show-current` prints `free-ai`.

### Step 2.6: claim the work
Add this line under `## Holding` in `CONTEXT.md` on `rust-guest-memory`, then commit and push:
```
- Free-AI worker (FreeLLMAPI + Aider, branch `free-ai`), since <date>: only the addresses in `docs/free-ai/queue.tsv`; listing fixes to one function at a time; merged only after a full gate.
```
**Check:** `git log -1` shows the claim, and it is pushed.

---

## 3. The task queue

The script builds `docs/free-ai/queue.tsv` (`address  file  function  reason`) from:
1. `docs/rust-plan/main-bodies-left-out.tsv` and `docs/rust-plan/phase15-left-out.tsv`, keeping **only** these reasons: mismatch, diverge, panic (bodies that run but give the wrong answer).
2. Dropping every row whose file is under a folder held in `CONTEXT.md`.
3. Dropping system, never-returns, uncalled, thread and MMIO rows. Those are not listing bugs.

A task is one row. One task = one function = one attempt.

---

## 4. What the script does for one task (the loop)

Each line is one step. On any **FAIL**, the script runs `git checkout -- .` in the worktree, writes the row to `docs/free-ai/results.tsv` with the reason, and goes to the next task.

1. `git pull --rebase` in `E:\FreeAI\wt`. FAIL if there is a conflict.
2. Take the next queue row that has no line in `results.tsv` yet.
3. Make the listing: `$env:LEN=400; $env:STOP=0; node tools/disasm-ppc.js <main.elf> <address>` → `listing.txt`, cut at the next function's start (the next address in `docs/rust-plan/phase1-name-table.tsv`). With the default settings it stops at the first `blr`/`b` and can miss the rest of the function.
4. Write `task.md` from the template in section 5.
5. Run Aider, one shot, auto-commit off:
   ```
   aider --model openai/auto:coding --openai-api-base http://localhost:3001/v1 --openai-api-key $env:FREEAI_KEY --message-file task.md --read listing.txt <file> --yes-always --no-auto-commits --no-stream --map-tokens 0
   ```
   Timeout: 10 minutes.
6. If the reply contains `SKIP:` → record `skip` and next task.
7. `git diff --stat` must show **only `<file>`** changed, and the diff must sit inside the one function. FAIL otherwise.
8. `cargo check --lib` (6 jobs, pinned). FAIL on any error.
9. Targeted lockstep run, with only this body switched in:
   ```
   scripts/rust-gate.ps1 ... -NoBuild -Set <address>
   ```
   after a build, pinned, with a 25-minute timeout. PASS means the run log shows `failed=0` for this address and at least one `validated`. FAIL otherwise, including `validated=0` (a body that was never called proves nothing).
10. PASS → add the address to `GATED` in `crates/native-hooks/src/lib.rs`, remove its row from the left-out tsv, commit to `free-ai`:
    ```
    git -c user.name="Jett Irgens" -c user.email="witherblitzplayz@gmail.com" commit -m "free-ai: fix <function> (<address>)" -m "Model: <X-Routed-Via header>"
    ```
11. Record `pass` in `results.tsv` with the model that did it.

**Batch gate:** after every 10 passes, or once a night, run the **full** gate (CPU-capped, `timeout 12600`).
- Full gate PASS → push `free-ai` to origin as `free-ai`. A person or a stronger AI merges it into `rust-guest-memory` and updates `CONTEXT.md` and `docs/RUST_PLAN.md`.
- Full gate FAIL → revert the batch's commits one at a time (newest first, `git revert`) until it passes, and mark the reverted rows `fail-full-gate`.

**Stop conditions:**
- The router answers 429 or "no provider available" 3 times in a row → sleep until the next day.
- 5 FAILs in a row → stop and write `STOPPED: 5 fails in a row` to `results.tsv`.
- Queue empty → stop.

---

## 5. The prompt the model gets (`task.md`)

Keep it exactly like this. Weak models do best with short, fixed instructions.

```
You are fixing ONE Rust function so it does exactly what its PowerPC listing does.

Function: <function> at <address>, in <file>.
Why it is broken: <reason from the tsv>.
The listing is in listing.txt (read-only).

Rules:
1. Change only the body of <function>. Do not touch any other function, import or comment.
2. Every change must match an instruction in listing.txt. Put `// observed <address>: <instruction>` above it.
3. Common bugs to look for first:
   - signed vs unsigned (lha vs lhz, srawi vs srwi, `as i16` vs `as u16`);
   - wrong register for an argument (r3, r4, r5... in order; floats in f1, f2...);
   - wrong struct offset (compare every `+0x..` with the listing);
   - float vs double (lfs/stfs are f32, lfd/stfd are f64);
   - a branch whose condition is flipped (beq vs bne, blt vs bge).
4. If you cannot find the bug, change nothing and reply only: SKIP: <one-line reason>.
```

---

## 6. Running it

```powershell
powershell -ExecutionPolicy Bypass -File E:\FreeAI\wt\tools\free-ai\run.ps1 -MaxTasks 20
```
To run it every night, use a Windows scheduled task at 01:00 with the same command. Turn it on only after a manual run worked.

**Check after the first run:** `docs/free-ai/results.tsv` has a line for every task it tried, and `git log free-ai` shows only `free-ai: fix ...` commits.

---

## 7. Things we decided NOT to do, and why

- **Restaurant support bots (the "McDonald's AI" trick).** The McDonald's story appears to be fake: McDonald's has no AI assistant in its app. The real case was Chipotle's support bot. Using a company's support bot as a free coding model is against its terms, can be shut off at any time, and sends this repo's code to a company that never agreed to get it. Not used.
- **OpenRouter alone.** 50 free requests a day is too few. It is one provider inside FreeLLMAPI instead.
- **Letting the model run git or the gate.** Weak models get these wrong. The script does it.
- **Pushing straight to `rust-guest-memory`.** Free models are weaker than the other contributors; their work waits on `free-ai` until a full gate passes and someone merges it.

---

## 8. Other routers, if FreeLLMAPI stops working

- RobinLLM (`akumaburn/RobinLLM`): OpenRouter free models only, picks the fastest one. OpenAI-compatible.
- free-coding-models (`vava-nessa/free-coding-models`): local OpenAI-compatible daemon that fails over between free models.
- `openrouter/free`: OpenRouter's own free-model router. Same 50 or 1,000 a day limit.

Swap the router by changing only `--openai-api-base` and `--model` in section 4, step 5.
