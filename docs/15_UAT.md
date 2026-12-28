# Uji penerimaan dan serah terima

Gunakan database latihan kosong. Siapkan dua RW fiktif dengan RT 01 dan 02, akun pengurus terpisah, serta satu operator tanpa hak persetujuan. Semua hasil masih menunggu implementasi. Catat tanggal, versi, penguji dan bukti tersamarkan untuk tiap kasus.

| ID | Percobaan | Hasil yang harus terlihat | Hasil aktual |
|---|---|---|---|
| U01 | Super Admin buat RW dan admin RW buat RT | Keduanya berhasil sesuai peran. RT ganda ditolak | — |
| U02 | Operator mencoba konfirmasi | Ditolak, data tetap | — |
| U03 | RT 01 membuka data atau dokumen RT 02 | Tidak ada data atau tautan yang diberikan | — |
| U04 | Admin RW lain membuka rekap dengan nomor RT sama | Hanya data RW sendiri | — |
| U05 | Impor Latihan.csv oleh RW | 3 orang, 2 rumah, 2 tetap, 1 sementara | — |
| U06 | Ulangi impor dan klik konfirmasi dua kali | Nol tambahan orang | — |
| U07 | Impor file latihan sebagai RT 01 | Baris RT 02 ditolak. Hanya 2 orang boleh tersimpan | — |
| U08 | Unggah identitas numerik 16 digit, tanggal ambigu dan rumus | Baris ditahan dengan alasan yang tepat | — |
| U09 | Dua KK fiktif dalam satu rumah dan pemilik tinggal di luar | Dua KK dan satu rumah. Pemilik tidak menambah penghuni | — |
| U10 | Ubah Sheets setelah pratinjau dan cabut izin pada percobaan kedua | Wajib tinjau ulang atau sambungkan kembali. Tidak ada perubahan diam-diam | — |
| U11 | Pindah dari RT 01 ke 02 pada 1 Februari | Pada 31 Januari masih di asal. Setelah persetujuan 1 Februari hanya di tujuan. Total RW tetap | — |
| U12 | Batalkan impor setelah satu catatan diubah | Kelompok terkait ditahan. Perubahan baru tetap ada | — |
| U13 | Ganti ketua lalu coba sesi lama | Akses lama berakhir. Riwayat wilayah tetap tersedia | — |
| U14 | Dua pengurus menerbitkan surat bersamaan | Nomor berbeda dan arsip bisa dibuka sesuai izin | — |
| U15 | Putus jaringan saat menyimpan, periksa status lalu ulangi | Tidak ada entri ganda atau data pribadi dalam cache PWA | — |
| U16 | Pulihkan backup di server terpisah | Rekap dan sampel dokumen cocok. Catat durasi dan usia data | — |
| U17 | Catat lahir, meninggal dan koreksi bulan lalu | Saldo cocok. Laporan lama tersimpan dan bulan terdampak perlu ditinjau | — |
| U18 | Uji 10.000 orang dan 20 pengguna | Lampirkan hasil pencarian, beranda dan pratinjau sesuai target PRD | — |

## Urutan penerapan

1. Kumpulkan 2–3 contoh struktur lama tanpa identitas. Tunjuk pengurus penanggung jawab dan sepakati kamus kolom.
2. Bangun akun, wilayah, pembatasan akses dan riwayat. Lanjutkan rumah, KK, warga, impor, mutasi, laporan dan pemulihan. Untuk U05 dan U06 di P0, gunakan hanya dua baris RT 01 dengan hasil 2 orang dan 1 rumah. Uji skenario lengkap lintas RT pada P1.
3. Jalankan satu RT percontohan. Catat batas waktu data lama, simpan daftar perubahan selama migrasi dan cocokkan hasil per rumah. Hentikan pencatatan ganda setelah verifikasi.
4. Tambahkan koneksi Sheets, impor lintas RT dan surat. Uji P1. Perluas ke tiga RT berikutnya, lalu 14 sisanya secara bertahap jika daftar 18 RT dikonfirmasi.
5. Tunda perluasan jika ada kebocoran akses, selisih yang belum dijelaskan, kehilangan digit identitas atau pemulihan gagal.

## Lembar verifikasi per RT

- Wilayah, operator dan tanggal potong ______________________
- Versi aplikasi, sumber dan nomor impor ______________________
- Baris sumber ____ = baru ____ + berubah ____ + tetap ____ + konflik ____ + ditolak ____
- Saldo awal ____ + masuk ____ + lahir ____ − keluar ____ − meninggal ____ + koreksi bersih ____ = akhir ____
- Rumah dihuni ____ / kosong terverifikasi ____ / belum diketahui ____
- KK teridentifikasi ____ / orang tanpa relasi KK ____
- Selisih, alasan, penanggung jawab dan batas perbaikan ______________________
- Bukti uji pemulihan, akses, pelatihan dan kontak dukungan ______________________
- Keputusan lanjut atau tunda ____ / pemeriksa RT ____ / pemeriksa RW ____ / tanggal ____

Saat serah terima, serahkan inventaris domain, penyedia hosting, repositori, versi, jadwal perpanjangan, prosedur pemulihan dan daftar pengurus. Pindahkan akses melalui pengelola sandi organisasi, cabut akses sementara tim KKM dan pastikan pengurus dapat masuk sendiri.
