# Progres RukunData

28 Desember 2026 • 0.1.0 • Lingkungan lokal sintetis

[ ] Belum dikerjakan · [~] Sedang dikerjakan · [x] Selesai dan terverifikasi · [!] Terhambat

## Fase 0 • Fondasi lokal

- [x] Inventarisasi spesifikasi, prompt, rencana, format sumber dan kontrak. Periksa keselarasan 42 FR dan AT.
- [x] Siapkan Rust, React, TypeScript strict, Vite dan database PostgreSQL 16 lokal. Pisahkan DB pengembangan, tes integrasi dan browser.
- [x] Jalankan build, migrasi dan pemeriksaan berurutan yang relevan dari dokumen 18.
- [!] Eksekusi Compose, image dan CI di runner Linux belum tersedia di komputer ini.

**Penerimaan lokal.** API dapat dihubungi, database dapat diinisialisasi ulang tanpa menghapus data, login termuat dan tes otomatis dijalankan. Lulus untuk jalur Windows native. Tidak ada perubahan produksi.

**Berkas.** README, .gitignore, .gitattributes, .dockerignore, backend/Cargo.*, frontend/package*.json, konfigurasi Vite/TS/ESLint/Playwright, scripts/, infrastructure/, tests/, .github/workflows/verify.yml dan docs/LOCAL.md.

## Fase 1 • Identitas dan wilayah

- [x] FR-01 / AT-01. Nomor RW dan RT, rentang atomik, isolasi dua RW dan 18 RT latihan.
- [x] FR-02 / AT-02. Bootstrap, aktivasi sekali pakai, kirim ulang dan pemeriksaan masa tugas.
- [x] FR-03 / AT-03. Sandi, MFA, sesi terbatas dan pemulihan kode.
- [x] FR-04 / AT-04. Reset dan pencabutan sesi lama.
- [~] FR-05 / AT-05. Pengalihan jabatan, larangan menunjuk diri sendiri dan penghentian sesi teruji. Periksa kembali ekspor tertunda pada fase 4.
- [~] FR-06 / AT-06. Permintaan izin dan keputusan independen teruji. Ulangi melalui impor pada fase 3.
- [~] FR-07 / AT-07. Isolasi RT, RW dan konteks teruji. Tambahkan pemeriksaan warga dan unduhan pada fase 2 dan 4.
- [x] Login adaptif di enam lebar, empat beranda dan aktivasi pengurus melalui Chrome.

**Penerimaan.** Implementasi lokal untuk akses dapat digunakan dengan data sintetis. Gerbang A tetap terbuka hingga seluruh kriteria AT-05–07 diperiksa pada fitur terkait. Tidak ada izin menggunakan data warga nyata.

**Berkas.** backend/migration/m001_access.sql, backend/src/, backend/tests/, frontend/src/, frontend/public/, frontend/e2e/, api/openapi.json, tests/fixtures/, docs/02_SRS.md, docs/05_Database.md, docs/08_API.md, docs/15_Matriks_Uji.md, docs/screenshots/ serta catatan status.

**Verifikasi.** [Hasil tes dan screenshot](TEST_RESULTS.md), [keputusan dan konflik](DECISIONS.md), [batasan](KNOWN_ISSUES.md), [riwayat](CHANGELOG.md), [cara menjalankan](LOCAL.md).

## Pembaruan 29 Desember 2026

- [x] FR-03 / AT-03. Pilihan perangkat pribadi dan pemulihan sesi setelah Chrome ditutup. Lihat [hasil verifikasi](TEST_RESULTS.md). Perubahan mencakup M002, layanan dan controller akses, App.tsx, Page.tsx, style.css, tes, kontrak API dan pintasan Windows.

## Audit akses 29 Desember 2026

- [x] FR-03 / AT-03. Uji keluar lintas tab dan penjelasan masa sesi pada halaman Akun.
- [x] FR-07 / AT-07. Periksa beranda terfilter untuk RT kosong dan RT berisi data sintetis. Pembuktian unduhan dan registri tetap tertunda.
- [Temuan menurut prioritas](AUDIT_AKSES.md) dan [catatan tes](TEST_RESULTS.md).

## Antrean sesudah lingkup ini

| Fase | Checklist dan kriteria penerimaan | Berkas, hasil dan verifikasi |
|---|---|---|
| 2 | [ ] Registri dan pencarian, AT-08–14 serta pengujian ulang FR-07 | Belum diimplementasi atau diuji |
| 3 | [ ] Impor dan undo, AT-15–22 serta AT-06 lengkap | Belum diimplementasi atau diuji |
| 4 | [ ] Mutasi, laporan, audit, PWA dan pemulihan, AT-23–30 serta AT-05 dan AT-07 lengkap | Belum diimplementasi atau diuji |
| 5 | [ ] Integrasi Sheets dan lintas RT, AT-31–33 | Menunggu penerimaan pilot dan kewenangan Google |
| 6 | [ ] Verifikasi, surat, arsip dan layanan RW, AT-34–39 | Menunggu aturan dan format lapangan |
| 7 | [ ] Kesiapan rilis, variasi wilayah dan ekspansi, AT-40–42 | Belum ada deployment atau uji staging |
