# Audit akses RukunData · 29 Desember 2026

RukunData mengatur wilayah, undangan, sesi dan tugas pengurus. Audit memakai asumsi pilot satu RT, berkembang ke 18 RT, dengan target 20 sesi serentak menurut NFR-01. Angka ini adalah target, belum hasil uji beban.

## Prioritas tinggi

| No. | Temuan dan dampak | Perbaikan atau tindakan |
| --- | --- | --- |
| 1 | **Diperbaiki · FR-07**. Di backend/src/services/akses.rs, permintaan Admin RW untuk RT tanpa pengurus masih mengembalikan dua baris pengurus tingkat RW. Filter semula hanya membatasi daftar RT. Tidak ditemukan bukti akses lintas RW pada kasus ini. | Server memeriksa RT dengan penugasan saat ini, lalu membatasi seluruh transaksi dengan RLS. Aktivitas tanpa pengenal RT hanya tampil di tingkat RW. Pengujian mencakup RT kosong, RT berisi data dan beranda tanpa filter. |
| 2 | **Diperbaiki · FR-03**. Tab yang sudah terbuka masih memperlihatkan informasi setelah pengguna keluar dari tab lain. Sesi server memang sudah dicabut, tetapi tampilan lama tetap terlihat. | frontend/src/App.tsx memberi sinyal tanpa identitas ke tab satu asal. Tab yang sudah masuk memuat ulang dan memeriksa sesi. Fitur ini memerlukan BroadcastChannel. Browser tanpa dukungan tetap memeriksa akses pada permintaan berikutnya. |
| 3 | **Sebelum pilot**. Berkas akses latihan lokal menyatukan sandi, QR dan kode pemulihan. Siapa pun yang bisa membuka berkas dapat memakai akun latihan. Sesi 30 hari di profil pribadi juga tetap aktif saat browser ditutup. | Jangan gunakan akun maupun kunci latihan di lingkungan nyata. Pisahkan faktor kedua dari sandi, siapkan saluran undangan privat, cabut sesi dan uji pemulihan sebelum menggunakan data warga. Jangan mengaktifkan sesi panjang di komputer bersama. |
| 4 | **Sebelum pilot**. backend/src/services/mail.rs menulis surat sebelum transaksi database selesai. Bila commit gagal, surat dapat berisi tautan yang tidak berlaku. Surat lama juga belum dibersihkan otomatis. | Untuk pengiriman sebenarnya, simpan pekerjaan pengiriman dalam transaksi dan kirim hanya setelah commit. Batasi masa simpan. Saat ini kotak surat hanya untuk latihan lokal. |

## Perlu ditindaklanjuti

| No. | Temuan dan dampak | Perbaikan atau tindakan |
| --- | --- | --- |
| 5 | **Diperbaiki · FR-03**. Menu Akun tidak menjelaskan mengapa sesi bertahan sesudah browser ditutup. | frontend/src/features/akses/Dashboard.tsx sekarang menampilkan masa sesi biasa atau waktu akhir sesi pribadi dalam WIB serta cara mengakhirinya. |
| 6 | **Operasional**. Pemeriksaan kesiapan backend/src/controllers/akses.rs hanya mengecek sebagian objek M001. Tanpa kolom remembered dari M002, pemeriksaan dapat berhasil walau sesi gagal. | Pastikan migrasi selesai sebelum startup. Tambahkan uji basis sebelum M002 dan uji kesiapan sesudah migrasi di lingkungan terisolasi. |
| 7 | **Skala**. backend/src/services/akses.rs mengambil semua pengurus dan undangan yang dapat diakses. Dashboard membagi daftar menjadi halaman setelah semua baris diterima. | Untuk perluasan lintas RW, ukur waktu dan ukuran respons pada target NFR-01. Pindahkan pencarian dan paginasi ke server jika hasil tidak memenuhi target. Gunakan agregat terpisah supaya jumlah di beranda tetap akurat. |
| 8 | **Pemeliharaan**. scripts/start.ps1 menjalankan executable langsung dari target/debug. Windows menolak penggantian executable yang sedang berjalan saat kompilasi. | Hentikan proses API proyek sebelum membangun ulang, atau jalankan salinan build terpisah saat verifikasi. Data PostgreSQL tidak perlu dihapus. |
| 9 | **Cakupan**. AT-05 sampai AT-07 memerlukan pekerjaan ekspor, impor dan data warga yang belum tersedia. Skenario akses saat ini belum membuktikan bahwa pekerjaan tertunda akan ditolak setelah pergantian pengurus. | Tambahkan pemeriksaan penugasan saat pekerjaan berjalan dan ketika berkas diunduh pada fase terkait. Pertahankan status parsial sampai ada bukti. |

## Ruang lingkup dan metode

Ditinjau pada tingkat alur dan konfigurasi meliputi README, rencana akses, SRS, matriks, manifest, Rust, React, migrasi, kontrak, skrip Windows, rancangan Docker dan CI. Metode menggunakan Ponytail Audit serta panduan Superpowers systematic-debugging, test-driven-development dan verification-before-completion pada revisi 522986dabe61efd8bee711a6ffe30df679cf6195. Panduan diambil ke folder lokal, tanpa instalasi global.

Belum dilakukan pemeriksaan baris demi baris untuk seluruh pustaka pihak ketiga, isi biner, dokumen historis dan rencana modul masa depan. Docker, runner GitHub Actions, restore, pengujian beban, perangkat fisik dan UAT belum diverifikasi. Tidak ada pengujian terhadap produksi. Lihat [hasil uji](TEST_RESULTS.md).

**Keputusan** — lanjutkan latihan sintetis. Penggunaan data warga asli menunggu pengamanan akun dan surat, pengujian pemulihan, serta penyelesaian kriteria penerimaan yang bergantung pada modul berikutnya.
