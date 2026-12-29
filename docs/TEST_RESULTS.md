# Hasil uji • 0.1.0 • 28 Desember 2026

Semua data sintetis. Windows x64, Rust 1.101.0 MSVC, Loco 1.4.0, SeaORM 2.0.4, PostgreSQL 16.16, Node 26.13.0, npm 11.20.0, React 19, Vite 8.4.6. Pengujian aplikasi melalui Chrome lokal. Folder sumber tidak memiliki riwayat Git untuk mencatat SHA.

## Hasil akhir

| Perintah atau pemeriksaan | Hasil yang teramati |
|---|---|
| `node scripts/local.mjs` | Server PostgreSQL 16.16 aktif di loopback port 55432. Tiga DB terpisah. |
| `cargo run --locked -- migrate` atau binary hasil build dengan profil test, e2e dan local | M001 berhasil pada DB kosong. Migrasi local kedua berhasil tanpa pembuatan tabel ulang. Upgrade dari rilis sebelumnya belum dapat diuji. |
| `node tests/contract.mjs` | 60 operasi unik dalam rancangan lintas fase, referensi skema utuh dan 42 pasangan FR/AT. Tidak berarti 60 operasi telah tersedia. |
| `.\scripts\verify.ps1` | Rangkaian verifikasi selesai dengan exit 0 ketika dijalankan langsung. |
| `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo build --offline --locked` | Lulus. Build debug Windows, belum build image rilis Linux. |
| `cargo test --offline --locked --test akses at_01`, `cargo test --offline --locked --test flows at_02`, suite auth, flows dan guards | Pemeriksaan fokus dan regresi dijelaskan di bawah. |
| `cargo test --locked -- --test-threads=1` | 19 lulus, 0 gagal. Dua unit validasi, satu integrasi akses, satu tautan, delapan alur dan tujuh pemeriksaan tambahan. |
| `npm ci --prefix .local/clean-web --no-audit --no-fund` | 251 paket dari salinan bersih package.json dan package-lock.json. Pemeriksaan web dijalankan pada frontend. |
| `npm run format`, `npm run lint`, `npm run typecheck`, `npm test -- --run`, `npm run build` | Lulus. Empat tes Vitest. Berkas utama JS 395,18 kB dan dashboard dimuat terpisah 119,76 kB sebelum gzip. |
| `npm run e2e` di frontend dengan profil e2e | Dua skenario lulus pada putaran akhir dalam 29,6 detik. Validasi payload dan respons memakai Ajv pada operasi yang dilalui skenario kedua. |
| Chrome + axe-core | Lebar 360, 390, 768, 1024, 1366, 1440 diperiksa untuk login tanpa overflow horizontal. Tab ke email, kesalahan form dan navigasi lupa sandi lulus. Axe WCAG 2 A/AA dan 2.1 AA pada login 360/1366, platform desktop, Admin RW mobile dan dialog penambahan RT mobile tidak melaporkan pelanggaran. |
| `curl.exe` melalui frontend setelah kembali ke profil local | GET /masuk dan GET /aktivasi 200. GET /api/health/ready 200 tanpa penanda E2E. GET /api/v1/dashboard tanpa sesi 401. |
| CLI `rukundata.exe bootstrap` | Undangan tunggal dibuat di rd_local. Pengulangan ditolak tanpa menambah surat. Pada rd_e2e dengan akun aktif, bootstrap juga ditolak. Pesan kedua keadaan diperiksa terpisah. |
| Skrip PowerShell | Lima berkas lolos parser. Setup, verify dan start (profil e2e serta lokal) berjalan sebagai skrip lengkap di instalasi yang sudah disiapkan. Belum diuji dari Windows kosong. Format penerima dan tautan diperiksa tanpa mencetak rahasia. Inbox interaktif tidak diluncurkan otomatis. |

## Pemetaan hasil

