<p align="center">
  <img src="docs/assets/hero.svg" alt="gatetrain - lanes are stacked into a train, proven at the gates, and merged only when green" width="100%">
</p>

<p align="center">
  <b>Run coding agents and long build chains across many machines.</b><br>
  Local PCs, home servers, cloud runners &mdash; every run measured, every red explained, nothing merges unproven.
</p>

<p align="center">
  <a href="#installation">Install</a> &middot;
  <a href="#how-it-works">How it works</a> &middot;
  <a href="#the-basic-workflow">Workflow</a> &middot;
  <a href="docs/chain.md">Chain</a> &middot;
  <a href="docs/multi-host.md">Multi-host</a> &middot;
  <a href="#profiles-from-zero-cost-to-cloud">Profiles</a> &middot;
  <a href="docs/lessons.md">Lessons</a> &middot;
  <a href="#roadmap">Roadmap</a>
</p>

<p align="center"><sub>Status: early. The method runs every day on a large monorepo. The tool is one Rust binary; the skills, plugin and docs are usable today.</sub></p>

---

## What's new in 0.6

- **`gatetrain record -- <command>`** puts a build that runs outside a chain into the ledger: wall time, exit code, peak memory, target-folder growth. Use it for a worker's `cargo test` or a lane's gates on a PC.
- **`gatetrain advise`** now names the costliest recorded commands, the largest target folders with their last use, and flaky steps, each with its evidence. It only prints.
- **Windows:** the command line starts again (a stack overflow killed it before any command), so `check`, `tidy` and `advise` work with a Windows `hosts.toml`.
- **`tidy`** reports what a Docker cache prune really freed, even when `docker system df` had planned less.

## Why gatetrain

Once several agents write code in parallel and one verification run takes hours, the hard part is no longer writing code. It is keeping the
line moving without lying to yourself.

| what goes wrong | what gatetrain does |
|---|---|
| A three-hour run dies on a mistake a ten-minute check would have caught. | **Pre-flight** every batch on a free machine first; the expensive run starts only when it is green. |
| Combining many branches quietly duplicates a line, drops a list entry, or re-applies old commits. | **Stack** by base, repair only known artefacts, and leave everything else red for a person. |
| An agent says "tests pass". | **Every claim carries its counts**, red first: a test that never failed has not proven anything. |
| Risky changes (money, permissions, data, network) slip through with the rest. | An **independent review** that gets the diff, not your conclusion, before the change is stacked. |
| Machines sit idle while work queues; the bill or the disk surprises you. | One **ledger** of every run and step: waiting time, idle hosts, flaky steps, cost per batch, agent quality. |
| A red is read as a real defect (or waved through as a flake) and the whole run is repeated. | **Diagnose** classifies every red from its own output: load flake, port collision, uncommitted generated file, shrink-only list drift, Windows-only artefact; anything unknown stays `real`. |
| Cleanup deletes real work. | **Tidy** that cannot: archive tags first, links unlinked first, exact names only, never the main checkout. |

<p align="center"><img src="docs/assets/preflight.svg" alt="Cheap before expensive: the same mistake costs 6 hours 10 minutes without a pre-flight, and 3 hours 40 minutes with one" width="100%"></p>

## Installation

gatetrain is one Rust binary, plus skills written as plain Markdown. There is no server and no database service to run: the ledger is one SQLite file that is compiled in. No Python is needed anywhere.

### The binary

You need Rust 1.89 or newer. Release binaries are not published yet, so build it from source:

```bash
git clone https://github.com/MassRelayAI/gatetrain
cd gatetrain
cargo install --path crates/gatetrain-cli      # puts `gatetrain` in ~/.cargo/bin
gatetrain --version
```

To skip the install, run `cargo build --release` and use `target/release/gatetrain`.

On a Windows host, `doctor` and `tidy` answer two small probes (the real path of a folder, and free disk space) with PowerShell, which every Windows host has; on the machine itself the real path is read in-process. Linux and macOS hosts need nothing.

### Claude Code (plugin)

```bash
/plugin marketplace add MassRelayAI/gatetrain
/plugin install gatetrain@gatetrain
```

### Any other agent (Codex, Cursor, Gemini CLI, OpenCode, ...)

Copy the skills where your agent reads instructions, and point its rules file at `skills/using-gatetrain/SKILL.md`:

```bash
cp -r skills ./.agents/gatetrain-skills     # or your agent's skills or rules folder
```

### Your machines and the ledger

```bash
cp config/hosts.example.toml config/hosts.toml    # git-ignored: your machines, roles, disks, cost, profile
gatetrain ledger migrate --db gatetrain.db        # creates the ledger file, or brings an old one forward
```

`ingest` and `status` also create and migrate the ledger when it is missing.

### The commands

<p align="center"><img src="docs/assets/commands.svg" alt="The gatetrain commands in five groups: read a run, guard the host, plan the stack, keep the disk clean, look at the repository" width="100%"></p>

This is the list as `gatetrain --help` prints it. Each command has its own `--help` with every option.

```text
Commands:
  parse      Parse a chain log (docs/log-format.md) and print what was read
  diagnose   Classify every red step of a chain log: class, evidence, remedy, rerun needed
  report     Text report of a chain log or of a run in the ledger
  trace      Chrome trace events of a chain log, as one JSON line
  eta        Predict when a running chain ends, from the ledger's history
  config     The hosts.toml file
  log        The decision log
  batch      The batch state machine (design 3)
  ledger     The ledger file
  check      Find leftovers: build targets, worktrees, containers, images, cache, recycle bin (read-only)
  tidy       Clean the leftovers `check` finds (dry run unless --apply or --auto)
  measure    What holds disk per host, each number with its method: worktrees, cargo targets, docker, VM disk images by on-disk size, the trash (--json)
  branches   Every branch and worktree on every host and the remote: size, ahead/behind, on main?, uncommitted, age, owner, state; --check exits 1 on a limit breach
  land       Land a branch on the remote main: merge in a scratch worktree, cheap checks, push (never force), record; FAST or SAFE by path rules (--plan)
  verdict    Record an independent read of a commit; a SAFE landing needs a pass for the branch tip
  main-watch When main has a commit with no full chain: start one, ingest it, list each red as a post-fix item with an owner; --deploy-cmd only for a green sha
  chain      Run a steps file: fast then slow tier in parallel, full output per step, log-format lines on stdout, a stamp when green and clean
  privacy-check  Fail when any file of a repository holds a word on its hashed deny-list `.privacy-denylist` (a hit names the file and line, never the word)
  watch      Read a repository's lanes and say what to do next (read-only): live, merged awaiting tidy, stale, ready to stack, stackable, blocked, next assignments
  ingest     Parse a chain log into the ledger (a run id already there is refused; --replace only for a running or stopped run)
  status     One table for every chain log given: state, eta and when to look next
  next-tick  When to look at a running chain next
  flaky      Steps red in one finished run and green in another on the same commit
  metrics    The minutes-lost view over the last N batches (see docs/metrics.md)
  stop       Stop a chain: queued followers first, then the processes (Linux only; a dry run unless --yes)
  doctor     Pre-run checks per host
  lanes      Pre-stack collision radar over lane refs
  generated  List untracked files under the generated directories
  hold       Hold the host lock as the PARENT of a command (the chain); `--status` reads the lock instead
  memory     Memory in the host model: record a step peak, or ask the admission rule
  running    Is a chain running? Reads the host lock, never the process table (exit 0 when held)
  tick       One bounded pass: doctor and `tidy --auto` per host, ingest finished logs, advance every open batch, one advice line, the storm line (3 to 6 lines; exit 1 when a batch needs a person)
  agent      The worker side of a multi-host chain, started by the coordinator over ssh (docs/multi-host.md): hello, run, clean
```

The three that change your disk have one shape. `check` only reads. `tidy` is a dry run until you ask:

```text
$ gatetrain tidy --help
Clean the leftovers `check` finds (dry run unless --apply or --auto)

Options:
      --config <CONFIG>  [default: hosts.toml]
      --host <HOST>      
      --apply            execute the plan (the default is a dry run)
      --class <CLS>      comma list of: targets,worktrees,containers,images,cache,trash
      --auto             for schedulers: check, then apply only the unattended classes
```

### Try it on your own chain log

Your chain prints a few marker lines, see [`docs/log-format.md`](docs/log-format.md).

