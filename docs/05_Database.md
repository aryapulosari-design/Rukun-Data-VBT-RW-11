# PostgreSQL 16 / kamus data dan migrasi

## Konvensi

Semua tabel memakai id uuid PK, created_at dan updated_at timestamptz NOT NULL, version bigint NOT NULL default 1. Selain rws, users dan sessions, setiap tabel membawa rw_id uuid NOT NULL FK rws.id serta UNIQUE(rw_id,id). Referensi antarentitas wilayah memakai FK (rw_id, kolom_id) ke (rw_id,id). Sufiks _id bertipe uuid, _on date dan _at timestamptz kecuali disebut lain. Tanda ? berarti boleh NULL. Kolom lain NOT NULL. Rentang aktif [start_on,end_on) dengan end_on kosong berarti belum berakhir. Tanggal mulai aktual yang tidak diketahui memakai awal observasi yang ditandai.

| Tabel | Kolom domain | Keunikan atau batas |
|---|---|---|
| rws | village_code text, number text, name text, state text | unique(village_code,number) |
| rts | number text, start_on, end_on? | Nomor unik selama periode aktif di RW |
| users | email_normalized text, password_hash text, mfa_ref text?, disabled_at? | email_normalized unik. Jangan gunakan satu akun bersama |
| sessions | user_id, expires_at, revoked_at?, last_seen_at, token_hash bytea | token_hash unik. FK users |
| assignments | user_id, rt_id?, role text, start_on, end_on?, revoked_at? | FK users, rts. Peran RT mewajibkan rt_id |
| grants | assignment_id, approved_by_id?, permission text, reason text, expires_at, state text | Pemeriksa merujuk assignments. Harus berbeda dari pemohon |
| invitations | rt_id?, email_cipher bytea, role text, token_hash bytea, expires_at, used_at?, revoked_at? | token_hash unik. Role terikat wilayah |
| houses | rt_id, code text, address text, occupancy_check text, checked_on?, archived_at? | unique(rw_id,rt_id,code) |
| ownerships | house_id, resident_id?, external_owner_cipher bytea?, start_on, end_on? | Pilih satu referensi pemilik. Boleh ada beberapa pemilik bersama |
| residents | code text, name text, nik_cipher bytea?, nik_index bytea?, birth_on?, sex char(1)?, state text | unique(rw_id,code), indeks unik parsial untuk nik_index terisi |
| families | kk_cipher bytea, kk_index bytea, registered_address_cipher bytea?, state text | unique(rw_id,kk_index). Tanpa nomor jangan buat KK fiktif |
| memberships | resident_id, family_id, relationship text, start_on, end_on? | Satu KK pada suatu tanggal, satu kepala per KK |
| stays | resident_id, house_id, domicile text, tenure text?, start_on, end_on?, date_origin text | Satu hunian per orang pada satu tanggal |
| movements | resident_id, from_house_id?, to_house_id?, effective_on, kind text, state text, proposer_id, reviewer_id?, reason text? | FKs houses dan assignments. Validasi sesuai jenis |
| import_batches | assignment_id, source text, observed_on, source_digest bytea, mapping jsonb, state text, expires_at | Hindari isi data mentah di metadata |
| import_rows | batch_id, row_no int, tab text, group_key text, result text, issues jsonb, payload_cipher bytea? | unique(rw_id,batch_id,tab,row_no) |
| change_sets | batch_id, group_key text, before_cipher bytea?, after_versions jsonb, undo_until timestamptz | Perubahan satu kelompok disimpan atomik |
| request_keys | assignment_id, operation text, key_hash bytea, payload_hash bytea, result_id?, expires_at | unique(rw_id,assignment_id,operation,key_hash). result_id adalah penunjuk lintas jenis |
| monthly_reviews | rt_id, month date, revision int, totals jsonb, state text, reviewer_id? | unique(rw_id,rt_id,month,revision), month tanggal satu |
| letters | rt_id?, resident_id, issuer_code text, kind text, issue_year smallint, serial int?, state text, template_version text, replaces_id? | Unik per RW, penerbit, tahun, jenis dan nomor terisi |
| documents | letter_id?, object_key text, checksum bytea, expires_at?, state text, assignment_id | Kunci objek unik. Akses bergantung izin terkini |
| audit_events | actor_id?, action text, object_type text, object_id?, reason text?, outcome text, request_id | Aktor merujuk users. ID objek polimorfik. Hanya tambah melalui layanan |
| territory_changes | effective_on, plan jsonb, expected_totals jsonb, state text, approved_by_id? | Validasi semua rumah sumber dan tujuan sebelum aktivasi P2 |

## Kendala waktu dan konkurensi

Contoh fragmen setelah tabel tersedia. Siapkan ekstensi btree_gist lewat migrasi berizin. Gunakan bentuk serupa untuk memberships per orang dan untuk kepala per family_id dengan predikat relationship = 'Kepala'.

