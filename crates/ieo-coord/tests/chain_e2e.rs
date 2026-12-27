//! 02-05 step 4 end to end: the chain from the sprint revision to the first action, with the
//! coordinator binary, a real PostgreSQL (`IEO_TEST_DB_URL`) and the role supervisor service
//! (`ieo-supervisor`, fake `claude`, no model call): a delivery's takeover is linked to it, the
//! first action is observed in the stream and reported (or filled from the after_run checkpoint
//! when the report is lost), a request alone is never a takeover, a takeover without a delivery
//! is refused, and getAssignmentChain answers the same after a coordinator restart. Skipped
//! without `IEO_TEST_DB_URL` outside CI.

mod common;
use common::free_port;
use ieo_supervisor::serve::{Config, Service};
use postgres::NoTls;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const MANIFEST: &str = include_str!("../../../docs/poc/Console_Coordinator_Sprints_v0.json");
const SHA1: &str = "1111111111111111111111111111111111111111";
const ADAPTER: &str = "e2e-adapter-token";

fn digest(t: &str) -> String {
    hex::encode(Sha256::digest(t.as_bytes()))
}

fn http(
    port: u16,
    who: Option<&str>,
    key: Option<&str>,
    method: &str,
    path: &str,
    body: Option<&Value>,
) -> Option<(u16, Value)> {
    let payload = body.map(|b| b.to_string()).unwrap_or_default();
    let mut s = std::net::TcpStream::connect(("127.0.0.1", port)).ok()?;
    s.set_read_timeout(Some(Duration::from_secs(30))).ok()?;
    let mut req = format!("{method} {path} HTTP/1.1\r\nHost: t\r\nConnection: close\r\n");
    if let Some(t) = who {
        req += &format!("Authorization: Bearer {t}\r\n");
    }
    if key.is_none() && path.starts_with("/v0/sprints?") {
        req += "Idempotency-Key: e2e-reg-0001\r\n";
    }
    if let Some(k) = key {
        req += &format!("Idempotency-Key: {k}\r\n");
    }
    req += &format!(
        "Content-Type: application/json\r\nContent-Length: {}\r\n\r\n{payload}",
        payload.len()
    );
    s.write_all(req.as_bytes()).ok()?;
    let mut out = String::new();
    s.read_to_string(&mut out).ok()?;
    let status = out.split_whitespace().nth(1)?.parse().ok()?;
    let b = out.split_once("\r\n\r\n").map(|(_, b)| b).unwrap_or("");
    Some((status, serde_json::from_str(b).unwrap_or(Value::Null)))
}

struct Coord {
    child: Option<Child>,
    port: u16,
    args: Vec<String>,
    db_url: String,
}

impl Coord {
    fn start(&mut self) {
        let child = Command::new(env!("CARGO_BIN_EXE_ieo-coord"))
            .args(&self.args)
            .env("IEO_DB_URL", &self.db_url)
            .stderr(std::process::Stdio::null())
            .spawn()
            .expect("spawn coordinator");
        self.child = Some(child);
        let t0 = Instant::now();
        while http(self.port, None, None, "GET", "/v0/health", None).map(|r| r.0) != Some(200) {
            assert!(
                t0.elapsed() < Duration::from_secs(20),
                "the coordinator did not start"
            );
            std::thread::sleep(Duration::from_millis(100));
        }
    }
    fn stop(&mut self) {
        if let Some(mut c) = self.child.take() {
            let _ = Command::new("kill")
                .args(["-TERM", &c.id().to_string()])
                .status();
            let t0 = Instant::now();
            while c.try_wait().ok().flatten().is_none() {
                if t0.elapsed() > Duration::from_secs(10) {
                    let _ = c.kill();
                }
                std::thread::sleep(Duration::from_millis(50));
            }
        }
    }
}

impl Drop for Coord {
    fn drop(&mut self) {
        self.stop();
    }
}

/// The role service behind an HTTP port.
struct Role {
    starts: Arc<std::sync::atomic::AtomicUsize>,
    svc: Arc<Service>,
    pause_status: Arc<Mutex<Option<std::sync::mpsc::Sender<tiny_http::Request>>>>,
    port: u16,
}

impl Role {
    fn new(cfg: Config) -> Role {
        let svc = Arc::new(Service::new(cfg));
        let pause_status = Arc::new(Mutex::new(
            None::<std::sync::mpsc::Sender<tiny_http::Request>>,
        ));
        let gate = Arc::clone(&pause_status);
        let starts = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let observed = starts.clone();
        let server = tiny_http::Server::http("127.0.0.1:0").expect("bind");
        let port = server.server_addr().to_ip().expect("ip").port();
        let h = Arc::clone(&svc);
        std::thread::spawn(move || {
            for req in server.incoming_requests() {
                if matches!(req.url(), "/v0/role/start" | "/v0/role/reconnect") {
                    observed.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                }
                // Hand only the selected GET to the test thread. The same
                // supervisor serves every other request in the meantime.
                if req.url() == "/v0/role/status"
                    && req.method() == &tiny_http::Method::Get
                    && let Some(held) = gate.lock().unwrap().take()
                {
                    held.send(req).expect("status receiver");
                    continue;
                }
                Self::respond(&h, req);
            }
        });
        Role {
            starts,
            svc,
            pause_status,
            port,
        }
    }
    fn respond(s: &Arc<Service>, mut req: tiny_http::Request) {
        let bearer = req
            .headers()
            .iter()
            .find(|x| x.field.equiv("Authorization"))
            .and_then(|x| x.value.as_str().strip_prefix("Bearer ").map(str::to_string));
        let mut body = Vec::new();
        let _ = req.as_reader().read_to_end(&mut body);
        let r = s.handle(req.method().as_str(), req.url(), bearer.as_deref(), &body);
        let _ = req.respond(
            tiny_http::Response::from_data(serde_json::to_vec(&r.body).unwrap_or_default())
                .with_status_code(r.status),
        );
    }
    fn call(&self, method: &str, path: &str, body: &Value) -> (u16, Value) {
        http(self.port, Some(ADAPTER), None, method, path, Some(body)).expect("role answered")
    }
    fn status(&self) -> Value {
        http(
            self.port,
            Some(ADAPTER),
            None,
            "GET",
            "/v0/role/status",
            None,
        )
        .expect("status")
        .1
    }
    fn wait(&self, attempt: &str) -> Value {
        let t0 = Instant::now();
        loop {
            let s = self.status();
            if s["running"].is_null() && s["last"]["attempt_id"] == attempt {
                return s;
            }
            assert!(t0.elapsed() < Duration::from_secs(30), "{s}");
            std::thread::sleep(Duration::from_millis(50));
        }
    }
}

/// A fake `claude` (no model call; the step 3 fake with actions). Session totals grow per session
/// (a resumed run's share is measurable). Lines: `init`, an `assistant` event without content,
/// then by prompt: default a `tool_use` event (the first action, offset 2); `TEXT` a text event;
/// `NOACT` none; `LATEACT` the `tool_use` event after 2 s, then 2 s more; `PRE` a text event
/// before `init` (not an action) and none after.
fn fake_claude(dir: &Path) -> PathBuf {
    let p = dir.join("fake-claude");
    let cum = dir.join("cum");
    std::fs::write(
        &p,
        format!(
            r#"#!/bin/sh
prompt=$(head -c 4096)
sid=$(printf '%s\n' "$@" | awk 'prev=="--session-id"||prev=="--resume"{{print; exit}} {{prev=$0}}')
f="{cum}-$sid"
set -- $(cat "$f" 2>/dev/null || echo 0 0 0 0)
i=$(($1+3)); o=$(($2+7)); r=$(($3+20)); c=$(($4+10))
echo "$i $o $r $c" > "$f"
u='"usage":{{"input_tokens":3,"output_tokens":5,"cache_creation_input_tokens":10,"cache_read_input_tokens":20}}'
case "$prompt" in *PRE*) printf '{{"type":"assistant","message":{{"id":"m-%s-%s","content":[{{"type":"text","text":"before init"}}],%s}}}}\n' "$sid" "$i" "$u";; esac
printf '{{"type":"system","subtype":"init","session_id":"%s"}}\n' "$sid"
printf '{{"type":"assistant","message":{{"id":"m-%s-%s",%s}}}}\n' "$sid" "$i" "$u"
act() {{ printf '{{"type":"assistant","message":{{"id":"m-%s-%s","content":[{{"type":"tool_use","id":"t1","name":"Bash","input":{{}}}}],%s}}}}\n' "$sid" "$i" "$u"; }}
case "$prompt" in
  *NOACT*|*PRE*) ;;
  *TEXT*) printf '{{"type":"assistant","message":{{"id":"m-%s-%s","content":[{{"type":"text","text":"hello"}}],%s}}}}\n' "$sid" "$i" "$u";;
  *WAITACT*)
    n=0
    until test -f "$f-release"; do
      n=$((n+1))
      test "$n" -lt 400 || exit 1
      sleep 0.05
    done
    act;;
  *LATEACT*) sleep 2; act; sleep 2;;
  *) act;;
esac
printf '{{"type":"rate_limit_event","rate_limit_info":{{"status":"allowed","overageStatus":"rejected","isUsingOverage":false}}}}\n'
printf '{{"type":"result","subtype":"success","is_error":false,"session_id":"%s","usage":{{"input_tokens":3,"output_tokens":7,"cache_creation_input_tokens":10,"cache_read_input_tokens":20}},"modelUsage":{{"m":{{"inputTokens":%s,"outputTokens":%s,"cacheReadInputTokens":%s,"cacheCreationInputTokens":%s}}}},"total_cost_usd":0.01}}\n' "$sid" "$i" "$o" "$r" "$c"
"#,
            cum = cum.display()
        ),
    )
    .expect("fake");
    let _ = Command::new("chmod").arg("+x").arg(&p).status();
    p
}

fn spec() -> Value {
    let m: Value = serde_json::from_str(MANIFEST).expect("manifest");
    let mut s = m["sprints"][0].clone();
    s["registration_state"] = json!("ready");
    s["target"] = json!({"repo_id": "repo-a", "repository_url": "https://example.invalid/repo-a"});
    s["limits"] = json!({"elapsed_seconds": 3600, "total_tokens": 100000, "correction_attempts": 3,
                         "unresolved_reason": null});
    s["unresolved_bindings"] = json!([]);
    s["revision"] = json!(5);
    s["tasks"][0]["outputs"] = json!([
        {"artifact_id": "01-01-output", "description": "required output", "required": true},
        {"artifact_id": "01-01-notes", "description": "optional notes", "required": false}]);
    s["digest"] = json!(ieo_spec::spec_digest(&s));
    s
}

fn unix_now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("clock")
        .as_secs()
}

/// A delivery's session id as a lowercase UUID (a start's `claude --session-id` takes only a
/// UUID; PR #83 review 67b5cae M-1): the test's short name, fixed per name.
fn sid(name: &str) -> String {
    let h = name.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3)
    });
    format!(
        "{:08x}-{:04x}-4{:03x}-8{:03x}-{:012x}",
        h >> 32,
        (h >> 16) & 0xffff,
        h & 0xfff,
        (h >> 4) & 0xfff,
        h & 0xffff_ffff_ffff
    )
}

#[test]
fn the_chain_links_delivery_takeover_and_first_action() {
    e2e("http", false, None);
}

/// The supervisor reaches the coordinator over gRPC (takeover, first action, own assignment);
/// deliveries and the chain are HTTP only.
#[test]
fn the_chain_links_delivery_takeover_and_first_action_over_grpc() {
    e2e("grpc", false, None);
}

#[test]
fn p02_supervisor_applies_the_approved_document_before_completion() {
    e2e("http", true, None);
}

const TABLES: [&str; 7] = [
    "role_checkpoints",
    "role_takeovers",
    "role_first_actions",
    "role_tamper_events",
    "role_deliveries",
    "role_delivery_results",
    "history",
];

