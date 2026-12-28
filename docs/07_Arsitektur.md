# Rancangan teknis RukunData

## Pembagian komponen

Gunakan satu repositori dengan backend Rust Loco.rs di atas Axum, SeaORM dan PostgreSQL. Web memakai React, TypeScript, Vite, Tailwind dan komponen shadcn/ui. Rilis awal memakai satu domain. Nginx melayani hasil build PWA dan meneruskan /api/ ke Rust. Flutter dapat memakai kontrak yang sama kelak.

Backend memisahkan modul accounts, territories, registry, imports, movements, reports, letters dan audit. Controller memeriksa sesi dan bentuk input. Service menerapkan aturan wilayah serta transaksi. Repository selalu menerima konteks wilayah. Worker Loco memproses file memakai antrean persisten. Gunakan Calamine untuk membaca XLSX, csv untuk CSV, rust_xlsxwriter untuk ekspor dan penyimpanan objek privat untuk dokumen. Kunci versi dependensi dan uji migrasi pada staging.

## Skema logis

Semua entitas bisnis membawa rw_id, id acak, version, created_at dan updated_at. Terapkan foreign key gabungan dengan rw_id agar hubungan lintas RW tertolak. Waktu kejadian teknis disimpan UTC. Tanggal sipil menggunakan DATE dan laporan lokal Asia/Jakarta.

| Tabel | Isi dan aturan utama |
|---|---|
| rws, rts | Kode kelurahan dan nomor RW unik bersama. Nomor RT unik dalam RW. Simpan awal dan akhir aktif |
| users, assignments | Identitas login terpisah dari warga. user_id, role, rw_id, rt_id opsional, valid_from, valid_to, status |
| grants, invitations | Aksi khusus, pemberi izin, tujuan, masa berlaku. Undangan sekali pakai menyimpan hash token |
| houses, ownerships | rt_id, kode, alamat, status pemeriksaan. Riwayat pemilik terpisah. Unik per RT dan kode |
| residents | kode_warga unik per RW, nama, nik terenkripsi opsional, tanggal lahir, jenis kelamin, status |
| families, memberships | Nomor KK terenkripsi dan alamat KK. Keanggotaan menghubungkan warga, KK, hubungan dan periode. Maksimal satu KK aktif per orang |
| stays | resident_id, house_id, domisili, hunian, mulai, akhir, asal_tanggal. Cegah periode tumpang tindih per orang |
| movements | Jenis, asal, tujuan, tanggal efektif, alasan, status, pengusul dan pemeriksa |
| import_batches, import_rows | Pemilik, sumber, waktu, sidik isi, versi pemetaan, posisi baris, status, masalah dan referensi perubahan |
| change_sets | Versi sebelum dan sesudah, referensi kelompok, batas pembatalan. Enkripsi nilai pemulihan dan hapus saat jendela berakhir |
| monthly_reviews | rt_id, bulan, versi, total, status, pemeriksa dan waktu verifikasi |
| letters, documents | Nomor, jenis, penerbit, tahun, status, versi templat, object_key privat, checksum |
| audit_events | Aktor, peran, wilayah, waktu, tindakan, ID objek, alasan dan hasil. Tanpa nilai NIK, isi berkas atau token |

Periode hunian memakai [mulai, akhir). Pada hari pindah, warga sudah terhitung di tujuan. Rumah terhubung ke KK lewat penghuni dan keanggotaan. Hindari satu kolom rumah permanen pada KK. Untuk pencarian tepat nomor identitas, gunakan indeks pencarian berkunci per RW terpisah dari data terenkripsi. Nomor kosong tidak ikut batas unik. Simpan kunci di pengelola rahasia dengan prosedur rotasi dan pemulihan.

## Ringkasan HTTP

Semua rute bisnis berawalan /api/v1. Gunakan JSON, unggahan multipart, ID acak dan paginasi cursor dengan batas 100. Konteks RT berasal dari penugasan aktif. Server memeriksa setiap objek, termasuk relasi dan hasil pekerjaan. Jangan mempercayai pilihan wilayah di browser.

