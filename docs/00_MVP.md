# MVP / Pilot satu RT

**Keputusan produk** — pilih satu RT yang bersedia menguji data lama dan memiliki contoh rumah dengan beberapa keluarga serta penghuni sementara. Nama RT ditentukan pengurus. Satu RW dengan 18 RT adalah cakupan rencana, bukan syarat agar pengguna pertama dapat bekerja.

## Pekerjaan yang harus selesai pada hari pertama

Ketua menerima undangan, mengaktifkan MFA, membuka wilayah, memilih Excel lama, memeriksa pemetaan dan mengesahkan kelompok valid. Ia mencari satu rumah, menambah satu penghuni, mencatat satu kepindahan lalu mengunduh laporan pada tanggal pilihan. RW dapat melihat agregat pilot. Operator teknis dapat memulihkan data tanpa memakai akun pengurus bersama.

| Penentu | P0 wajib sebelum pilot | Ditunda |
|---|---|---|
| Pengguna | Super Admin, Admin RW, Ketua RT dan sekretaris dengan izin minimum | Akun warga di luar lingkup |
| Data | Rumah, KK, penghuni, kepemilikan, draf, riwayat, mutasi lokal, pemeriksaan ulang | Perpindahan terotomasi lintas RT pada P1 |
| Impor | XLSX, CSV, hasil unduhan Sheets, pemetaan, konflik, pembatalan | Picker Google dan berkas gabungan RW pada P1 |
| Laporan | Rekap agregat PDF dan XLSX, status kelengkapan, audit | Pengesahan bulanan RW, surat dan arsip pada P1 |
| Infrastruktur | HTTPS, MFA, isolasi wilayah, ekspor terbatas, cadangan, latihan pemulihan | Flutter, peta dan perluasan SaaS pada P2 |

## Uji demonstrasi 15 menit

1. Menit 0–3. Masuk sebagai ketua. Pastikan wilayah benar dan belum ada penduduk. Impor Latihan.csv. Dua baris RT 01 valid dan satu RT 02 tertolak.
2. Menit 3–6. Simpan dua baris. Ulangi impor tanpa perubahan. Tunjukkan dua penghuni dan satu rumah. Belum ada KK teridentifikasi.
3. Menit 6–10. Tambah satu penghuni tetap ke rumah kedua, lalu keluarkan U-002 pada tanggal laporan melalui menu mutasi. Saldo akhir dua orang, dua rumah berpenghuni dan nol penghuni sementara.
4. Menit 10–13. Unduh rekap, cocokkan saldo dan buka riwayat. Masuk sebagai sekretaris dan buktikan ia tidak dapat menyetujui impor.
5. Menit 13–15. Tunjukkan hasil backup terakhir dan bukti pemulihan. Catat tugas yang membuat pengurus meminta bantuan.

## Kriteria lanjut

- [ ] Semua AT-01 sampai AT-30 dan NFR-01 sampai NFR-10 lulus pada build yang sama. Tidak ada isu penghalang terkait akses, kehilangan data atau saldo.
- [ ] Pengurus menyetujui daftar kolom, tujuan, wewenang, retensi dan hasil rekonsiliasi. Setiap konflik memiliki pemilik dan tanggal penyelesaian.
- [ ] Dua pengguna menyelesaikan tugas mandiri. Ada kontak dukungan, cadangan terverifikasi dan jalur kembali ke pencatatan lama dengan daftar perubahan sejak cutover.
- [ ] Sebelum skala RW, AT-31 sampai AT-39 dan regresi P0 lulus. AT-40 sampai AT-42 berlaku saat ekspansi P2.

Jika syarat gagal, tunda perluasan, pertahankan sumber lama sebagai acuan dan perbaiki temuan di lingkungan uji. Pencatatan resmi hanya mempunyai satu sumber aktif pada satu waktu.
