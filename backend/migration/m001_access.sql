CREATE TABLE rws (
 id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
 village_code text NOT NULL, number text NOT NULL CHECK(number ~ '^[0-9]{2,3}$'),
 name text NOT NULL, state text NOT NULL DEFAULT 'active', UNIQUE(village_code,number)
);
CREATE TABLE rts (
 id uuid PRIMARY KEY DEFAULT gen_random_uuid(), rw_id uuid NOT NULL REFERENCES rws,
 number text NOT NULL CHECK(number ~ '^[0-9]{2,3}$'), start_on date NOT NULL, end_on date,
 CHECK (end_on IS NULL OR end_on>start_on), UNIQUE(rw_id,id), UNIQUE(rw_id,number)
);
CREATE TABLE users (
 id uuid PRIMARY KEY DEFAULT gen_random_uuid(), name text NOT NULL, email_normalized text UNIQUE NOT NULL,
 password_hash text NOT NULL, mfa_ref bytea, recovery_hash bytea, last_step bigint, disabled_at timestamptz
);
CREATE TABLE assignments (
 id uuid PRIMARY KEY DEFAULT gen_random_uuid(), user_id uuid NOT NULL REFERENCES users,
 role text NOT NULL, rw_id uuid REFERENCES rws, rt_id uuid, start_on date NOT NULL, end_on date,
 suspended_at timestamptz, revoked_at timestamptz,
 UNIQUE(rw_id,id), FOREIGN KEY(rw_id,rt_id) REFERENCES rts(rw_id,id),
 CHECK(end_on IS NULL OR end_on>=start_on),
 CHECK((role='super_admin' AND rw_id IS NULL AND rt_id IS NULL) OR
       (role='admin_rw' AND rw_id IS NOT NULL AND rt_id IS NULL) OR
       (role IN ('ketua_rt','sekretaris') AND rw_id IS NOT NULL AND rt_id IS NOT NULL))
);
CREATE INDEX assignments_user ON assignments(user_id);
CREATE INDEX assignments_rt ON assignments(rw_id,rt_id);
CREATE UNIQUE INDEX single_bootstrap ON assignments(role) WHERE role='super_admin';
CREATE TABLE sessions (
 id uuid PRIMARY KEY DEFAULT gen_random_uuid(), user_id uuid NOT NULL REFERENCES users,
 assignment_id uuid REFERENCES assignments, token_hash bytea UNIQUE NOT NULL,
 expires_at timestamptz NOT NULL, revoked_at timestamptz, last_seen_at timestamptz NOT NULL DEFAULT now(),
 verified boolean NOT NULL DEFAULT false
);
CREATE INDEX sessions_user ON sessions(user_id);
CREATE INDEX sessions_assignment ON sessions(assignment_id);
CREATE TABLE invitations (
 id uuid PRIMARY KEY DEFAULT gen_random_uuid(), kind text NOT NULL CHECK(kind IN ('invite','bootstrap','recover','reset')),
 rw_id uuid REFERENCES rws, rt_id uuid, role text, name text NOT NULL, email_cipher bytea NOT NULL,
 email_hash bytea NOT NULL, token_hash bytea NOT NULL UNIQUE, seed bytea, user_id uuid REFERENCES users,
 start_on date NOT NULL, end_on date, expires_at timestamptz NOT NULL, used_at timestamptz, revoked_at timestamptz,
 UNIQUE(rw_id,id), FOREIGN KEY(rw_id,rt_id) REFERENCES rts(rw_id,id),
 CHECK(end_on IS NULL OR end_on>start_on),
 CHECK(kind<>'invite' OR (rw_id IS NOT NULL AND role IS NOT NULL AND
 ((role='admin_rw' AND rt_id IS NULL) OR (role IN ('ketua_rt','sekretaris') AND rt_id IS NOT NULL))))
);
CREATE INDEX invitations_rt ON invitations(rw_id,rt_id);
CREATE INDEX invitations_email ON invitations(email_hash,kind);
CREATE INDEX invitations_user ON invitations(user_id);
CREATE TABLE grants (
 id uuid PRIMARY KEY DEFAULT gen_random_uuid(), rw_id uuid NOT NULL REFERENCES rws,
 assignment_id uuid NOT NULL, approved_by_id uuid, permission text NOT NULL, reason text NOT NULL,
 expires_at timestamptz NOT NULL, state text NOT NULL DEFAULT 'pending',
 CHECK(assignment_id<>approved_by_id), UNIQUE(rw_id,id),
 FOREIGN KEY(rw_id,assignment_id) REFERENCES assignments(rw_id,id),
 FOREIGN KEY(rw_id,approved_by_id) REFERENCES assignments(rw_id,id)
);
CREATE INDEX grants_assignment ON grants(rw_id,assignment_id);
CREATE INDEX grants_approver ON grants(rw_id,approved_by_id);
CREATE TABLE audit_events (
 id uuid PRIMARY KEY DEFAULT gen_random_uuid(), actor_id uuid REFERENCES users, rw_id uuid REFERENCES rws,
 assignment_id uuid REFERENCES assignments, action text NOT NULL, object_id uuid, reason text, outcome text NOT NULL,
 request_id uuid NOT NULL, UNIQUE(rw_id,id)
);
CREATE TABLE request_keys (
 id uuid PRIMARY KEY DEFAULT gen_random_uuid(), rw_id uuid REFERENCES rws,
 assignment_id uuid NOT NULL REFERENCES assignments, key_hash bytea NOT NULL, operation text NOT NULL,
 payload_hash bytea NOT NULL, result jsonb NOT NULL, expires_at timestamptz NOT NULL,
 UNIQUE(assignment_id,operation,key_hash), UNIQUE(rw_id,id)
);
CREATE TABLE rate_limits (bucket bytea PRIMARY KEY, hits integer NOT NULL, until_at timestamptz NOT NULL);
CREATE INDEX rate_until ON rate_limits(until_at);
CREATE FUNCTION rd_version() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN NEW.version:=OLD.version+1; NEW.updated_at:=now(); RETURN NEW; END $$;
DO $$
DECLARE t text;
BEGIN
 FOREACH t IN ARRAY ARRAY['rws','rts','users','sessions','assignments','invitations','grants','request_keys','audit_events'] LOOP
  EXECUTE format('ALTER TABLE %I ADD COLUMN version bigint NOT NULL DEFAULT 1, ADD COLUMN created_at timestamptz NOT NULL DEFAULT now(), ADD COLUMN updated_at timestamptz NOT NULL DEFAULT now()',t);
  EXECUTE format('CREATE TRIGGER revision BEFORE UPDATE ON %I FOR EACH ROW EXECUTE FUNCTION rd_version()',t);
 END LOOP;