| Pasangan | Status | Bukti dan batas |
|---|---|---|
| FR-01 / AT-01 | [x] | RW 11 dan 12 sama-sama menerima RT 01. Duplikat ditolak. Cakupan RLS kosong tanpa konteks, satu RW terlihat ketika diatur. Fixture 18 RT terpisah. Pembuatan 01–18 melalui UI dan penolakan rentang terbalik teruji. Tidak ada penambahan sebagian saat RT 20 sudah ada dalam rentang 19–21. Ulangan kunci identik mengembalikan hasil sama, payload berbeda 409. |
| FR-02 / AT-02 | [x] | Undangan Admin RW untuk Ketua RT diterima sekali. Tautan lama, kedaluwarsa, tidak diketahui dan versi usang ditolak. Jangka 24 jam dan penolakan undangan untuk diri sendiri diverifikasi. Pengiriman berupa berkas lokal. |
| FR-03 / AT-03 | [x] | Sebelum MFA, dashboard 401. Setelah TOTP benar, dashboard sesuai tugas. Pemulihan melalui kode sekali pakai diuji. Sesi diam 30 menit dan pembatasan percobaan diperiksa. |
| FR-04 / AT-04 | [x] | Dua permintaan reset. Tautan pertama ditolak, kedua sekali pakai. Sesi lama ditolak setelah reset. |
| FR-05 / AT-05 | [~] | Penunjukan diri sendiri ditolak. Pengalihan ketua mencabut sesi lama dan mempertahankan baris riwayat. Belum ada ekspor tertunda atau unduhan nyata. |
| FR-06 / AT-06 | [~] | Sekretaris dapat mengajukan persiapan dan draf. Persetujuan sendiri, permintaan import.commit dan pembuatan RT ditolak. Admin RW dapat menyetujui dan menangguhkan. Draf file dan commit impor sebenarnya belum ada. |
| FR-07 / AT-07 | [~] | Filter daftar, akses RT saudara dan lintas RW, pilihan dua wilayah dan penolakan tugas asing teruji. Belum ada data warga dan unduhan yang perlu diuji pada modul berikut. |

E2E mencakup bootstrap awal, aktivasi dan login MFA, pembuatan wilayah, undangan berjenjang, beranda empat peran, pengajuan izin oleh sekretaris, logout perangkat saat ini dan semua perangkat. Identitas platform sintetis dipakai kembali pada pengulangan. Pengujian tidak menyimpan kode QR, sandi atau tautan pada screenshot. Pemeriksaan NFR-04, 06, 08 dan 10 bersifat parsial. NFR lain, AT-08–42, pemulihan cadangan, Docker, GitHub Actions, TLS dan UAT belum diverifikasi.

## Riwayat kegagalan dan perbaikan

1. Halaman awal gagal menemukan judul masuk melalui `npm test -- --run src/features/akses/Page.test.tsx`. Sesudah implementasi, pemeriksaan fokus lulus. Import font diubah ke ekspor yang valid. API paginasi disesuaikan dengan TanStack Table 8.
2. Sebelum migrasi, pemeriksaan langsung gagal karena tabel rts belum ada. Kompilasi tes Rust pertama gagal karena masa hidup string SQL. Setelah perbaikan, tes fokus berjalan pada M001. Kegagalan kompilasi tersebut tidak dihitung sebagai tes perilaku.
3. PostgreSQL membutuhkan peluncuran pg_ctl di luar sandbox Windows. Loco memerlukan mode ForegroundBlocking. Setelah konfigurasi benar, tes tautan gagal 404 sebelum rute ditambahkan dan menjadi 410 sesuai kontrak sesudah implementasi.
4. Enam tes alur awal gagal karena rute sesi belum ada. Pemeriksaan bertahap meloloskan autentikasi, reset dan cakupan terlebih dahulu. Tanggal tugas pada fixture undangan yang mendahului pembentukan RT diperbaiki. Dua kompilasi bersamaan sempat mengunci executable Windows. Pengulangan berurutan lulus.
5. Skenario sekretaris sempat memilih dua elemen dengan teks serupa. Pemilihan berdasarkan peran tombol memperbaiki tes. PowerShell 5 menafsirkan keluaran informasi cargo sebagai error saat seluruh skrip dialihkan ke berkas. Eksekusi langsung selesai tanpa kesalahan.

6. `cargo test --offline --locked --test flows at_01` awalnya hanya mengembalikan 01 dan 02. Setelah pemrosesan rentang ditambahkan, daftar 01–18 lengkap dan uji pembatalan transaksi lulus.
7. `cargo test --offline --locked --test guards at_02_tidak_bisa` dan `cargo test --offline --locked --test flows at_05` awalnya mengembalikan 200 pada pemberian jabatan ke diri sendiri. Keduanya sekarang mengembalikan 403. Pergantian oleh pihak lain tetap bisa dilakukan.
8. Playwright menghentikan pengujian yang menulis data ketika API belum memasang penanda uji. Setelah perubahan, profil e2e dengan DB rd_e2e memberi penanda. API rd_local tidak memberikannya.

