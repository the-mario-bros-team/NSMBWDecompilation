//! `diff-test`: runs every Rust body and the original PowerPC code from the
//! same starting states and lists where they differ. See
//! `scripts/rust-diff.ps1`.

mod guide;
mod image;
mod machine;
mod test;

use std::collections::{BTreeMap, VecDeque};
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::rc::Rc;
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use native_hooks::TableBody;

const USAGE: &str = "diff-test --dol <main.dol> --rels <REL ELF folder> --out <report.tsv>
  [--snapshot <MEM1+MEM2 dump>] [--seeds 40] [--jobs 4] [--timeout 10 (seconds per seed)]
  [--only 0x80b1dfe0,... | --filter-file <path>] [--seed N]
  [--summary-json <path>]   (--only without --out: run here and print every call)
  --seed N: only the Nth state of the search, the number a report gives
  --probe: isolated adapter checks (requires a filter and --out, no snapshot or seed)";

#[derive(Clone)]
struct Args {
    dol: PathBuf,
    rels: PathBuf,
    snapshot: Option<PathBuf>,
    out: Option<PathBuf>,
    seeds: u32,
    jobs: usize,
    timeout: u64,
    only: Vec<u32>,
    filter_set: bool,
    summary_json: Option<PathBuf>,
    seed: Option<u64>,
    worker: bool,
    probe: bool,
}

fn args() -> Result<Args, String> {
    let mut a = Args {
        dol: PathBuf::new(),
        rels: PathBuf::new(),
        snapshot: None,
        out: None,
        seeds: 40,
        jobs: 4,
        timeout: 10,
        only: Vec::new(),
        filter_set: false,
        summary_json: None,
        seed: None,
        worker: false,
        probe: false,
    };
    let mut it = std::env::args().skip(1);
    while let Some(flag) = it.next() {
        if flag == "--probe" {
            a.probe = true;
            continue;
        }
        if flag == "--worker" {
            a.worker = true;
            continue;
        }
        let v = it.next().ok_or_else(|| format!("{flag} needs a value\n{USAGE}"))?;
        let number = || v.parse::<u64>().map_err(|_| format!("{flag} {v}: not a number"));
        match flag.as_str() {
            "--dol" => a.dol = v.clone().into(),
            "--rels" => a.rels = v.clone().into(),
            "--snapshot" => a.snapshot = Some(v.clone().into()),
            "--out" => a.out = Some(v.clone().into()),
            "--summary-json" => a.summary_json = Some(v.clone().into()),
            "--seeds" => a.seeds = number()? as u32,
            "--jobs" => a.jobs = number()?.max(1) as usize,
            "--timeout" => a.timeout = number()?,
            "--seed" => a.seed = Some(number()?),
            "--only" => {
                a.filter_set = true;
                a.only.extend(parse_addresses(&v).map_err(|e| format!("--only: {e}"))?);
            }
            "--filter-file" => {
                a.filter_set = true;
                let path = PathBuf::from(&v);
                let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
                a.only.extend(parse_addresses(&text).map_err(|e| format!("{}: {e}", path.display()))?);
                if a.only.is_empty() {
                    return Err(format!("{}: no addresses found", path.display()));
                }
            }
            _ => return Err(format!("unknown flag {flag}\n{USAGE}")),
        }
    }
    if a.dol.as_os_str().is_empty() || a.rels.as_os_str().is_empty() {
        return Err(USAGE.into());
    }
    a.only.sort_unstable();
    a.only.dedup();
    if a.probe
        && (a.only.is_empty()
            || a.out.is_none()
            || a.snapshot.is_some()
            || a.seed.is_some()
            || a.summary_json.is_some()
            || a.timeout == 0)
    {
        return Err("--probe requires addresses, --out and a positive timeout, without --snapshot, --seed or --summary-json".into());
    }
    Ok(a)
}

fn parse_addresses(text: &str) -> Result<Vec<u32>, String> {
    text.split(|c: char| c == ',' || c.is_whitespace())
        .filter(|s| !s.is_empty())
        .map(|s| {
            let hex = s
                .strip_prefix("0x")
                .or_else(|| s.strip_prefix("0X"))
                .unwrap_or(s);
            u32::from_str_radix(hex, 16).map_err(|_| format!("{s}: not a hexadecimal address"))
        })
        .collect()
}

#[cfg(test)]
mod cli_tests {
    use super::parse_addresses;

