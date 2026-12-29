# Riwayat perubahan

## 0.1.0 • 28 Desember 2026

- Fase 0 menambahkan workspace Rust dan web beserta lockfile, setup PostgreSQL privat, tiga database lokal, skrip verifikasi dan rancangan CI. Paket spesifikasi, buku HTML, prompt dan templat asli dipertahankan.
- FR-01 menambahkan migrasi M001 dan pengelolaan RW/RT. Formulir RT mendukung satu nomor atau rentang sekaligus. Duplikat membatalkan seluruh transaksi.
- FR-02–04 menambahkan undangan, aktivasi, QR TOTP lokal, pemulihan, verifikasi dua langkah, pengelolaan sesi dan kotak surat uji.
- FR-05–07 menambahkan penugasan berbatas waktu, pergantian ketua, nonaktif dan aktif ulang, pembatasan wilayah dengan RLS, permintaan izin serta pencatatan tindakan.
- FR-02 dan FR-05 menolak pemberian jabatan kepada diri sendiri melalui undangan atau penggantian ketua.
- UI menambahkan logo, ilustrasi, login, keadaan gagal dan kosong, navigasi adaptif dan empat beranda. Angka wilayah dan tugas berasal dari API.
- Bootstrap membedakan undangan yang masih berlaku dan akun aktif. Playwright hanya membuat data saat API terhubung ke rd_e2e dengan profil uji.
- Kontrak OpenAPI 2.0.1 menandai operasi yang diterapkan dengan `x-local`. Belum ada rilis eksternal.

## 29 Desember 2026 · Audit akses FR-03 dan FR-07

- Tab RukunData pada profil yang sama memeriksa ulang sesi saat tab lain masuk, keluar atau berganti penugasan. Tidak ada identitas atau kunci yang dikirim melalui BroadcastChannel.
- Menu Akun menampilkan durasi sesi biasa atau waktu akhir sesi pribadi dalam WIB.
- Filter RT pada beranda kini membatasi seluruh daftar terkait. Aktivitas RW hanya tampil pada beranda tanpa filter RT.

## 29 Desember 2026 · FR-03 / AT-03

- Pilihan mengingat perangkat pribadi selama 30 hari muncul pada verifikasi masuk. Halaman utama dan /masuk memulihkan sesi yang sah. Sesi biasa tetap dibatasi 30 menit tanpa aktivitas atau 12 jam absolut.
- Migrasi m002_remember_device.sql mempertahankan sesi lama sebagai sesi biasa. Jalankan setup.ps1 pada instalasi sebelumnya saat server dihentikan.
- Pintasan Buka RukunData.cmd menggunakan profil Chrome khusus. Skrip lokal memeriksa koneksi database saat memulai sehingga berkas PID lama tidak menghalangi startup.