END $$;
CREATE INDEX audit_time ON audit_events(rw_id,created_at DESC);
CREATE INDEX audit_actor ON audit_events(actor_id);
CREATE INDEX audit_assignment ON audit_events(assignment_id);
CREATE FUNCTION rd_scope(tenant uuid) RETURNS boolean LANGUAGE sql STABLE AS $$
 SELECT current_setting('rd.scope',true) IN ('platform','auth') OR current_setting('rd.scope',true)=tenant::text
$$;
CREATE FUNCTION rd_rt(territory uuid) RETURNS boolean LANGUAGE sql STABLE AS $$
 SELECT coalesce(current_setting('rd.rt',true),'')='' OR current_setting('rd.rt',true)=territory::text
$$;
ALTER TABLE rws ENABLE ROW LEVEL SECURITY;
CREATE POLICY rw_scope ON rws USING(rd_scope(id));
ALTER TABLE rts ENABLE ROW LEVEL SECURITY;
CREATE POLICY rt_scope ON rts USING(rd_scope(rw_id) AND rd_rt(id));
ALTER TABLE assignments ENABLE ROW LEVEL SECURITY;
CREATE POLICY assignment_scope ON assignments USING(rd_scope(rw_id) AND rd_rt(rt_id));
ALTER TABLE invitations ENABLE ROW LEVEL SECURITY;
CREATE POLICY invite_scope ON invitations USING(rd_scope(rw_id) AND rd_rt(rt_id));
ALTER TABLE grants ENABLE ROW LEVEL SECURITY;
CREATE POLICY grant_scope ON grants USING(rd_scope(rw_id) AND EXISTS(SELECT 1 FROM assignments a WHERE a.id=assignment_id));
ALTER TABLE request_keys ENABLE ROW LEVEL SECURITY;
CREATE POLICY key_scope ON request_keys USING(rd_scope(rw_id));
ALTER TABLE audit_events ENABLE ROW LEVEL SECURITY;
CREATE POLICY audit_scope ON audit_events USING(rd_scope(rw_id));
GRANT USAGE ON SCHEMA public TO rd_app;
GRANT SELECT,INSERT,UPDATE ON users,assignments,invitations,sessions,grants,rate_limits,request_keys TO rd_app;
GRANT SELECT,INSERT ON rws,rts,audit_events TO rd_app;
GRANT DELETE ON rate_limits,request_keys TO rd_app;