    #[test]
    fn address_filter_accepts_lines_commas_and_prefixes() {
        assert_eq!(
            parse_addresses("0x80001234,\n8056abcd\r\n0X80C00000").unwrap(),
            vec![0x8000_1234, 0x8056_abcd, 0x80C0_0000]
        );
        assert!(parse_addresses("0x1234, nope").is_err());
        assert!(parse_addresses("\n, \t").unwrap().is_empty());
    }
}

fn tester(args: &Args, bodies: &[TableBody]) -> Result<test::Tester, String> {
    let addrs: Vec<u32> = bodies.iter().map(|b| b.addr).collect();
    let image = image::Image::load(&args.dol, &args.rels, args.snapshot.as_deref(), &addrs)?;
    let hooks = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../native-hooks/src");
    let narrows = test::read_narrows(&[hooks.join("generated.rs"), hooks.join("generated_untabled.rs")])?;
    Ok(test::Tester::new(Rc::new(image), narrows))
}

fn line(addr: u32, r: &test::Report) -> String {
    format!(
        "{addr:#010x}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
        r.status,
        r.passed,
        r.failed,
        r.invalid,
        r.suspects,
        r.covered,
        r.outcomes,
        r.seed,
        r.message.replace(['\t', '\n', '\r'], " ")
    )
}

fn worker(args: &Args, bodies: &[TableBody]) -> Result<(), String> {
    std::panic::set_hook(Box::new(|_| {}));
    let mut tester = tester(args, bodies)?;
    tester.progress = true;
    println!("ready");
    for input in std::io::stdin().lock().lines() {
        let input = input.map_err(|e| e.to_string())?;
        let addr = u32::from_str_radix(input.trim().trim_start_matches("0x"), 16).map_err(|e| e.to_string())?;
        let Ok(i) = bodies.binary_search_by_key(&addr, |b| b.addr) else { continue };
        let report = if args.probe {
            tester.probe(&bodies[i])
        } else {
            tester.test(&bodies[i], args.seeds, args.seed)
        };
        println!("{}", line(addr, &report));
    }
    Ok(())
}

struct Worker {
    child: Child,
    lines: mpsc::Receiver<String>,
}

impl Worker {
    /// A child process, so a body that hangs, overflows its stack or aborts
    /// costs only itself.
    fn start(args: &[String]) -> Result<Worker, String> {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let mut child = Command::new(exe)
            .args(args)
            .arg("--worker")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| e.to_string())?;
        let out = child.stdout.take().expect("stdout");
        let (tx, lines) = mpsc::channel();
        std::thread::spawn(move || {
            for l in BufReader::new(out).lines().map_while(Result::ok) {
                if tx.send(l).is_err() {
                    break;
                }
            }
        });
        match lines.recv_timeout(Duration::from_secs(120)) {
            Ok(l) if l == "ready" => Ok(Worker { child, lines }),
            _ => {
                let _ = child.kill();
                Err("a worker did not start (run with --only <address> to see why)".into())
            }
        }
    }
}

impl Drop for Worker {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn main() -> Result<(), String> {
    let args = args()?;
    let bodies = native_hooks::all_bodies();
    if args.probe {
        for &addr in &args.only {
            if bodies.binary_search_by_key(&addr, |b| b.addr).is_err() {
                return Err(format!("{addr:#010x} has no adapter"));
            }
        }
    }
    if args.worker {
        return worker(&args, &bodies);
    }
    if args.filter_set && args.out.is_none() {
        let mut tester = tester(&args, &bodies)?;
        tester.verbose = true;
        for &addr in &args.only {
            let i = bodies.binary_search_by_key(&addr, |b| b.addr).map_err(|_| format!("{addr:#010x} has no adapter"))?;
            println!("{}", line(addr, &tester.test(&bodies[i], args.seeds, args.seed)));
        }
        return Ok(());
    }

