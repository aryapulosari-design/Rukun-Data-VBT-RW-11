# Blueprint antarmuka per layar

Contoh visual ada di awal buku panduan HTML. Angka pada mockup berasal dari latihan. Gunakan satu konteks wilayah aktif yang terlihat di setiap layar. Menu desktop berada di kiri dan isi utama di kanan. Pada HP tampilkan Beranda, Warga, Rumah, Lainnya di bawah. Impor dan Tambah warga juga tersedia dari beranda.

| Rute web | Informasi utama | Tindakan dan validasi | Keadaan kosong atau gagal |
|---|---|---|---|
| /masuk | Email, sandi, langkah MFA | Masuk, kirim pemulihan, masukkan kode | Pesan umum tanpa mengungkap akun |
| /aktivasi | Wilayah, peran, tanggal akhir | Atur sandi dan faktor kedua, konfirmasi | Undangan lama mengarahkan ke pengurus |
| /wilayah | Daftar penugasan pribadi | Pilih satu wilayah aktif | Tampilkan kontak pemberi undangan |
| /platform | RW aktif, status layanan dan admin | Tambah RW, undang admin | Tidak ada tabel identitas warga |
| /rw | Jumlah RT, cakupan, status per bulan | Filter RT dan periode, unduh rekap | Belum didata berbeda dari nol |
| /rt | Pencarian, saldo, mutasi, draf | Tambah warga, impor atau lanjutkan draf | Arahkan ke impor pertama |
| /pengurus | Nama, jabatan, masa tugas, izin | Undang, alihkan, cabut dengan ringkasan dampak | Tahan pencabutan admin terakhir |
| /rumah | Filter blok, status dan kode | Tambah atau pilih rumah | Tawarkan rumah baru setelah pencarian |
| /rumah/:id | Alamat, pemilik, penghuni, KK, riwayat | Alihkan kepemilikan dengan tanggal | Tanpa penghuni tidak otomatis kosong |
| /kk/:id | Nomor tersamar, kepala, relasi, alamat KK | Tambah anggota atau pisah KK, tinjau tanggal | Tampilkan tugas pilih kepala |
| /warga | Daftar nama, kode, rumah, domisili | Filter, cari, buka detail | Kosongkan filter tanpa membuang data |
| /warga/baru | Rumah, identitas, KK, periode | Tinjau calon duplikat, simpan draf atau konfirmasi | Fokus ke kolom salah pertama |
| /warga/:id | Identitas tersamar, relasi, riwayat | Koreksi beralasan atau ajukan mutasi | Perubahan serentak membuka perbandingan versi |
| /impor | Sumber, lembar, header, tanggal potong | Pilih file, petakan, validasi | Tawarkan XLSX jika Google gagal |
| /impor/:id | Lima hasil, contoh baris, wilayah, selisih | Pilih kelompok valid, periksa perubahan lalu setujui | Versi usang wajib divalidasi ulang |
| /riwayat-impor | Waktu, aktor, jumlah, batas pembatalan | Simulasikan dampak, batalkan yang memenuhi syarat | Tautkan ke koreksi manual setelah batas |
| /mutasi | Jenis, orang, tanggal, tujuan | Tinjau perubahan saldo, setujui atau tolak | Pertahankan asal jika tertunda |
| /laporan | Tanggal, versi, cakupan, saldo | Unduh PDF atau XLSX, verifikasi bulanan | Tampilkan RT yang belum lengkap |
| /surat | Jenis, pemohon, templat, status | Tinjau isi, ajukan lalu terbitkan | Ulangi render dengan nomor tetap |
| /arsip | Wilayah, tahun, bulan, jenis | Cari, buka, unduh dokumen | Perbarui izin unduh tanpa URL publik |
| /audit | Aktor, waktu, tindakan, hasil | Filter periode dan jenis | Tidak menampilkan payload mentah |
| /profil | Penugasan, perangkat dan MFA | Keluar dari perangkat lain, ganti sandi | Jalur pemulihan terverifikasi |

## Alur formulir HP

Pisahkan pemilihan rumah, data orang, relasi KK dan ringkasan. Simpan draf di server setelah izin diperiksa. Tampilkan tahap aktif dan tombol kembali. Pada layar konfirmasi, baca ulang nama, RT, alamat dan tanggal efektif. Gunakan tindakan jelas seperti “Simpan 2 warga RT 01”. Jika pengguna menutup form yang belum tersimpan, beri pilihan kembali mengedit atau membuang perubahan.

## Keadaan bersama

Tampilkan indikator pemuatan dengan label. Setelah 10 detik beri status masih diproses dan pilihan melihat riwayat. Jika koneksi putus saat menulis, periksa ID permintaan lama sebelum mengizinkan ulangan. Jika sesi berakhir, hapus data layar dan minta masuk ulang. Jika izin baru lebih sempit, jangan memulihkan detail yang kini dilarang.
