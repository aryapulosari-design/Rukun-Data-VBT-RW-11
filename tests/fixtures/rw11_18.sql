INSERT INTO rws(village_code,number,name) VALUES('SCALE-18','11','Kelurahan Simulasi');
INSERT INTO rts(rw_id,number,start_on) SELECT rws.id,lpad(n::text,2,'0'),DATE '2026-01-01' FROM rws CROSS JOIN generate_series(1,18) n WHERE village_code='SCALE-18';