```bash
gatetrain ingest my-chain.log --db gatetrain.db            # parse it into the ledger
gatetrain report --db gatetrain.db --run my-chain          # totals, reds, slowest steps, busiest stretch
gatetrain diagnose my-chain.log                            # per red step: class, evidence, remedy, full rerun needed
gatetrain trace my-chain.log > trace.json                  # open trace.json in https://ui.perfetto.dev
gatetrain eta my-running.log --db gatetrain.db             # when will it end (needs earlier runs in the ledger)
gatetrain next-tick --log my-running.log --db gatetrain.db # when to look next
```

The sample logs in `tests/fixtures/` have real timings and shape with generic names: a 466-step run with one red, then a run in progress. This is the output of the Rust binary on them:

```text
$ gatetrain ingest tests/fixtures/run-one-red.log --db gatetrain.db
ingested run-one-red: red, 466 steps, 1 red
$ gatetrain report --db gatetrain.db --run run-one-red
run run-one-red: red  commit 0a1b2c3d4  host builder-1
steps 466  finished 466  red 1  cached 0  unknown start 0
wall time 2h47m29s  busy time 16h55m15s  average parallelism 6.1
reds: e2e-001(rc=1)
10 slowest steps:
     39m33s  test-api
     32m47s  test-tools
     28m14s  cargo-test
...
$ gatetrain eta tests/fixtures/run-partial-red.log --db gatetrain.db
eta 2026-11-11T20:33:32.497407+07:00
band p25-p75: 2026-11-11T20:04:02.756155+07:00 .. 2026-11-11T21:14:40.820733+07:00
basis: 250 steps finished at 2.1/min, parallelism 5.3 (max seen 8), 215 steps remaining, last log line 2026-11-11T19:18:15+07:00
dominant remaining steps: db-gate-264 (~9m31s), db-gate-318 (~6m02s), db-gate-404 (~5m46s), db-gate-425 (~5m43s), db-gate-273 (~5m37s)
$ gatetrain next-tick --log tests/fixtures/run-partial-red.log --db gatetrain.db --now 2026-11-11T18:15:00+07:00
5 min - a red appeared in the last 5 minutes: look again at the minimum
```

A one-table view of several runs at once:

```text
$ gatetrain status --log tests/fixtures/run-one-red.log --log tests/fixtures/run-partial-red.log --log tests/fixtures/run-stopped.log --now 2026-11-11T18:15:00+07:00
run              host       steps    reds  state    eta    band         next look (min)
run-one-red      builder-1  466/466  1     red      -      -            -
run-partial-red  builder-1  250/465  6     running  20:33  20:04-21:14  5
run-stopped      builder-1  31/465   1     stopped  -      -            -
next look: 5 min (run-partial-red: a red appeared in the last 5 minutes: look again at the minimum)
```

Pre-run checks. Real output of `doctor` on a Windows workstation with a small local config (`reach = "local"`; the removable disk is not mounted, the tool does not exist and one port is listed twice, all on purpose):

```text
$ gatetrain doctor --config local.toml
PASS  L18,L30  this-pc disk: F:/: 417 GB free >= 20
WARN  L18      this-pc disk: E:/external-ssd: removable disk is not mounted  -> fix: attach and mount E:/external-ssd; what it enables is dropped meanwhile
PASS  L18,L19  this-pc capacity: can run now: preflight
PASS  L31      this-pc containers: no exited container with prefix gate-
PASS  L29      this-pc toolchain: git: git version 2.45.1.windows.1
PASS  L29      this-pc toolchain: cargo: cargo 1.98.1 (797e8a9bc 2026-08-05)
FAIL  L29      this-pc toolchain: no-such-tool: does not resolve or prints no version  -> fix: install no-such-tool or fix the PATH or version file the chain uses
PASS  L21      this-pc ports: port 5500 is outside every ephemeral or reserved range
PASS  L21      this-pc ports: port 5501 is outside every ephemeral or reserved range
PASS  L21      this-pc ports: port 5500 is outside every ephemeral or reserved range
FAIL  L22      this-pc ports: duplicate port(s): 5500  -> fix: give every gate its own port
```

`gatetrain stop PATTERN [--follower PATTERN] [--yes]` is a dry run until `--yes`, and works on Linux only. The ssh runner and the Linux checks are covered by tests with canned outputs, not yet by a run against a real host.

Before stacking, `gatetrain lanes` reads only git and tells you which lanes will collide, with each other, with a commit they both carry, and with main itself. Real output from a throwaway repo (`auth` and `billing` branched from an unmerged side branch that edits `server.rs`; `ui` from main edits the same import line as the side branch; main has since moved on and edited the line `ui` also edits in `app.js`):

```text
$ gatetrain lanes --repo . --main main auth billing ui
lanes against main

1. bases and containment
   auth: merge-base c267d76fa, 2 own commits, base for stacking a322f8843
   billing: merge-base c267d76fa, 2 own commits, base for stacking a322f8843
   ui: merge-base c267d76fa, 1 own commits
   both carry 1 commits up to a322f8843 (auth and billing): stack with that tip as lane base
   pass 1: base c267d76fa (on main): ui
   pass 1: stack the carried commits up to a322f8843 (base c267d76fa) on main, once, for auth and billing
   pass 2: base a322f8843 (carried tip, after pass 1): auth, billing

2. collision hotspots
   SAME-LINES  app.js  [ui x main] lines 1-2 -> certain conflict, merge by hand
   SAME-LINES  server.rs  [auth x billing] lines 3 -> certain conflict, merge by hand
   SAME-LINES  server.rs  [carried a322f8843 x ui] lines 1 -> certain conflict, merge by hand
   CODE-BOTH   server.rs: lanes auth, ui, billing -> a person reads both diffs

3. doubled-line risk
   server.rs:3 [auth x billing] -> likely doubled line after stacking: keep one, check it appears once
   server.rs:1 [carried a322f8843 x ui] -> likely doubled line after stacking: keep one, check it appears once

4. resource clashes
   none

5. paired counts (heuristic)
   ui: EXPECTED 13 -> 12 in app.js; count changed here but its check still says 13 in gate.test.mjs:1 -> update it
   ui: EXPECTED 13 -> 12 in gate.mjs; count changed here but its check still says 13 in gate.test.mjs:1 -> update it

6. parallel plan
   group 1: auth
   group 2: billing  (after the groups above; conflicts with them)
   group 3: ui  (after the groups above; conflicts with them)
3 lanes: 3 independent groups; 3 certain conflicts; 0 shared hubs; 0 resource clashes
```

It is advice (exit 0 unless git fails); the same data with `--json`. Heuristics are listed in [`modules/plan.md`](modules/plan.md).

### The step runner: `gatetrain chain`

`chain` runs a steps file in two tiers and reports every red. The full guide and every key is [`docs/chain.md`](docs/chain.md).

<p align="center"><img src="docs/assets/tiers.svg" alt="The fast tier runs in parallel, a red stops the slow tier, every red is reported" width="100%"></p>

```toml
cwd = "."

[[step]]
name = "lint"
tier = "fast"
run = "echo lint ok"

[[step]]
name = "unit"
tier = "fast"
run = "echo 3 passed"
inputs = ["web/**"]

[[step]]
name = "e2e"
tier = "slow"
needs = ["unit"]
timeout_s = 600
run = "echo e2e ok"
```

Real output on a throwaway git repository (the host name is replaced by `builder-1`):

```text
$ gatetrain chain --steps steps.toml --out out --cache cache
branch master at 9e7eba84b7befc39b6bb0492a447707361a30752 on builder-1
CHAIN_MODE preflight
CHAIN_PARALLEL 4
STEP_START lint 2026-11-17T13:06:50.636601+00:00
STEP_START unit 2026-11-17T13:06:50.736785+00:00
STEP_TIME lint 0.1s
STEP_EXIT lint 0
STEP_TIME unit 0.1s
STEP_EXIT unit 0
STEP_START e2e 2026-11-17T13:06:50.792727+00:00
STEP_TIME e2e 0.1s
STEP_EXIT e2e 0
RED_SUMMARY: none
GATES_DONE
chain: green, stamp out\stamp-9e7eba84b7befc39b6bb0492a447707361a30752.json
```

