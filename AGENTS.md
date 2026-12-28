# Pedoman pengembangan RukunData

Baca README.md, docs/00_MVP.md, docs/02_SRS.md dan rencana modul terkait sebelum mengubah kode. Bekerja pada satu kelompok FR dan AT dalam satu perubahan. Laporkan ID, berkas, tes yang dijalankan, hasil, batasan dan langkah lanjutan. Jangan mengklaim lulus jika tes tidak dijalankan.

- Pertahankan Rust, Loco, Axum, SeaORM dan PostgreSQL 16 dalam satu aplikasi modular. Gunakan React, TypeScript dan Vite untuk PWA. Hindari layanan baru tanpa alasan terukur.
- Mulai dari satu tes yang gagal karena perilaku belum tersedia. Terapkan perubahan minimum, jalankan ulang tes fokus lalu regresi. Catat perintah dan status sebenarnya.
- Gunakan data sintetis untuk fixture, log, tangkapan layar dan pengujian. Jangan membuka file penduduk asli di alat pengembang. Jangan menyimpan rahasia, dump atau token di Git.
- Server memeriksa penugasan dan objek pada setiap tindakan, termasuk pekerjaan latar dan unduhan. Pertahankan UUID, versi, kunci idempoten dan audit tanpa identitas mentah.
- Perbarui migrasi, kontrak OpenAPI, SRS dan matriks uji secara bersamaan bila perilaku berubah. Jangan mengubah migrasi yang sudah dipakai produksi. Jangan menjalankan migrasi produksi atau deploy sebagai bagian dari coding lokal.
- Pakai teks Indonesia, tampilkan keadaan kosong, proses, berhasil, gagal, sesi berakhir dan konflik. Uji HP serta desktop. Jangan menyimpan identitas di cache luring.
- Jangan menambahkan iuran, pembayaran, akun warga, publikasi identitas atau sinkronisasi otomatis dua arah. Perubahan prioritas perlu dicatat dalam PRD.
- Jika belum ada proyek aplikasi, buat struktur pada tugas pertama dan definisikan skrip uji dari dokumen 18. Jangan membuat hasil tes buatan.