9. Perintah bootstrap kedua semula menampilkan pesan konflik versi yang tidak relevan. Sesudah perbaikan dan `cargo build --offline --locked`, pengulangan di lokal menyarankan membuka undangan pertama. Pada profil pengujian yang sudah aktif, CLI menyarankan masuk atau memakai pemulihan.

## Bukti visual

[Login 360](screenshots/masuk-360.png) · [390](screenshots/masuk-390.png) · [768](screenshots/masuk-768.png) · [1024](screenshots/masuk-1024.png) · [1366](screenshots/masuk-1366.png) · [1440](screenshots/masuk-1440.png)

[Tambah RT desktop](screenshots/tambah-rt-1366.png) · [Tambah RT HP](screenshots/tambah-rt-390.png)

[Super Admin](screenshots/platform-1366.png) · [Admin RW](screenshots/admin-rw-390.png) · [Ketua RT](screenshots/ketua_rt-390.png) · [Sekretaris](screenshots/sekretaris-390.png)

## 29 Desember 2026 · FR-03 / AT-03 · Perangkat pribadi

- Sebelum perubahan, simulasi sesi tanpa aktivitas dua hari menghasilkan 401 dan tes UI gagal menemukan pilihan perangkat. Setelah M002 pada rd_test, rd_e2e dan rd_local, tiga tes fokus AT-03 dan lima tes UI lulus.
- Verifikasi dengan scripts/verify.ps1 setelah membetulkan lint tes menghasilkan 20 tes Rust dan 5 tes UI lulus. Format, Clippy, lint, TypeScript, kontrak dan build lulus.
- Chrome pertama kali menemukan lebar kolom sandi aktivasi 0 px pada layar 390 px. Sesudah koreksi CSS, kolom berukuran 231 px. Build web diulang dan dua skenario npm run e2e lulus dalam 31,5 detik. Cookie persisten, sesi biasa, pembukaan /masuk dan keluar ikut diperiksa.
- Pengujian tambahan dengan profil Chrome lokal khusus akun latihan menutup proses browser sepenuhnya lalu membukanya lagi di /masuk. Ringkasan platform tampil tanpa POST login atau MFA. Pintasan dijalankan setelah API dan Vite dihentikan. Readiness kembali 200.
- Batas 30 hari diuji dengan simulasi waktu kedaluwarsa server. Belum ada uji 30 hari kalender atau perangkat HP fisik.

## 29 Desember 2026 · Audit FR-03 / AT-03 dan FR-07 / AT-07

| Perintah | Hasil akhir |
| --- | --- |
| `npm run e2e -- sesi.spec.ts` | Sebelum perubahan dua tes gagal. Sesudah perbaikan, dua tes Chrome dengan API simulasi lulus untuk sesi biasa dan sesi 30 hari. Menu Akun diperiksa di keduanya. |
| `cargo test --locked --offline --test guards at_07_filter_dashboard_admin` | Awalnya dua pengurus tampil pada RT kosong. Setelah perbaikan satu tes lulus untuk RT kosong, RT berisi data, dan tampilan RW penuh. |
| `cargo test --locked --offline --test flows at_07` | Dua tes lulus untuk penugasan ganda, RT saudara dan RW lain. |
| `.\scripts\verify.ps1` | Exit 0. Format, Clippy, 21 tes Rust, lint, TypeScript, 5 tes Vitest, build web, pemeriksaan 60 operasi rancangan dan 42 pasangan FR/AT lulus. |
| `npm --prefix frontend run e2e` | Empat skenario lulus dalam 48,5 detik. Dua memakai API simulasi, satu menguji layar masuk, dan satu menjalankan alur pengurus serta keluar antartab dengan API Rust dan PostgreSQL rd_e2e. |
| `npm run typecheck` dan `npm run build` | Lulus setelah perubahan pemeriksa kontrak. |
| HTTP setelah memulihkan profil lokal | GET /api/health/ready 200 tanpa penanda E2E. GET /api/v1/dashboard tanpa cookie 401. |

Dua putaran awal pengujian browser gagal membaca isi respons ketika berpindah halaman. Menunggu validasi sebelum navigasi saja belum cukup. frontend/e2e/contract.ts sekarang menggunakan route.fetch untuk memeriksa respons server sebelum meneruskannya ke browser. Kontrak tidak dilonggarkan. Skenario kedua memakai dua tab nyata. Tidak ada data warga yang dipakai.

Windows sempat menolak kompilasi ulang karena executable API digunakan. Server sementara dijalankan dari salinan lokal selama build dan dikembalikan ke executable baru setelah tes.

Lihat [temuan dan keterbatasan](AUDIT_AKSES.md).