| Metode dan rute | Perilaku |
|---|---|
| POST /sessions, DELETE /sessions/current | Masuk dengan faktor kedua, keluar dan cabut sesi |
| POST /rws, POST /rts, POST /invitations | Buat wilayah atau undangan setelah cek peran |
| POST /assignments/{id}/replace | Alihkan jabatan dan cabut akses lama |
| GET /dashboard?as_of=2026-12-28 | Rekap, cakupan dan waktu pembaruan |
| GET atau POST /houses, /families, /residents | Daftar terfilter atau buat entitas. Gunakan PATCH /residents/{id} dengan If-Match untuk koreksi |
| POST /imports/upload, POST /imports/google | Buat proses dari file atau pilihan Google. Kembalikan 202 dan batch_id |
| PUT /imports/{id}/mapping | Pilih lembar, header, cakupan RT dan kolom. Jalankan validasi ulang |
| GET /imports/{id} | Progres, ringkasan, versi pratinjau dan baris yang diizinkan |
| POST /imports/{id}/commit | Kirim preview_version, mode dan daftar kelompok terpilih dengan Idempotency-Key |
| POST /imports/{id}/undo | Tinjau dampak terlebih dahulu, konfirmasi dengan alasan dan versi |
| POST /movements, POST /movements/{id}/decision | Usulkan dan putuskan mutasi |
| POST /reviews, POST /exports | Verifikasi bulanan atau antrekan ekspor |
| POST /letters, POST /letters/{id}/approve | Buat draf lalu terbitkan setelah persetujuan |
| GET /documents/{id}/download | Periksa kembali izin, masa berlaku, lalu catat akses |

Contoh respons pratinjau untuk data latihan setelah pemetaan.

```json
{"status":"review","preview_version":1,"rows":3,"new":3,"changed":0,"unchanged":0,"conflict":0,"rejected":0,"by_rt":{"01":2,"02":1}}
```

401 meminta login ulang, 403 untuk tindakan yang tidak diizinkan, 404 untuk objek di luar wilayah, 409 untuk versi usang, 413 untuk berkas terlalu besar, 422 untuk kolom tidak valid dan 429 untuk pembatasan permintaan. Beri kode masalah dan pesan Indonesia yang bisa ditindaklanjuti. Jangan memasukkan nilai identitas dalam URL, log atau pesan kesalahan.

## Keamanan dan siklus data

- Terapkan kebijakan akses gagal tertutup, pemeriksaan di service dan pembatasan per RW di PostgreSQL sebagai lapisan tambahan. Jalankan aplikasi dengan peran tanpa hak pemilik tabel atau bypass RLS. Uji juga worker dan koneksi yang dipakai ulang.
- Gunakan pustaka autentikasi terpelihara, Argon2id untuk sandi, cookie Secure, HttpOnly dan SameSite, perlindungan CSRF, pembatasan percobaan dan rotasi sesi. Akhiri sesi diam setelah 30 menit sebagai nilai awal. Cache-Control no-store untuk data privat.
- Batasi unggahan di proxy dan aplikasi. Ekspor nilai masukan sebagai teks literal untuk mencegah eksekusi formula. Jangan memasukkan data produksi ke analitik, pengujian, repositori atau layanan AI.
- Usulan retensi sementara adalah maksimum 24 jam untuk sumber impor dan salinan pembatalan, 15 menit untuk akses unduh dan 14 hari untuk cadangan harian. Masa simpan data induk, audit dan surat ditetapkan bersama penanggung jawab sebelum penerapan. Catat penghapusan dan terapkan ulang setelah pemulihan.
- Sebelum data asli, dokumentasikan tujuan, dasar pemrosesan, penanggung jawab, permintaan koreksi, pemberitahuan kepada warga, lokasi dan pihak pemroses. Tinjau kewajiban perlindungan data yang berlaku bersama pihak berwenang. Jika terjadi insiden, batasi akses, jaga bukti, laporkan ke penanggung jawab dan jalankan prosedur pemberitahuan yang disepakati.

Rujukan teknis [Loco](https://loco.rs/docs/), [OWASP Authorization](https://cheatsheetseries.owasp.org/cheatsheets/Authorization_Cheat_Sheet.html) dan [PostgreSQL Row Security](https://www.postgresql.org/docs/current/ddl-rowsecurity.html).


Kontrak lengkap untuk rilis yang direncanakan ada di 08_API.md dan api/openapi.json. Ringkasan di atas hanya mencakup rute utama.
