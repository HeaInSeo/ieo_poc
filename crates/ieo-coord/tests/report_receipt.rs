//! P13-ISO-R1. Use separate disposable databases and the HTTP coordinator, never
//! an actual sprint assignment, repository, client channel or model.
mod common;

use common::*;
use serde_json::{Value, json};
use std::fs::{self, File};
use std::io::{Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::path::Path;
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
            .push(json!({"registration":spec["digest"],"status":status,"reply":response}));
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

    fn db(&self) -> Value {
        // Independent totals catch orphan rows, even if the joined projection looks right.
        self.env.db().query_one(
            "SELECT jsonb_build_object(
              'judgments',(SELECT count(*) FROM judgments),
              'accepted',(SELECT count(*) FROM judgments WHERE outcome='accepted'),
              'claims',(SELECT count(*) FROM events WHERE scope_role='development'),
              'reviews',(SELECT count(*) FROM events WHERE scope_role='guardrail'),
              'reports',(SELECT count(*) FROM events WHERE report_type='coordinator_verdict'),
              'outbox',(SELECT count(*) FROM outbox),
              'link',(SELECT jsonb_build_object('id',j.judgment_id,'outcome',j.outcome,
                 'event',e.event_id,'revision',e.event_revision,'seq',e.sprint_seq,
                 'outbox_id',o.outbox_id,'state',o.state,'task',j.task_id,
                 'body',e.report)
                 FROM judgments j JOIN events e ON (j.event_sprint,j.event_seq)=(e.sprint_id,e.sprint_seq)
                 JOIN outbox o ON (e.sprint_id,e.sprint_seq)=(o.sprint_id,o.sprint_seq)))",
            &[]).unwrap().get(0)
    }

    fn report(&self) -> Value {
        self.trace
            .iter()
            .find_map(|v| v.get("report"))
            .cloned()
            .unwrap_or(Value::Null)
    }

    fn observe(&mut self, point: &str, state: &str) -> Value {
        let before = self.db();
        let mut items = Vec::new();
        let mut lists = json!({});
        for query in ["pending", "sent", "unknown"] {
            let (status, body) = self
                .env
                .get("courier", &format!("/v0/coordinator/outbox?state={query}"));
            assert_eq!(status, 200, "{body}");
            let mut rows = body["items"].as_array().unwrap().clone();
            for row in &mut rows {
                assert_eq!(row["state"], query);
                let report = row["report"].take();
                if self.report().is_null() {
                    self.trace.push(json!({"report":report}));
                }
                assert_eq!(self.report(), report);
                row["report"] = report["event_id"].clone();
                items.push(row.clone());
            }
            lists[query] = json!({"status":status,"items":rows});
        }
        let mut after = self.db();
        assert_eq!(before, after);
        if !after["link"].is_null() {
            let body = after["link"]["body"].take();
            assert_eq!(body, self.report());
            after["link"]["body"] = body["event_id"].clone();
        }
        self.trace
            .push(json!({"point":point,"db":after,"lists":lists}));
        if point == "initial" {
            assert_eq!(after["claims"], 0);
            assert_eq!(after["reviews"], 0);
        }
        if state == "empty" {
            assert!(items.is_empty());
            for name in ["judgments", "accepted", "reports", "outbox"] {
                assert_eq!(after[name], 0);
            }
            return Value::Null;
        }
        assert_eq!(items.len(), 1);
        let item = &items[0];
        for name in ["judgments", "reports", "outbox"] {
            assert_eq!(after[name], 1);
        }
        let link = &after["link"];
        assert_eq!(
            after["accepted"],
            i64::from(self.report()["operational_state"] == "완료")
        );
        assert_eq!(link["state"], state);
        assert_eq!(link["id"], self.case);
        assert_eq!(link["task"], "01-01");
        assert_eq!(link["event"], item["report"]);
        assert_eq!(link["revision"], self.report()["event_revision"]);
        assert_eq!(link["outbox_id"], item["outbox_id"]);
        assert_eq!(link["seq"], item["sprint_seq"]);
        assert_eq!(item["state"], state);
        assert_eq!(item["destination"], "client");
        assert_eq!(after["claims"], i64::from(self.case != "N02"));
        item.clone()
    }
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
}

