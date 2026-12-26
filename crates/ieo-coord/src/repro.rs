//! Durable coordinator queue for one-shot supervisor reproductions.
use ieo_supervisor::repro::{Job, Runner};
use postgres::Client;
use serde_json::{Value, json};
use std::{collections::BTreeMap, path::Path};

pub fn configure(config: &Value) -> Result<BTreeMap<String, Runner>, String> {
    let repos = config
        .as_object()
        .ok_or("repro configuration must be an object")?;
    repos
        .iter()
        .map(|(repo, entry)| {
            let field = |name: &str| {
                entry[name]
                    .as_str()
                    .ok_or_else(|| format!("{repo}: missing {name}"))
            };
            let runner = Runner::new(
                Path::new(field("repository")?),
                Path::new(field("bundles")?),
                Path::new(field("state")?),
                field("image")?.to_owned(),
            )?;
            Ok((repo.clone(), runner))
        })
        .collect()
}

/// Called under Guardrail scope for admission, reservation and start.
/// A new review round, never a return to the old SHA, clears departure.
pub(crate) fn current(
    tx: &mut postgres::Transaction<'_>,
    repo: &str,
    body: &Value,
) -> Result<bool, postgres::Error> {
    Ok(tx.query_one(
        "SELECT EXISTS (SELECT 1 FROM assignment_heads h JOIN assignments a USING (assignment_id,generation)
         WHERE h.repo_id=$1 AND h.role='guardrail' AND a.repo_id=$1 AND a.role='guardrail'
           AND a.assignment_id=$2::jsonb->>'assignment_id' AND a.generation::text=$2::jsonb->>'generation'
           AND a.target_sha=$2::jsonb->>'target_sha'
           AND NOT EXISTS (SELECT FROM review_pending_pr_scope p
               WHERE (p.repo_id,p.sprint_id,p.task_id)=(a.repo_id,a.sprint_id,a.task_id))
           AND NOT review_head_departed(a.repo_id,a.sprint_id,a.task_id)
           AND NOT coalesce((
             SELECT r.response->>'phase'='Blocked' FROM review_transitions r
             WHERE (r.repo_id,r.sprint_id,r.task_id)=(a.repo_id,a.sprint_id,a.task_id)
               AND r.response->>'outcome'<>'preserved_late'
             ORDER BY r.seq DESC LIMIT 1), false))",
        &[&repo, &body],
    )?.get(0))
}

fn reserve(
    db: &mut Client,
    repo: &str,
    image: &str,
) -> Result<Option<(String, String, Value)>, postgres::Error> {
    let mut tx = db.transaction()?;
    tx.query_one(
        "SELECT pg_advisory_xact_lock(hashtextextended($1, 0))",
        &[&format!("scope:{repo}:guardrail")],
    )?;
    // Standalone migration can leave a task waiting for the service's
    // legacy PR policy. Skip it before LIMIT so it neither consumes a key
    // nor blocks unrelated work. Service migration restores departures
    // in the same transaction that resolves the pending scope.
    let next = tx.query_opt(
        "SELECT request_id, body FROM repro_requests q WHERE q.repo_id=$1 AND q.state='queued'
           AND NOT EXISTS (
             SELECT FROM assignments a JOIN review_pending_pr_scope p USING (repo_id,sprint_id,task_id)
             WHERE a.repo_id=q.repo_id AND a.role='guardrail'
               AND a.assignment_id=q.body->>'assignment_id' AND a.generation::text=q.body->>'generation')
         ORDER BY q.created_at, q.request_id LIMIT 1 FOR UPDATE OF q",
        &[&repo],
    )?;
    let Some(next) = next else {
        tx.commit()?;
        return Ok(None);
    };
    let id: String = next.get(0);
    let body: Value = next.get(1);
    let active = current(&mut tx, repo, &body)?;
    let row = tx.query_one(
        "UPDATE repro_requests SET
           state=CASE WHEN $4 THEN 'running' ELSE 'rejected_stale_generation' END,
           run_key=CASE WHEN $4 THEN 'ieo-repro-' || gen_random_uuid()::text END,
           runner_image=CASE WHEN $4 THEN $3 END
         WHERE repo_id=$1 AND request_id=$2 RETURNING run_key",
        &[&repo, &id, &image, &active],
    )?;
    let key: Option<String> = row.get(0);
    tx.commit()?;
    Ok(key.map(|key| (id, key, body)))
}

