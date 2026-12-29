# Menjalankan RukunData lokal

Gunakan data rekaan dan perangkat pribadi. Akses [halaman masuk](http://localhost:5173/masuk) melalui **localhost**, termasuk saat membuka undangan. Alamat 127.0.0.1 untuk API langsung hanya digunakan untuk diagnostik. Semua perintah Windows berikut dimulai di folder yang berisi README.md.

## 1. Menjalankan aplikasi

Pada Windows dengan Chrome, klik dua kali **Buka RukunData.cmd** di folder utama setelah instalasi. Pintasan membuka profil Chrome khusus dan menjalankan layanan bila perlu. Gunakan pintasan yang sama setiap kali membuka aplikasi. Profil Chrome lain memiliki sesi sendiri. Di komputer bersama jangan aktifkan pilihan mengingat perangkat. Jika baru memperbarui versi sebelumnya, hentikan layanan aplikasi dan jalankan `.\scripts\setup.ps1` sekali untuk menerapkan M002.

Pada instalasi yang sudah siap, bila halaman belum berjalan, buka PowerShell dan jalankan satu perintah.

```powershell
.\scripts\start.ps1
```

Biarkan terminal ini terbuka. Skrip menjalankan PostgreSQL, API dan Vite. Tekan Ctrl+C untuk menghentikan frontend dan API yang dijalankan skrip. Untuk menghentikan PostgreSQL secara terpisah, jalankan `node scripts/local.mjs stop`. Data disimpan di `.local/pgdata`. Jangan hapus folder ini atau kuncinya.

Untuk komputer Windows x64 baru, pasang Node.js 26, Rust stable dengan Rustfmt dan Clippy, MSVC Build Tools C++ dan Windows SDK. Jalankan `.\scripts\setup.ps1` sekali sebelum start. Skrip memasang biner PostgreSQL 16 dari paket portabel, membuat konfigurasi acak jika belum ada, membangun backend, menjalankan migrasi ketiga DB lokal dan memasang frontend dari lockfile. Sambungan internet diperlukan pada instalasi awal. Di komputer kerja ini Rust ada di `.local`, tidak mengubah PATH sistem. Dot-source `. .\scripts\env.ps1` setiap kali perlu perintah cargo manual.

## 2. Membuat Super Admin pertama

Dengan aplikasi aktif, buka PowerShell kedua di akar proyek. Gunakan alamat sintetis berbeda bagi setiap pengurus.

Jika undangan sudah dibuat di komputer ini dan masih aktif, cukup jalankan perintah berikut dengan alamat yang dipakai saat bootstrap.

```powershell
.\scripts\inbox.ps1 -Email pemilik@example.test
```

**Untuk instalasi baru atau setelah undangan pertama kedaluwarsa**, buat undangan saat belum ada akun Super Admin.

```powershell
Push-Location backend
.\target\debug\rukundata.exe bootstrap pemilik@example.test
Pop-Location
.\scripts\inbox.ps1 -Email pemilik@example.test
```

Bootstrap hanya menerbitkan undangan saat belum ada Super Admin atau undangan bootstrap aktif. Jika tautan masih berlaku, cukup jalankan perintah inbox. Setelah lewat 24 jam, bootstrap dapat diulang bila belum ada akun platform. Inbox membuka tautan terbaru di browser lokal, tanpa menyalinnya ke percakapan atau log. Sebagai alternatif, buka berkas terbaru untuk alamat tersebut di `.local/mail-rd_local` secara privat. Seluruh tautan di sana adalah rahasia sementara.

1. Buat kata sandi unik minimal 12 karakter. Buka aplikasi autentikator TOTP, pindai QR atau masukkan kunci manual.
2. Ketik enam angka, pilih **Aktifkan akun**, lalu simpan kode pemulihan sekali pakai secara terpisah. Jangan mengambil screenshot pada tahap ini.
3. Masuk dengan email tadi, kata sandi pribadi dan kode autentikator yang berlaku. Bila kode sudah pernah digunakan untuk login, tunggu kode berikutnya.
4. Tidak ada pendaftaran, pilihan jabatan saat login atau kata sandi bawaan. Untuk akun dengan beberapa penugasan, pilih satu setelah MFA. Gunakan **Akun → Ganti penugasan** untuk berpindah.

### Membuka kembali tanpa login

Di layar verifikasi, centang **Ingat perangkat ini selama 30 hari** hanya di komputer pribadi. Buka http://localhost:5173/ di profil browser yang sama. Cukup tutup tab saat selesai. Memilih **Keluar** atau menghapus cookie mengakhiri akses di browser itu. Mode privat tidak menyimpan sesi setelah semua jendelanya ditutup. Kode pemulihan hanya digunakan jika autentikator tidak dapat diakses.

## 3. Menambah RW, RT dan pengurus

| Pengguna | Tugas |
|---|---|
| Super Admin | Pilih **Tambah RW**, isi nama kelurahan dan kota, kode kelurahan rekaan dan nomor RW. Pada baris RW, pilih **Tambah RT**. Masukkan **Nomor awal** `01` dan **Nomor akhir** `18`, cek jumlah pada pratinjau dan pilih tanggal mulai. Kosongkan nomor akhir jika hanya membuat satu RT. |
| Super Admin | Pilih **Undang**, isi nama, alamat seperti `rw11@example.test`, jabatan **Admin RW** dan tanggal tugas. Untuk Ketua RT atau Sekretaris pilih juga RT. |
| Penerima | Jalankan `.\scripts\inbox.ps1 -Email rw11@example.test`. Selesaikan aktivasi seperti di atas. Anda tidak dapat mengundang atau menunjuk diri sendiri untuk jabatan lain. Gunakan profil browser terpisah atau keluar sebelum berganti akun. |
| Admin RW | Di **Pengurus → Undang pengurus**, pilih Ketua RT atau Sekretaris. Gunakan `ketua01@example.test` dan `sekretaris01@example.test` sebagai contoh. Buka inbox untuk masing-masing alamat. |
| Admin RW | **Pengurus** menampilkan kirim ulang, pembatalan, nonaktif, aktifkan kembali dan penggantian ketua. Pengganti harus sudah mempunyai tugas sekretaris aktif pada RT yang sama. Masa baru mengikuti sisa periode ketua yang dialihkan. |
| Sekretaris | **Izin → Ajukan izin** untuk akses draf atau persiapan impor. Admin RW lain memeriksa alasan dan dapat menyetujui, menolak atau mencabut. Modul registri dan impor belum dibuka. |

Tanggal akhir adalah hari pertama di luar masa tugas. Jangan memakai email asli. Tidak ada kiriman SMTP, seluruh undangan dan pemulihan masuk ke kotak surat berkas di mesin ini. Lupa sandi menggunakan tautan 15 menit. Pemulihan MFA memerlukan kata sandi, kode pemulihan serta tautan email dengan pendaftaran ulang. **Akun** menyediakan keluar dari satu atau seluruh perangkat.

## 4. Menjalankan tiap layanan secara terpisah

Gunakan cara ini jika perlu mengisolasi error. Hindari menjalankan dua API pada port 5150 atau dua Vite pada 5173.

```powershell
# PostgreSQL privat di 127.0.0.1 port 55432
node scripts/local.mjs

# API di terminal pertama
. .\scripts\env.ps1
Set-Location backend
cargo run --locked -- migrate
cargo run --locked -- serve
```

```powershell
# Web di terminal kedua
Set-Location frontend
npm run dev
```

Saat siap, `curl.exe -f http://localhost:5173/api/health/ready` memberi HTTP 200 tanpa isi. Jika koneksi gagal, cek PostgreSQL, migrasi, API lalu Vite secara berurutan. Bila Windows melaporkan LNK1104 saat kompilasi, hentikan proses uji atau server proyek yang memakai executable itu sebelum mengulang. Hindari menampilkan .env atau isi kotak surat ketika membagikan laporan.

## 5. Verifikasi

- `.\scripts\verify.ps1` menjalankan pemeriksaan kontrak, format, Clippy, tes Rust pada `rd_test`, lint, tipe, Vitest dan build web. Jalankan setelah setup. Tes Rust membuat catatan sintetis ber-ID acak khusus database uji.
- Untuk Playwright, hentikan API lokal terlebih dahulu. Siapkan basis `rd_e2e` yang terpisah. Pada instalasi baru jalankan perintah berikut. Lewati bootstrap jika identitas penguji sudah dibuat oleh pengujian sebelumnya. Chrome diperlukan di Windows.
 
```powershell
$env:RD_PROFILE='e2e'
Push-Location backend
.\target\debug\rukundata.exe bootstrap platform@example.test
Pop-Location
Remove-Item Env:RD_PROFILE
.\scripts\start.ps1 -ProfileName e2e
```

Di terminal lain jalankan `npm --prefix frontend run e2e`. Tes memerlukan API dengan profil e2e dan Vite lokal. Sebelum menulis, Playwright memeriksa penanda database uji pada pemeriksaan kesiapan. Jika ditolak, pastikan profil dan basis data sudah benar. Identitas dan kunci acak uji disimpan di `.local` saja. Setiap eksekusi menambah wilayah sintetis dan menulis ulang bukti gambar. Setelah tes hentikan server uji dan jalankan kembali profil lokal. Jangan menggunakan identitas penguji otomatis pada DB pengembangan.

## 6. Alternatif Docker untuk pengembangan

Berkas Compose, Dockerfile, init PostgreSQL dan contoh Nginx ada di `infrastructure/`. Jalur ini belum diuji di komputer ini. Hentikan layanan native yang menggunakan port yang sama. Salin `infrastructure/.env.example` ke `infrastructure/.env` dan buat tiga nilai heksadesimal acak 32 byte yang berbeda. Gunakan `docker compose -f infrastructure/compose.yaml up --build -d` lalu jalankan Vite terpisah. Jalankan bootstrap melalui `docker compose -f infrastructure/compose.yaml run --rm api bootstrap pemilik@example.test`. Kotak surat Docker berada di volume privat /mail, terpisah dari jalur Windows. Hentikan dengan `docker compose -f infrastructure/compose.yaml down` tanpa opsi penghapusan volume.

Contoh Nginx membutuhkan sertifikat lokal dan APP_ORIGIN=https://localhost. Gunakan dist hasil build pada root yang dikonfigurasi. Tahap ini tidak menyediakan domain, sertifikat, SMTP organisasi atau konfigurasi aplikasi produksi. Rujuk dokumen 17 dan 19 sebelum merancang staging dan latihan pemulihan.

## Jika muncul kendala

| Yang terlihat | Langkah pemeriksaan |
|---|---|
| Halaman tidak dapat dibuka | Pastikan terminal `start.ps1` tetap terbuka. Buka `http://localhost:5173/masuk`. Bila port terpakai, periksa apakah aplikasi sudah berjalan sebelum memulai proses lain. |
| Undangan Super Admin masih aktif | Jalankan `.\scripts\inbox.ps1 -Email pemilik@example.test` di folder proyek. Ganti alamat bila Anda memakai alamat uji lain saat bootstrap. |
| Super Admin sudah ada | Masuk dengan akun yang telah diaktifkan. Jika lupa sandi, minta tautan pemulihan lalu buka kembali inbox dengan email yang sama. |
| Tautan tidak berlaku | Gunakan surat terbaru. Untuk pengurus wilayah, minta pengundang memilih **Pengurus → Kirim ulang**. |
| Kode sudah dipakai | Tunggu kode baru di autentikator dan pastikan waktu perangkat tersetel otomatis. Jangan bagikan QR, kunci, kode atau tautan. |
| Tidak ada penugasan aktif | Minta pengelola memeriksa wilayah, tanggal mulai, akhir masa tugas dan status penugasan. |
| Nomor RT sudah ada | Periksa daftar RT di RW yang dipilih. Tambahkan hanya rentang yang belum ada. Jika server menolak satu nomor, seluruh rentang dibatalkan. |
| Data sudah berubah | Muat ulang, periksa status terbaru lalu ulangi tindakan hanya jika masih diperlukan. |

## Struktur yang relevan

```text
backend/         Cargo.toml, Cargo.lock, .env.example, migration/, src/, tests/
  src/           app.rs, main.rs, migration.rs, controllers/, services/,
                 authorization.rs, middleware.rs, validators.rs, models.rs, errors.rs
frontend/        package.json, package-lock.json, public/, src/, e2e/
  src/           App.tsx, main.tsx, components/ui/, features/akses/, CSS
api/             openapi.json
docs/            spesifikasi, catatan keputusan, hasil uji, screenshots/
infrastructure/  Dockerfile, compose.yaml, init.sh, nginx.conf, .env.example
scripts/         env.ps1, setup.ps1, start.ps1, inbox.ps1, verify.ps1, local.mjs, ci.sh
tests/           contract.mjs, fixtures/rw11_18.sql
.github/         workflows/verify.yml
templates/       Template_Warga.xlsx dan Latihan.csv
prompts/         tujuh prompt tahap asli
.local/          peralatan, DB, kunci dan surat lokal. Diabaikan Git
```