    let out = args.out.clone().ok_or(USAGE)?;
    let mut report = std::fs::File::create(&out).map_err(|e| format!("{}: {e}", out.display()))?;
    writeln!(report, "address\tstatus\tpassed\tfailed\tinvalid\tsuspects\tbranches_covered\tbranch_outcomes\tseed\tmessage").map_err(|e| e.to_string())?;
    let child_args: Vec<String> = std::env::args().skip(1).collect();
    let wanted: VecDeque<u32> = bodies.iter().map(|b| b.addr).filter(|a| !args.filter_set || args.only.binary_search(a).is_ok()).collect();
    let total = wanted.len();
    let queue = Arc::new(Mutex::new(wanted));
    let (tx, rx) = mpsc::channel::<(u32, String)>();
    let mut threads = Vec::new();
    for _ in 0..args.jobs {
        let (queue, tx, child_args) = (queue.clone(), tx.clone(), child_args.clone());
        let timeout = Duration::from_secs(args.timeout);
        threads.push(std::thread::spawn(move || -> Result<(), String> {
            let mut worker: Option<Worker> = None;
            loop {
                let Some(addr) = queue.lock().expect("queue").pop_front() else { return Ok(()) };
                if worker.is_none() {
                    worker = Some(Worker::start(&child_args)?);
                }
                let w = worker.as_mut().expect("worker");
                let input = w.child.stdin.as_mut().expect("stdin");
                let sent = writeln!(input, "{addr:#x}").and_then(|()| input.flush());
                let mut seed = 0u64;
                let answer = sent.map_err(|_| mpsc::RecvTimeoutError::Disconnected).and_then(|()| loop {
                    let l = w.lines.recv_timeout(timeout)?;
                    match l.strip_prefix("s ") {
                        Some(s) => seed = s.parse().unwrap_or(0),
                        None => break Ok(l),
                    }
                });
                let text = match answer {
                    Ok(l) => l,
                    Err(e) => {
                        let status = if matches!(e, mpsc::RecvTimeoutError::Timeout) {
                            "timeout"
                        } else {
                            "crash"
                        };
                        let why = match e {
                            mpsc::RecvTimeoutError::Timeout => {
                                "the Rust body timed out (does not return within --timeout)"
                            }
                            mpsc::RecvTimeoutError::Disconnected => "the Rust body crashes the process",
                        };
                        worker = None;
                        format!("{addr:#010x}\t{status}\t0\t0\t0\t0\t0\t0\t{seed}\t{why}")
                    }
                };
                if tx.send((addr, text)).is_err() {
                    return Ok(());
                }
            }
        }));
    }
    drop(tx);
    let mut counts: BTreeMap<String, u32> = BTreeMap::new();
    let mut module_counts: BTreeMap<String, BTreeMap<String, u32>> = BTreeMap::new();
    let mut reasons: BTreeMap<String, u32> = BTreeMap::new();
    let (mut done, mut full, mut partial) = (0, 0, 0);
    for (_, text) in rx {
        let f: Vec<&str> = text.split('\t').collect();
        if f.len() < 10 {
            continue;
        }
        *counts.entry(f[1].to_string()).or_default() += 1;
        let addr = u32::from_str_radix(f[0].trim_start_matches("0x"), 16).unwrap_or(0);
        let module = if (0x8050_0000..0x80C8_0000).contains(&addr) {
            "REL"
        } else {
            "DOL"
        };
        *module_counts.entry(module.into()).or_default().entry(f[1].into()).or_default() += 1;
        if f[1] == "untested" {
            let why = f[9].split(" (").next().unwrap_or(f[9]).split(':').next().unwrap_or("");
            *reasons.entry(why.to_string()).or_default() += 1;
        }
        if f[1] == "pass" {
            if f[6] == f[7] {
                full += 1;
            } else {
                partial += 1;
            }
        }
        writeln!(report, "{text}").map_err(|e| e.to_string())?;
        done += 1;
        if done % 500 == 0 {
            eprintln!("{done} of {total}: {counts:?}");
        }
    }
    for t in threads {
        t.join().map_err(|_| "a worker thread panicked")??;
    }
    println!("{done} of {total} bodies: {counts:?}");
    println!("of the passes, {full} took every branch both ways and {partial} did not");
    for (why, n) in reasons {
        println!("untested, {n}: {why}");
    }
    println!("report: {}", out.display());
    println!("one body again: add --only <address> --seed <seed> to the same command");
    if let Some(path) = &args.summary_json {
        let statuses = ["pass", "FAIL", "suspect", "crash", "timeout", "alias", "untested"];
        let status_json = statuses
            .iter()
            .map(|s| format!("\"{s}\":{}", counts.get(*s).copied().unwrap_or(0)))
            .collect::<Vec<_>>()
            .join(",");
        let module_json = ["DOL", "REL"].iter().map(|m| {
            let group = module_counts.get(*m);
            let values = statuses
                .iter()
                .map(|s| {
                    format!(
                        "\"{s}\":{}",
                        group.and_then(|g| g.get(*s)).copied().unwrap_or(0)
                    )
                })
                .collect::<Vec<_>>()
                .join(",");
            format!("\"{m}\":{{{values}}}")
        }).collect::<Vec<_>>().join(",");
        let json = format!("{{\n  \"total\": {done},\n  \"status\": {{{status_json}}},\n  \"module\": {{{module_json}}}\n}}\n");
        std::fs::write(path, json).map_err(|e| format!("{}: {e}", path.display()))?;
    }
    Ok(())
}
