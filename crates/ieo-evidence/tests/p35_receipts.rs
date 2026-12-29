//! Cross-check the retained synthetic P35 child segments through the 02-01 reader.
//! This adapter has no provider connection and no authority over real assignments.
use ieo_evidence::{record::Tokens, stream::child_transcript_total};
use serde_json::{Value, json};

fn checked_sum(samples: &[Value]) -> Result<Tokens, String> {
    let mut children = Tokens::default();
    for child in ["c1", "c2", "c3"] {
        let mut transcript = String::new();
        for sample in samples.iter().filter(|s| s["child"] == child) {
            let u = &sample["meter"];
            let line = json!({
                "type": "assistant", "agentId": child,
                "message": {"id": sample["step"], "stop_reason": "end_turn", "usage": {
                    "input_tokens": u[0], "output_tokens": u[1],
                    "cache_creation_input_tokens": u[2], "cache_read_input_tokens": u[3]
                }}
            });
            transcript.push_str(&line.to_string());
            transcript.push('\n');
        }
        let (total, count, _) = child_transcript_total(child, transcript.as_bytes())?;
        assert_eq!(count, if child == "c2" { 2 } else { 1 });
        children.add(&total);
    }
    Ok(children)
}

#[test]
fn p35_parent_includes_interrupted_work_and_its_continuation_once() {
    let evidence: Value = serde_json::from_str(include_str!(
        "../../../docs/poc/reports/tasks/04-14/p35-offline/raw.json"
    ))
    .unwrap();
    let full = evidence["full"]["samples"].as_array().unwrap();
    let mut tokens = checked_sum(full).unwrap();
    assert_eq!(
        tokens,
        Tokens {
            input: 14,
            output: 8,
            cache_creation: 2,
            cache_read: 20
        }
    );
    assert_eq!(full[0]["child"], "dev.parent");
    let p = &full[0]["meter"];
    tokens.add(&Tokens {
        input: p[0].as_u64().unwrap(),
        output: p[1].as_u64().unwrap(),
        cache_creation: p[2].as_u64().unwrap(),
        cache_read: p[3].as_u64().unwrap(),
    });
    assert_eq!(
        json!([
            tokens.input,
            tokens.output,
            tokens.cache_creation,
            tokens.cache_read
        ]),
        evidence["full"]["total"]
    );
    let gap = evidence["gap"]["samples"].as_array().unwrap();
    assert!(checked_sum(gap).is_err());
    assert_eq!(evidence["gap"]["total"], "INCONCLUSIVE");
}
