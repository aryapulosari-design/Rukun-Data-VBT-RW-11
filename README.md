# Rukun-Data-VBT-RW-11

**RukunData** adalah aplikasi internal pengurus RT dan RW yang dikembangkan oleh Velkira Studio untuk rencana uji coba di RW 11 Merjosari, Kota Malang. Uji coba dimulai dari satu RT dengan rencana perluasan hingga 18 RT setelah daftar wilayah dikonfirmasi pengurus.

> **Status 0.1.0 · Pengembangan lokal**
> Gunakan data rekaan selama pengujian. Aplikasi belum siap untuk data penduduk asli.

[Panduan lokal](docs/LOCAL.md) · [Progres](docs/PROGRESS.md) · [Hasil uji](docs/TEST_RESULTS.md) · [Batasan](docs/KNOWN_ISSUES.md)

![Halaman masuk RukunData di desktop](docs/screenshots/masuk-1366.png)

[Lihat tampilan HP](docs/screenshots/masuk-390.png) · [Beranda Admin RW](docs/screenshots/admin-rw-390.png) · [Tambah RT sekaligus](docs/screenshots/tambah-rt-1366.png)

## Apa yang sudah bisa dilakukan?

| Peran | Tindakan yang tersedia |
| --- | --- |
| Super Admin Velkira | Membuat RW dan RT, mengundang Admin RW, serta memantau status layanan dan aktivitas |
| Admin RW | Menambah RT, mengundang pengurus, menonaktifkan atau memulihkan akses, serta mengatur pergantian ketua di RW sendiri |
| Ketua RT | Melihat wilayah dan penugasan RT aktif serta mengelola sesi akun |
| Sekretaris | Memeriksa izin dan mengajukan akses untuk tugas yang memerlukan persetujuan Admin RW |

Akun hanya tersedia melalui undangan. Setelah membuat kata sandi dan mengaktifkan verifikasi dua langkah, pengurus dengan beberapa penugasan dapat memilih wilayah aktif. Server memeriksa kembali kewenangan pada setiap tindakan.

**Contoh penyiapan RW 11** — Pilih **Tambah RW**, lalu **Tambah RT** pada baris RW tersebut. Isi nomor awal `01` dan nomor akhir `18`. Periksa pratinjau jumlah sebelum menyimpan. Jika satu nomor sudah ada, seluruh penambahan dibatalkan. Kosongkan nomor akhir untuk menambah satu RT saja.

## Menjalankan aplikasi di Windows

Siapkan Windows x64, Node.js 26, Rust stable dengan Rustfmt dan Clippy, MSVC Build Tools C++ serta Windows SDK. Buka PowerShell. Jika proyek sudah tersedia, buka folder utamanya dan lewati langkah unduh.

```powershell
# Unduh proyek sekali jika belum ada di komputer
git clone https://github.com/aryapulosari-design/Rukun-Data-VBT-RW-11.git
Set-Location Rukun-Data-VBT-RW-11

# Instalasi pertama
.\scripts\setup.ps1

# Setiap kali menjalankan aplikasi
.\scripts\start.ps1
```

Setelah setup, pengguna Windows dengan Chrome juga bisa mengeklik dua kali **Buka RukunData.cmd**. Gunakan pintasan itu setiap kali untuk membuka profil yang sama. Saat verifikasi pertama, pilih **Ingat perangkat ini selama 30 hari** hanya di perangkat pribadi.

Jika menggunakan start.ps1 secara manual, biarkan terminal terbuka, lalu buka [halaman masuk](http://localhost:5173/masuk). Skrip menjalankan PostgreSQL 16, API Rust dan frontend Vite. Jika halaman gagal dimuat, periksa koneksi API dan database dari terminal kedua.

```powershell
curl.exe -i http://localhost:5173/api/health/ready
```

Respons HTTP 200 menandakan layanan siap. Jika gagal, periksa terminal aplikasi serta port 55432 untuk PostgreSQL, 5150 untuk API dan 5173 untuk Vite.

## Aktivasi Super Admin pertama

Pada instalasi lokal baru, terbitkan satu undangan dari terminal kedua. Alamat berikut hanya untuk latihan.

```powershell
Push-Location backend
.\target\debug\rukundata.exe bootstrap pemilik@example.test
Pop-Location
.\scripts\inbox.ps1 -Email pemilik@example.test
```

1. Jika undangan masih aktif, cukup jalankan perintah terakhir. Kotak surat lokal membuka tautan sekali pakai yang berlaku 24 jam.
2. Buat kata sandi pribadi minimal 12 karakter, pindai kode QR dengan aplikasi autentikator, lalu masukkan enam digit kode verifikasi.
3. Simpan kode pemulihan secara privat. Masuk dan pilih **Undang** pada RW yang sudah dibuat untuk menambahkan Admin RW.
4. Admin RW dapat membuka **Pengurus → Undang pengurus** untuk menambahkan Ketua RT atau Sekretaris. Gunakan alamat latihan yang berbeda dan buka kotak surat masing-masing melalui `inbox.ps1`.

Selama pengembangan, surat disimpan di komputer lokal. Jangan membagikan tautan aktivasi, QR, kode pemulihan, berkas konfigurasi rahasia atau isi folder `.local/`.

## Arsitektur dan pengujian

| Lokasi dalam paket lengkap | Isi |
| --- | --- |
| `backend/` | Rust, Loco, Axum, SeaORM, migrasi PostgreSQL 16 dan tes integrasi |
| `frontend/` | React, TypeScript, Vite, Tailwind CSS, komponen shadcn/ui dan tes Playwright |
| `api/openapi.json` | Kontrak REST API versi 1. Operasi yang sudah diterapkan ditandai dengan `x-local` |
| `scripts/`, `tests/` | Penyiapan lokal, verifikasi kontrak dan data sintetis |
| `docs/`, `templates/`, `prompts/` | Spesifikasi, panduan, templat latihan dan rencana pengembangan |
| `infrastructure/`, `.github/workflows/` | Konfigurasi Docker, Nginx dan GitHub Actions yang masih perlu diverifikasi |

Jalankan `.\scripts\verify.ps1` untuk memeriksa kontrak, format Rust, Clippy, tes backend, lint, tipe TypeScript, tes UI dan build web. Tes browser memakai database terpisah. Ikuti petunjuk profil E2E di `docs/LOCAL.md` sebelum menjalankan `npm --prefix frontend run e2e`.

Pada 28 Desember 2026, pengujian lokal paket sumber mencatat **19 tes Rust, 4 tes UI dan 2 skenario Chrome lulus**. Halaman masuk diperiksa pada lebar 360, 390, 768, 1024, 1366 dan 1440 piksel.

## Tahap berikutnya

[Rencana 30 Desember 2026 — Rumah dan riwayat kepemilikan](docs/RENCANA_2026-12-30.md)

Prioritas berikutnya adalah pencatatan rumah, kartu keluarga, penduduk dan pencarian. Impor, mutasi, ekspor dan laporan dijadwalkan setelah registri tersedia. Pengujian akses terhadap data warga, impor dan unduhan masih perlu dilengkapi sebelum uji lapangan.

Dalam paket lengkap, mulai dari `docs/00_MVP.md` untuk ruang lingkup, `docs/02_SRS.md` untuk persyaratan, serta `docs/PROGRESS.md`, `docs/TEST_RESULTS.md` dan `docs/KNOWN_ISSUES.md` untuk bukti dan batasan. Panduan pengembangan ada di `AGENTS.md`.