#[test]
fn p07_replacement_reaches_the_supervisor_once() {
    for phase in ["after_run", "takeover", "error"] {
        e2e("http", false, Some(phase));
    }
}

fn e2e(transport: &str, p02: bool, p07: Option<&str>) {
    let Ok(base) = std::env::var("IEO_TEST_DB_URL") else {
        assert!(
            std::env::var("CI").is_err(),
            "IEO_TEST_DB_URL must be set in CI"
        );
        eprintln!("SKIP: IEO_TEST_DB_URL not set");
        return;
    };
    let cfg: postgres::Config = base.parse().expect("IEO_TEST_DB_URL");
    let label = p07.unwrap_or(if p02 { "p02" } else { transport });
    let dbname = format!("ieo_t_chain_{label}_{}", std::process::id());
    let mut admin = cfg.connect(NoTls).expect("connect");
    let _ = admin.batch_execute(&format!("DROP DATABASE IF EXISTS {dbname} WITH (FORCE)"));
    admin
        .batch_execute(&format!("CREATE DATABASE {dbname}"))
        .expect("create db");
    let dir = std::env::temp_dir().join(format!("ieo-chain-e2e-{label}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("dir");
    let tok = |n: &str| format!("chn-{n}-{}", std::process::id());
    let principals = json!({"principals": [
        {"name": "alice", "token_sha256": digest(&tok("alice")), "kind": "user", "scopes": ["sprints:register", "sprints:read"], "repo_ids": ["repo-a"]},
        {"name": "bob", "token_sha256": digest(&tok("bob")), "kind": "user", "scopes": ["review:semantic", "sprints:read"], "repo_ids": ["repo-a"]},
        {"name": "assigner", "token_sha256": digest(&tok("assigner")), "kind": "service", "scopes": ["coordinator:assign"], "repo_ids": ["repo-a"]},
        {"name": "operator", "token_sha256": digest(&tok("operator")), "kind": "service", "scopes": ["roles:control"], "repo_ids": ["repo-a"]},
        {"name": "operator-b", "token_sha256": digest(&tok("operator-b")), "kind": "service", "scopes": ["roles:control"], "repo_ids": ["repo-b"]},
        {"name": "sup-dev", "token_sha256": digest(&tok("sup")), "kind": "agent", "scopes": ["checkpoint:report"], "repo_ids": ["repo-a"], "role": "development"},
        {"name": "gr", "token_sha256": digest(&tok("gr")), "kind": "agent", "scopes": ["agent:report"], "repo_ids":["repo-a"],"role":"guardrail"},
        {"name": "gr-sup", "token_sha256": digest(&tok("gr-sup")), "kind": "agent", "scopes": ["checkpoint:report"], "repo_ids":["repo-a"],"role":"guardrail"},
        {"name": "recovery-user", "token_sha256": digest(&tok("recovery-user")), "kind": "user", "scopes": ["roles:control"], "repo_ids":["repo-a"]},
        {"name": "dev", "token_sha256": digest(&tok("dev")), "kind": "agent", "scopes": ["agent:report"], "repo_ids": ["repo-a"], "role": "development"},
        {"name": "judge", "token_sha256": digest(&tok("judge")), "kind": "service", "scopes": ["judge:verify"], "repo_ids": ["repo-a"]},
        {"name": "ingest", "token_sha256": digest(&tok("ingest")), "kind": "service", "scopes": ["evidence:ingest"], "repo_ids": ["repo-a"]}]});
    std::fs::write(dir.join("tokens.json"), principals.to_string()).expect("tokens");
    let root = dir.join("dev");
    std::fs::create_dir_all(root.join("etc/template")).expect("etc");
    std::fs::write(
        root.join("etc/template/settings.json"),
        r#"{"autoMemoryEnabled": false}"#,
    )
    .expect("t");
    std::fs::create_dir_all(root.join("cred")).expect("cred");
    std::fs::write(root.join("cred/oauth_token"), "fake-oauth-token\n").expect("o");
    std::fs::write(root.join("cred/adapter.sha256"), digest(ADAPTER)).expect("a");
    std::fs::write(root.join("cred/coordinator_token"), tok("sup")).expect("c");
    std::fs::write(dir.join("adapter_token"), ADAPTER).expect("at");
    let claude = fake_claude(&dir);
    let port = free_port();
    let grpc_port = free_port();
    let central_port = if transport == "grpc" { grpc_port } else { port };
    let role = Role::new(
        Config::from_json(&json!({"role": "development", "repo": "repo-a",
            "state": root.join("state"), "etc": root.join("etc"), "cred": root.join("cred"),
            "claude": claude, "budget": "02-04", "quota_group_id": "anthropic-shared-0104",
            "checkpoint_central": {"url": format!("http://127.0.0.1:{central_port}"),
                                   "token_file": root.join("cred/coordinator_token"),
                                   "transport": transport},
            "share": {"max_runs": 12, "total_seconds": 9_600, "billable_tokens": 1_000_000,
                      "cache_read_tokens": 10_000_000}}))
        .expect("role config"),
    );
    let groot = dir.join("guard");
    std::fs::create_dir_all(groot.join("etc/template")).expect("etc");
    std::fs::write(
        groot.join("etc/template/settings.json"),
        r#"{"autoMemoryEnabled": false}"#,
    )
    .expect("t");
    std::fs::create_dir_all(groot.join("cred")).expect("cred");
    std::fs::write(groot.join("cred/adapter.sha256"), digest(ADAPTER)).expect("a");
    let guard_central = if p07.is_some() {
        std::fs::write(groot.join("cred/oauth_token"), "synthetic-only").unwrap();
        std::fs::write(groot.join("cred/coordinator_token"), tok("gr-sup")).unwrap();
        json!({"url":format!("http://127.0.0.1:{port}"),"token_file":groot.join("cred/coordinator_token"),"transport":"http"})
    } else {
        json!("local_only")
    };
    let guard = Role::new(
        Config::from_json(&json!({"role": "guardrail", "repo": "repo-a",
            "state": groot.join("state"), "etc": groot.join("etc"), "cred": groot.join("cred"),
            "claude": if p07.is_some() {claude.as_path()} else {Path::new("/nonexistent")}, "budget": "02-04", "quota_group_id": "anthropic-shared-0104",
            "checkpoint_central": guard_central,
            "share": {"max_runs": 2, "total_seconds": 4_800, "billable_tokens": 500_000,
                      "cache_read_tokens": 5_000_000}}))
        .expect("guardrail config"),
    );
    let first = dir.join("first-observation.jsonl");
    std::fs::write(&first, "{\"type\":\"rate_limit_event\",\"rate_limit_info\":{\"status\":\"allowed\",\"overageStatus\":\"rejected\",\"isUsingOverage\":false}}\n").expect("obs");
    let ledger = dir.join("ledger");
    std::fs::write(
        dir.join("roles.json"),
        json!({"repo-a": {
            "development": {"url": format!("http://127.0.0.1:{}", role.port),
                            "adapter_token_file": dir.join("adapter_token"),
                            "quota_group_id": "anthropic-shared-0104",
                            "image_digest": "sha256:img", "profile_id": "dev-profile",
                            "profile_revision": 1},
            "guardrail": {"url": format!("http://127.0.0.1:{}", guard.port),
                          "adapter_token_file": dir.join("adapter_token"),
                          "quota_group_id":"anthropic-shared-0104",
                          "image_digest": "sha256:img", "profile_id": "guard-profile",
                          "profile_revision": 1},
            "budget_plan": {"budget": "02-04", "ledger_dir": ledger,
                "first_observation": {"stream": first, "observed_unix": unix_now()},
                "roles": {"development": {"max_window_seconds": 120,
                    "share": {"max_runs": 8, "total_seconds": 9_600,
                              "billable_tokens": 1_000_000, "cache_read_tokens": 10_000_000}},
                "guardrail": {"max_window_seconds": 120,
                    "share": {"max_runs": 2, "total_seconds": 4_800,
                              "billable_tokens": 500_000, "cache_read_tokens": 5_000_000}}}}}})
        .to_string(),
    )
    .expect("roles");
    let rootdir = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
    let mut coord = Coord {
        child: None,
        port,
        db_url: format!("{base} dbname={dbname}"),
        args: vec![
            "serve".into(),
            "--listen".into(),
            format!("127.0.0.1:{port}"),
            "--tokens".into(),
            dir.join("tokens.json").display().to_string(),
            "--roles".into(),
            dir.join("roles.json").display().to_string(),
            "--manifest".into(),
            format!("{rootdir}/docs/poc/Console_Coordinator_Sprints_v0.json"),
            "--policy".into(),
            format!("{rootdir}/contracts/judgment-policy-v0.json"),
        ],
    };
    if transport == "grpc" {
        coord.args.push("--grpc-listen".into());
        coord.args.push(format!("127.0.0.1:{grpc_port}"));
    }
    coord.start();
    let c = |who: &str, method: &str, path: &str, body: Option<&Value>| {
        http(port, Some(&tok(who)), None, method, path, body).expect("coordinator answered")
    };
    let db = || {
        let mut c2 = cfg.clone();
        c2.dbname(&dbname);
        c2.connect(NoTls).expect("db")
    };
    let counts = || -> Vec<i64> {
        let mut d = db();
        TABLES
            .iter()
            .map(|t| {
                d.query_one(&format!("SELECT count(*) FROM {t}"), &[])
                    .expect("count")
                    .get(0)
            })
            .collect()
    };
    let state = root.join("state");
    let records = || -> Vec<Value> {
        std::fs::read_to_string(ledger.join("records.jsonl"))
            .unwrap_or_default()
            .lines()
            .map(|l| serde_json::from_str(l).expect("record"))
            .collect()
    };
    let settled = |attempt: &str| -> Value {
        let t0 = Instant::now();
        loop {
            if let Some(r) = records().into_iter().find(|r| r["attempt_id"] == attempt)
                && !ledger.join("inflight.json").exists()
            {
                return r;
            }
            assert!(
                t0.elapsed() < Duration::from_secs(60),
                "no record of {attempt}"
            );
            std::thread::sleep(Duration::from_millis(100));
        }
    };
    let deliver = |key: &str, body: &Value| {
        http(
            port,
            Some(&tok("operator")),
            Some(key),
            "POST",
            "/v0/repos/repo-a/roles/development/deliveries",
            Some(body),
        )
        .expect("coordinator answered")
    };
    let dbody = |attempt: &str, generation: u64, session: &str, extra: Value| {
        let mut v = json!({"assignment_id": "A1", "generation": generation,
                           "attempt_id": attempt, "session_id": sid(session), "prompt": "hi"});
        for (k, x) in extra.as_object().expect("obj") {
            v[k] = x.clone();
        }
        v
    };
    let chain_as = |who: &str, generation: u64| {
        c(
            who,
            "GET",
            &format!("/v0/coordinator/assignments/A1/generations/{generation}/chain"),
            None,
        )
    };
    let chain = |generation: u64| {
        let (st, b) = chain_as("operator", generation);
        assert_eq!(st, 200, "{b}");
        b
    };
    let cp_report = |raw: &Value| {
        let seq = raw["seq"].as_u64().expect("seq");
        c(
            "sup",
            "POST",
            "/v0/repos/repo-a/roles/development/checkpoints",
            Some(
                &json!({"seq": seq, "checkpoint_json": serde_json::to_string_pretty(raw).expect("j")}),
            ),
        )
    };
    let local_cp = || -> Value {
        serde_json::from_slice(&std::fs::read(state.join("checkpoint.json")).expect("cp"))
            .expect("cp json")
    };
    // the first-action body of the local after_run checkpoint, as the supervisor sent it
    let fa_body = |cp: &Value| {
        let f = &cp["first_action"];
        json!({"assignment_id": cp["assignment_id"], "generation": cp["generation"],
               "attempt_id": f["attempt_id"], "session_id": cp["session_id"],
               "event_offset": f["event_offset"], "observed_at": f["observed_at"], "kind": f["kind"]})
    };
    let report_done = |attempt: &str| -> Value {
        let t0 = Instant::now();
        loop {
            let s = role.status();
            let r = &s["first_action_report"];
            if r["attempt_id"] == attempt && r["pending"] == false {
                return s;
            }
            assert!(t0.elapsed() < Duration::from_secs(30), "{s}");
            std::thread::sleep(Duration::from_millis(50));
        }
    };
    let link = |ch: &Value, d: &str| -> Value {
        ch["links"]
            .as_array()
            .expect("links")
            .iter()
            .find(|l| l["delivery_id"] == d)
            .cloned()
            .unwrap_or_else(|| panic!("no link {d}: {ch}"))
    };

    if p02 {
        p02_application(port, &tok, &role, &db, &deliver, &dbody, &dir);
        coord.stop();
        let _ = std::fs::remove_dir_all(&dir);
        let _ = admin.batch_execute(&format!("DROP DATABASE IF EXISTS {dbname} WITH (FORCE)"));
        return;
    }
    // the sprint revision and assignment generation 0 of (repo-a, development)
    let s = spec();
    let sd = s["digest"].as_str().expect("digest").to_string();
    assert_eq!(
        c("alice", "POST", "/v0/sprints?mode=executable", Some(&s)).0,
        201
    );
    let (st, b) = c(
        "bob",
        "POST",
        "/v0/sprints/POC-01/revisions/5/semantic-review",
        Some(&json!({"decision": "passed", "reason": "scope ok", "digest": sd})),
    );
    assert_eq!(st, 201, "{b}");
    let assign = |generation: u64, expected: Value| {
        c(
            "assigner",
            "POST",
            "/v0/coordinator/assignments",
            Some(
                &json!({"repo_id": "repo-a", "role": "development", "assignment_id": "A1",
                "generation": generation, "sprint_id": "POC-01", "sprint_revision": 5,
                "task_id": "01-01", "target_sha": SHA1, "expected_current": expected,
                "branch_ref": "refs/heads/feat/a1"}),
            ),
        )
    };
    assert_eq!(assign(0, Value::Null).0, 201);
    if let Some(phase) = p07 {
        replacement(phase, &mut coord, &guard, &tok, &db, &dir, &settled);
        coord.stop();
        drop(guard);
        drop(role);
        std::fs::remove_dir_all(&dir).unwrap();
        admin
            .batch_execute(&format!("DROP DATABASE {dbname} WITH (FORCE)"))
            .unwrap();
        return;
    }
    // 02-05 step 7: the evidence service's record of the assigned branch at the target SHA
    // (trusted input, fixed here): the GitHub basis of every development resume below
    let (st, b) = c(
        "ingest",
        "POST",
        "/v0/coordinator/evidence",
        Some(
            &json!({"evidence_id": "gh-head-1", "repo_id": "repo-a", "kind": "branch_head",
                     "sha": SHA1, "ref": "refs/heads/feat/a1", "source_ref": "fixture://github/head"}),
        ),
    );
    assert_eq!(st, 201, "{b}");
    // the chain of a generation with nothing delivered yet
    let ch = chain(0);
    assert_eq!(
        (
            ch["deliveries"].clone(),
            ch["takeovers"].clone(),
            ch["links"].clone()
        ),
        (json!([]), json!([]), json!([]))
    );
    for (who, st) in [
        ("sup", 403),
        ("alice", 403),
        ("operator-b", 404),
        ("assigner", 200),
    ] {
        assert_eq!(chain_as(who, 0).0, st, "{who}");
    }

    // 1. the whole chain: delivery (verified) → takeover → first action → after_run (claims)
    let (st, d1) = deliver("chn-key-0001", &dbody("a1", 0, "s1", json!({})));
    assert_eq!(st, 201, "{d1}");
    assert_eq!(d1["result"]["outcome"], "accepted", "{d1}");
    let d1_id = d1["delivery_id"].as_str().expect("id").to_string();
    role.wait("a1");
    settled("a1");
    let st1 = report_done("a1");
    assert_eq!(st1["first_action_report"]["result"]["ok"], true, "{st1}");
    let cp1 = local_cp();
    assert_eq!(
        (
            cp1["phase"].as_str(),
            cp1["delivery_id"].as_str(),
            cp1["first_action"]["event_offset"].as_u64(),
            cp1["first_action"]["kind"].as_str(),
            cp1["first_action"]["attempt_id"].as_str()
        ),
        (
            Some("after_run"),
            Some(d1_id.as_str()),
            Some(2),
            Some("tool_use"),
            Some("a1")
        ),
        "{cp1}"
    );
    // the session status's last actual action is that observation (C14), not the run's end
    assert_eq!(
        st1["last_actual_action_at"], cp1["first_action"]["observed_at"],
        "{st1}"
    );
    assert_ne!(st1["last_actual_action_at"], st1["last"]["ended_at"]);
    let ch = chain(0);
    assert_eq!(ch["sprint"]["evidence_level"], "verified");
    assert_eq!(
        (
            ch["sprint"]["revision"].as_u64(),
            ch["sprint"]["digest"].as_str()
        ),
        (Some(5), Some(sd.as_str()))
    );
    assert_eq!(
        ch["sprint"]["sources"].as_array().map(Vec::len),
        s["sources"].as_array().map(Vec::len)
    );
    assert_eq!(ch["assignment"]["evidence_level"], "verified");
    assert_eq!(
        (
            ch["assignment"]["target_sha"].as_str(),
            ch["assignment"]["current"].as_bool(),
            ch["assignment"]["limits"]["total_tokens"].as_u64()
        ),
        (Some(SHA1), Some(true), Some(100_000))
    );
    let d = &ch["deliveries"][0];
    assert_eq!(
        (
            d["delivery_id"].as_str(),
            d["evidence_level"].as_str(),
            d["outcome"].as_str(),
            d["cause"].as_str()
        ),
        (
            Some(d1_id.as_str()),
            Some("verified"),
            Some("accepted"),
            Some("operator")
        ),
        "{d}"
    );
    assert!(
        d["requested_at"].is_string() && d["responded_at"].is_string(),
        "{d}"
    );
    let t = &ch["takeovers"][0];
    assert_eq!(
        (
            t["delivery_id"].as_str(),
            t["seq"].as_u64(),
            t["session_id"].as_str(),
            t["evidence_level"].as_str()
        ),
        (
            Some(d1_id.as_str()),
            Some(1),
            Some(sid("s1").as_str()),
            Some("claim")
        ),
        "{t}"
    );
    assert_eq!(
        t["applied"],
        json!({"sprint_id": "POC-01", "sprint_revision": 5, "spec_digest": sd})
    );
    let f = &ch["first_actions"][0];
    assert_eq!(
        (
            f["attempt_id"].as_str(),
            f["event_offset"].as_u64(),
            f["kind"].as_str(),
            f["source"].as_str(),
            f["delivery_id"].as_str(),
            f["evidence_level"].as_str()
        ),
        (
            Some("a1"),
            Some(2),
            Some("tool_use"),
            Some("report"),
            Some(d1_id.as_str()),
            Some("claim")
        ),
        "{f}"
    );
    assert_eq!(
        ch["checkpoints"]
            .as_array()
            .expect("cps")
            .iter()
            .map(|c| (c["phase"].clone(), c["delivery_id"].clone()))
            .collect::<Vec<_>>(),
        vec![
            (json!("takeover"), json!(d1_id)),
            (json!("after_run"), json!(d1_id))
        ]
    );
    let l = link(&ch, &d1_id);
    assert_eq!(
        (
            l["taken_over"].as_bool(),
            l["takeover_seq"].as_u64(),
            l["first_action"]["source"].as_str(),
            l["first_action_conflict"].as_bool()
        ),
        (Some(true), Some(1), Some("report"), Some(false)),
        "{l}"
    );
    assert_eq!(ch["agent_reports"], json!([]));
    // the same first action again: 200; other content: 409; nothing new either way
    let fa_path = "/v0/repos/repo-a/roles/development/first-actions";
    let before = counts();
    let (st, b) = c("sup", "POST", fa_path, Some(&fa_body(&cp1)));
    assert_eq!(st, 200, "{b}");
    let mut other = fa_body(&cp1);
    other["event_offset"] = json!(3);
    let (st, b) = c("sup", "POST", fa_path, Some(&other));
    assert_eq!(
        (st, b["rejections"][0]["code"].as_str()),
        (409, Some("EVENT_CONTENT_CONFLICT")),
        "{b}"
    );
    assert_eq!(counts(), before);

    // 2. a request alone is never a takeover: the supervisor refuses the delivery (no model
    //    credential); the chain shows the delivery without a takeover
    std::fs::rename(root.join("cred/oauth_token"), root.join("cred/oauth.away")).expect("mv");
    let (st, d2) = deliver("chn-key-0002", &dbody("a2", 0, "s9", json!({})));
    std::fs::rename(root.join("cred/oauth.away"), root.join("cred/oauth_token")).expect("mv");
    assert_eq!(
        (st, d2["result"]["outcome"].as_str()),
        (201, Some("refused")),
        "{d2}"
    );
    let d2_id = d2["delivery_id"].as_str().expect("id").to_string();
    let ch = chain(0);
    assert_eq!(ch["takeovers"].as_array().map(Vec::len), Some(1));
    let l = link(&ch, &d2_id);
    assert_eq!(
        (l["taken_over"].as_bool(), l["first_action"].clone()),
        (Some(false), Value::Null),
        "{l}"
    );
    // a takeover naming it, none, an unknown one or one already taken over: 409, no row
    let crafted = |delivery: Value, generation: u64| {
        let mut cp = local_cp();
        cp["seq"] = json!(cp["seq"].as_u64().expect("seq") + 1);
        cp["phase"] = json!("takeover");
        cp["session_id"] = json!("s-crafted");
        cp["generation"] = json!(generation);
        cp["first_action"] = Value::Null;
        cp["delivery_id"] = delivery;
        cp
    };
    let before = counts();
    for (delivery, code) in [
        (json!(d2_id), "DELIVERY_MISMATCH"),
        (Value::Null, "DELIVERY_REQUIRED"),
        (json!("D-unknown"), "DELIVERY_MISMATCH"),
        (json!(d1_id), "DELIVERY_MISMATCH"),
    ] {
        let (st, b) = cp_report(&crafted(delivery.clone(), 0));
        assert_eq!(
            (st, b["rejections"][0]["code"].as_str()),
            (409, Some(code)),
            "{delivery} {b}"
        );
    }
    assert_eq!(counts(), before, "refused takeovers leave no row");

    // 3. a run without an action (an assistant event without content, a text event before
    //    `init`): the after_run says `none`, nothing is recorded, never offset 0
    let (st, d3) = deliver(
        "chn-key-0003",
        &dbody("a3", 0, "s9", json!({"prompt": "PRE"})),
    );
    assert_eq!(
        (
            st,
            d3["result"]["op"].as_str(),
            d3["result"]["outcome"].as_str()
        ),
        (201, Some("reconnect"), Some("accepted")),
        "{d3}"
    );
    let d3_id = d3["delivery_id"].as_str().expect("id").to_string();
    role.wait("a3");
    settled("a3");
    assert_eq!(local_cp()["first_action"], "none");
    let ch = chain(0);
    assert_eq!(ch["first_actions"].as_array().map(Vec::len), Some(1));
    assert_eq!(link(&ch, &d3_id)["first_action"], "none");
    // C1: the delivery named session s9; the reconnect resumed the checkpoint's session s1, and
    // the takeover records that session (never the delivery's or a logical name)
    let t3 = ch["takeovers"]
        .as_array()
        .expect("t")
        .iter()
        .find(|t| t["delivery_id"] == d3_id.as_str())
        .cloned()
        .expect("takeover of d3");
    assert_eq!(t3["session_id"], sid("s1"), "{t3}");
    assert_eq!(d3["session_id"], sid("s9"));
    assert_eq!(link(&ch, &d3_id)["taken_over"], true);
    // the last actual action is still the one of a1
    assert_eq!(
        role.status()["last_actual_action_at"],
        cp1["first_action"]["observed_at"]
    );

    // 4. a newer generation: a delivery of the older one is never the newer one's takeover; a
    //    delivery of the newer one is
    assert_eq!(
        assign(1, json!({"assignment_id": "A1", "generation": 0})).0,
        201
    );
    let before = counts();
    let (st, b) = deliver("chn-key-0010", &dbody("a10", 0, "s9", json!({})));
    assert_eq!(
        (st, b["rejections"][0]["code"].as_str()),
        (409, Some("STALE_ASSIGNMENT")),
        "{b}"
    );
    let (st, b) = cp_report(&crafted(json!(d3_id), 1));
    assert_eq!(
        (st, b["rejections"][0]["code"].as_str()),
        (409, Some("DELIVERY_MISMATCH")),
        "{b}"
    );
    assert_eq!(counts(), before);
    let (st, d4) = deliver(
        "chn-key-0004",
        &dbody(
            "a4",
            1,
            "s2",
            json!({"new_session": true, "prompt": "TEXT"}),
        ),
    );
    assert_eq!(
        (
            st,
            d4["result"]["decision"].as_str(),
            d4["result"]["op"].as_str()
        ),
        (201, Some("stale_generation"), Some("start")),
        "{d4}"
    );
    let d4_id = d4["delivery_id"].as_str().expect("id").to_string();
    role.wait("a4");
    settled("a4");
    report_done("a4");
    let ch1 = chain(1);
    assert_eq!(ch1["assignment"]["current"], true);
    assert_eq!(chain(0)["assignment"]["current"], false);
    assert_eq!(
        ch1["deliveries"]
            .as_array()
            .expect("d")
            .iter()
            .map(|d| d["delivery_id"].clone())
            .collect::<Vec<_>>(),
        vec![json!(d4_id)]
    );
    assert_eq!(ch1["takeovers"][0]["delivery_id"], d4_id.as_str());
    assert_eq!(ch1["takeovers"][0]["session_id"], sid("s2"));
    assert_eq!(
        (
            ch1["first_actions"][0]["kind"].as_str(),
            ch1["first_actions"][0]["event_offset"].as_u64()
        ),
        (Some("text"), Some(2))
    );
    let ch0 = chain(0);
    assert_eq!(ch0["deliveries"].as_array().map(Vec::len), Some(3));
    assert_eq!(ch0["takeovers"].as_array().map(Vec::len), Some(2));

    // 5. the first-action report is lost (the supervisor cannot read its coordinator
    //    credential at that moment): the run goes on and its after_run fills the record
    let (st, d5) = deliver(
        "chn-key-0005",
        &dbody("a5", 1, "s9", json!({"prompt": "LATEACT"})),
    );
    assert_eq!(
        (st, d5["result"]["outcome"].as_str()),
        (201, Some("accepted")),
        "{d5}"
    );
    let d5_id = d5["delivery_id"].as_str().expect("id").to_string();
    let t0 = Instant::now();
    loop {
        let n: i64 = db()
            .query_one(
                "SELECT count(*) FROM role_takeovers WHERE delivery_id = $1",
                &[&d5_id],
            )
            .expect("q")
            .get(0);
        if n == 1 {
            break;
        }
        assert!(t0.elapsed() < Duration::from_secs(10), "no takeover of d5");
        std::thread::sleep(Duration::from_millis(20));
    }
    let token = root.join("cred/coordinator_token");
    std::fs::rename(&token, root.join("cred/coordinator_token.away")).expect("mv");
    let s5 = report_done("a5");
    std::fs::rename(root.join("cred/coordinator_token.away"), &token).expect("mv");
    assert_eq!(s5["first_action_report"]["result"]["ok"], false, "{s5}");
    assert!(s5["running"].is_object(), "the run goes on: {s5}");
    role.wait("a5");
    settled("a5");
    let cp5 = local_cp();
    let ch1 = chain(1);
    let l = link(&ch1, &d5_id);
    assert_eq!(
        (
            l["first_action"]["source"].as_str(),
            l["first_action"]["kind"].as_str(),
            l["first_action"]["event_offset"].as_u64()
        ),
        (Some("checkpoint"), Some("tool_use"), Some(2)),
        "{l}"
    );
    // the late report of the same action: 200, nothing new
    let before = counts();
    let (st, b) = c("sup", "POST", fa_path, Some(&fa_body(&cp5)));
    assert_eq!(st, 200, "{b}");
    assert_eq!(counts(), before);

    // 6. the coordinator restarts: the chain is the same
    let both = (chain(0), chain(1));
    coord.stop();
    coord.start();
    assert_eq!((chain(0), chain(1)), both);

    // 7. review fe924b7 I-2: the re-query of a delivery without a recorded request digest (the
    //    coordinator stopped before transaction 2) never counts the supervisor's stored answer
    //    as accepted. The delivery as transaction 1 left it (test fixture, older than 120 s);
    //    the supervisor holds an accepted attempt under its attempt id.
    let b6 = dbody("a6", 1, "s9", json!({}));
    db().execute(
        "INSERT INTO role_deliveries (delivery_id, repo_id, role, request_id, body, assignment_id,
             generation, attempt_id, session_id, logical_name, coordinator_record, target_sha,
             requested_by, requested_at)
         VALUES ('D-nodigest', 'repo-a', 'development', 'chn-key-0006', $1, 'A1', 1, 'a6', 's9',
                 'repo-a-development', $2, $3, 'operator', now() - interval '10 minutes')",
        &[
            &b6,
            &json!({"generation": 1, "assignment_id": "A1", "sprint_id": "POC-01",
                    "sprint_revision": 5, "spec_digest": sd, "image_digest": "sha256:img",
                    "profile_id": "dev-profile", "profile_revision": 1, "task_id": "01-01",
                    "limits": {"elapsed_seconds": 3600, "total_tokens": 100000}}),
            &SHA1,
        ],
    )
    .expect("fixture");
    let direct = |attempt: &str, extra: Value| {
        let mut v = json!({"attempt_id": attempt, "prompt": "hi", "target_sha": SHA1,
            "coordinator": {"generation": 1, "assignment_id": "A1", "sprint_id": "POC-01",
                "sprint_revision": 5, "spec_digest": sd, "image_digest": "sha256:img",
                "profile_id": "dev-profile", "profile_revision": 1},
            "limits": {"timeout_ms": 20_000, "billable_room": 100_000, "cache_read_room": 100_000,
                       "grace_ms": 1_000}});
        for (k, x) in extra.as_object().expect("obj") {
            v[k] = x.clone();
        }
        v
    };
    let (st, b) = role.call(
        "POST",
        "/v0/role/reconnect",
        &direct("a6", json!({"delivery_id": "D-nodigest"})),
    );
    assert_eq!(st, 202, "{b}");
    role.wait("a6");
    let (st, d6) = deliver("chn-key-0006", &b6);
    assert_eq!(st, 200, "{d6}");
    let r = &d6["result"];
    assert_eq!(
        (
            r["n"].as_u64(),
            r["outcome"].as_str(),
            r["requeried"].as_bool()
        ),
        (Some(1), Some("unknown"), Some(true)),
        "{d6}"
    );
    assert!(
        r["reasons"][0]
            .as_str()
            .is_some_and(|x| x.contains("no recorded request digest")),
        "{d6}"
    );

    // 8. a start sent to the supervisor without a delivery (the 02-04 host caller's path): the
    //    coordinator refuses its takeover, nothing runs and no row is written
    let before = counts();
    let (st, b) = role.call(
        "POST",
        "/v0/role/start",
        &direct("a7", json!({"session_id": "s7"})),
    );
    assert_eq!(st, 202, "{b}");
    let s7 = role.wait("a7");
    assert_eq!(
        (
            s7["last"]["spawned"].as_bool(),
            s7["last"]["stop"].as_str(),
            s7["last"]["central_refusal"]["coordinator_answer"]["rejections"][0]["code"].as_str()
        ),
        (
            Some(false),
            Some("CentralRefused"),
            Some("DELIVERY_REQUIRED")
        ),
        "{s7}"
    );
    assert_eq!(counts(), before);
    assert!(!state.join("runs/a7/stdout.jsonl").exists());

    // every takeover has its delivery; deliveries without a takeover are visible as such
    let mut d = db();
    let n: i64 = d
        .query_one(
            "SELECT count(*) FROM role_checkpoints c WHERE c.phase = 'takeover'
               AND NOT EXISTS (SELECT 1 FROM role_takeovers t WHERE t.repo_id = c.repo_id
                                 AND t.role = c.role AND t.seq = c.seq)",
            &[],
        )
        .expect("q")
        .get(0);
    assert_eq!(n, 0, "a stored takeover without its delivery link");
    let n: i64 = d
        .query_one("SELECT count(*) FROM role_takeovers", &[])
        .expect("q")
        .get(0);
    // a1, a3, a4, a5, a6
    assert_eq!(n, 5);
    drop(d);
    coord.stop();
    let _ = std::fs::remove_dir_all(&dir);
    let _ = admin.batch_execute(&format!("DROP DATABASE IF EXISTS {dbname} WITH (FORCE)"));
}

fn p02_application(
    port: u16,
    tok: &impl Fn(&str) -> String,
    role: &Role,
    db: &impl Fn() -> postgres::Client,
    deliver: &impl Fn(&str, &Value) -> (u16, Value),
    dbody: &impl Fn(&str, u64, &str, Value) -> Value,
    dir: &std::path::Path,
) {
    let post = |actor: &str, path: &str, body: &Value| {
        http(port, Some(&tok(actor)), None, "POST", path, Some(body)).expect("response")
    };
    let register = |candidate: &Value, key: &str| {
        let reply = http(
            port,
            Some(&tok("alice")),
            Some(key),
            "POST",
            "/v0/sprints?mode=executable",
            Some(candidate),
        )
        .expect("registered");
        assert_eq!(reply.0, 201, "{reply:?}");
    };
    let approve = |candidate: &Value| {
        let reply = post(
            "bob",
            &format!(
                "/v0/sprints/POC-01/revisions/{}/semantic-review",
                candidate["revision"]
            ),
            &json!({"decision":"passed","reason":"P02","digest":candidate["digest"]}),
        );
        assert_eq!(reply.0, 201, "{reply:?}");
    };
    let assign = |revision: u64, generation: u64, sha: &str, previous: Value| {
        let reply = post(
            "assigner",
            "/v0/coordinator/assignments",
            &json!({
                "repo_id":"repo-a","role":"development","assignment_id":"A1",
                "generation":generation,"sprint_id":"POC-01","sprint_revision":revision,
                "task_id":"01-01","target_sha":sha,"expected_current":previous
            }),
        );
        assert_eq!(reply.0, 201, "{reply:?}");
    };
    let ingest = |id: &str, kind: &str, mut fields: Value| {
        fields["repo_id"] = json!("repo-a");
        fields["evidence_id"] = json!(id);
        fields["kind"] = json!(kind);
        let reply = post("ingest", "/v0/coordinator/evidence", &fields);
        assert_eq!(reply.0, 201, "{reply:?}");
    };
    let judge = |id: &str| {
        let reply = post(
            "judge",
            "/v0/coordinator/judgments",
            &json!({
                "repo_id":"repo-a","sprint_id":"POC-01","task_id":"01-01","judgment_id":id
            }),
        );
        assert_eq!(reply.0, 201, "{reply:?}");
        println!("P02 {id}: {}", reply.1);
        reply.1
    };
    let completion_evidence = |tag: &str, sha2: &str, merge: &str| {
        for (id, kind, fields) in [
            (
                "ci",
                "ci_run",
                json!({"sha":sha2,"conclusion":"success","source_ref":"p02-ci"}),
            ),
            (
                "review",
                "review",
                json!({"sha":sha2,"reviewer":"r","author":"a","state":"approved","source_ref":"p02-pr"}),
            ),
            (
                "merge",
                "merge",
                json!({"head_sha":sha2,"merged_sha":merge,"source_ref":"p02-pr"}),
            ),
            (
                "main",
                "main_ci",
                json!({"sha":merge,"conclusion":"success","source_ref":"p02-main"}),
            ),
            (
                "output",
                "output",
                json!({"sha":sha2,"task_id":"01-01","artifact_id":"01-01-output","ref":"p02-output"}),
            ),
            (
                "followups",
                "followups",
                json!({"sha":merge,"task_id":"01-01","accepted":true,"ref":"p02-ledger"}),
            ),
        ] {
            ingest(&format!("{tag}-{id}"), kind, fields);
        }
    };
    let dependent = |revision: u64, generation: u64| {
        post(
            "assigner",
            "/v0/coordinator/assignments",
            &json!({
                "repo_id":"repo-a","role":"development","assignment_id":"P02-DEPENDENT",
                "generation":0,"sprint_id":"POC-01","sprint_revision":revision,
                "task_id":"01-02","target_sha":"3".repeat(40),
                "expected_current":{"assignment_id":"A1","generation":generation}
            }),
        )
    };
    let mut v1 = spec();
    v1["sources"] = json!([{"kind":"provided_document","ref":"p02-source", "revision":"r1",
        "digest":digest("contract-1"),"observed_at":null}]);
    v1["digest"] = json!(ieo_spec::spec_digest(&v1));
    register(&v1, "p02-register-v1");
    approve(&v1);
    assign(5, 0, SHA1, Value::Null);
    let v1_delivery = deliver(
        "p02-deliver-v1",
        &dbody("p02-v1", 0, "p02-first", json!({})),
    );
    assert_eq!(
        v1_delivery.1["result"]["outcome"], "accepted",
        "{v1_delivery:?}"
    );
    role.wait("p02-v1");
    completion_evidence("v1", SHA1, &"5".repeat(40));
    assert_eq!(judge("p02-v1-previously-accepted")["outcome"], "accepted");
    let mut v2 = v1.clone();
    v2["revision"] = json!(6);
    v2["sources"][0]["revision"] = json!("r2");
    v2["sources"][0]["digest"] = json!(digest("contract-2"));
    v2["tasks"][0]["verification"] = json!("contract-v2");
    v2["digest"] = json!(ieo_spec::spec_digest(&v2));
    ingest(
        "p02-change",
        "document_change",
        json!({
            "sprint_id":"POC-01","task_id":"01-01","revision":6,"digest":v2["digest"],
            "source_ref":"p02-source","previous_source_digest":v1["sources"][0]["digest"],
            "source_digest":v2["sources"][0]["digest"],"required_check":"contract-v2"
        }),
    );
    let blocked = dependent(5, 0);
    assert_eq!(blocked.0, 409, "{blocked:?}");
    assert_eq!(
        blocked.1["rejections"][0]["code"], "PREREQUISITE_UNMET",
        "{blocked:?}"
    );
    println!("P02 dependent while held: {}", blocked.1);
    let old = deliver("p02-held-v1", &dbody("p02-held", 0, "p02-first", json!({})));
    assert_eq!(old.0, 409, "{old:?}");
    assert_eq!(old.1["code"], "DOCUMENT_CHANGE_PENDING");
    register(&v2, "p02-register-v2");
    approve(&v2);
    let sha2 = "2".repeat(40);
    let merge = "4".repeat(40);
    assign(6, 1, &sha2, json!({"assignment_id":"A1","generation":0}));
    let mut late: Value = serde_json::from_str(include_str!(
        "../../../docs/poc/reports/contract_examples/development_progress.json"
    ))
    .expect("report fixture");
    for (field, value) in [
        ("event_id", json!("p02-real-late")),
        ("sprint_id", json!("POC-01")),
        ("sprint_revision", json!(5)),
        ("task_id", json!("01-01")),
        ("repo_id", json!("repo-a")),
        ("assignment_id", json!("A1")),
        ("generation", json!(0)),
    ] {
        late[field] = value;
    }
    late["body"]["target_sha"] = json!(SHA1);
    let (status, late) = post("dev", "/v0/agent/reports", &late);
    assert_eq!(status, 202, "{late}");
    assert_eq!(late["disposition"], "preserved_late");
    assert_eq!(late["counts_for_current_judgment"], false);
    println!("P02 late v1: {late}");
    completion_evidence("v2", &sha2, &merge);
    let result = judge("p02-no-delivery");
    assert_eq!(result["outcome"], "not_accepted");
    assert_eq!(result["facts"]["document_applied"], false);
    let completed = || -> i64 {
        db().query_one("SELECT count(*) FROM events WHERE report_type='coordinator_verdict' AND report->>'operational_state'='완료' AND report->>'sprint_revision'='6'", &[])
            .expect("completion events").get(0)
    };
    assert_eq!(completed(), 0);
    let (_, delivery) = deliver(
        "p02-deliver-v2",
        &dbody("p02-v2", 1, "p02-second", json!({"new_session":true})),
    );
    assert_eq!(delivery["result"]["outcome"], "accepted", "{delivery}");
    role.wait("p02-v2");
    let applied: Value = db().query_one(
        "SELECT c.checkpoint->'applied_document' FROM role_takeovers t JOIN role_checkpoints c
         ON (c.repo_id,c.role,c.seq)=(t.repo_id,t.role,t.seq) WHERE t.delivery_id=$1 AND t.generation=1",
        &[&delivery["delivery_id"].as_str().expect("delivery ID")],
    ).expect("durable authenticated application").get(0);
    assert_eq!(applied, v2);
    println!(
        "P02 published/received/applied revision {} digest {}",
        v2["revision"], v2["digest"]
    );
    let result = judge("p02-applied-no-check");
    assert_eq!(result["facts"]["document_applied"], true);
    assert_eq!(result["outcome"], "not_accepted");
    let check = |id: &str, delivery: &Value, document: &Value, expected: bool| {
        use ieo_evidence::record::{Expected, SessionMode};
        use ieo_evidence::run::{RunSpec, execute};
        let input = dir.join(format!("{id}.json"));
        std::fs::write(&input, document.to_string())
            .expect("export applied document for collector");
        let run = execute(&RunSpec {
            task_id: "01-01".into(), attempt_id: id.into(), command_id: "contract-v2".into(),
            role: "coordinator".into(), retry_of: None, cwd: dir.to_path_buf(),
            argv: vec!["/bin/sh".into(), "-c".into(),
                r#"if /usr/bin/grep -Fq '"verification":"contract-v2"' "$1"; then printf 'P02-CONTRACT-PASS\n'; else exit 1; fi"#.into(),
                "contract-v2".into(), input.display().to_string()],
            env_allow: vec![], timeout: Some(Duration::from_secs(5)), grace: Duration::from_secs(1),
            model_request: false, session_mode: SessionMode::Unknown, resume_base: None,
            required_artifacts: vec![], required_markers: vec!["P02-CONTRACT-PASS".into()],
            expected: Expected::Success, out_root: dir.join("checks"), secrets: vec![],
            child_transcripts: Default::default(),
        }).expect("collector run");
        let record = serde_json::to_value(run).expect("record");
        assert_eq!(
            record["judgment"]["counts_as_success"], expected,
            "{record}"
        );
        println!("P02 collector {id}: {}", record["judgment"]);
        ingest(
            id,
            "run_record",
            json!({"sha":sha2,"source_ref":"contract-v2",
            "application_delivery_id":delivery,"record":record}),
        );
    };
    check(
        "wrong-generation-check",
        &v1_delivery.1["delivery_id"],
        &applied,
        true,
    );
    assert_eq!(
        judge("p02-wrong-generation-check")["outcome"],
        "not_accepted"
    );
    check(
        "failed-required-check",
        &delivery["delivery_id"],
        &v1,
        false,
    );
    assert_eq!(judge("p02-check-failed")["outcome"], "not_accepted");
    assert_eq!(completed(), 0);
    check(
        "passed-required-check",
        &delivery["delivery_id"],
        &applied,
        true,
    );
    assert_eq!(judge("p02-accepted")["outcome"], "accepted");
    assert_eq!(completed(), 1);
    assert_eq!(dependent(6, 1).0, 201);
}

fn expire_review(db: &mut postgres::Client) {
    db.batch_execute(
        "BEGIN;
        ALTER TABLE review_transitions DISABLE TRIGGER review_transitions_append_only;
        UPDATE review_transitions SET recorded_at=clock_timestamp()-interval '61 minutes';
        ALTER TABLE review_transitions ENABLE TRIGGER review_transitions_append_only; COMMIT;",
    )
    .unwrap();
}

fn replacement(
    phase: &str,
    coord: &mut Coord,
    guard: &Role,
    tok: &impl Fn(&str) -> String,
    db: &impl Fn() -> postgres::Client,
    dir: &Path,
    settled: &impl Fn(&str) -> Value,
) {
    let port = coord.port;
    let post = |who: &str, path: &str, key: Option<&str>, body: &Value| {
        http(port, Some(&tok(who)), key, "POST", path, Some(body)).expect("HTTP response")
    };
    let assign = |id: &str, generation: i64| {
        post(
            "assigner",
            "/v0/coordinator/assignments",
            None,
            &json!({
        "repo_id":"repo-a","role":"guardrail","assignment_id":id,"generation":generation,
        "sprint_id":"POC-01","sprint_revision":5,"task_id":"01-01","target_sha":SHA1,"expected_current":null}),
        )
    };
    let transition =
        |body: &Value| post("assigner", "/v0/coordinator/review-transitions", None, body);
    let deliver = |key: &str, body: &Value| {
        post(
            "operator",
            "/v0/repos/repo-a/roles/guardrail/deliveries",
            Some(key),
            body,
        )
    };
    let observed = |attempt: &str| {
        let status = guard.wait(attempt);
        assert_eq!(status["last"]["exit_code"], 0);
        assert_eq!(settled(attempt)["attempt_id"], attempt);
    };
    let cp_path = dir.join("guard/state/checkpoint.json");
    let cp = || serde_json::from_slice::<Value>(&std::fs::read(&cp_path).unwrap()).unwrap();
    assert_eq!(assign("G1", 0).0, 201);
    let mut event = json!({"event_id":"submit","action":"submit","repo_id":"repo-a","sprint_id":"POC-01","task_id":"01-01",
        "head_sha":SHA1,"pull_request":7,"assignment_id":"G1","generation":0});
    let before_submit = matches!(phase, "pre_open" | "post_open");
    if !before_submit {
        assert_eq!(transition(&event).0, 201);
    }
    let request = |name: &str, generation: i64| {
        json!({"assignment_id":"G1","generation":generation,
        "attempt_id":name,"session_id":sid(name),"prompt":"synthetic review","new_session":true})
    };
    if matches!(phase, "final_approved" | "final_departed") {
        let report = common::report("guardrail", "before-fence", "G1", 0, "01-01", SHA1);
        assert_eq!(post("gr", "/v0/agent/reports", None, &report).0, 202);
        let key = "p07-final-check";
        let body = request("final-check", 0);
        let operator = tok("operator");
        let send = body.clone();
        let (tx, rx) = std::sync::mpsc::channel();
        *guard.pause_status.lock().unwrap() = Some(tx.clone());
        let pending = std::thread::spawn(move || {
            http(
                port,
                Some(&operator),
                Some(key),
                "POST",
                "/v0/repos/repo-a/roles/guardrail/deliveries",
                Some(&send),
            )
            .expect("delivery")
        });
        // Respond to first comparison, budget admission and second comparison.
        // Hold the last status read before the coordinator locks the facts.
        let status = || {
            rx.recv_timeout(Duration::from_secs(5))
                .expect("guard status")
        };
        for _ in 0..3 {
            let req = status();
            *guard.pause_status.lock().unwrap() = Some(tx.clone());
            Role::respond(&guard.svc, req);
        }
        let last = status();
        let delivery:String=db().query_one(
            "SELECT delivery_id FROM role_deliveries d
             WHERE request_id='p07-final-check' AND EXISTS (SELECT FROM history h
                 WHERE h.action='guardrail.budget_admitted' AND h.subject->>'delivery_id'=d.delivery_id)
               AND NOT EXISTS (SELECT FROM role_delivery_results r WHERE r.delivery_id=d.delivery_id)",&[]
        ).unwrap().get(0);
        let (reason, correction) = if phase == "final_approved" {
            event["event_id"] = json!("close");
            event["action"] = json!("approve");
            event["report_id"] = json!("before-fence");
            event["report_revision"] = json!(1);
            let done = transition(&event);
            assert_eq!(done.1["approved_head"], SHA1, "{done:?}");
            (
                "the current review phase does not authorize this delivery",
                "check the review phase and target generation before delivery",
            )
        } else {
            let branch = post(
                "ingest",
                "/v0/coordinator/evidence",
                None,
                &json!({
                    "repo_id":"repo-a","kind":"branch_head","evidence_id":"departed",
                    "ref":"refs/heads/feat/a1","sha":common::SHA2,"source_ref":"fixture/head"
                }),
            );
            assert_eq!(branch.0, 201, "{branch:?}");
            (
                "a retired review generation cannot receive work",
                "issue a new review generation before delivery",
            )
        };
        Role::respond(&guard.svc, last);
        let first = pending.join().unwrap();
        assert_eq!(first.0, 201, "{first:?}");
        assert_eq!(first.1["delivery_id"], delivery);
        assert_eq!(first.1["result"]["outcome"], "not_called", "{first:?}");
        assert!(
            first.1["result"]["sent_sha256"].is_null() && first.1["result"]["supervisor"].is_null()
        );
        coord.stop();
        coord.start();
        let replay = deliver(key, &body);
        assert_eq!(replay.0, 200, "{replay:?}");
        assert_eq!(replay.1["delivery_id"], delivery);
        assert_eq!(replay.1["result"], first.1["result"]);
        let refused = deliver("p07-final-new", &request("separate-attempt", 0));
        assert_eq!(refused.0, 409, "{refused:?}");
        assert_eq!(
            refused.1,
            json!({"rejections":[{"code":"STALE_ASSIGNMENT","field":"generation",
            "message":reason,"correction":correction,"retryable_after_edit":true}]})
        );
        let row=db().query_one("SELECT (SELECT count(*) FROM role_deliveries),
              (SELECT count(*) FROM role_delivery_results), reasons FROM role_delivery_results WHERE delivery_id=$1", &[&delivery]).unwrap();
        let starts = guard.starts.load(std::sync::atomic::Ordering::SeqCst);
        let why = row.get::<_, Value>(2);
        assert_eq!(
            (row.get::<_, i64>(0), row.get::<_, i64>(1), starts),
            (1, 1, 0)
        );
        assert_eq!(why, first.1["result"]["reasons"]);
        println!(
            "P07 R56-2 phase={phase} status=201 outcome=not_called replay=200 same_id=true new=409 rows=1 results=1 starts={starts} reasons={why}"
        );
        assert_eq!(
            why,
            json!([format!("final delivery fence closed: {reason}"), correction])
        );
        return;
    }
    if phase == "pending_departed" {
        let mut responses = Vec::new();
        for (id, sha) in [
            ("away", Some(common::SHA2)),
            ("back", Some(SHA1)),
            ("restart", None),
        ] {
            if let Some(sha) = sha {
                let branch = post(
                    "ingest",
                    "/v0/coordinator/evidence",
                    None,
                    &json!({
                        "repo_id":"repo-a","kind":"branch_head","evidence_id":id,
                        "ref":"refs/heads/feat/a1","sha":sha,"source_ref":id
                    }),
                );
                assert_eq!(branch.0, 201, "{branch:?}");
            } else {
                coord.stop();
                coord.start();
            }
            let stale = deliver(&format!("departed-{id}"), &request(id, 0));
            let rows=db().query_one("SELECT count(*) FROM role_deliveries WHERE assignment_id='G1' AND generation=0",&[]).unwrap().get::<_,i64>(0);
            let starts = guard.starts.load(std::sync::atomic::Ordering::SeqCst);
            println!(
                "P07 R54-2 step={id} status={} rows={rows} starts={starts} response={}",
                stale.0, stale.1
            );
            assert_eq!((stale.0, rows, starts), (409, 0, 0));
            responses.push(stale.1);
        }
        for body in responses {
            assert_eq!(
                body,
                json!({"rejections":[{
                    "code":"STALE_ASSIGNMENT",
                    "field":"generation",
                    "message":"a retired review generation cannot receive work",
                    "correction":"issue a new review generation before delivery",
                    "retryable_after_edit":true
                }]})
            );
        }
        return;
    }
    if matches!(
        phase,
        "reverse_claimed" | "reverse_action" | "reverse_unclaimed"
    ) {
        let unclaimed = phase == "reverse_unclaimed";
        let claimed = phase == "reverse_claimed";
        let (tx, rx) = std::sync::mpsc::channel();
        *guard.pause_status.lock().unwrap() = Some(tx);
        let mut d1 = request("requested-first", 0);
        let mut d2 = request("requested-second", 0);
        if claimed {
            d1["prompt"] = json!("WAITACT");
        } else if !unclaimed {
            d2["prompt"] = json!("NOACT");
        }
        let operator = tok("operator");
        let pending = std::thread::spawn(move || {
            http(
                port,
                Some(&operator),
                Some("p07-request-first"),
                "POST",
                "/v0/repos/repo-a/roles/guardrail/deliveries",
                Some(&d1),
            )
            .expect("D1 response")
        });
        let paused = rx
            .recv_timeout(Duration::from_secs(5))
            .expect("D1 status after commit");
        assert_eq!(
            db().query_one(
                "SELECT attempt_id FROM role_deliveries WHERE role='guardrail'",
                &[]
            )
            .unwrap()
            .get::<_, String>(0),
            "requested-first"
        );
        let second = deliver("p07-request-second", &d2);
        assert_eq!(second.1["result"]["outcome"], "accepted", "{second:?}");
        observed("requested-second");
        assert_eq!(cp()["phase"], "after_run");
        if unclaimed {
            // The supervisor accepts D1, but its asynchronous takeover fails.
            db().batch_execute(
                "CREATE FUNCTION refuse_takeover() RETURNS trigger LANGUAGE plpgsql AS
                $$ BEGIN RAISE EXCEPTION 'fixture takeover refused'; END $$;
                CREATE TRIGGER refuse_takeover BEFORE INSERT ON role_takeovers
                FOR EACH ROW EXECUTE FUNCTION refuse_takeover();",
            )
            .unwrap();
        }
        Role::respond(&guard.svc, paused);
        let first = pending.join().unwrap();
        assert_eq!(first.1["result"]["outcome"], "accepted", "{first:?}");
        let marker = dir.join(format!("cum-{}", sid("requested-first")));
        if claimed {
            let start = Instant::now();
            while !marker.exists() {
                assert!(
                    start.elapsed() < Duration::from_secs(10),
                    "D1 did not start"
                );
                std::thread::sleep(Duration::from_millis(10));
            }
            assert_eq!(cp()["phase"], "takeover");
        } else if unclaimed {
            assert_eq!(guard.wait("requested-first")["last"]["spawned"], false);
            settled("requested-first");
            assert!(!marker.exists());
        } else {
            observed("requested-first");
        }
        let rows = db()
            .query(
                "SELECT d.attempt_id,coalesce(t.seq,0),a.attempt_id IS NOT NULL FROM role_deliveries d
            LEFT JOIN role_takeovers t USING(delivery_id)
            LEFT JOIN role_first_actions a ON a.attempt_id=d.attempt_id AND a.current_assignment
            WHERE d.role='guardrail' ORDER BY d.seq",
                &[],
            )
            .unwrap();
        let order: Vec<(String, i64, bool)> = rows
            .iter()
            .map(|r| (r.get(0), r.get(1), r.get(2)))
            .collect();
        assert_eq!(
            order,
            [
                (
                    "requested-first".into(),
                    if unclaimed { 0 } else { 3 },
                    !claimed && !unclaimed
                ),
                ("requested-second".into(), 1, claimed || unclaimed)
            ]
        );
        expire_review(&mut db());
        event["event_id"] = json!("reverse-expiry");
        event["action"] = json!("timeout");
        let expiry = transition(&event);
        if claimed {
            std::fs::write(
                dir.join(format!("cum-{}-release", sid("requested-first"))),
                b"release",
            )
            .unwrap();
            observed("requested-first");
        }
        assert_eq!(expiry.0, 201, "{expiry:?}");
        assert_eq!(expiry.1["replacement_candidate"], true);
        coord.stop();
        coord.start();
        assert_eq!(transition(&event), (200, expiry.1.clone()));
        let expected = if unclaimed {
            "Unclaimed"
        } else if claimed {
            "Claimed"
        } else {
            "InProgress"
        };
        println!(
            "P07 requests=D1,D2 takeovers=D2@1,D1@{} current_action={} expiry={} replay=200",
            order[0].1, order[0].2, expiry.1["review_activity"]
        );
        assert_eq!(expiry.1["review_activity"], expected, "{order:?}");
        return;
    }
    if matches!(phase, "takeover_first" | "revoke_first") {
        event["event_id"] = json!("expire");
        event["action"] = json!("timeout");
        let assigner = tok("assigner");
        let expiry = || {
            http(
                port,
                Some(&assigner),
                None,
                "POST",
                "/v0/coordinator/review-transitions",
                Some(&event),
            )
            .unwrap()
        };
        guard_race(phase == "takeover_first", guard, db, dir, expiry);
        return;
    }
    let first = deliver("p07-first", &request("original", 0));
    assert_eq!(first.1["result"]["outcome"], "accepted", "{first:?}");
    observed("original");
    assert_eq!(cp()["phase"], "after_run");
    if before_submit {
        if phase == "post_open" {
            let mut open = event.clone();
            open["action"] = json!("open");
            open["assignment_id"] = json!("A1");
            open["event_id"] = json!("bind");
            let bound = transition(&open);
            assert_eq!(bound.0, 201, "{bound:?}");
        }
        coord.stop();
        coord.start();
        let issue = |id, generation| {
            post(
                "assigner",
                "/v0/coordinator/assignments",
                None,
                &json!({"repo_id":"repo-a","role":"guardrail","assignment_id":id,"generation":generation,
            "sprint_id":"POC-01","sprint_revision":5,"task_id":"01-01","target_sha":SHA1,
            "expected_current":{"assignment_id":"G1","generation":0}}),
            )
        };
        let incompatible = issue("G2", 0);
        assert_eq!(incompatible.0, 409, "{phase} {incompatible:?}");
        assert_eq!(
            db().query_one(
                "SELECT issued FROM task_attempts WHERE role='guardrail'",
                &[]
            )
            .unwrap()
            .get::<_, i64>(0),
            1
        );
        assert_eq!(issue("G1", 1).0, 201);
        event["generation"] = json!(1);
        assert_eq!(transition(&event).0, 201);
        let successor = deliver("p07-pre-submit", &request("continued", 1));
        assert_eq!(
            successor.1["result"]["outcome"], "accepted",
            "{successor:?}"
        );
        observed("continued");
        assert_eq!(cp()["generation"], 1);
        assert_eq!(cp()["session_id"], sid("continued"));
        println!("P07 R10-4 {phase} incompatible=409 same_id_successor=201 after_run=1");
        return;
    }
    if phase == "retired_before_open" {
        let mut report = common::report("guardrail", "close-first", "G1", 0, "01-01", SHA1);
        report["evidence"] = json!([
            format!("ieo-delivery:{}", first.1["delivery_id"].as_str().unwrap()),
            "ieo-attempt:original"
        ]);
        assert_eq!(post("gr", "/v0/agent/reports", None, &report).0, 202);
        event["event_id"] = json!("approved");
        event["action"] = json!("approve");
        event["report_id"] = json!("close-first");
        event["report_revision"] = json!(1);
        let approved = transition(&event);
        assert_eq!(approved.1["approved_head"], SHA1, "{approved:?}");
        let ingest = |kind: &str, id: &str, mut v: Value| {
            v["repo_id"] = json!("repo-a");
            v["kind"] = json!(kind);
            v["evidence_id"] = json!(id);
            let got = post("ingest", "/v0/coordinator/evidence", None, &v);
            assert_eq!(got.0, 201, "{got:?}");
        };
        ingest(
            "ci_run",
            "green",
            json!({"sha":SHA1,"source_ref":"fixture/check","conclusion":"success","pull_request":7}),
        );
        ingest(
            "merge",
            "merged",
            json!({"head_sha":SHA1,"merged_sha":common::MERGE,"source_ref":"pull/7","pull_request":7}),
        );
        ingest(
            "main_ci",
            "main",
            json!({"sha":common::MERGE,"conclusion":"success","source_ref":"actions/run/1"}),
        );
        ingest(
            "output",
            "out",
            json!({"sha":SHA1,"task_id":"01-01","artifact_id":"01-01-output","ref":"a.md"}),
        );
        ingest(
            "followups",
            "follow",
            json!({"sha":common::MERGE,"task_id":"01-01","accepted":true,"ref":"ledger"}),
        );
        let accepted = post(
            "judge",
            "/v0/coordinator/judgments",
            None,
            &json!({"judgment_id":"judge-one","repo_id":"repo-a","sprint_id":"POC-01","task_id":"01-01"}),
        );
        assert_eq!(accepted.1["outcome"], "accepted", "{accepted:?}");
        let issue = |role: &str, id: &str, generation: u64, prev: &str| {
            let mut body = json!({"repo_id":"repo-a","role":role,"assignment_id":id,"generation":generation,
                "sprint_id":"POC-01","sprint_revision":5,"task_id":"01-02","target_sha":common::SHA2,
                "expected_current":{"assignment_id":prev,"generation":0}});
            if role == "development" {
                body["branch_ref"] = json!("refs/heads/task-two");
            }
            post("assigner", "/v0/coordinator/assignments", None, &body)
        };
        let second = issue("development", "D2", 0, "A1");
        assert_eq!(second.0, 201, "{second:?}");
        let guard2 = issue("guardrail", "G2", 0, "G1");
        assert_eq!(guard2.0, 201, "{guard2:?}");
        for (id, sha) in [("away", common::SHA3), ("back", common::SHA2)] {
            ingest(
                "branch_head",
                id,
                json!({"ref":"refs/heads/task-two","sha":sha,"source_ref":id}),
            );
        }
        coord.stop();
        coord.start();
        let second_request = |id: &str, n: i64| {
            let mut q = request(id, n);
            q["assignment_id"] = json!("G2");
            q
        };
        let starts = || guard.starts.load(std::sync::atomic::Ordering::SeqCst);
        let before = starts();
        let stale = deliver("retired-before-open", &second_request("retired", 0));
        let rows = db()
            .query_one(
                "SELECT count(*) FROM role_deliveries WHERE assignment_id='G2' AND generation=0",
                &[],
            )
            .unwrap()
            .get::<_, i64>(0);
        println!(
            "P07 R21-4 status={} result={} starts={} deliveries={rows}",
            stale.0,
            stale.1["result"]["outcome"],
            starts() - before
        );
        assert_eq!(stale.0, 409, "{stale:?}");
        // Check the entire delivery rejection. common::code also accepts
        // a top-level Problem, which is not a valid 409 on this route.
        println!("P07 R53-3 response={}", stale.1);
        assert_eq!(
            stale.1,
            json!({"rejections":[{
                "code":"STALE_ASSIGNMENT",
                "field":"generation",
                "message":"a retired review generation cannot receive work",
                "correction":"issue a new review generation before delivery",
                "retryable_after_edit":true
            }]})
        );
        assert_eq!((starts() - before, rows), (0, 0));
        assert_eq!(issue("guardrail", "G2", 1, "G2").0, 201);
        assert_eq!(issue("guardrail", "G2", 1, "G2").0, 200);
        let fresh = deliver("new-after-retirement", &second_request("successor", 1));
        assert_eq!(fresh.1["result"]["outcome"], "accepted", "{fresh:?}");
        observed("successor");
        assert_eq!(starts() - before, 1);
        assert_eq!(cp()["assignment_id"], "G2");
        assert_eq!(cp()["generation"], 1);
        assert_eq!(cp()["phase"], "after_run");
        println!("P07 R21-4 successor=201 replay=200 starts=1 closed=1");
        return;
    }
    let after_approval = matches!(phase, "approved_change" | "approved_change_timeout");
    if after_approval || matches!(phase, "corrected" | "corrected_timeout") {
        // Keep the previous real checkpoint. Change the development head and
        // request the next assignment BEFORE recording the change in review.
        let mut report = common::report("guardrail", "first-review", "G1", 0, "01-01", SHA1);
        if !after_approval {
            report["body"]["verdict"] = json!("reject");
            report["body"]["findings"] = json!([{"finding_id":"F1","violated_condition":"fixture",
                "reproduction":{"command":"fixture","input":"fixture"},"expected":"yes","actual":"no",
                "severity":"P2","confidence":"reproduced","original_log_ref":"logs/1.txt"}]);
        }
        report["evidence"] = json!([
            format!("ieo-delivery:{}", first.1["delivery_id"].as_str().unwrap()),
            "ieo-attempt:original"
        ]);
        assert_eq!(post("gr", "/v0/agent/reports", None, &report).0, 202);
        let mut verdict = event.clone();
        verdict["action"] = if after_approval {
            json!("approve")
        } else {
            json!("reject")
        };
        verdict["event_id"] = json!("resolve-original");
        verdict["report_id"] = json!("first-review");
        verdict["report_revision"] = json!(1);
        let resolved = transition(&verdict);
        if after_approval {
            assert_eq!(resolved.1["approved_head"], SHA1, "{resolved:?}");
            event["action"] = json!("head_changed");
        } else {
            assert_eq!(resolved.1["phase"], "Correction");
        }
        let issue = |role: &str, id: &str, generation: i64, expected: Value| {
            post(
                "assigner",
                "/v0/coordinator/assignments",
                None,
                &json!({"repo_id":"repo-a","role":role,"assignment_id":id,"generation":generation,
              "sprint_id":"POC-01","sprint_revision":5,"task_id":"01-01","target_sha":common::SHA2,"expected_current":expected}),
            )
        };
        assert_eq!(
            issue(
                "development",
                "A1",
                1,
                json!({"assignment_id":"A1","generation":0})
            )
            .0,
            201
        );
        let old = json!({"assignment_id":"G1","generation":0});
        let wrong = issue("guardrail", "G2", 0, old.clone());
        assert_eq!(wrong.0, 409, "other id status={}", wrong.0);
        assert_eq!(issue("guardrail", "G1", 1, old).0, 201);
        event["event_id"] = json!("submit-correction");
        event["generation"] = json!(1);
        event["head_sha"] = json!(common::SHA2);
        let submitted = transition(&event);
        assert_eq!(submitted.1["phase"], "Pending", "{submitted:?}");
        assert_eq!(submitted.1["unauthorized_head_change"], after_approval);
        assert_eq!(submitted.1["approved_head"], Value::Null);
        let expired = matches!(phase, "corrected_timeout" | "approved_change_timeout");
        let generation = if expired {
            let mut hold = request("hold", 1);
            hold["new_session"] = json!(false);
            assert_eq!(
                deliver("p07-hold-correction", &hold).1["result"]["outcome"],
                "not_called"
            );
            expire_review(&mut db());
            event["event_id"] = json!("expire-correction");
            event["action"] = json!("timeout");
            let timeout = transition(&event);
            assert_eq!(timeout.1["review_activity"], "Unclaimed", "{timeout:?}");
            assert_eq!(timeout.1["replacement_candidate"], true);
            coord.stop();
            coord.start();
            assert_eq!(issue("guardrail", "G2", 0, Value::Null).0, 409);
            let next = issue("guardrail", "G1", 2, Value::Null);
            assert_eq!(next.0, 201, "{next:?}");
            2
        } else {
            1
        };
        let next = request("correction", generation);
        let sent = deliver("p07-correction", &next);
        assert_eq!(sent.1["result"]["outcome"], "accepted", "{sent:?}");
        assert_eq!(sent.1["result"]["op"], "start");
        observed("correction");
        let last = cp();
        assert_eq!(last["target_sha"], common::SHA2);
        assert_eq!(last["generation"], generation);
        assert_eq!(last["phase"], "after_run");
        assert_eq!(last["delivery_id"], sent.1["delivery_id"]);
        let mut r = common::report(
            "guardrail",
            "correction-verdict",
            "G1",
            generation as u64,
            "01-01",
            common::SHA2,
        );
        r["evidence"] = json!([
            format!("ieo-delivery:{}", last["delivery_id"].as_str().unwrap()),
            "ieo-attempt:correction"
        ]);
        assert_eq!(post("gr", "/v0/agent/reports", None, &r).0, 202);
        event["event_id"] = json!("accept-correction");
        event["action"] = json!("approve");
        event["generation"] = json!(generation);
        event["report_id"] = json!("correction-verdict");
        event["report_revision"] = json!(1);
        let approved = transition(&event);
        assert_eq!(approved.1["phase"], "Approved", "{approved:?}");
        assert_eq!(approved.1["unauthorized_head_change"], after_approval);
        let merge_head = if after_approval {
            Value::Null
        } else {
            json!(common::SHA2)
        };
        assert_eq!(approved.1["approved_head"], merge_head, "{approved:?}");
        coord.stop();
        coord.start();
        assert_eq!(
            deliver("p07-correction", &next).1["delivery_id"],
            sent.1["delivery_id"]
        );
        let counts = db()
            .query_one(
                "SELECT (SELECT issued FROM task_attempts WHERE role='guardrail'),
            (SELECT count(*) FROM role_takeovers),(SELECT count(*) FROM role_first_actions),
            (SELECT count(*) FROM review_transitions WHERE request->>'action'='replace')",
                &[],
            )
            .unwrap();
        assert_eq!(
            (0..4).map(|i| counts.get::<_, i64>(i)).collect::<Vec<_>>(),
            [generation + 1, 2, 2, i64::from(expired)]
        );
        println!(
            "P07 {phase} foreign_id=409 original=G1/0 corrected=G1/{generation} corrected_takeovers=1 corrected_actions=1 merge_head={merge_head}"
        );
        return;
    }
    if phase != "after_run" {
        // Model a lost termination / failed run with a reconciled no-call ledger
        // entry, exactly as in the existing recovery fixture.
        db().batch_execute("INSERT INTO role_deliveries (delivery_id,repo_id,role,request_id,body,
          assignment_id,generation,attempt_id,session_id,logical_name,coordinator_record,target_sha,requested_by)
          SELECT 'D-p07-crash',repo_id,role,'fixture-crash','{}',assignment_id,generation,'fixture-crash',
                 session_id,logical_name,coordinator_record,target_sha,requested_by FROM role_deliveries
                 WHERE attempt_id='original';
          INSERT INTO role_delivery_results(delivery_id,n,decision,reasons,op,outcome)
          VALUES ('D-p07-crash',1,'resume_allowed','[]','reconnect','accepted');").unwrap();
        let mut f = std::fs::OpenOptions::new()
            .append(true)
            .open(dir.join("ledger/records.jsonl"))
            .unwrap();
        writeln!(
            f,
            "{}",
            json!({"format":"ieo-role-run/v0","attempt_id":"fixture-crash","role":"guardrail",
                   "model_request":false,"reason":"synthetic no-call receipt"})
        )
        .unwrap();
        for step in ["takeover", "error"] {
            let mut c = cp();
            let seq = c["seq"].as_u64().unwrap() + 1;
            c["seq"] = json!(seq);
            c["phase"] = json!(step);
            c["attempt_id"] = json!("fixture-crash");
            c["delivery_id"] = json!("D-p07-crash");
            c["first_action"] = Value::Null;
            c["expected_checkpoint_sha256"] = json!(hex::encode(Sha256::digest(
                std::fs::read(&cp_path).unwrap()
            )));
            let raw = serde_json::to_string_pretty(&c).unwrap();
            let reply = post(
                "gr-sup",
                "/v0/repos/repo-a/roles/guardrail/checkpoints",
                None,
                &json!({"seq":seq,"checkpoint_json":raw}),
            );
            assert_eq!(reply.0, 201, "{reply:?}");
            std::fs::write(&cp_path, &raw).unwrap();
            std::fs::write(
                dir.join(format!("guard/state/checkpoints/{seq:020}.json")),
                raw,
            )
            .unwrap();
            if step == phase {
                break;
            }
        }
    }
    expire_review(&mut db());
    event["event_id"] = json!("expire");
    event["action"] = json!("timeout");
    assert_eq!(transition(&event).1["replacement_candidate"], true);
    coord.stop();
    coord.start();
    assert_eq!(assign("G1", 0).1["is_current"], false);
    assert_eq!(assign("G1", 2).0, 409);
    assert_eq!(assign("G2", 0).0, 409);
    assert_eq!(assign("G2", 1).0, 409);
    let successor = assign("G1", 1);
    assert_eq!(successor.0, 201, "{successor:?}");
    assert_eq!(assign("G1", 1).0, 200);
    let mut next = request("successor", 1);
    let mut probe = request("hold", 1);
    probe["new_session"] = json!(phase != "after_run");
    let refusal = deliver("p07-refusal", &probe);
    assert_eq!(refusal.1["result"]["outcome"], "not_called", "{refusal:?}");
    assert_eq!(guard.status()["last"]["attempt_id"], "original");
    let decision = if phase == "after_run" {
        assert_eq!(refusal.1["result"]["decision"], "stale_generation");
        "stale_generation"
    } else {
        assert_eq!(
            refusal.1["result"]["decision"],
            "external_reconciliation_required"
        );
        let target = json!({"assignment_id":"G1","generation":1,"checkpoint_seq":cp()["seq"],
             "checkpoint_sha256":hex::encode(Sha256::digest(std::fs::read(&cp_path).unwrap())),
             "reason":"synthetic reconciled fixture"});
        let approve = |who| {
            post(
                who,
                "/v0/repos/repo-a/roles/guardrail/recoveries",
                Some("p07-recovery"),
                &target,
            )
        };
        assert_eq!(approve("operator").0, 403);
        let approved = approve("recovery-user");
        assert_eq!(approved.1["state"], "approved", "{approved:?}");
        next["recovery_id"] = approved.1["recovery_id"].clone();
        "recovery_allowed"
    };
    let (st, sent) = deliver("p07-successor", &next);
    assert_eq!(st, 201, "{sent}");
    assert_eq!(sent["result"]["decision"], decision, "{sent}");
    assert_eq!(sent["result"]["outcome"], "accepted", "{sent}");
    assert_eq!(sent["result"]["op"], "start");
    observed("successor");
    let last = cp();
    assert_eq!(last["generation"], 1);
    assert_eq!(last["phase"], "after_run");
    assert_eq!(last["delivery_id"], sent["delivery_id"]);
    assert_eq!(last["session_id"], sid("successor"));
    let mut review = common::report("guardrail", "replacement-verdict", "G1", 1, "01-01", SHA1);
    review["evidence"] = json!([
        format!("ieo-delivery:{}", sent["delivery_id"].as_str().unwrap()),
        "ieo-attempt:successor"
    ]);
    assert_eq!(post("gr", "/v0/agent/reports", None, &review).0, 202);
    event["action"] = json!("approve");
    event["event_id"] = json!("accept-current");
    event["report_id"] = review["event_id"].clone();
    event["report_revision"] = json!(1);
    event["generation"] = json!(1);
    let approved = transition(&event);
    assert_eq!(approved.1["approved_head"], SHA1, "{approved:?}");
    coord.stop();
    coord.start();
    assert_eq!(transition(&event), (200, approved.1));
    let replay = deliver("p07-successor", &next);
    assert_eq!(replay.0, 200, "{replay:?}");
    assert_eq!(sent["delivery_id"], replay.1["delivery_id"]);
    let rows = db()
        .query_one(
            "SELECT
        (SELECT count(*) FROM role_takeovers WHERE generation=1),
        (SELECT count(*) FROM role_first_actions WHERE generation=1),
        (SELECT count(*) FROM review_transitions WHERE request->>'action'='replace'),
        (SELECT count(*) FROM role_recovery_uses),
        (SELECT issued FROM task_attempts WHERE role='guardrail')",
            &[],
        )
        .unwrap();
    assert_eq!(
        (0..5).map(|i| rows.get::<_, i64>(i)).collect::<Vec<_>>(),
        [1, 1, 1, i64::from(phase != "after_run"), 2]
    );
    let ledger = std::fs::read_to_string(dir.join("ledger/records.jsonl")).unwrap();
    assert_eq!(
        ledger
            .lines()
            .filter(|l| serde_json::from_str::<Value>(l).unwrap()["attempt_id"] == "successor")
            .count(),
        1
    );
    println!(
        "P07 previous={phase} G1/0->G1/1 hold=not_called decision={decision} start=1 takeover=1 action=1 verdict=approved replay=200 usage_rows=1"
    );
}

#[test]
fn p07_timeout_uses_takeover_order_claimed() {
    e2e("http", false, Some("reverse_claimed"));
}

#[test]
fn p07_timeout_uses_takeover_order_in_progress() {
    e2e("http", false, Some("reverse_action"));
}

#[test]
fn p07_timeout_uses_takeover_order_unclaimed() {
    e2e("http", false, Some("reverse_unclaimed"));
}

#[test]
fn p07_r10_checkpoint_before_open() {
    e2e("http", false, Some("pre_open"));
}

#[test]
fn p07_r10_checkpoint_after_open() {
    e2e("http", false, Some("post_open"));
}

#[test]
fn p07_approved_head_change_keeps_the_guardrail_checkpoint_lineage() {
    for case in ["approved_change", "approved_change_timeout"] {
        e2e("http", false, Some(case));
    }
}

#[test]
fn p07_correction_keeps_the_guardrail_checkpoint_lineage() {
    for case in ["corrected", "corrected_timeout"] {
        e2e("http", false, Some(case));
    }
}

#[test]
fn p07_guardrail_takeover_and_revocation_are_serialized() {
    for case in ["revoke_first", "takeover_first"] {
        e2e("http", false, Some(case));
    }
}

// Hold the first transaction after its decision but before commit. The other
// transaction must wait on the role scope. Observe the locks, never infer order
// from a sleep. The supervisor calls the real checkpoint endpoint asynchronously.
fn guard_race(
    takeover_first: bool,
    guard: &Role,
    db: &impl Fn() -> postgres::Client,
    dir: &Path,
    expire: impl FnOnce() -> (u16, Value) + Send,
) {
    let mut gate = db();
    let mut watch = db();
    let record = json!({"generation":0,"assignment_id":"G1","sprint_id":"POC-01",
        "sprint_revision":5,"spec_digest":spec()["digest"],"image_digest":"sha256:img",
        "profile_id":"guard-profile","profile_revision":1});
    gate.execute("INSERT INTO role_deliveries(delivery_id,repo_id,role,request_id,body,
        assignment_id,generation,attempt_id,session_id,logical_name,coordinator_record,target_sha,requested_by)
        VALUES ('D-race','repo-a','guardrail','race-key','{}','G1',0,'race',$1,'guard',$2,$3,'fixture')",
        &[&sid("race"),&record,&SHA1]).unwrap();
    gate.batch_execute(
        "INSERT INTO role_delivery_results(delivery_id,n,reasons,outcome,op)
        VALUES ('D-race',1,'[]','accepted','start')",
    )
    .unwrap();
    expire_review(&mut gate);
    gate.batch_execute(
        "CREATE FUNCTION pause_first() RETURNS trigger LANGUAGE plpgsql AS
        $$ BEGIN PERFORM pg_advisory_xact_lock(40701); RETURN NULL; END $$;",
    )
    .unwrap();
    let point = if takeover_first {
        "INSERT ON role_takeovers"
    } else {
        "DELETE ON assignment_heads"
    };
    gate.batch_execute(&format!(
        "CREATE TRIGGER pause_first AFTER {point} FOR EACH ROW EXECUTE FUNCTION pause_first()"
    ))
    .unwrap();
    gate.query_one("SELECT pg_advisory_lock(40701)", &[])
        .unwrap();
    let start = || {
        let (st,v)=guard.call("POST","/v0/role/start",&json!({"attempt_id":"race","session_id":sid("race"),
            "coordinator":record,"delivery_id":"D-race","target_sha":SHA1,"prompt":"synthetic",
            "limits":{"timeout_ms":20_000,"billable_room":100_000,"cache_read_room":100_000,"grace_ms":1_000}}));
        assert_eq!(st, 202, "{v}");
    };
    let mut waiting = |first: bool| {
        let t = Instant::now();
        loop {
            if watch.query_one("SELECT EXISTS (SELECT 1 FROM pg_locks WHERE locktype='advisory'
                AND NOT granted AND database=(SELECT oid FROM pg_database WHERE datname=current_database())
                AND CASE WHEN $1 THEN objid=40701 ELSE
                (classid::bigint<<32 | objid::bigint)=hashtextextended('scope:repo-a:guardrail',0) END)",
                &[&first]).unwrap().get::<_,bool>(0) {return true;}
            if t.elapsed() > Duration::from_secs(4) {
                return false;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    };
    let (serialized, timeout) = std::thread::scope(|scope| {
        if takeover_first {
            start();
            assert!(waiting(true));
        }
        let expiry = scope.spawn(expire);
        if !takeover_first {
            assert!(waiting(true));
            start();
        }
        let serialized = waiting(false);
        gate.query_one("SELECT pg_advisory_unlock(40701)", &[])
            .unwrap();
        (serialized, expiry.join().unwrap())
    });
    let end = guard.wait("race");
    let spawned = dir.join(format!("cum-{}", sid("race"))).exists();
    let row = gate
        .query_one(
            "SELECT (SELECT count(*) FROM role_takeovers),
        (SELECT count(*) FROM assignment_heads WHERE role='guardrail'),
        (SELECT count(*) FROM role_checkpoints WHERE phase='after_run' AND NOT current_assignment)",
            &[],
        )
        .unwrap();
    let n = row.get::<_, i64>(0);
    println!(
        "P07 takeover_first={takeover_first} serialized={serialized} takeover={n} spawned={spawned} activity={}",
        timeout.1["review_activity"]
    );
    assert_eq!(timeout.0, 201, "{timeout:?}");
    assert_eq!(row.get::<_, i64>(1), 0);
    assert_eq!(n, i64::from(takeover_first));
    assert_eq!(spawned, takeover_first);
    assert!(serialized);
    if takeover_first {
        assert!(matches!(
            timeout.1["review_activity"].as_str(),
            Some("Claimed" | "InProgress")
        ));
        assert_eq!(end["last"]["exit_code"], 0);
        assert_eq!(row.get::<_, i64>(2), 1);
    } else {
        assert_eq!(timeout.1["review_activity"], "Unclaimed");
        assert_eq!(end["last"]["spawned"], false);
        assert_eq!(end["last"]["stop"], "CentralRefused");
        assert!(!dir.join("guard/state/checkpoint.json").exists());
    }
}

#[test]
fn p07_r21_retired_before_open_never_reaches_the_supervisor() {
    e2e("http", false, Some("retired_before_open"));
}

#[test]
fn p07_r54_2_submitted_departure_never_reaches_the_supervisor() {
    e2e("http", false, Some("pending_departed"));
}

#[test]
fn p07_r56_2_final_approval_preserves_the_delivery_reason() {
    e2e("http", false, Some("final_approved"));
}

#[test]
fn p07_r56_2_final_departure_preserves_the_delivery_reason() {
    e2e("http", false, Some("final_departed"));
}