The fast tier runs up to `--par` steps at once. A red there skips the slow tier (`STEP_SKIPPED`) unless `--keep-going`; every red is
printed as `RED_NOW` when it happens and listed in `RED_SUMMARY`; each step's whole output is in `out/<step>.full`. A step that outlives
its `timeout_s` has its whole process tree killed, on Linux and on Windows. The exit code is 0 green, 1 red, 2 a bad steps file. A green
run on a clean tree writes `stamp-<sha>.json`. A step with `inputs` can be skipped by the cache below.

### Scheduling: longest first, and cores

With `--db`, `chain` starts the longest ready step first (the median of its earlier runs; `--order file` keeps file order, and without history the order is the file's). A step may declare `cores = 4`; the run has a budget, `--cores K` (default: the host's cores), a step never starts unless its cores are free, and on Linux it runs under `taskset` on CPUs reserved for it. A step asking for more than the budget is a config error (exit 2).

```text
$ gatetrain chain --steps steps.toml --out out --db ledger.db --cores 12
CHAIN_ORDER longest
CHAIN_CORES 12
```

See [`docs/chain.md`](docs/chain.md#scheduling-longest-first-and-cores).

### The admission guard (sharing a host with something that matters)

A chain on a host that also serves something (a production site, a database) can starve it. The guard sits in front of every NEW step and
HOLDS it, never fails or kills anything, while a disk is near full, a protected service is slow (`max_ms`), answers 5xx or not at all
(`fails` probes in a row), or memory pressure is severe. Everything else (load, CPU and IO pressure, disk use) is only monitored unless you
set a threshold. After `max_hold_s` the run goes on one step at a time. Every knob lives in the `[guard]` table of the hosts file `tidy`
reads, is re-read before every check (an edit applies at the next step: `GUARD_CONFIG changed: <diff>`), and a flag overrides it.

| knob (`[guard]`) | flag | default | holds? |
|---|---|---|---|
| `[[guard.disk]] path, min_free_gb` | `--min-free-disk PATH=GB` | none | yes, below the floor |
| `[[guard.probe]] url, max_ms, fails` | `--probe URL --probe-max-ms N --probe-fails N` | max_ms 2000, fails 3 | yes, slow/5xx/silent N in a row |
| `max_psi_mem_full` | `--max-psi-mem` | unset | when set |
| `max_psi_io_full`, `max_psi_cpu_some`, `max_load` | `--max-psi-io`, `--max-psi-cpu`, `--max-load` | unset | when set; else monitor only |
| `every_s`, `max_hold_s`, `monitor_every_s`, `probe_every_s` | `--guard-every`, `--max-hold`, `--monitor-every`, `--probe-every` | 5, 1800, 300, 30 | - |
| `[guard.caps]` scope, cpu_quota, memory_max, memory_high, nice, ionice_idle, container_cpus, container_memory | `gatetrain guard env` prints them | all off | no: a launcher applies them |

```text
$ gatetrain chain --steps steps.toml --out out --par 12 --guard-config hosts.toml
GUARD_ON config=hosts.toml hold: disk=[/>=10GB] probe=[https://service.example/<=2000ms*3] psi_mem_full>20 ...
GUARD_MONITOR at=... disk=[/=48.2GB(98%used)] psi mem_full10=0 io_full10=0.4 cpu_some10=31 load1=52 probe=[https://service.example/=180ms/200]
GUARD_HOLD probe https://service.example/ bad 3x in a row (last 2730ms/200, max 2000ms)
GUARD_RELEASE held=95.0s
```

`gatetrain guard wait|monitor|status|env` gives the same guard to a shell loop. See [`docs/admission.md`](docs/admission.md).

### Incremental re-run (`--since`)

`gatetrain chain --since <sha>` re-runs only the steps a fix can have changed: a step runs when it was not green in the previous run, its declared `inputs` or definition differ, it declares no `inputs`, a lockfile or toolchain pin changed, or a step it needs runs. Every other step carries the previous green result, labelled `STEP_REUSED <step> <run-id> <sha>`, `reused-from` in the ledger and `freshness: "reused"` in the stamp (never silently green). `--full` runs everything. See [`docs/since.md`](docs/since.md).

### The step cache (pre-flight only)

`gatetrain chain --cache <dir>` skips a step whose inputs have not changed since it last passed. A step opts in with `inputs = ["apps/web/**", "package-lock.json"]` (git pathspecs, relative to the plan's `cwd`) and may add `cache_salt = "..."` to invalidate its entries. A step without `inputs` always runs.

The key is a sha-256 over the step's command, `cwd`, salt and `git ls-files -s -- <inputs>`. A dirty or untracked input means the step runs and writes no entry (its `.full` says why). A hit prints `STEP_START`, `STEP_CACHED <step>`, `STEP_TIME <step> 0.0s`, `STEP_EXIT <step> 0` and runs nothing; `needs` treat it as green. Only a green run writes an entry. `--no-cache-for a,b` forces steps to run, and the stamp lists the cached steps in `"cached"`. The cache folder is per host and your choice; nothing is shared implicitly. A proof run must not pass `--cache` (`batch` accepts a cached step in a proof only under its evidence rule, below). The key is taken relative to the repository top, so a pre-check and a later run in two worktrees of one commit share an entry.

### Diagnose groups reds by cause

One broken file can turn hundreds of steps red. `diagnose` keeps each step's class, evidence and remedy, and first prints a `causes:` section: red steps that share a message are one cause, with the most specific evidence line. A baseline file that did not parse once made about 440 steps of an adopter's chain red; it was one cause.

<p align="center"><img src="docs/assets/causes.svg" alt="About 440 red steps collapse into one cause" width="100%"></p>

Real output on a small log of five red steps (four share a message):

```text
$ gatetrain diagnose causes-demo.log
causes:
  4 steps: error: baseline.json: expected value at line 1 column 1 (db-gate-1, db-gate-2, db-gate-3, +1 more)
5 red steps from 2 causes (1 cause explains 4)
db-gate-1: real (rc=1, 1 block(s))
  [real] error: baseline.json: expected value at line 1 column 1
...
```

A run with a single red prints no `causes:` section.

### Shards, the ledger and `diagnose --out`

`shards = 4` (with `{shard}` and `{shards}`, 1-based; `shards = 1` is an ordinary run) splits one long step into parallel shards and reports it as one step; `shard_check` and `shard_env` complete it. `chain --db gatetrain.db [--run-id ID --mode --host]` writes the run into the ledger itself, and `diagnose` reads a red step's output from the `.full` files the log's `CHAIN_OUT` line names (or `--out DIR`). **A v3 ledger needs `gatetrain ledger migrate` once.** The details, with real output, are in [`docs/chain.md`](docs/chain.md).

### Governance rules for a batch

Rules in the batch engine keep a red from costing a whole round (design: [ADR 002](docs/design/adr-002-lane-stamp-and-cause-gated-rerun.md) and [engine v2](docs/design/engine-v2.md)). Each is off or neutral until configured, so an existing config behaves as before.

- **Lane stamp.** `[lanes] require_stamp = true` and `stamp_dir`: stacking is refused (`stack.lane-stamp`) unless every lane tip has the `stamp-<sha>.json` that `chain` writes after a green run on a clean tree. The refusal names each lane without one.
- **Cause-gated retry.** A red batch is retried only when its tip moved (a new commit addresses the causes), or when a person recorded the red as a `flake` or `infra` with a reason; otherwise `retry.causes-open` refuses. A blind rerun is a lottery ticket that hides the red.
- **Full-run budget.** `[chain] max_full_runs_per_batch` caps full proofs per batch (`budget.full-runs`); absent means unlimited. A run that was stopped is not charged.

The command-line verbs for the retry and the cause note are not wired yet; the rules are in the engine and tested.

### Evidence, the launched pre-flight and pipelining (`gatetrain.toml`)

One evidence rule decides whether a proof may accept a step result it did not run: the result must be for the same commit, carry the key
the proof host computes, come from a stamped run of the same steps file, and from a host whose role is accepted. The log shows it as a
keyed `STEP_CACHED`, and the engine checks it against its own stamps. A cache key must show shadow would-hits with no defect before it counts.

| key | meaning |
|---|---|
| `[merge] allow_cached_steps` | `verified` (default) or `never`: `never` refuses every proof that holds a cached step |
| `[proof] accept_roles` | host roles whose portable results may count on another host (default `["proof"]`) |
| `[proof.host_roles]` | host name to role, so a result's host is judged by its role |
| `[proof] max_age_hours` | a result older than this is refused; unset means no limit |
| `[proof] shadow_min` | would-hits without a defect a key must show first (default 3) |
| `[proof] host`, `host_class` | the proof host's name and class, used when evidence is selected at launch |
| `[chain] steps_file` | the chain's steps file; its sha-256 is the digest a source stamp must equal |
| `[evidence] stamp_dirs` | folders of `stamp-*.json` the engine reads step results from |
| `[preflight] chain_command` | launches the pre-flight as a run under the holder on a light host (state `preflighting`); needs `stamp_dir` |
| `[preflight] steps_file`, `stamp_dir` | the pre-flight's steps file, and where its stamp is written |
| `[pipeline] max_ahead` | unmerged batches a new batch may be stacked on (default 1) |
| `[pipeline] prove_ahead` | prove before the base is proven (default false) |

The older `[preflight] command` and the engine's own `<sha>.stamp` still work. A light run is refused on a host whose proof lock is held. `gatetrain batch new --base <batch>` stacks a batch on another; the guard `pipeline.base-not-merged` refuses to merge it before its base is merged. Details and the deviations from the design are in [engine v2](docs/design/engine-v2.md) (section 14).

### Precheck (`gatetrain batch precheck`)

`gatetrain batch precheck --config gatetrain.toml --base main <lane>...` runs every cheap pre-stacking check in parallel and prints all findings at once: pairwise lane conflicts and each lane against the base (`git merge-tree`), per-lane commands in a temporary checkout, host readiness (local base equals the remote base, no untracked file where a lane adds one, host commands) and operator-declared known reds. Read-only; exit 0 green, 1 red, 2 config error. Config block and output in [`docs/precheck.md`](docs/precheck.md).

### Close (`gatetrain.toml [close]`)

With `[close] tidy = true` the T9 step tidies only what the batch itself recorded, and only below `[close] roots`. A refusal is a decision
row and the batch stays `live`; `gatetrain batch close --with-residue` closes it by hand and writes the same rows (with `tidy = false`
it tidies nothing at all).

| key | meaning |
|---|---|
| `[close] tidy` | tidy the owned set at close (default false) |
| `[close] roots` | required with `tidy = true`. A folder owns what sits strictly below it (never itself, never a file-system root, never a folder that holds the main checkout). `prefix:<folder>/<name>` owns the entries of `<folder>` whose name starts with `<name>`: lane worktrees beside the main checkout, without owning the folder that holds it. The name prefix may not be empty and may not match the main checkout's own name |
| `[close] own_workdir` | the batch's chain checkout is part of the owned set (default false) |
| `[close] protected_container_prefixes` | container names never removed, besides the built-in `mr-ref-` |

A recorded target or temp folder is never a registered worktree, never inside the main checkout, never one of `[chain] target_dirs`
(nor holds or sits inside one), and inside a lane worktree only when it holds no tracked or uncommitted file (an ignored `target/`).
The tidy config's `keep_paths` (absolute paths only), `keep_lanes` and `keep_branches` are honoured for every item, and for anything
inside a kept worktree. A recorded folder with a `.git` at its top (a repository of its own) is never moved.

Known limit: a git repository further down inside a recorded target or temp folder (for example `<target>/vendor/clone`, or a bare
repository) is not looked for; it goes to the recycle bin with the folder. A clone inside a lane worktree that git does not ignore is
still caught, because `git status` shows it.

```toml
# main checkout /srv/repos/main, lane worktrees /srv/repos/main-wt-<lane>, build output /srv/build
[close]
tidy = true
roots = ["prefix:/srv/repos/main-wt-", "/srv/build"]
own_workdir = false
```

### Tests

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
gatetrain privacy-check             # no deny-listed word in any file (hashed list `.privacy-denylist`; `--hash W` prints a line to add)
```

Real runs (2026-11-19), from `cargo test --workspace`, summed over the `test result` lines of its 42 test binaries: Windows 803 tests, 0 failed; Linux (WSL 2) 811 tests, 0 failed (the Linux-only watchdog and process-group tests are the difference). Clippy with `-D warnings` is clean. The privacy check has 8 of the core tests. CI repeats all of it on Linux, macOS and Windows. The tests that once compared against the Python version now read what it printed: `tests/golden/` and `tests/corpus/`.

Works alongside single-branch development skill sets (brainstorming, plans, test-driven development, code review, such as
[Superpowers](https://github.com/obra/superpowers)): those make one lane good; gatetrain runs many lanes on many machines and proves the batch.

## How it works

<p align="center"><img src="docs/assets/flow.svg" alt="The flow: plan, lanes, review, stack, pre-flight, chain, merge on proof, tidy; the tick watches every host; the ledger records every run" width="100%"></p>

Work is cut into **lanes**. A lane is one branch, one worktree, one owner and a list of owned files. Lanes whose files do not overlap run **in parallel** on whatever machine has a free slot.

Finished lanes are **stacked** into a **batch**. The batch gets a cheap **pre-flight**: `gatetrain chain` runs the fast checks in parallel, reports every red at once and stops short of the slow tier when one is red. Then one **chain** (the full verification run) proves it on the builder. Only a chain that is green on exactly the tested commit **merges**.

<p align="center"><img src="docs/assets/pipeline.svg" alt="Lane stamp, stack, pre-flight on a light host, proof on a proof host, merge; the next batch pre-flights while one proves" width="100%"></p>

A cheap recurring **tick** watches every machine, chain, lane and disk. It acts only where a written rule covers it, and it reports in a few lines. Everything is a row in the **ledger**. Every failure that happened twice becomes a **lesson**: a rule plus a test that proves it.

The binary is the part that measures and guards:

| step of the flow | commands that do it |
|---|---|
| plan and stack | `lanes`, `generated`, `batch` |
| pre-flight and chain | `chain`, `doctor`, `hold`, `memory`, `running`, `stop` |
| read the run | `ingest`, `report`, `trace`, `eta`, `next-tick`, `status`, `diagnose`, `flaky` |
| tick | `tick` (and the read-only `status`, `next-tick`, `watch`) |
| tidy | `check`, `tidy` |
| the record | `ledger`, `log` |

The agents' side of each step is a skill, see [the basic workflow](#the-basic-workflow).

### What a tick looks like (example)

> **Before you enable it (2026-11-18).** The items of both rounds of the enable-readiness review are closed in this release. `[tick] enabled`
> stays off by default: turning it on is your decision, for your deploy targets. What each guarantee covers, and what it does not:
>
> | guarantee | Linux | Windows |
> |---|---|---|
> | a plugin that does not survive its parent dies with gatetrain, its children too | its leader is a watchdog (`gt-watchdog`, a fork of gatetrain made between fork and exec, no shell) that `PR_SET_PDEATHSIG` signals when the spawning thread ends; it kills its process group with SIGKILL. A signal the plugin sends its own group (`kill -HUP 0`, any signal but KILL, STOP and the fault signals SEGV, BUS, FPE, ILL, the real-time ones included) does not kill it, an INT or TERM sent to it from outside the group is forwarded to the group (one sent to the whole group from outside reaches the plugin twice), and it exits with the plugin's code (128 + the signal for a plugin a signal ended). The plugin starts with every signal at its default disposition, so `trap ... INT` and `timeout -s INT` work. Not covered: a process that left the group (`setsid`, a process group of its own), one running as another user (a setuid program such as `sudo`: the watchdog may not signal it), and a watchdog that is itself killed with SIGKILL before gatetrain dies | a job object that kills its processes when gatetrain's handle closes, set while the plugin runs; a job that cannot be made, set to kill on close or joined (`AssignProcessToJobObject`) fails the step, and the plugin, still suspended, is ended before it runs. Not covered: a process started outside the job (through a service, the task scheduler or WMI) |
> | a deploy is recorded before it runs | an intent marker before the spawn; the pid and its start token right after the spawn (the command has started; a crash in between leaves a marker without a pid, which needs a person: `deploy.record-unverifiable`, exit 1) | an intent marker before the spawn; the pid and its start token while the process is still suspended, before it runs |
> | a recorded deploy is told from a dead one | the leader's pid under its start token (`/proc/<pid>/stat` starttime); a pid reused by a later process is not it; members of its process group count unless the target says `survives_parent` | the leader's pid under its creation time, alive by its wait state (an exit code of 259 is not "alive"); only the leader is judged |
> | one deploy per target at a time, across the batches of one ledger | the per-target record and `deploy.another-batch-deploying`; a batch merges only after the batch merged before it settled its deploy, and deploys only once no other batch is `deploying` (health checks running, or held while they ran) on the same target. Within one ledger and its state folder only: two configurations with ledgers of their own that deploy the same target are not coordinated (give them one ledger) | the same |
> | an older sha is never deployed over a newer one | `deploy.superseded`, from the ledger's per-target checkpoints, for a fresh and a resumed attempt; a step that succeeded marks its record `deployed <sha>` before its checkpoint row, and the next advance of any batch writes a checkpoint a crash prevented from that record | the same |
>
> Neither platform sees a deploy that runs on another machine (an ssh or API deploy that outlives its local command), and a record
> without a pid or start token, or one that cannot be read, needs a person at once (`deploy.record-unverifiable`, the tick exits 1), for
> its own batch and for every other one. On macOS and BSD nothing ties a plugin to its parent and no start token is
> read, so every crash mid-deploy needs a person. Until you enable the tick, `batch advance` by hand is the supported path.

**Before turning it on:** run one batch end to end as a shadow. Run `gatetrain tick` by hand at each step, with deploy targets pointed at a throwaway target or a no-op command. Compare each transition and refusal with what you would have done by hand. Turn it on only when they match.

`gatetrain tick` is off until `gatetrain.toml` says `[tick] enabled = true`; without it the tick exits 2 and writes nothing. Turn it on
only when every deploy target has `timeout_min` and a deploy command that is safe to run twice (a tick that dies mid-deploy may leave a
target for a person or a probe to settle, and a target the tick deploys again must not break by being deployed twice).
A target's `tier` is `staging`, `production` (never deployed by the engine) or a tier listed in `[deploy] auto_tiers`, spelled
exactly; any other spelling (`Production`, `prod`) is refused at load. With `[tick] enabled` every target names its `tier` (the
default `staging` is not assumed for an unattended deploy), and `[deploy] auto_tiers` refuses `production` or `prod` in any case. With `[tick] enabled`, a `[postmerge] command` needs `[postmerge] idempotent = true` too: a crash during it means it runs again.
`gatetrain.toml` is refused at load when an automatic deploy target (any tier but `production`) has neither `idempotent = true` nor a
`probe = [...]` that exits 0 when the target already serves `{sha}`, and, with `[tick] enabled`, when it has no `timeout_min` (a
finite number of minutes, at most 1440). Each target that deployed is a `deploy.checkpoint` row of the decision log, so a later
attempt for the same sha never deploys it again (the step's last act marks its record `deployed <sha>` before that row, so a
crash in between is turned into the row by the next advance, `from_record`); a target a crash left in doubt is asked its probe, deployed again only when it is
idempotent, and otherwise waits for a person (`batch advance --retry`).

`gatetrain tick` is one bounded pass. It takes the ledger lock (`<db>.tick.lock`; a second tick prints
`tick: another tick holds the lock` and exits 0), runs `doctor` on every enabled host of `--hosts`, ingests the finished chain logs
(and their `.samples.jsonl`) the batches point at, then calls `batch advance` on every open batch until it waits or is refused, runs
`tidy --auto` per host (the unattended classes only), prints at most one advice line and, when one cause explains at least
`[chain] storm_reds` (default 20) reds of a running log, a storm line that names the stop command. On the test fixture of two
batches and three hosts:

```text
b1: proving -> proven -> merged -> deploying -> live -> closed
b2: proving, waits: run b2-p1 is still proving
hosts: alpha ok, tidy 2.0 GB reclaimed; beta 1 FAIL (ports) 1 WARN (disks), tidy nothing to tidy; gamma no runner (reach 'none'), tidy skipped; ingested 1 run
advice: none
```

A batch blocked by a rule that needs a person reads `b3: proving -> red, BLOCKED floor.zero-red: red step a (rc 1); a person commits a
fix and restacks`, and the tick exits 1 (a busy host or a base batch still on its way is a wait, exit 0; a config error is exit 2).

It never opens a batch, chooses lanes, applies advice, runs a probe, edits a config file or leaves anything queued to fire later. A
batch merges only because `advance` found its proof accepted by every guard; the merge, postmerge and deploy commands are the ones
`gatetrain.toml` already names. Nothing is armed: the schedule is yours. Every 5 minutes from cron:

```text
*/5 * * * * cd /srv/control && gatetrain tick --db gatetrain.db --config gatetrain.toml --hosts hosts.toml --host builder-1 >> tick.log 2>&1
```

`--host` names the host whose lock and admission the state machine uses (as `batch --hosts --host`; default `[proof] host`; with
neither the tick exits 2), and `--lock` overrides its host lock file as for `batch`. `--json` prints the same report as one JSON object.

The ledger lock is shared with people: every `batch` command that writes (`new`, `advance`, `hold`, `release`, `restack`, `retry`,
`note-cause`, `close`, `clear-record`, `abandon`) takes it too, and while it is held refuses with `a tick is running (pid, started)` (or names the
`batch` command that holds it) and **exit 73** (75 stays the busy host lock of `hold`), or waits with `--wait <secs>`. The lock file is
`<canonical db path>.tick.lock`; the holder writes `<lock>.info` (pid, start time, who) whole, through a rename, and removes it when it
lets go. A sidecar whose pid is dead is ignored. A tick that finds the lock held longer than `[tick] stuck_minutes` (default 60), by the
sidecar's heartbeat (`beat_ms`, refreshed every 30 s while the holder runs, so a long healthy deploy is not stuck) or, with none, by
the lock file's age, says so and exits 1. The heartbeat also names the step the holder runs (`<batch> <transition> <step>`) and
that step's deadline: a holder that beats but runs a step more than a minute past its deadline, or that has held the lock longer than
`[tick] max_hold_minutes` (default 720) however recently it beat, makes the tick exit 1 too. Every plugin runs with a time limit, in a
process group (a job object on Windows) of its own so a timeout ends what it started: a deploy target's `timeout_min` (default 60),
`[preflight] timeout_min` (60), `[postmerge] timeout_min` (30), `[timeouts] plugin_min` (30) for the stack command, hub rebuilds,
regen, health checks, deploy probes, cache verification and the legacy stamp, and `[timeouts] git_min` (30) for every git call the
engine makes (git runs hooks, which can hang; a key of its own, so a short health-check limit never cuts a slow hook short). A command past its limit fails the attempt (`the local process tree
was signalled; a remote or detached deploy may still run`); a health check past it is a wait. A plugin dies with gatetrain, with the
processes it started in its process group (Linux: a watchdog leader that `PR_SET_PDEATHSIG` signals and that kills its group, and
that survives the signals its plugin sends the group;
Windows: a job object that kills on close while the plugin runs; see the table above for what is not covered) unless its deploy target
says `survives_parent = true` (it starts a long-lived service). A deploy step records its process per target, whichever batch runs it
(`<state>/running/<target>.json`: batch, sha, pid and start time) while it runs: if gatetrain dies and the deploy lives on, the next
advance of that batch waits (`... is still running as pid N`) and every other batch is refused `deploy.another-batch-deploying`
(clears by itself) instead of merging or deploying beside it. A batch is not merged either while another batch is `merged` and its
deploy is not settled, and of two merged batches the older merge deploys first. A batch whose health checks have not passed yet
(`deploying`) holds the next batch's deploy on the same target, so a health check never runs against a newer sha. A deploy whose sha is behind what a newer batch
already deployed to a target is refused `deploy.superseded` (a person decides), fresh or resumed, and never runs. A record is judged
by its leader: the recorded pid under its recorded start token (a later process that reuses the pid is not it), and, for a step that
does not survive its parent, any member of its process group (Unix). A `survives_parent` deploy is judged by its leader only: the
service it started is meant to live. A record without a pid (gatetrain died between the intent marker and the spawn) or without a
start token (it could not be read), or a record file that cannot be read, cannot be told from a live deploy and never clears by itself:
every batch is refused `deploy.record-unverifiable` (a person decides, the tick exits 1). **Clearing a record by hand:** the refusal names the
step, the batch and the process group; a person checks that it is gone or ends it (`kill -KILL -- -<pgid>` on Unix,
`taskkill /T /F /PID <pid>` on Windows; for a gentle stop on Linux, `kill -TERM <pid>` or `kill -INT <pid>` to the recorded pid
alone, the watchdog, which passes it on to the group once; never an INT or TERM to the whole group, `kill -TERM -- -<pgid>`, which
reaches the plugin twice, and tools such as terraform or docker compose read a second interrupt as a force-quit), then runs `gatetrain batch advance <batch> --retry --reason <why>`, which removes that batch's
records with an override row naming them (`retry.person`, `cleared_records`); the next advance probes the deploy as after any crash.
The retry checks first: while a recorded process (or, for a step that does not survive its parent, a member of its process group)
still runs, it is refused `deploy.record-live`, names the pid and the command that ends it, and clears nothing. A record without a pid
or a start token is cleared only with `--retry --clear-unverifiable-record`, which says that a second deploy may start beside one
nobody can see if it still runs. A held, abandoned or closed batch is never retried, so the record it left is cleared with
`gatetrain batch clear-record <batch> --reason <why>` (the same check and flag; an override row `record.clear-person`; no batch
moves), and the wait names that command for such a batch.
Before it advances anything the tick verifies the decision log; a
log that does not verify stops every automatic transition (`floor.log-append-only`, exit 1). One log that does not parse is named
`not ingested` and one batch that cannot be advanced is `FAILED` (exit 1); the other batches and the tidy still run.

The engine, not the tick, decides whether a failed transition is tried again, and it decides the same for a tick and a person: once
the failed attempts of a transition exceed its `[retry] budget` (`budget = { T4 = 1 }`; every transition defaults to 0, T7 and T8a
included) the batch is refused with `batch.failed-needs-person` (a tick shows it `BLOCKED`, exit 1; a plain `batch advance` exits 3)
until a person runs `batch advance <id> --retry --reason <why>`, which records an override row and lets one more attempt through. A
hold and a release do not clear it. Crashes are not failures, but `[retry] max_interrupts` (default 3) crashes of one transition in a
row (`batch.interrupt-cap`), or as many proof runs in a row that stop without `GATES_DONE` (`batch.stopped-cap`), need the same
override. A deploy target that is removed from `gatetrain.toml` while a batch deploys it is refused `deploy.target-unknown`. So a failing deploy, merge or launch runs once, not once per tick. A wait has an age, read
from the ledger row that put the batch in its state: past `[tick] max_run_minutes` (default 360) for a proving or pre-flight run, or
`[tick] max_wait_minutes` (default 120) for anything else (a host that keeps refusing), the batch is
`BLOCKED tick.wait-too-long` with its age (exit 1). A health check that never passes has one timer, the engine's: the target's
`health_timeout_min`, else `[tick] max_wait_minutes`, from the row that put the batch in `deploying` (`BLOCKED deploy.health-timeout`). A host with no close environment is `BLOCKED close.no-environment` with the
reason. A held batch reads `held (<reason>)` and is exit 0: a person already decided.

## The basic workflow

1. **using-gatetrain** - Activates when a session runs more than one lane, more than one machine, or a long verification run. Introduces the rest.
2. **plan-lanes** - Activates before work is split. Maps the code first, cuts lanes with owned files, finds hidden coupling, marks risky lanes, schedules the longest first across free machines.
3. **review-lane** - Activates when a lane is handed to a worker and when a risky lane is finished. A brief with red-first proof; an independent reviewer who gets the diff, not your conclusion.
4. **preflight-and-chain** - Activates when lanes are finished. Stacks by base, repairs known artefacts only, pre-flights on a free machine with `gatetrain chain`, runs the full chain on the builder, stops safely.
5. **tick** - Activates on a timer. Chains, merges, queues, reviews due, branches, disk; acts only on written rules; reports in a few lines.
6. **tidy** - Activates after a merge. Archive tags first, links unlinked first, exact names only, never the main checkout.

**Mandatory, not suggestions:** claims carry counts, tests fail before they pass, nothing merges unless the tested commit is the merged one.

## Tidy and check

Disks fill with leftovers: build folders of merged lanes, a shared chain target that outgrew its budget, exited throwaway containers,
unused test images, a recycle bin nobody empties. The tool finds and cleans them itself.

```
gatetrain check [--config hosts.toml] [--host NAME] [--json]     # read-only; exit 1 when a threshold is crossed
gatetrain tidy  [--host NAME] [--class targets,worktrees,containers,images,cache,trash]   # dry run
gatetrain tidy  --apply [--class ...]                             # execute, class by class
gatetrain tidy  --auto                                            # for a scheduler: check, then the unattended classes only
```

`check` prints one table per host (disk free against its minimum, build targets with size, idle time, lane, merged, CACHEDIR.TAG,
worktrees with branch, merged, dirty and links inside, exited containers, images, build cache, recycle bin, browser profiles in the
wrong place) and a "would tidy" plan with bytes per item. Exit code 1 means a threshold is crossed: a disk below its minimum, a target over
its budget, a profile inside an evidence folder.

### What tidy may remove, and why

Tidy removes an item only when one of these rules names it. The rule is written to the action log with the removal. An item that matches no rule is never removed and is reported as `kept: no rule`.

| class | rule (as logged) | what must be true |
|---|---|---|
| worktrees | `merged-clean-worktree` | The branch is not main, and its content is on main: an ancestor, or a merge into main changes nothing (`git merge-tree --write-tree`, git 2.38+). No uncommitted work (ignored files do not count). Not locked, not a link, not on a keep list, a plain branch name, and no file changed in the last `worktree_min_idle_days` when that is set. |
| worktrees | `merged-detached-checkout` | A worktree with no branch (a chain checkout) whose commit is on main (same proof as above). Clean, not locked, not a link, not on a keep list, no file changed in the last `worktree_min_idle_days`, and **nothing running holds it** (Linux: no process of the user running tidy has its working directory, executable or an open file inside it, no running container mounts it, a parent or a child of it, an unreadable process of that user counts as held; processes of other users cannot be read and are covered only by the idle rule. Known limitation: own processes with an unreadable working directory are skipped only when their name is exactly `systemd`, `(sd-pam)`, `ssh-agent`, `gpg-agent` or `dbus-daemon`; docker installed but unreachable counts as unknown. Windows: always kept, there is no handle check), not named by the host lock, and no rebase, merge, cherry-pick or bisect in progress. Proved again at the moment of action, on the commit the plan named. Removed by the link-safe removal, then `git worktree remove` unregisters exactly that checkout. |
| worktrees | `aged-detached-checkout` | Only when `chain_checkout_max_age_days` is above 0: the same checks for a detached checkout whose commit is NOT on main, with nothing inside changed for that many days. Its commit is archived under the tag `archive/detached-<12 hex>` before anything is removed. |
| targets | `lane-merged-target` | A folder under `target_roots`, named after a lane whose branch content is on main. Idle for `min_idle_min`, no file inside changed in that time, not named by a running `hold`, its worktree not dirty, not a link, not on a keep list. |
| targets | `orphan-target` | The same, for a lane with no branch, and only when `orphan_targets = "clean"`. |
| targets | `over-budget-target` | A folder named in `targets` whose measured size is over its `budget_gb`. Attended only: `--auto` never takes it. |
| containers | `exited-container` | The name starts with `container_prefix`, and the container exited and is not running. Removed by exact name. |
| images | `unused-image` | The name matches `image_patterns`, and no container uses it. Removed by exact name. |
| cache | `old-build-cache` | `cache_days` is above 0. Prunes build cache older than that. |
| trash | `old-trash-entry` | A direct child of `trash_dir`, older than `trash_days`. Age counts from when tidy first saw it, or from the stamp in its name, whichever is later. |

Every `--apply` and `--auto` action appends one line to the tidy log (`log`, default `tidy-log.jsonl`): the item, the class, the bytes before and after, the time, the `rule` and the `why` (the facts for this item, such as `branch line/x is on main`). A line with status `intent` is written before the action, so a crash leaves a trace.

### What tidy reports as freed, links, and the `keep_lanes` warning

- **Freed is measured, never planned.** The build-cache prune reports what `docker builder prune` itself printed (`Total:` or `Total reclaimed space:`); only when the command printed neither is it the before and after of `docker system df`, and when that cannot be read the freed size is `unknown` and counts as nothing. A prune that ran is never reported as `0 B` because `df` did not move, and the planned size is an upper bound, never a result.
- **A worktree removal never follows a link out of the worktree.** Before anything is removed the worktree's links are listed. A link whose target is inside the worktree (an npm workspace link, a relative symlink) goes with it. A link whose target is outside it (another checkout's `node_modules`, say) is unlinked first, as a link, by `unlink` on Linux and macOS or `rmdir` (directory junction) / `del` (file link) on Windows, and is never walked or deleted through. The removal is then a plain recursive remove of what is left, and afterwards every link target is checked to still exist: a missing one stops the run as a guard violation. A listing that cannot be trusted refuses the item. On Windows a junction is read from the reparse-point attribute and removed with `rmdir` on the junction itself, which removes only the junction.
- **A `keep_lanes` entry that matches nothing** is a fact about the config, not about the host. `check` always shows it. `tidy` (with `--apply` or `--auto`) shows it the first time, remembers the set of such entries in `<log>.notified`, and does not show it again, nor count it as a crossed threshold, until the set changes. A dry run reads that file and never writes it. Disk and budget thresholds are never hidden.

### The naming report

Tidy never renames anything, but it can flag folders that break the naming convention. Configure roots to scan and folder names to exempt:

```toml
[tidy.naming]
roots  = ["/srv/repos"]       # every direct child folder is checked (local hosts only)
exempt = ["legacy-checkout"]  # folder names (case-insensitive) that are never flagged
```

A dry run and `--apply` end with a `naming report` block listing each folder that breaks a rule: (a) a git worktree not named
`<repo>-wt-<lane>`, `<repo>` being the folder name of its main clone; (b) a folder starting with a bare `wt-`, `kk-`, `tmp-` or `tmp_` (git or not);
(c) a main clone whose folder name differs from the last part of its remote url without `.git` (the `origin` remote, else the first one).
It is a report only: the exit code is unchanged and nothing is renamed or removed.

### Protected paths

`protect` is a list of paths or globs. The default is empty.

```toml
[tidy]
protect = ["/srv/captures", "/srv/repo/docs/reference/*"]
```

In a dry run, `--apply` and `--auto`, no class removes an item that is inside a protected path, is a protected path, or contains one. A link that leads into a protected path counts too, and is never followed for deletion. The item is kept and printed as `kept: protected`. The check runs twice: when the plan is made, and again at the moment of each action.

It ends in bounded time and is never silent (L76): each worktree, target and recycle-bin entry is reported on stderr as soon as it is
judged (`tidy: worktree 3/54 <path>: not merged`; ` [12s]` when an item was slow; `GATETRAIN_PROGRESS=0` turns it off). The cheap checks
decide first (keep lists, merge proof, `git status`): only a worktree that would be removed has its links listed, its size measured
and its idle time walked, and only a recycle-bin entry old enough to go is sized (a kept worktree shows `-` for links). All probes of
one item share `item_budget_s`; an item that runs out is `skipped`, its size unknown, and it is never planned.

Sizes are best effort (L51). A size probe that times out or fails gives an unknown size, printed as `?`, never a fake 0: a
recycle-bin entry is still removed by age; a target with a budget and an unknown size is reported as `size unknown` and is never
cleaned on budget grounds; totals read "X + N item(s) of unknown size"; when `cargo clean` cannot be measured by size, the tool compares the
disk's free space before and after, and says `freed: unknown` if even that is unavailable. On a slow disk set `measure = "age-only"`
in its `[[hosts.disks]]` entry: paths under it are never sized, only aged and checked with `df`.

```toml
[[hosts.disks]]
path = "/srv/trash-disk"
measure = "age-only"                    # du | age-only (default du)
```

```toml
[tidy]                                  # defaults for every host; [hosts.tidy] overrides per host
main_checkout = "/srv/repo/main"        # needed for lane / worktree logic
root_checkout = "/srv/repo/root"        # pinned, never touched
keep_paths    = ["/srv/repo/chain-wt"]  # worktrees or folders in use
protect       = ["/srv/captures"]       # never removed, never contained in a removal, never reached through a link; paths or globs, default none
keep_lanes    = ["lane-x"]              # lane names are the worktree FOLDER NAME minus worktree_prefix; an entry that matches nothing is reported once per config change (see below)
worktree_prefix = "wt-"                 # a prefix of the folder name (wt-lane-x -> lane-x), never a path: a separator is a config error
target_roots  = ["/srv/build/targets"]  # each child folder is one lane's target, named after the lane
targets       = [{ path = "/srv/build/chain", budget_gb = 300 }]   # a shared target: reported, cleaned only by hand
min_idle_min  = 60                      # a folder used more recently is kept (the newest file inside counts, not only the folder's own time)
worktree_min_idle_days = 2              # a worktree with a file changed in the last N days is kept, even when merged and clean (0 = off)
chain_checkout_max_age_days = 0         # a detached checkout NOT on main goes after this many idle days, tagged first (0 = only merged ones go)
main_volatile_paths = [".obsidian/"]    # tools rewrite these inside main while tidy runs; they do not count as a change of main (tracked content and untracked-but-not-ignored files elsewhere do)
link_list_timeout_s = 300               # the link listing walks a whole worktree and gets this long; a timeout refuses that ONE item, it does not stop the run
item_budget_s = 600                     # every probe of ONE item (worktree, target, recycle-bin entry) shares this; an item that runs out is skipped and reported (0 = none)
idle_walk_depth = 12                    # how deep "the newest file inside" is looked for (bounded by size_timeout_s; a timeout means not idle)
# NOTE: `check` writes one small file: .gatetrain-seen.json inside trash_dir (when tidy first saw each entry); nothing else is written
trash_dir     = "/srv/trash"
trash_days    = 7
container_prefix = "gate-"
image_patterns   = ["gate-img:*"]
cache_days    = 0                       # > 0 opts in to pruning docker build cache older than N days
evidence_dirs = ["/srv/evidence"]
unattended    = ["targets", "containers", "trash"]    # the default; add images / cache / worktrees to opt in
size_timeout_s = 30                     # a size probe (du) slower than this is "unknown" (shown as ?), never a crash
remove_timeout_s = 1800                 # a removal, move or cargo clean slower than this is "stopped", never counted as done
log           = "tidy-log.jsonl"
# Windows: scratch_dir for generated scripts; link_canary / link_canary_count for a known folder with a known link count
```

**Ignored files are not uncommitted work.** A worktree whose only changes are files git ignores (build output, `node_modules`) counts as clean, by design: they can be rebuilt, and the folder is removed with them. A file git does not ignore, changed or new, keeps the worktree.

**Memory in `hosts.toml`.** Each host sets `memory_gb` and `memory_reserve_gb`, and `step_default_gb` (GB, in the same `[[hosts]]` table) for a step with no recorded peak; `hold` and `batch` refuse a step with no history without it. `memory_check = false` in that table is the only way to switch the memory check off. An unknown key in a host table is an error everywhere (`hold`, `memory admit`, `doctor`).

Safety rules (lessons L43-L51, L60-L65):

- Dry run by default. `--apply` runs the plan class by class, appends one JSON line per action (before and after bytes, free space) to the
  log, and stops at the first guard violation.
- Never `docker system prune`, never a glob, never a recursive force-remove. Containers and images are removed by exact name; the wrapper refuses a bulk command.
- Never the main or root checkout, anything on the keep lists, a running container, a worktree with uncommitted work, or a lane whose
  branch content is not on main (an ancestor, or `git merge-tree --write-tree` yields main's own tree; git 2.38+, otherwise not merged), a locked worktree, a link, or a branch whose name is not plain.
- git, docker and cargo run as argument lists (no shell) on a local host; ssh gets strict POSIX quoting; a Windows host refuses `" % ^ ! & | < >` in anything interpolated. Every removal passes one `safe_path` (absolute, no `.`/`..`, no control character); a recycle-bin entry is exactly one component below a bin that is not a root and does not hold or sit inside a kept path.
- The branch is deleted only after its sha is archived under a verified tag (`update-ref -d` with that sha); a move or removal is verified, a timeout is `stopped`, an unknown existence is a violation, and an `intent` line is logged before every action.
- `cargo clean` is never run quiet. If it frees nothing on a folder that is clearly a cargo target and lacks `CACHEDIR.TAG`, the standard tag is written and it runs again.
- On Windows, links inside a folder are listed (the listing proven to have run, against a configured canary with a known count), unlinked with `rmdir` or `del` by type from a generated `.cmd` file, confirmed gone, and only then is the folder removed; afterwards the main checkout tracked-file count and status must be unchanged.
- A folder that is not a cargo target is moved to the recycle bin, not deleted. Browser profiles inside evidence folders are reported, never removed.

## When something goes wrong

A batch went red three times, a run is slower than it should be, an agent claimed green and was not, the bill jumped. Ask your agent to
"diagnose this run": the **diagnose-run** skill collects the evidence lines, classifies the red (stacking artefact, flaky, real defect,
environment, process), names the fix, and turns anything seen twice into a lesson. Of the 76 lessons today, 57 are checked by code (`doctor`, `check`, `diagnose`,
`tidy`, `stop`, `lanes`, `watch`, the ledger); 19 are written rules in a module page that an agent follows, marked as such in
[the lessons](docs/lessons.md) until a check exists.

## What's inside

- **Orchestration** - `using-gatetrain`, `plan-lanes`, `preflight-and-chain`, `tick`
- **Quality** - `review-lane`, `diagnose-run`
- **Hygiene** - `tidy`
- **Reference** - the [method](docs/method.md), the [module pages](#modules), the [lessons](docs/lessons.md), the [ledger schema](ledger/schema.sql), [example hosts](config/hosts.example.toml)

## Modules

| module | what it does |
|---|---|
| [`plan`](modules/plan.md) | detect independent work (owned files, shared hubs, hidden coupling, resources); schedule it across hosts, critical path first |
| [`hosts`](modules/hosts.md) | the machines (local, server, cloud), their roles, limits and cost |
| [`tick`](modules/tick.md) | the recurring check; acts only on written rules |
| [`watch`](modules/watch.md) | one read-only look at a repository's lanes: live, merged awaiting tidy, stale, ready to stack, stackable (conflicts only in files the stacker rebuilds), blocked, what to assign next |
| [`chain`](modules/chain.md) | lock holder, per-step results, step cache, a stop that also cancels queued follow-ups |
| [`stack`](modules/stack.md) | combine lanes by base, repair known artefacts, pre-flight before the expensive run |
| [`review`](modules/review.md) | briefs, independent review for risky lanes, citation checks, persona juries |
| [`merge`](modules/merge.md) | merge only on proof, then deploy and wait for health |
| [`ledger`](modules/ledger.md) | runs, steps, hand-backs and host samples as rows |
| [`tidy`](modules/tidy.md) | cleanup that cannot destroy work |

## Profiles: from zero cost to cloud

<p align="center"><img src="docs/assets/fleet.svg" alt="A fleet: workstation for pre-flight and lane checks, build server for the chain and merges, an optional metered cloud runner, and models local or by API" width="100%"></p>

| profile | where work runs | spend |
|---|---|---|
| `zero-cost` | local devices only: PCs, laptops, SSDs, home or office servers, WSL; local models where good enough | 0 |
| `budget` | local first; a cloud runner only when the measured wait passes your limit, under a monthly cap | capped |
| `speed` | the long chain on cloud runners; pre-flight and lane checks on local machines | metered |
| `mixed` | a build server for the chain, a workstation for pre-flight, cloud APIs for the agents | metered |

## How it compares

gatetrain is not a CI service or a workflow engine; it sits on top of whatever runs your steps.

| | merge queues (Zuul, bors, hosted queues) | CI analytics | workflow engines | **gatetrain** |
|---|---|---|---|---|
| test the merged result before merging | yes | &ndash; | &ndash; | yes, per batch |
| many machines incl. your own PCs, zero cost | partly | &ndash; | yes | **yes, by profile** |
| coding agents as workers, with briefs and reviews | &ndash; | &ndash; | &ndash; | **yes** |
| cheap pre-flight before the expensive run | &ndash; | &ndash; | &ndash; | **yes** |
| flaky steps, waiting time, cost per batch | &ndash; | yes | partly | **yes (ledger)** |
| safe cleanup of branches, worktrees, outputs | &ndash; | &ndash; | &ndash; | **yes** |

## Lessons it is built on

Seventy-six so far, each with the rule and what enforces it ([`docs/lessons.md`](docs/lessons.md)). Three of them:

- A stop that kills the run but not the merger scheduled five minutes later lets that merger attach to the next run. **A stop cancels queued follow-ups too.**
- Database tests that run as a superuser pass while the real application role is denied. **Every database lane runs one step as the application role.**
- Three long runs stopped on reds a ten-minute check would have found. **Pre-flight first.**

## Philosophy

- **Proof over claims.** A number and the command that produced it, or it did not happen.
- **Cheap before expensive.** Ten minutes on a free machine before three hours on the builder.
- **Repair only what you understand.** Known artefacts are fixed automatically; everything else stays red for a person.
- **Independent eyes on risk.** Whoever wrote it does not review it.
- **Nothing is lost in cleanup.** Archive, unlink, then remove.
- **Zero cost is a first-class mode.** Your own machines are a fleet.

## Roadmap

Done:

- [x] Method, lessons, module pages, host profiles, ledger schema
- [x] Agent skills: using-gatetrain, plan-lanes, review-lane, preflight-and-chain, tick, diagnose-run, tidy
- [x] Claude Code plugin manifest and marketplace
- [x] `gatetrain doctor` (pre-run checks per host, disks as resources) and `gatetrain stop` (chain plus queued followers)
- [x] `gatetrain watch`: a repository's lanes and the next assignments, read-only (log watchers are still `status` / `next-tick`)
- [x] `gatetrain hold`, `running`, `memory` and `batch`: the host lock, the memory rule and the batch state machine
- [x] Ledger writer: `gatetrain ingest` (chain logs into runs and steps), `report`, `trace` (Perfetto timeline)
- [x] `gatetrain eta` (prediction from the ledger) and `gatetrain next-tick` (adaptive cadence)
- [x] `gatetrain lanes`: pre-stack collision radar (bases, containment, hotspots, doubled lines, port clashes, paired counts, parallel groups)
- [x] Ledger views: critical path approximation (`report`), flaky steps (`flaky`)
- [x] `gatetrain chain`: the fast/slow step runner, every red reported, full output per step, tree kill on Linux and Windows, `STEP_SKIPPED`, a stamp
- [x] The input-keyed step cache for pre-flight (`--cache`)
- [x] `diagnose` causes: red steps grouped by shared message
- [x] Batch governance: lane stamp, cause-gated retry, the full-run budget (ADR 002)
- [x] E1: `chain` feeds the ledger (`--db`, `--mode`, `--host`, `--run-id`, `CHAIN_OUT`); `diagnose --out`; ledger v4
- [x] E2: shards (`shards`, `shard_check`, `shard_env`, `STEP_SHARD`); ledger v5
- [x] E3 (batch side): one evidence rule, shadow before hits, the evidence file at launch
- [x] E5: the launched pre-flight (state `preflighting`), a light run refused on a proving host, batch pipelining
- [x] GT-10: multi-host chains (`chain --hosts`, `gatetrain agent`): tags and slots, exact commit and tool fingerprint per host, longest-first packing with work stealing, lost steps re-run elsewhere, one merged stamp; ledger v9 ([multi-host](docs/multi-host.md))
- [x] E10: `gatetrain tick`, one bounded pass that advances the batches through `batch advance` and prints 3 to 6 lines; the ledger lock; the cause-storm line

Next, in the order of [engine v2](docs/design/engine-v2.md) (a design; nothing below is built):

- [ ] E6, E7, E8: `probe` (measure a disk), the sampler, `advise` (read-only advice from the ledger)
- [ ] E9 (rest of multi-host): a detached holder, `reach = "wsl"`, the fast tier off the proof host, Windows workers
- [ ] T9 and the disk floor
- [ ] Decision-log anchors: the tick verifies the whole log every pass (`floor.log-append-only`); the tail check from the last anchor and `verify --anchors` wait for the anchors themselves

Not scheduled: `gatetrain stack` with base detection and artefact repair, `gatetrain plan` (owned files, hidden coupling, critical path), ledger views for cost per batch and an agent scorecard, cloud adapters for the `budget` and `speed` profiles.

## Contributing

Issues and lessons are welcome: a failure you hit twice, the rule you wrote for it, and the test that proves it.

## Brand

<img src="docs/assets/logo.svg" alt="gatetrain logo" width="72" align="left">

The gatetrain mark: a train of lanes passing under a gate with a green signal. SVG in [`docs/assets/logo.svg`](docs/assets/logo.svg), light and dark.
<br clear="left">

## Licence

[Apache License 2.0](LICENSE) - use it, change it, ship it, commercially too; keep the notice, and the patent grant protects everyone who uses it.