fn finish(
    db: &mut Client,
    repo: &str,
    id: &str,
    key: &str,
    result: &Value,
) -> Result<bool, postgres::Error> {
    let state = result["state"].as_str().unwrap_or("runner_failed");
    Ok(db.execute(
        "UPDATE repro_requests SET state=$4, result=$5
         WHERE repo_id=$1 AND request_id=$2 AND run_key=$3 AND state='running'",
        &[&repo, &id, &key, &state, result],
    )? == 1)
}

/// Each tick may start one queued request per configured repo. Running rows are
/// read-only reconciled by the original container ID and never dispatched again.
pub fn tick(db: &mut Client, repo: &str, runner: &Runner) -> Result<(), postgres::Error> {
    let pending = db.query(
        "SELECT request_id, run_key, runner_image FROM repro_requests
         WHERE repo_id=$1 AND state='running' AND runner_image IS NOT NULL AND run_key IS NOT NULL",
        &[&repo],
    )?;
    for row in pending {
        let id: &str = row.get(0);
        let key: &str = row.get(1);
        if let Some(result) = runner.observe(key, row.get(2))
            && finish(db, repo, id, key, &result)?
        {
            runner.cleanup(key);
        }
    }
    let Some((id, key, body)) = reserve(db, repo, &runner.image)? else {
        return Ok(());
    };
    let job = Job {
        key: &key,
        sha: body["target_sha"].as_str().unwrap_or_default(),
        bundle: body["bundle_digest"].as_str().unwrap_or_default(),
        command: body["command"]
            .as_array()
            .map(Vec::as_slice)
            .unwrap_or_default(),
        timeout: body["timeout_seconds"].as_u64().unwrap_or(60),
    };
    if let Err(reason) = runner.prepare(&job) {
        let mut tx = db.transaction()?;
        let result = json!({"state":"runner_failed","runner_image_digest":runner.image,
            "finished_at": time_now(&mut tx)?, "reason":reason});
        tx.execute(
            "UPDATE repro_requests SET state='runner_failed', result=$4
             WHERE repo_id=$1 AND request_id=$2 AND run_key=$3 AND state='running'",
            &[&repo, &id, &key, &result],
        )?;
        tx.commit()?;
        runner.cleanup(&key);
        return Ok(());
    }
    // The durable reservation survived preparation. Hold the existing role
    // fence only around the final authorization and the one external start.
    let mut tx = db.transaction()?;
    tx.query_one(
        "SELECT pg_advisory_xact_lock(hashtextextended($1, 0))",
        &[&format!("scope:{repo}:guardrail")],
    )?;
    if current(&mut tx, repo, &body)? {
        if let Err(reason) = runner.start(&key) {
            let result = json!({"state":"runner_failed","runner_image_digest":runner.image,
                "finished_at": time_now(&mut tx)?, "reason":reason});
            tx.execute(
                "UPDATE repro_requests SET state='runner_failed', result=$4
                 WHERE repo_id=$1 AND request_id=$2 AND run_key=$3 AND state='running'",
                &[&repo, &id, &key, &result],
            )?;
            tx.commit()?;
            runner.cleanup(&key);
            return Ok(());
        }
        tx.commit()
    } else {
        tx.execute(
            "UPDATE repro_requests SET state='rejected_stale_generation'
             WHERE repo_id=$1 AND request_id=$2 AND run_key=$3 AND state='running'",
            &[&repo, &id, &key],
        )?;
        tx.commit()?;
        runner.cleanup(&key);
        Ok(())
    }
}

fn time_now(tx: &mut postgres::Transaction<'_>) -> Result<String, postgres::Error> {
    Ok(tx.query_one("SELECT to_char(clock_timestamp() AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS.US\"Z\"')", &[])?.get(0))
}
