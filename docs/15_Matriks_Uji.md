# Ketertelusuran kebutuhan dan pengujian

Tabel berikut adalah kriteria penerimaan. Lihat [hasil per ID](TEST_RESULTS.md) untuk pelaksanaan lokal dan batas pemeriksaan. Pakai fixture terpisah untuk setiap kasus. P0 diuji sebelum pilot, P1 sebelum perluasan, P2 sebelum aktivasi fitur. Gunakan lampiran UAT untuk serah terima.

| Uji | SRS | Rilis | Aktor | Langkah dan masukan | Hasil wajib |
|---|---|---|---|---|---|
| AT-01 | FR-01 | P0 | Super Admin | Buat RT 01 dua kali di RW 11 lalu sekali di RW 12 | Duplikat kedua ditolak, RW 12 tetap bisa dibuatkan RT 01 |
| AT-02 | FR-02 | P0 | Admin RW | Gunakan undangan dua kali atau lewat 24 jam | Aktivasi pertama yang sah berhasil sekali, sisanya ditolak |
| AT-03 | FR-03 | P0 | Pengurus | Kirim sandi benar tanpa faktor kedua | Tidak ada sesi bisnis hingga faktor kedua valid |
| AT-04 | FR-04 | P0 | Pengurus | Ajukan reset dua kali kemudian gunakan tautan pertama | Tautan lama gagal, sesi lama dicabut setelah reset berhasil |
| AT-05 | FR-05 | P0 | Admin RW | Ganti ketua saat ada ekspor tertunda | Pengurus lama tidak dapat mengunduh, riwayat tetap ada |
| AT-06 | FR-06 | P0 | Sekretaris | Siapkan impor lalu usulkan konfirmasi sendiri | Draf tersimpan dan konfirmasi ditolak |
| AT-07 | FR-07 | P0 | Ketua RT | Buka rekaman fiktif RT 02 dari RT 01 | Tidak ada detail, jumlah atau unduhan lintas wilayah |
| AT-08 | FR-08 | P0 | Ketua RT | Buat rumah lalu tandai kosong terverifikasi | Rumah bertambah satu, jumlah orang tetap |
| AT-09 | FR-09 | P0 | Ketua RT | Alihkan satu dari dua rumah pemilik yang sama | Hanya riwayat rumah terpilih berubah, jumlah penghuni tetap |
| AT-10 | FR-10 | P0 | Operator | Kosongkan nama lalu lengkapi dan konfirmasi | Draf tidak dihitung sampai konfirmasi |
| AT-11 | FR-11 | P0 | Ketua RT | Isi dua keluarga dan satu penghuni kos tanpa KK | Satu rumah, dua KK dan satu orang tanpa relasi KK |
| AT-12 | FR-12 | P0 | Ketua RT | Pindahkan satu anggota ke KK baru pada 1 Februari | Laporan Januari memakai KK lama, Februari memakai KK baru |
| AT-13 | FR-13 | P0 | Ketua RT | Akhiri masa kepala lama lalu ajukan pengganti | Status menunggu sampai disetujui, maksimal satu kepala aktif |
| AT-14 | FR-14 | P0 | Pengurus | Cari dua orang bernama sama di alamat berbeda | Dua hasil terpisah dengan alamat dan identitas tersamarkan |
| AT-15 | FR-15 | P0 | Ketua RT | Masukkan dua baris RT 01 melalui setiap jalur pada DB kosong terpisah | Setiap jalur menghasilkan dua orang dan satu rumah |
| AT-16 | FR-16 | P0 | Operator | Petakan No KTP dan NIK ke satu atribut sekaligus | Lanjut diblokir sampai hanya satu sumber dipilih |
| AT-17 | FR-17 | P0 | Operator | Bandingkan sel angka 16 digit dengan teks 16 digit fiktif | Angka ditahan, teks dipertahankan tepat termasuk nol awal |
| AT-18 | FR-18 | P0 | Ketua RT | Masukkan Latihan.csv melalui RT 01 | Dua baris dapat disimpan, satu ditolak |
| AT-19 | FR-19 | P0 | Ketua RT | Masukkan dua kode untuk satu NIK fiktif | Kedua baris berkonflik, tidak ada penggabungan otomatis |
| AT-20 | FR-20 | P0 | Ketua RT | Klik konfirmasi dua kali lalu unggah ulang sumber identik | Satu hasil proses, impor berikutnya nol tambahan |
| AT-21 | FR-21 | P0 | Ketua RT | Kosongkan hunian dan hilangkan satu orang dari file | Hunian lama tetap dan orang tidak otomatis pindah |
| AT-22 | FR-22 | P0 | Ketua RT | Ubah satu kelompok setelah impor lalu minta pembatalan dalam 24 jam | Hanya kelompok independen yang utuh dipulihkan |
| AT-23 | FR-23 | P0 | Ketua RT | Tambahkan bayi dan akhiri hunian orang lain hari yang sama | Saldo tetap dengan dua kejadian terpisah |
| AT-24 | FR-24 | P0 | Ketua RT | Tutup masa kos, lalu buka lagi untuk kode sama bulan berikutnya | Satu orang, dua periode, jeda tidak dihitung |
| AT-25 | FR-25 | P0 | Ketua RT | Pindah rumah dalam satu RT pada tanggal laporan | Rumah tujuan aktif dan total orang tetap |
| AT-26 | FR-26 | P0 | Operator | Dua sesi menyimpan dari versi 4 secara berurutan | Penulisan kedua menerima 409 dan pilihan muat ulang |
| AT-27 | FR-27 | P0 | Ketua RT | Unduh rekap latihan RT 01 per 28 Desember 2026 | Dua orang, satu rumah, dua tanpa KK dan tanpa NIK |
| AT-28 | FR-28 | P0 | Admin RW | Periksa log setelah ekspor dan koreksi | Aktor, waktu, objek dan alasan tersedia tanpa identitas mentah |
| AT-29 | FR-29 | P0 | Pengurus | Putuskan jaringan setelah konfirmasi lalu sambung ulang | Status diambil dari server, tidak ada pengiriman ganda |
| AT-30 | FR-30 | P0 | Operator teknis | Ikuti simulasi pada dokumen 19 | Jumlah cocok, akses terpisah, usia dan durasi tercatat |
| AT-31 | FR-31 | P1 | Ketua RT | Pilih B5:N505 lalu cabut akses Google sebelum simpan | Konfirmasi berhenti tanpa perubahan dan tersedia jalur XLSX |
| AT-32 | FR-32 | P1 | Ketua RT | Edit nama di Sheets setelah pratinjau | Versi lama ditolak dan perbedaan baru ditampilkan |
| AT-33 | FR-33 | P1 | Admin RW | Impor seluruh Latihan.csv di RW kosong | Tiga orang, dua rumah, rekap per RT 2 dan 1 |
| AT-34 | FR-34 | P1 | Ketua RT | RT tujuan menolak lalu menyetujui usulan baru | Penolakan mempertahankan asal, penerimaan mengubah RT sekali |
| AT-35 | FR-35 | P1 | Ketua RT | Koreksi tanggal efektif setelah verifikasi | Versi terdahulu utuh, bulan terdampak perlu verifikasi ulang |
| AT-36 | FR-36 | P1 | Admin RW | Dua RT memiliki anggota KK sama, satu RT terverifikasi | Satu KK unik tingkat RW dan cakupan 1 dari 2 |
| AT-37 | FR-37 | P1 | Penerbit | Setujui dua draf serentak | Nomor berbeda, tiap PDF sesuai versi templat |
| AT-38 | FR-38 | P1 | Penerbit | Batalkan surat terbit lalu buat pengganti | Nomor lama tidak digunakan ulang, referensi asal tersimpan |
| AT-39 | FR-39 | P1 | Pengurus | Cabut penugasan sebelum 15 menit berlalu | Tautan ditolak walau belum kedaluwarsa |
| AT-40 | FR-40 | P2 | Admin RW | Simulasikan rumah tanpa RT tujuan lalu lengkapi | Aktivasi ditahan sampai pemetaan lengkap dan total RW cocok |
| AT-41 | FR-41 | P2 | Super Admin | Daftarkan RW baru dengan kode rumah yang sama | Rekap RW baru kosong sampai datanya sendiri ditambahkan |
| AT-42 | FR-42 | P2 | Admin RW | Ekspor, verifikasi penerimaan, tutup akses lalu uji ulang | Akses tertutup dan jadwal penghapusan terdokumentasi |