```sql
CREATE EXTENSION IF NOT EXISTS btree_gist;
ALTER TABLE stays ADD CHECK (end_on IS NULL OR end_on > start_on);
ALTER TABLE stays ADD CONSTRAINT stays_no_overlap
EXCLUDE USING gist (
  rw_id WITH =, resident_id WITH =,
  daterange(start_on, end_on, '[)') WITH &&
);
CREATE UNIQUE INDEX resident_identity_idx
  ON residents(rw_id, nik_index) WHERE nik_index IS NOT NULL;
CREATE INDEX stays_house_idx ON stays(rw_id, house_id, start_on);
CREATE INDEX house_scope_idx ON houses(rw_id, rt_id, code);
CREATE INDEX audit_time_idx ON audit_events(rw_id, created_at DESC);
```

Perubahan serentak menggunakan pemeriksaan version lama pada UPDATE. Jika nol baris terpengaruh, cek akses lalu kembalikan konflik. Pada pindah rumah, kunci penghuni dan masa aktif, validasi kedua wilayah, tutup masa lama dan buka masa baru, tulis audit dalam satu transaksi. Kegagalan membatalkan semuanya. Nomor surat dialokasikan dengan pencacah transaksional per penerbit, tahun dan jenis, disertai batas unik. Hindari MAX+1 tanpa penguncian.

## Urutan migrasi dan seed

1. M001 menyiapkan users, sesi, wilayah, penugasan dan izin. Identitas platform dikelola di luar hak data tenant. Gunakan peran layanan terbatas untuk bootstrap.
2. M002 menambahkan registri, relasi, kendala periode dan peristiwa. M003 menambahkan proses impor, kunci permintaan, audit dan kebijakan isolasi. Aktifkan isolasi sebelum endpoint dibuka.
3. M004 menambahkan rekap, surat dan arsip P1. M005 menambah rencana perubahan wilayah P2. Untuk pemekaran tutup rumah lama dan buat referensi rumah penerus pada tanggal efektif dengan pemetaan ID tersimpan di plan. Pisahkan riwayat kepemilikan dan hunian tanpa menciptakan orang baru.
4. Muat dua RW fiktif, dua RT per RW, satu akun per peran lewat undangan uji dan data Latihan.csv pada RW pertama. Seed harus menolak lingkungan produksi dan aman dijalankan ulang. Uji basis data kosong dan peningkatan dari versi sebelumnya.
5. Tambah kolom kompatibel dahulu, isi ulang bertahap, bandingkan hasil lalu aktifkan kendala. Hapus struktur lama hanya pada rilis terpisah sesudah cadangan diuji. Arsipkan dengan tanggal efektif. Jangan memakai CASCADE untuk menghapus riwayat warga.

[Rujukan rentang PostgreSQL](https://www.postgresql.org/docs/16/rangetypes.html)

## Migrasi lokal M001

Sumber eksekusi ada di [m001_access.sql](../backend/migration/m001_access.sql) melalui SeaORM Migrator. Diperlukan role rd_app nonpemilik tanpa BYPASSRLS. RLS berlaku pada wilayah, penugasan, undangan, izin, kunci dan audit. Service menetapkan cakupan transaksi dan memeriksa ulang penugasan sebelum operasi wilayah. Akses internal autentikasi dan platform lintas tugas tidak memberi hak kependudukan.

Pengecualian konvensi awal berlaku untuk objek global. Penugasan Super Admin, bootstrap, audit global, pemulihan akun dan kunci operasi platform dapat tidak memiliki rw_id. Trigger menaikkan versi dan updated_at saat pembaruan. Rate_limits menggunakan bucket hash sebagai kunci teknis. Identitas login disimpan terpisah. Token sesi dan undangan berupa hash. Kunci TOTP serta alamat undangan dienkripsi menggunakan DATA_KEY. M001 sudah menyertakan permintaan idempoten dan audit akses. M003 kelak memperluasnya tanpa membuat ulang tabel.

Rentang RT memanfaatkan satu INSERT dengan generate_series. Kendala unik (rw_id, number) yang sudah ada di M001 melindungi seluruh rentang termasuk permintaan bersamaan. Satu catatan audit merujuk RT pertama beserta rentang nomor. Tidak ada perubahan skema untuk operasi ini.

M002 (m002_remember_device.sql) menambahkan sessions.remembered dengan nilai awal false. Sesi lama tetap biasa. Batas absolut disimpan di expires_at dan tidak diperpanjang saat berganti wilayah.

FR-07. Beranda memeriksa RT di bawah cakupan penugasan semula, lalu mempersempit cakupan transaksi ke RW dan RT terpilih. Kebijakan RLS M001 sudah mencakup tabel terkait. Audit tidak menyimpan rt_id, sehingga respons terfilter tidak menyertakan aktivitas RW. Tidak diperlukan migrasi tambahan.

Pemisahan runtime, migrasi dan tes dijelaskan di [panduan lokal](LOCAL.md). Gunakan migrasi maju untuk perubahan berikut. Jangan menurunkan skema dengan menghapus riwayat.
