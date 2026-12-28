# Privasi dan pengelolaan akses

Sebelum penerapan, dokumentasikan dasar pemrosesan dan pembagian tanggung jawab RW, Velkira serta penyedia layanan. Gunakan data sintetis sampai penanggung jawab menyetujui daftar tujuan, atribut dan prosedur. Dokumen ini tidak menyatakan kepatuhan hukum telah terverifikasi.

| Kelompok | Tujuan dan pembaca | Batas simpan usulan |
|---|---|---|
| Nama, kode, alamat, periode | Pelayanan pengurus wilayah aktif | Sesuai jadwal arsip tertulis RW, tinjau saat pindah |
| NIK dan KK | Pencocokan jika disetujui. Tersamar untuk tampilan biasa | Tinjau kebutuhan berkala, hapus sesuai keputusan penanggung jawab |
| File dan baris impor | Validasi, koreksi, pembatalan terbatas | Maksimal 24 jam per salinan sementara, hapus juga hasil gagal |
| Ekspor sementara | Pengunduh yang diberi izin | Akses maksimal 15 menit, hapus objek sementara setelah masa berlaku |
| Surat dan audit | Pelayanan dan penelusuran | Tetapkan jadwal per jenis sebelum produksi |
| Backup | Pemulihan oleh operator terbatas | Rotasi harian 14 hari setelah disetujui. Catat pengecualian retensi |

## Pemulihan akses

Permintaan lupa sandi selalu mengeluarkan jawaban umum. Batasi laju, gunakan tautan acak sekali pakai berlaku 15 menit, batalkan tautan sebelumnya dan cabut sesi setelah berhasil. Reset sandi tidak menonaktifkan MFA. Jika HP hilang, gunakan kode pemulihan sekali pakai atau pemeriksaan manual oleh dua petugas berwenang yang berbeda. Jangan memakai NIK sebagai bukti tunggal. Catat keputusan, beri tahu pemilik melalui kanal terdaftar, batalkan faktor lama dan wajibkan pendaftaran ulang sebelum membuka data.

## Permintaan warga dan insiden

1. Sekretariat menerima permintaan koreksi melalui kanal resmi tanpa membuat akun warga. Catat nomor tiket, tujuan dan bukti minimum. Verifikasi hubungan pemohon dengan data secara proporsional.
2. Pengurus mengecek catatan, mengoreksi melalui perubahan berversi dan memberi hasil melalui kanal yang sesuai. Catat alasan bila ditunda. Tentukan proses keberatan dan masa tanggap bersama RW.
3. Untuk dugaan paparan, cabut akses terdampak, hentikan ekspor, pertahankan bukti terbatas, hubungi penanggung jawab dan dokumentasikan cakupan serta waktu. Evaluasi kewajiban pemberitahuan sesuai aturan yang berlaku. Pulihkan hanya sesudah pemeriksaan dan catat tindakan perbaikan.
4. Tinjau akses setiap bulan dan setiap pergantian pengurus. Uji pencabutan sesi, tautan, token Google dan worker tertunda. Simpan kunci terpisah dari backup. Jangan menyalin data pribadi ke issue, screenshot publik atau prompt AI.

[Rujukan pemulihan akun OWASP](https://cheatsheetseries.owasp.org/cheatsheets/Forgot_Password_Cheat_Sheet.html)