## Pemeriksaan tambahan akses lokal

- AT-01 menambahkan RT 02–18 setelah RT 01, menolak rentang terbalik dan memeriksa bahwa bentrok pada RT 20 tidak menyimpan RT 19 maupun 21. Periksa juga pratinjau, satu nomor dan duplikat melalui UI.
- AT-02 menolak undangan ke alamat sendiri walau huruf kapital berbeda. AT-05 menolak admin yang menunjuk dirinya sendiri sebagai ketua, lalu menerima pengganti lain tanpa kehilangan riwayat.
- AT-03. Uji dua tab pada kedua jenis sesi. Setelah keluar, kedua tab menutup beranda. Pastikan halaman Akun menampilkan jenis sesi.
- AT-07. Sebagai Admin RW, pilih RT kosong dan RT berisi pengurus, undangan serta izin. Periksa data setiap daftar, aktivitas tingkat RW disembunyikan, dan tampilan RW utuh saat filter dilepas.
- AT-01 dan AT-07 memakai nomor RT sama pada RW berbeda dan RT 02 pada RW yang sama. Sertakan RLS tanpa konteks, dua tugas per akun, CSRF dan ulangan kunci.
- AT-03 / NFR-10. Setelah MFA, tutup browser dan buka /masuk di profil yang sama. Perangkat yang diingat memulihkan beranda hingga 30 hari. Periksa kedaluwarsa, keluar, pemulihan MFA serta sesi biasa tanpa cookie persisten.
- AT-02 dan AT-03 menguji tautan awal, pengiriman ulang, kedaluwarsa, challenge tanpa sesi bisnis, pembatasan laju, pencabutan dan MFA pemulihan.
- AT-04 memeriksa dua tautan serta sesi lama. AT-05 dan AT-06 menguji penggantian jabatan, permintaan izin, keputusan terpisah dan suspend. Uji terhadap worker, impor dan unduhan tidak dihapus dari kriteria.
- NFR-06 diotomatisasi pada enam viewport untuk login. Jalankan pengujian perangkat nyata dan UAT sebelum pilot. Lihat [rincian hasil](TEST_RESULTS.md).
