# GitHub Actions dan rilis terkontrol

Rancangan untuk repositori aplikasi yang akan dibangun. Simpan workflow di .github/workflows saat kode sudah tersedia. Pisahkan database, domain, bucket, OAuth, SMTP dan kunci per lingkungan.

| Lingkungan | Data dan pemicu | Ketentuan |
|---|---|---|
| Lokal | Seed sintetis dan Docker Compose lokal | Debug hanya lokal, email ditangkap di kotak uji |
| CI | PostgreSQL 16 sementara setiap pull request | Tanpa rahasia produksi, izin baca sumber, hasil tes tersamarkan |
| Staging | Merge main yang hijau | Deploy otomatis image berdigest, migrasi, smoke test, UAT sintetis |
| Produksi | Tag versi dari commit staging yang disetujui | Persetujuan operator, satu deployment pada satu waktu, promosi digest sama |

## Urutan pekerjaan

1. **verify-backend** dari backend/. Jalankan cargo fmt --all -- --check, cargo clippy --locked --all-targets -- -D warnings lalu cargo test --locked. Uji migrasi DB kosong dan dari snapshot sintetis versi terdahulu.
2. **verify-web** dari frontend/. Jalankan npm ci, npm run lint, npm run typecheck, npm test -- --run dan npm run build. Jalankan pengujian alur browser pada layar 360 dan 1366 px. Skrip npm ini perlu didefinisikan saat scaffolding.
3. **contract** memeriksa OpenAPI, request dan respons, penolakan lintas wilayah, impor ulang dan riwayat. Gagalkan build jika kontrak tidak sama. Lindungi main dengan pemeriksaan wajib.
4. **package** hanya di cabang tepercaya. Bangun satu image Rust untuk api, worker dan perintah migrasi. Arsipkan dist, checksum, daftar dependensi, commit dan versi migrasi. Jangan masukkan .env ke konteks build.
5. **stage** jalankan prosedur 17. Uji readiness, login, impor, mutasi, ekspor dan pemulihan. Catat durasi dan hasil. Jangan mempromosikan build yang diuji dengan tag berbeda.
6. **promote** gunakan environment terlindungi jika tersedia atau persetujuan manual tercatat. Tolak jika backup usang, migrasi belum diuji atau persetujuan tidak cocok. Batasi deployment serentak dengan concurrency group production. Jangan membatalkan migrasi aktif.
7. Setelah deploy pantau 15 menit. Kembalikan versi jika readiness gagal berulang, rekap tidak cocok atau akses salah. Ikuti langkah 17 dan 19. Catat pemilik keputusan dan waktu.

Gunakan OIDC bila tersedia, beri izin minimum per job, kunci action pihak ketiga ke SHA terverifikasi dan hindari ekspansi teks PR sebagai perintah. Jangan menjalankan kode PR eksternal bersama kredensial rilis. [Panduan GitHub](https://docs.github.com/en/actions/reference/security/secure-use)
