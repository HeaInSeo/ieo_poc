//! P02 source-change hold and applied-document evidence for development assignments.
use crate::api::{Resp, find_task, one, only_keys, problem, str_field};
use postgres::Transaction;
use serde_json::Value;

pub(crate) fn validate_change(body: &Value) -> Result<String, Resp> {
    only_keys(
        body,
        &[
            "repo_id",
            "evidence_id",
            "kind",
            "sprint_id",
            "task_id",
            "revision",
            "digest",
            "source_ref",
            "previous_source_digest",
            "source_digest",
            "required_check",
        ],
    )?;
    for (key, size) in [
        ("sprint_id", 256),
        ("task_id", 32),
        ("source_ref", 512),
        ("required_check", 512),
    ] {
        str_field(body, key, size)?;
    }
    for key in ["digest", "previous_source_digest", "source_digest"] {
        let digest = str_field(body, key, 64)?;
        if digest.len() != 64
            || !digest
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        {
            return Err(one(
                400,
                "SCHEMA_VIOLATION",
                key,
                "expected lowercase SHA-256",
                "provide the canonical digest",
            ));
        }
    }
    if body["revision"].as_i64().is_none_or(|n| n < 2)
        || body["source_digest"] == body["previous_source_digest"]
    {
        return Err(problem(
            400,
            "SCHEMA_VIOLATION",
            "expected a newer revision and a changed source digest",
        ));
    }
    Ok(body["source_digest"].as_str().unwrap_or_default().into())
}

fn cites(spec: &Value, change: &Value, key: &str) -> bool {
    spec["sources"]
        .as_array()
        .into_iter()
        .flatten()
        .any(|source| source["ref"] == change["source_ref"] && source["digest"] == change[key])
}

pub(crate) fn change(
    tx: &mut Transaction<'_>,
    repo: &str,
    sprint: &str,
    task: &str,
) -> Result<Option<Value>, Resp> {
    Ok(tx
        .query_opt(
            "SELECT body FROM evidence WHERE repo_id=$1 AND kind='document_change'
           AND body->>'sprint_id'=$2 AND body->>'task_id'=$3
         ORDER BY (body->>'revision')::bigint DESC, seq DESC LIMIT 1",
            &[&repo, &sprint, &task],
        )?
        .map(|row| row.get(0)))
}

pub(crate) fn check_change(tx: &mut Transaction<'_>, repo: &str, body: &Value) -> Result<(), Resp> {
    let sprint = body["sprint_id"].as_str().unwrap_or_default();
    let task = body["task_id"].as_str().unwrap_or_default();
    let revision = body["revision"].as_i64().unwrap_or_default();
    let previous = tx.query_opt(
        "SELECT spec FROM sprint_revisions WHERE sprint_id=$1 AND repo_id=$2
           AND revision<$3 AND review_state='semantic_review_passed'
         ORDER BY revision DESC LIMIT 1",
        &[&sprint, &repo, &revision],
    )?;
    if previous.is_none_or(|row| {
        let spec: Value = row.get(0);
        !cites(&spec, body, "previous_source_digest") || find_task(&spec, task).is_none()
    }) || change(tx, repo, sprint, task)?
        .is_some_and(|old| old["revision"].as_i64().unwrap_or_default() >= revision)
    {
        return Err(problem(
            409,
            "DOCUMENT_CHANGE_CONFLICT",
            "change must advance a known approved task and its cited source",
        ));
    }
    Ok(())
}

pub(crate) fn approved(spec: &Value, task: &str, change: &Value) -> bool {
    spec["revision"] == change["revision"]
        && spec["digest"] == change["digest"]
        && cites(spec, change, "source_digest")
        && find_task(spec, task).is_some()
}

/// The supervisor includes the complete document it loaded in its authenticated takeover.
pub(crate) fn check_takeover(
    tx: &mut Transaction<'_>,
    repo: &str,
    role: &str,
    task: &str,
    checkpoint: &Value,
) -> Result<(), Resp> {
    let delivery = checkpoint["delivery_id"].as_str().unwrap_or_default();
    let delivered: Value = tx
        .query_one(
            "SELECT coordinator_record FROM role_deliveries WHERE delivery_id=$1",
            &[&delivery],
        )?
        .get(0);
    let document = &checkpoint["applied_document"];
    let expected = &delivered["application_document"];
    if role == "development"
        && let Some(change) = change(
            tx,
            repo,
            checkpoint["sprint_id"].as_str().unwrap_or_default(),
            task,
        )?
        && !approved(document, task, &change)
    {
        return Err(problem(
            409,
            "DOCUMENT_CHANGE_PENDING",
            "takeover requires the approved replacement document",
        ));
    }
    if document != expected
        || (!document.is_null()
            && (document["sprint_id"] != checkpoint["sprint_id"]
                || document["revision"] != checkpoint["sprint_revision"]
                || document["digest"] != checkpoint["spec_digest"]
                || ieo_spec::spec_digest(document)
                    != checkpoint["spec_digest"].as_str().unwrap_or_default()
                || find_task(document, task).is_none()))
    {
        return Err(problem(
            409,
            "DOCUMENT_NOT_APPLIED",
            "takeover must attest the exact delivered document",
        ));
    }
    Ok(())
}
