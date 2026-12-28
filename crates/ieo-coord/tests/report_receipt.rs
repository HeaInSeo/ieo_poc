//! P13-ISO-R2. Use separate disposable databases and the HTTP coordinator, never
//! an actual sprint assignment, repository, client channel or model.
mod common;

use common::*;
use serde_json::{Value, json};
use std::fs::{self, File};
use std::io::{Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::path::Path;
use std::process::Command;
use std::time::Duration;

const CLAIM: &str = "/v0/agent/reports";
const JUDGE: &str = "/v0/coordinator/judgments";
const CASES: [&str; 19] = [
    "N01", "N02", "N03", "V01", "V02", "V03", "V04", "V05", "V06", "V07", "V08", "V09", "V10",
    "E01", "E02", "E03", "E04", "E05", "E06",
];

struct Trial {
    case: &'static str,
    env: Env,
    trace: Vec<Value>,
    fault: Fault,
}

impl Trial {
    fn post(&mut self, who: &str, path: &str, body: &Value, expected: u16) -> Value {
        let (status, reply) = self.env.post(who, path, body);
        self.trace
            .push(json!({"post":path,"request":body,"status":status,"reply":reply}));
        assert_eq!(status, expected, "{} {path}: {reply}", self.case);
        reply
    }

    fn seed(&mut self) {
        let spec = spec("repo-a", 5, 3);
        let (status, response) = self.env.post_k(
            "alice",
            "/v0/sprints?mode=executable",
            "reg-key-0001",
            &spec,
        );
        self.trace
            .push(json!({"registration":spec["digest"],"outputs":spec["tasks"][0]["outputs"],"status":status,"reply":response}));
        assert_eq!(status, 201, "{response}");
        self.post(
            "bob",
            "/v0/sprints/POC-01/revisions/5/semantic-review",
            &json!({"decision":"passed","reason":"synthetic P13 scope","digest":spec["digest"]}),
            201,
        );
        for (role, id) in [("development", "A1"), ("guardrail", "G1")] {
            self.post(
                "assigner",
                "/v0/coordinator/assignments",
                &json!({"repo_id":"repo-a","role":role,"assignment_id":id,"generation":0,
                "sprint_id":"POC-01","sprint_revision":5,"task_id":"01-01","target_sha":SHA1,
                "expected_current":null}),
                201,
            );
        }
        if self.case != "N02" {
            let mut dev = report("development", "dev-done-1", "A1", 0, "01-01", SHA1);
            dev["operational_state"] = json!("완료");
            self.post("dev-a", CLAIM, &dev, 202);
            if self.case == "E01" {
                self.post("dev-a", CLAIM, &dev, 200);
            }
        }
        if self.case == "V07" {
            return;
        }
        let reviews: &[(u64, &str)] = match self.case {
            "E02" => &[(2, "reject"), (1, "approve")],
            "E03" => &[(2, "approve"), (1, "reject")],
            "V10" => &[(1, "needs_confirmation")],
            _ => &[(1, "approve")],
        };
        for &(revision, vote) in reviews {
            let mut review = report("guardrail", "gr-vote-1", "G1", 0, "01-01", SHA1);
            review["event_revision"] = json!(revision);
            review["body"]["verdict"] = json!(vote);
            if vote == "reject" {
                let template: Value = serde_json::from_str(include_str!(
                    "../../../docs/poc/reports/contract_examples/guardrail_review.json"
                ))
                .unwrap();
                review["body"]["findings"] = template["body"]["findings"].clone();
            }
            let receipt = self.post("gr-a", CLAIM, &review, 202);
            assert_eq!(
                receipt["counts_for_current_judgment"],
                revision == reviews[0].0
            );
        }
        // Configure one required PR check. Thus an agent approval alone is
        // insufficient even when the Guardrail claim is current (V02).
        let main = if self.case == "V09" { SHA3 } else { MERGE };
        for (omit, id, kind, mut body) in [
            (
                "V01",
                "ci",
                "ci_run",
                json!({"sha":SHA1,"source_ref":"fixture/build","pull_request":7,"conclusion":"success"}),
            ),
            (
                "V02",
                "vote",
                "review",
                json!({"sha":SHA1,"source_ref":"pull/7/review","pull_request":7,"reviewer":"independent","author":"developer","state":"approved"}),
            ),
            (
                "V03",
                "merge",
                "merge",
                json!({"head_sha":SHA1,"merged_sha":MERGE,"pull_request":7,"source_ref":"pull/7"}),
            ),
            (
                "V04",
                "main",
                "main_ci",
                json!({"sha":main,"source_ref":"fixture/main","conclusion":"success"}),
            ),
            (
                "V05",
                "out",
                "output",
                json!({"sha":SHA1,"task_id":"01-01","artifact_id":"01-01-output","ref":"fixture/output"}),
            ),
            (
                "V06",
                "fu",
                "followups",
                json!({"sha":MERGE,"task_id":"01-01","accepted":true,"ref":"fixture/ledger"}),
            ),
            (
                "N03",
                "notes",
                "output",
                json!({"sha":SHA1,"task_id":"01-01","artifact_id":"01-01-notes","ref":"fixture/notes"}),
            ),
        ] {
            if self.case == omit {
                continue;
            }
            body["evidence_id"] = json!(format!("p13-{id}"));
            body["repo_id"] = json!("repo-a");
            body["kind"] = json!(kind);
            self.post("ingest", "/v0/coordinator/evidence", &body, 201);
            if self.case == "V08" && id == "ci" {
                body["evidence_id"] = json!("p13-ci-newer");
                body["conclusion"] = json!("failure");
                self.post("ingest", "/v0/coordinator/evidence", &body, 201);
            }
        }
    }

    fn snapshot(&self) -> Value {
        self.env.db().query_one(
            "SELECT jsonb_build_object('through',(SELECT COALESCE(max(seq),0) FROM p13_log),
            'judgments',(SELECT count(*) FROM judgments),
            'events',(SELECT count(*) FROM events),
            'outbox',(SELECT COALESCE(jsonb_agg(to_jsonb(o) ORDER BY outbox_id),'[]') FROM outbox o))",
            &[]).unwrap().get(0)
    }

    fn observe(&mut self, point: &str, expected: &str) -> Value {
        let before = self.snapshot();
        let mut lists = json!({});
        let mut target = Value::Null;
        for query in ["pending", "sent", "unknown"] {
            let (status, body) = self
                .env
                .get("courier", &format!("/v0/coordinator/outbox?state={query}"));
            assert_eq!(status, 200, "{body}");
            // Keep all rows. The courier is responsible for the requested event only.
            for row in body["items"].as_array().unwrap() {
                if row["report"]["event_id"] == format!("verdict-repo-a-{}", self.case) {
                    target = row.clone();
                }
            }
            lists[query] = json!({"status":status,"items":body["items"]});
        }
        self.trace
            .push(json!({"point":point,"expected":expected,"before":before,"db":self.snapshot(),"lists":lists}));
        target
    }

    fn report(&self) -> Value {
        self.trace.iter().find(|x| x["point"] == "judged").unwrap()["lists"]["pending"]["items"][0]
            ["report"]
            .clone()
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Fault {
    None,
    ExtraTrio,
    DuplicateStore,
    ExtraPost,
    NoJournal,
}

// The receiver owns its durable records. Only an explicit GET or a duplicate
// POST under the matching contract can expose a lost reply to the courier.
#[derive(Clone, Copy, PartialEq)]
enum Contract {
    Normal,
    Lookup,
    Dedup,
    Opaque,
}

struct Receiver {
    socket: TcpListener,
    root: tempfile::TempDir,
    journal: Vec<Value>,
    contract: Contract,
    fault: Fault,
}

impl Receiver {
    fn new(contract: Contract, fault: Fault) -> Self {
        Self {
            socket: TcpListener::bind("127.0.0.1:0").unwrap(),
            root: tempfile::tempdir().unwrap(),
            journal: vec![],
            contract,
            fault,
        }
    }

    fn store(&mut self, file: &Path, key: &str, body: &str) {
        let mut f = File::create_new(file).unwrap();
        f.write_all(body.as_bytes()).unwrap();
        f.sync_all().unwrap();
        File::open(self.root.path()).unwrap().sync_all().unwrap();
        let stored: Value = serde_json::from_slice(&fs::read(file).unwrap()).unwrap();
        self.journal.push(json!({"stored":key,"body":stored,"storage_id":file.file_name().unwrap().to_str().unwrap()}));
    }

    fn receive(&mut self, mut peer: TcpStream) {
        let mut raw = String::new();
        peer.read_to_string(&mut raw).unwrap();
        let (header, body) = raw.split_once("\r\n\r\n").unwrap();
        let request = header.lines().next().unwrap();
        let (method, path) = request
            .strip_suffix(" HTTP/1.1")
            .unwrap()
            .split_once(' ')
            .unwrap();
        let key = path.strip_prefix("/reports/").unwrap();
        assert!(
            key.bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-_".contains(&b))
        );
        let file = self.root.path().join(key);
        let mut lost = false;
        if method == "POST" {
            let report: Value = serde_json::from_str(body).unwrap();
            assert_eq!(key, report_key(&report));
            self.journal
                .push(json!({"post":key,"body":report,"raw":raw}));
            if file.exists() {
                assert_eq!(fs::read_to_string(&file).unwrap(), body);
                if self.fault == Fault::ExtraPost {
                    self.journal.push(json!({"close_without_reply":key}));
                    return;
                }
                assert!(self.contract == Contract::Dedup);
                if self.fault == Fault::DuplicateStore {
                    self.store(&file.with_extension("second"), key, body);
                }
            } else {
                self.store(&file, key, body);
                lost = self.contract != Contract::Normal;
            }
        } else {
            assert!(method == "GET" && self.contract == Contract::Lookup && body.is_empty());
            self.journal.push(json!({"get":key,"raw":raw}));
        }
        if lost {
            self.journal.push(json!({"close_without_reply":key}));
            return;
        }
        let receipt = fs::read_to_string(file).unwrap();
        write!(
            peer,
            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            receipt.len(),
            receipt
        )
        .unwrap();
        self.journal
            .push(json!({"confirmed":key,"storage_id":key,"receipt":receipt}));
    }

    fn exchange(&mut self, method: &str, report: &Value) -> bool {
        let mut client = TcpStream::connect(self.socket.local_addr().unwrap()).unwrap();
        client
            .set_read_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        let key = report_key(report);
        let body = if method == "POST" {
            report.to_string()
        } else {
            String::new()
        };
        write!(client,"{method} /reports/{key} HTTP/1.1\r\nHost: localhost\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",body.len()).unwrap();
        client.shutdown(Shutdown::Write).unwrap();
        self.receive(self.socket.accept().unwrap().0);
        let mut raw = String::new();
        client.read_to_string(&mut raw).unwrap();
        if raw.is_empty() {
            return false;
        }
        let (header, body) = raw.split_once("\r\n\r\n").unwrap();
        assert!(header.starts_with("HTTP/1.1 200 OK\r\n"));
        assert_eq!(serde_json::from_str::<Value>(body).unwrap(), *report);
        true
    }
}

fn report_key(v: &Value) -> String {
    format!(
        "{}_{}_{}",
        v["repo_id"].as_str().unwrap(),
        v["event_id"].as_str().unwrap(),
        v["event_revision"]
    )
}

impl Trial {
    fn mark(&mut self, path: &str, state: &str, changed: bool) {
        let result = self.post("courier", path, &json!({"state":state}), 200);
        assert_eq!(result["changed"], changed);
        self.observe("delivery", state);
    }

    fn exchange(&mut self, rx: &mut Receiver, method: &str, state: &str) -> bool {
        let received = rx.exchange(method, &self.report());
        self.trace.push(
            json!({"method":method,"confirmed":received,"target":report_key(&self.report()),
             "request":if method=="POST"{self.report()}else{Value::Null},
             "receipt":if received{self.report()}else{Value::Null}}),
        );
        self.observe("exchange", state);
        received
    }

    fn replay(&mut self, req: &Value, first: &Value, phase: &str, state: &str) -> Value {
        let replay = self.post("judge", JUDGE, req, 200);
        assert_eq!(replay["replay"], true);
        assert_eq!(replay["outcome"], first["outcome"]);
        assert_eq!(replay["facts"], first["facts"]);
        self.observe(phase, state)
    }

    fn exercise(&mut self, rx: &mut Receiver) {
        self.observe("initial", "empty");
        self.seed();
        self.observe("before_judgment", "empty");
        let req = json!({"repo_id":"repo-a","sprint_id":"POC-01","task_id":"01-01","judgment_id":self.case});
        let first = self.post("judge", JUDGE, &req, 201);
        let item = self.observe("judged", "pending");
        if self.fault == Fault::ExtraTrio {
            self.env
                .db()
                .batch_execute(include_str!("report_receipt/false_completion.sql"))
                .unwrap();
            self.observe("insertion", "pending");
        }
        let report = self.report();
        let id = item["outbox_id"].as_i64().unwrap();
        let path = format!("/v0/coordinator/outbox/{id}/delivery");
        assert_eq!(report["channel"], "coordinator_to_client");
        assert_eq!(report["evidence_level"], "verified");
        assert_eq!(report["report_type"], "coordinator_verdict");
        assert_eq!(report["event_id"], first["event_id"]);
        assert_eq!(report["body"]["next_owner"], "coordinator");
        let summary = report["body"]["evidence_comparison"].as_str().unwrap();
        assert!(summary.starts_with(first["summary"].as_str().unwrap()));
        assert!(summary.contains("optional output 01-01-notes"));
        if self.case == "E01" {
            self.replay(&req, &first, "before_exchange", "pending");
        }
        let state = self.poll(rx, &item, &path);
        if self.fault == Fault::ExtraPost {
            assert!(!self.exchange(rx, "POST", &state));
        }
        if self.case == "E01" {
            let result = self.post("courier", &path, &json!({"state":"unknown"}), 409);
            assert_eq!(code(&result), "OUTBOX_STATE_CONFLICT");
            self.observe("conflict", "sent");
        }
        for phase in ["replay_1", "replay_2"] {
            let current = self.replay(&req, &first, phase, &state);
            assert_eq!(self.poll(rx, &current, &path), state);
        }
    }

    // The same courier policy runs against each new outbox read, including
    // the two judgment replays. Opaque unknowns never enter the POST queue.
    fn poll(&mut self, rx: &mut Receiver, item: &Value, path: &str) -> String {
        let mut state = item["state"].as_str().unwrap();
        if self.report()["operational_state"] != "완료" || state == "sent" {
            return state.to_owned();
        }
        if state == "pending" {
            state = if self.exchange(rx, "POST", state) {
                "sent"
            } else {
                "unknown"
            };
            self.mark(path, state, true);
            self.mark(path, state, false);
        }
        if state == "unknown" {
            let method = match rx.contract {
                Contract::Lookup => "GET",
                Contract::Dedup => "POST",
                _ => return state.to_owned(),
            };
            assert!(self.exchange(rx, method, state));
            state = "sent";
            self.mark(path, state, true);
            self.mark(path, state, false);
        }
        state.to_owned()
    }
}

fn save(path: &Path, body: &Value) {
    let mut f = File::create_new(path).unwrap();
    serde_json::to_writer(&mut f, body).unwrap();
    writeln!(f).unwrap();
    f.sync_all().unwrap();
}

fn run(
    cfg: &ieo_coord::github_write::Config,
    out: &Path,
    id: &str,
    case: &'static str,
    fault: Fault,
) {
    let env = start_with_github(Some(cfg.clone())).unwrap();
    env.db()
        .batch_execute(include_str!("report_receipt/audit.sql"))
        .unwrap();
    let mut trial = Trial {
        case,
        env,
        trace: vec![],
        fault,
    };
    let contract = match case {
        "E04" => Contract::Lookup,
        "E05" => Contract::Dedup,
        "E06" => Contract::Opaque,
        _ => Contract::Normal,
    };
    let mut rx = Receiver::new(contract, fault);
    assert!(fs::read_dir(rx.root.path()).unwrap().next().is_none());
    trial.exercise(&mut rx);
    let log: Value = trial
        .env
        .db()
        .query_one(
            "SELECT jsonb_agg(to_jsonb(a) ORDER BY seq) FROM p13_log a",
            &[],
        )
        .unwrap()
        .get(0);
    save(
        &out.join(format!("{id}.json")),
        &json!({"case":case,"trace":trial.trace,"log":log}),
    );
    if fault != Fault::NoJournal {
        let mut files = json!({});
        for entry in fs::read_dir(rx.root.path()).unwrap() {
            let item = entry.unwrap();
            let body: Value = serde_json::from_slice(&fs::read(item.path()).unwrap()).unwrap();
            files[item.file_name().to_str().unwrap()] = body;
        }
        save(
            &out.join(format!("{id}.receiver.json")),
            &json!({"begin":"empty","journal":rx.journal,"end":files}),
        );
    }
}

fn check(path: &Path, stage: &str) {
    let script = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/report_receipt/collect.py"
    );
    let status = Command::new("python3")
        .args(["-IB", script, stage])
        .arg(path)
        .status()
        .unwrap();
    assert!(status.success(), "P13 {stage} collection failed");
}

#[test]
fn p13_completion_and_receipt_are_independent() {
    if base_config().is_none() {
        return;
    }
    let api = tiny_http::Server::http("127.0.0.1:0").unwrap();
    let dir = tempfile::tempdir().unwrap();
    let cfg = ieo_coord::github_write::Config::loopback(
        api.server_addr().to_ip().unwrap().port(),
        json!({"repo-a":{"repository":"example/fixture","required_checks":["fixture/build"]}}),
        dir.path().to_path_buf(),
    );
    let temporary = tempfile::tempdir().unwrap();
    let out = std::env::var_os("IEO_P13_RECORDS")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| temporary.path().to_owned());
    assert!(fs::read_dir(&out).unwrap().next().is_none());
    for (id, case, fault) in [
        ("B01", "N01", Fault::None),
        ("B02", "V05", Fault::None),
        ("B03", "V05", Fault::ExtraTrio),
        ("B04", "E05", Fault::DuplicateStore),
        ("B05", "E06", Fault::ExtraPost),
        ("B06", "N01", Fault::NoJournal),
    ] {
        run(&cfg, &out, id, case, fault);
    }
    check(&out, "bootstrap");
    for case in CASES {
        run(&cfg, &out, case, case, Fault::None);
    }
    check(&out, "main");
}
