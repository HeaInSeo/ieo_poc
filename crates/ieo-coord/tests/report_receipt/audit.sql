-- Installed only in the disposable per-case DB. Observe all rows, including
-- unrelated IDs and writes which disappear before the next outbox poll.
CREATE TABLE p13_log (
  seq bigserial PRIMARY KEY, tx bigint NOT NULL, rel text NOT NULL,
  op text NOT NULL, record jsonb NOT NULL
);
CREATE FUNCTION p13_capture() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
  INSERT INTO p13_log(tx,rel,op,record) VALUES
    (txid_current(),TG_TABLE_NAME,TG_OP,
     CASE WHEN TG_OP='DELETE' THEN to_jsonb(OLD) ELSE to_jsonb(NEW) END);
  RETURN NULL;
END $$;
DO $$
DECLARE rel text;
BEGIN
  FOREACH rel IN ARRAY ARRAY['assignments','events','evidence','judgments','outbox']
  LOOP
    EXECUTE format('CREATE TRIGGER observe AFTER INSERT OR UPDATE OR DELETE ON %I
                    FOR EACH ROW EXECUTE FUNCTION p13_capture()', rel);
  END LOOP;
END $$;
