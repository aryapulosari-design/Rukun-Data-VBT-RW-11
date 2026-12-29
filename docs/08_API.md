# API REST / kontrak rilis

Buka api/openapi.json pada editor OpenAPI 3.1 lokal. Seluruh rute di bawah diawali /api/v1. Pengecualian GET /api/health/ready mengembalikan 200 bila siap, 503 bila tidak. Dokumen ini merupakan kontrak desain. Item.data, pemetaan impor dan ringkasan agregat masih berupa objek fleksibel yang harus dikunci dengan uji kontrak tiap modul sebelum implementasi klien.

Gunakan cookie sesi HttpOnly, token CSRF dan Idempotency-Key untuk mutasi terautentikasi. Server mengikat kunci ke aktor, wilayah, operasi dan sidik payload selama 24 jam. Payload sama mengembalikan hasil sebelumnya setelah cek akses, payload berbeda mengembalikan 409. PATCH dan PUT mengirim If-Match berisi versi dalam tanda petik. PATCH hanya mengganti kolom yang dikirim. Pemeriksaan kepemilikan mendahului validasi versi. Publik hanya untuk aktivasi, pemulihan atau login terbatas laju. GET tidak mengubah data. Pencarian sensitif memakai POST dan tidak dicatat dalam log isi.

| Fase | Rute | Izin minimum | Tujuan | Sukses |
|---|---|---|---|---|
| P0 | POST `/sessions` | Publik | Mulai sesi | 200 Session |
| P0 | POST `/sessions/mfa` | Publik | Selesaikan faktor kedua | 200 Session |
| P0 | POST `/sessions/context` | Pengurus | Pilih penugasan | 200 Session |
| P0 | DELETE `/sessions/current` | Pengurus | Cabut sesi | 200 Receipt |
| P0 | POST `/password/request` | Publik | Kirim instruksi bila cocok | 200 Receipt |
| P0 | POST `/password/reset` | Publik | Atur ulang sandi | 200 Receipt |
| P0 | POST `/rws` | Super Admin | Buat RW | 200 Item |
| P0 | POST `/rts` | Pengelola wilayah | Buat RT | 200 Item |
| P0 | GET `/rts` | Pengurus | Daftar RT | 200 Page |
| P0 | POST `/invitations` | Pengelola wilayah | Undang pengurus | 200 Item |
| P0 | POST `/invitations/accept` | Publik | Aktivasi dan daftarkan MFA | 200 Receipt |
| P0 | POST `/assignments/{id}/replace` | Pengelola wilayah | Alihkan jabatan | 200 Item |
| P0 | POST `/grants` | Pengurus | Ajukan izin terbatas | 200 Item |
| P0 | POST `/grants/{id}/decision` | Pemeriksa independen | Putuskan izin | 200 Item |
| P0 | GET `/dashboard` | Pengurus | Rekap wilayah | 200 Item |
| P0 | GET `/houses` | Pengurus wilayah | Daftar rumah | 200 Page |
| P0 | POST `/houses` | Penulis wilayah | Buat rumah | 200 Item |
| P0 | PATCH `/houses/{id}` | Penulis wilayah | Koreksi rumah | 200 Item |
| P0 | POST `/houses/{id}/ownerships` | Ketua RT | Catat alih kepemilikan | 200 Item |
| P0 | GET `/families` | Pengurus wilayah | Daftar KK tersamarkan | 200 Page |
| P0 | POST `/families` | Penulis wilayah | Buat KK | 200 Item |
| P0 | POST `/families/{id}/memberships` | Ketua RT | Ubah keanggotaan | 200 Item |
| P0 | GET `/residents` | Pengurus wilayah | Daftar warga | 200 Page |
| P0 | GET `/residents/{id}` | Pengurus wilayah | Detail tersamarkan | 200 Item |
| P0 | POST `/residents/search` | Pengurus wilayah | Cari dalam wilayah | 200 Page |
| P0 | POST `/residents` | Penulis wilayah | Simpan draf atau warga | 200 Item |
| P0 | PATCH `/residents/{id}` | Penulis wilayah | Koreksi data | 200 Item |
| P0 | POST `/residents/{id}/reveal` | Izin identity.reveal | Tampilkan identitas setelah autentikasi ulang | 200 Item |
| P0 | POST `/imports/upload` | Penyiap impor | Unggah sumber | 202 Job |
| P1 | POST `/imports/google` | Penyiap impor | Ambil file dari Picker | 202 Job |
| P1 | POST `/google/connect` | Penyiap impor | Mulai persetujuan OAuth | 200 Item |
| P1 | DELETE `/google/{id}` | Pemilik koneksi | Cabut koneksi | 200 Receipt |
| P0 | PUT `/imports/{id}/mapping` | Penyiap impor | Validasi kolom | 202 Job |
| P0 | GET `/imports/{id}` | Penyiap atau pemeriksa | Ringkasan pratinjau | 200 Preview |
| P0 | GET `/imports/{id}/rows` | Penyiap atau pemeriksa | Baris dan koreksi | 200 Page |
| P0 | POST `/imports/{id}/commit` | Penyetuju impor | Simpan kelompok | 202 Job |
| P0 | POST `/imports/{id}/undo` | Penyetuju impor | Simulasi atau kompensasi | 202 Job |
| P0 | GET `/jobs/{id}` | Pemilik berizin | Pantau proses | 200 Item |
| P0 | POST `/movements` | Ketua RT | Catat mutasi | 200 Item |
| P1 | POST `/movements/{id}/decision` | Ketua RT tujuan | Tanggapi pindah | 200 Item |
| P1 | POST `/reviews` | Ketua wilayah | Verifikasi atau buka ulang | 200 Item |
| P0 | POST `/exports` | Pengurus berizin | Buat rekap | 202 Job |
| P0 | GET `/documents/{id}/download` | Pengurus berizin | Unduh berkas | 200 File |
| P0 | GET `/audit` | Pemeriksa wilayah | Tinjau aktivitas | 200 Page |
| P1 | POST `/letters` | Penulis surat | Buat draf | 200 Item |
| P1 | POST `/letters/{id}/submit` | Penulis surat | Ajukan surat | 200 Item |
| P1 | POST `/letters/{id}/approve` | Penerbit | Setujui dan render | 202 Job |
| P1 | POST `/letters/{id}/decision` | Penerbit | Tolak atau batalkan | 200 Item |
| P1 | GET `/letters` | Pengurus berizin | Daftar arsip | 200 Page |
| P2 | POST `/territory-changes` | Admin RW | Pratinjau pemekaran atau gabungan | 200 Item |
| P2 | POST `/territory-changes/{id}/apply` | Admin RW | Terapkan pemetaan | 202 Job |
| P2 | POST `/rws/{id}/closure` | Super Admin | Proses penghentian layanan | 202 Job |