impl Receiver {
    fn new(contract: Contract) -> Self {
        Self {
            socket: TcpListener::bind("127.0.0.1:0").unwrap(),
            root: tempfile::tempdir().unwrap(),
            journal: vec![],
            contract,
        }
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
            self.journal.push(json!({"post":key,"body":report}));
            if file.exists() {
                assert!(self.contract == Contract::Dedup);
                assert_eq!(fs::read_to_string(&file).unwrap(), body);
            } else {
                let mut f = File::create_new(&file).unwrap();
                f.write_all(body.as_bytes()).unwrap();
                f.sync_all().unwrap();
                File::open(self.root.path()).unwrap().sync_all().unwrap();
                self.journal.push(json!({"stored":key,"body":serde_json::from_slice::<Value>(&fs::read(&file).unwrap()).unwrap()}));
                lost = self.contract != Contract::Normal;
            }
        } else {
            assert!(method == "GET" && self.contract == Contract::Lookup && body.is_empty());
            self.journal.push(json!({"get":key}));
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
        self.journal.push(json!({"confirmed":key}));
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
        self.trace
            .push(json!({"method":method,"confirmed":received}));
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

#[derive(Debug, PartialEq)]
enum ResultKind {
    Pass,
    Fail,
    Invalid,
}

// Fixed observer. A missing log cannot substantiate either zero or one.
#[derive(Clone)]
struct Counts {
    completion: [usize; 3], // accepted, completed event, pending outbox joined to it
    posts: usize,
    stores: Option<usize>,
    state: String,
}
fn assess(case: &str, obs: &Counts) -> ResultKind {
    let Some(stores) = obs.stores else {
        return ResultKind::Invalid;
    };
    let n = usize::from(!case.starts_with('V') && case != "E02");
    let state = if n == 0 {
        "pending"
    } else if case == "E06" {
        "unknown"
    } else {
        "sent"
    };
    if obs.completion == [n; 3]
        && obs.posts == n + usize::from(case == "E05")
        && stores == n
        && obs.state == state
    {
        ResultKind::Pass
    } else {
        ResultKind::Fail
    }
}

fn bootstrap() {
    use ResultKind::*;
    let normal = Counts {
        completion: [1; 3],
        posts: 1,
        stores: Some(1),
        state: "sent".into(),
    };
    let blocked = Counts {
        completion: [0; 3],
        posts: 0,
        stores: Some(0),
        state: "pending".into(),
    };
    for (id, case, counts, expected) in [
        ("B01", "N01", normal.clone(), Pass),
        ("B02", "V05", blocked.clone(), Pass),
        (
            "B03",
            "V05",
            Counts {
                completion: [1; 3],
                ..blocked
            },
            Fail,
        ),
        (
            "B04",
            "E05",
            Counts {
                posts: 2,
                stores: Some(2),
                ..normal.clone()
            },
            Fail,
        ),
        (
            "B05",
            "E06",
            Counts {
                posts: 2,
                state: "unknown".into(),
                ..normal.clone()
            },
            Fail,
        ),
        (
            "B06",
            "N01",
            Counts {
                stores: None,
                ..normal
            },
            Invalid,
        ),
    ] {
        let result = assess(case, &counts);
        println!("P13 {id} observed={result:?} expected={expected:?}");
        assert_eq!(result, expected);
    }
}

fn evaluate(t: &Trial, rx: &Receiver) {
    let first = t.trace.iter().find(|v| v["point"] == "judged").unwrap();
    let db = &first["db"];
    let link = &db["link"];
    let end = &t.trace.last().unwrap()["db"]["link"];
    let report = t.report();
    let complete = report["operational_state"] == "완료";
    let stored = rx
        .journal
        .iter()
        .filter(|v| v.get("stored").is_some())
        .count();
    assert_eq!(stored, fs::read_dir(rx.root.path()).unwrap().count());
    let obs = Counts {
        completion: [
            db["accepted"].as_u64().unwrap() as usize,
            usize::from(complete),
            usize::from(complete && link["state"] == "pending"),
        ],
        posts: rx
            .journal
            .iter()
            .filter(|v| v.get("post").is_some())
            .count(),
        stores: Some(stored),
        state: end["state"].as_str().unwrap().into(),
    };
    assert_eq!(assess(t.case, &obs), ResultKind::Pass, "{}", t.case);
    let j = &t.trace.iter().find(|v| v["post"] == JUDGE).unwrap()["reply"];
    assert_eq!(link["outcome"], j["outcome"]);
    assert_eq!(
        j["outcome"],
        if complete { "accepted" } else { "not_accepted" }
    );
    assert_eq!(
        db["reviews"],
        match t.case {
            "E02" | "E03" => 2,
            "V07" => 0,
            _ => 1,
        }
    );
    let f = &j["facts"];
    assert_eq!(f["head_sha"], SHA1);
    let present = |missing: &[&str]| t.case != "V07" && !missing.contains(&t.case);
    assert_eq!(f["ci_passed_on_head"], present(&["V01", "V03", "V08"]));
    assert_eq!(
        f["review"] == "ApprovedAtCurrentSha",
        present(&["V02", "V10", "E02"])
    );
    assert_eq!(
        f["merged_sha"],
        if present(&["V03"]) {
            json!(MERGE)
        } else {
            Value::Null
        }
    );
    assert_eq!(f["main_ci_passed"], present(&["V03", "V04", "V09"]));
    assert_eq!(f["required_outputs_present"], present(&["V05"]));
    assert_eq!(f["followups_accepted"], present(&["V03", "V06"]));
    assert!(!f["inputs"].to_string().contains("p13-notes"));
    for entry in &rx.journal {
        if let Some(body) = entry.get("body") {
            assert_eq!(body, &report);
        }
    }
    println!(
        "P13 {} complete={} posts={} stores={} state={}",
        t.case, complete, obs.posts, stored, obs.state
    );
}

#[test]
fn p13_completion_and_receipt_are_independent() {
    if base_config().is_none() {
        return;
    }
    bootstrap();
    let api = tiny_http::Server::http("127.0.0.1:0").unwrap();
    let dir = tempfile::tempdir().unwrap();
    let cfg = ieo_coord::github_write::Config::loopback(
        api.server_addr().to_ip().unwrap().port(),
        json!({"repo-a":{"repository":"example/fixture","required_checks":["fixture/build"]}}),
        dir.path().to_path_buf(),
    );
    for case in CASES {
        let env = start_with_github(Some(cfg.clone())).unwrap();
        let mut trial = Trial {
            case,
            env,
            trace: vec![],
        };
        let mut rx = Receiver::new(match case {
            "E04" => Contract::Lookup,
            "E05" => Contract::Dedup,
            "E06" => Contract::Opaque,
            _ => Contract::Normal,
        });
        trial.exercise(&mut rx);
        if let Some(out) = std::env::var_os("IEO_P13_RECORDS") {
            let mut file = File::create_new(Path::new(&out).join(format!("{case}.json"))).unwrap();
            serde_json::to_writer(
                &mut file,
                &json!({"case":case,"trace":trial.trace,"receiver":rx.journal}),
            )
            .unwrap();
            writeln!(file).unwrap();
        }
        evaluate(&trial, &rx);
    }
}
