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
