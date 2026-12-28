-- Negative control on synthetic data only. Add a separate committed trio,
-- retaining the original judgment, missing output and original reason.
BEGIN;
INSERT INTO events(sprint_id,sprint_seq,scope_repo,scope_role,event_id,event_revision,task_id,report_type,
    evidence_level,disposition,assignment_id,generation,attributed_sha,report,stored_at,policy_digest)
SELECT sprint_id, sprint_seq+1, scope_repo, scope_role, 'spurious', event_revision,
       task_id, report_type, evidence_level, disposition, assignment_id, generation,
       attributed_sha, report || '{"event_id":"spurious","operational_state":"완료"}',
       now(), policy_digest
FROM events WHERE report_type='coordinator_verdict';
INSERT INTO outbox(sprint_id,sprint_seq,destination)
SELECT sprint_id,sprint_seq,'client' FROM events WHERE event_id='spurious';
INSERT INTO judgments
SELECT repo_id, 'spurious', request || '{"judgment_id":"spurious"}', sprint_id, sprint_revision,
       task_id, 'accepted', head_sha, merged_sha, facts, policy_digest,
       event_sprint, event_seq+1, judged_by, now() FROM judgments;
COMMIT;