## Siklus dan contoh

Setelah login, simpan cookie sementara untuk challenge MFA. Setelah verifikasi, putar sesi, pilih penugasan lalu peroleh token CSRF dari header respons. Job memberi job_id. Pada impor job_id sama dengan ID batch. Gunakan GET /jobs/{id} untuk status queued, running, succeeded atau failed. Setelah validasi berhasil, GET /imports/{id} memberi Preview. Untuk ekspor selesai, data.document_id menunjuk unduhan privat. Daftar memakai items dan next_cursor opsional. Batas halaman 100.

Contoh konfirmasi hanya untuk kelompok yang tampil pada pratinjau versi 3.

```json
{"preview_version":3,"mode":"insert","groups":["rt01-a1-12"]}
```

Contoh konflik 409. Muat ulang dan minta konfirmasi baru sebelum mengulangi.

```json
{"code":"STALE_PREVIEW","message":"Data berubah. Periksa kembali pratinjau.","request_id":"11111111-1111-4111-8111-111111111111"}
```

Gunakan 400 untuk format rusak, 401 untuk sesi tidak sah, 403 untuk tindakan terlarang, 404 untuk objek tidak terlihat, 413 untuk ukuran, 422 untuk masalah kolom, 429 untuk jeda dan 503 untuk ketergantungan tidak siap. Uji kontrak dengan akun sah dan peran tanpa izin. Nomor identitas hanya keluar melalui izin khusus. Rujukan [OpenAPI 3.1](https://spec.openapis.org/oas/v3.1.0.html).

## Implementasi akses 0.1.0

[OpenAPI 2.0.1](../api/openapi.json) menandai operasi fase ini dengan x-local. Seluruh operasi browser yang mengubah keadaan menyertakan Origin sesuai APP_ORIGIN. Setelah login, challenge terikat cookie. Sesudah MFA, cookie diganti dan X-CSRF-Token dikirim melalui header. GET /sessions/current memberikan nama dan daftar konteks yang masih sah serta memperbarui token CSRF di klien. DELETE /sessions menutup semua sesi. Perpindahan melalui /sessions/context memutar cookie. Operasi pengelolaan menggunakan Idempotency-Key. Untuk perubahan pada objek lama, gunakan If-Match dengan versi dalam tanda petik.

POST /sessions/mfa menerima remember_device opsional bertipe boolean (default false). Setelah MFA, GET /sessions/current dan POST /sessions/context menyertakan remember_seconds. Nilai 0 berarti sesi biasa. Cookie perangkat memakai Max-Age sesuai sisa waktu tanpa mengubah batas 30 hari.

POST /rts menerima rw_id, number, start_on dan end_number opsional. Nomor berupa teks 1–3 digit bernilai 1–999, dengan akhir inklusif. Item mengembalikan id RT pertama beserta data.number, data.end_number dan data.count. Rentang terbalik menghasilkan 422. Bentrok menghasilkan 409 tanpa penambahan parsial. Pengundang dan pemberi persetujuan penggantian yang menunjuk dirinya sendiri mendapat 403.

Undangan memuat name, email, role, rw_id, rt_id bila jabatan RT, start_on dan end_on opsional. POST /invitations/preview menerima token di body. Tautan tidak berlaku mengembalikan 410. POST /invitations/accept menerima password dan mfa_enrollment berupa kode TOTP. POST /mfa/recover memulai pendaftaran ulang terverifikasi. Tautan lokal memakai fragmen URL yang dibersihkan sesudah dibaca. Jangan catat payload, respons enrollment atau kode pemulihan.

Tambahan operasi POST mencakup /invitations/{id}/resend, /invitations/{id}/revoke, /assignments/{id}/suspend dan /assignments/{id}/reactivate. Gunakan objek JSON kosong untuk keempat operasi. GET /dashboard mengembalikan Item dengan wilayah dan daftar sesuai kewenangan. Jika rt_id diisi, seluruh daftar mengikuti RT yang dipilih dan RW induknya. Aktivitas tingkat RW tidak ditampilkan dalam hasil terfilter. Parameter as_of dicadangkan untuk fase laporan. GET /rts memakai cursor UUID dengan maksimum 100 entri. Readiness pada /api/health/ready memeriksa koneksi, versi mayor PG, role runtime dan keberadaan objek inti beserta RLS wilayah.
