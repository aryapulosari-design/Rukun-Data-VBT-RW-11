# Memindahkan data lama tanpa mengetik ulang

Template dapat diisi sekarang. Tombol aplikasi di panduan ini merupakan rancangan untuk pengembang. Gunakan contoh fiktif selama latihan.

## Pilih jalur kerja

| Kondisi | Langkah |
|---|---|
| RT punya Excel lama | Gandakan file, pilih tab dan baris judul, petakan kolom. Tidak perlu menyalin semua data ke template |
| Mulai pendataan baru | Salin templates/Template_Warga.xlsx per RT, isi tab Warga mulai baris 6. Ada 500 baris berformat. Buat salinan lanjutan jika perlu |
| Beberapa pengurus mengisi bersama | Impor template ke Google Sheets privat milik organisasi. Batasi editor ke pengurus RT yang berwenang. Gunakan satu file per RT karena tab bukan pembatas akses |
| RW memiliki satu buku gabungan | Admin dengan izin lintas RT memilih kolom RT atau menetapkan satu RT per tab. Periksa rekap tiap RT sebelum menyetujui |
| Tanpa koneksi API Google | Di Sheets pilih File, Download, Microsoft Excel (.xlsx). Unggah salinan terbaru dan catat waktu unduh |
| Koneksi Google aktif | Di RukunData pilih Hubungkan Google, pilih file, pilih tab, tentukan rentang lalu klik Ambil pratinjau. Lanjutkan setelah memeriksa perubahan |

Jangan aktifkan publikasi ke web atau akses siapa pun yang memiliki tautan. Jangan kirim data asli melalui grup percakapan. Gunakan perangkat pengurus dan penyimpanan yang disetujui. Bila kewenangan menyimpan data di Google belum jelas, gunakan jalur Excel lokal.

## Kamus template

Header berada di B5:N5. Jangan gabungkan sel. Isi satu penghuni per baris. Kolom B–F dan J wajib untuk template. Kolom lain boleh kosong bila tidak diperlukan atau belum diketahui.

| Kolom | Isi dan pemeriksaan |
|---|---|
| B • RT | Teks seperti 01. Harus terdaftar. RT akun tunggal dapat diisikan server jika kolom lama tidak ada. Tolak perbedaan RT |
| C • Kode Rumah | Kode tetap per RT, misalnya A1-12. Gunakan kode sama untuk semua penghuni rumah ini |
| D • Alamat Domisili | Alamat aktual, misalnya Blok A1 No 12. Kode rumah sama dengan alamat berbeda masuk pemeriksaan |
| E • Kode Warga | Kode unik dalam satu RW, misalnya M11-01-0001. Jangan gunakan nomor baris atau mengganti kode saat pindah RT |
| F • Nama Lengkap | Nama sesuai catatan yang diperiksa. Kemiripan nama hanya menjadi usulan pemeriksaan |
| G • NIK | Opsional. Jika diisi, wajib 16 digit teks. Pemeriksaan format tidak membuktikan identitas resmi |
| H • Nomor KK | Opsional, 16 digit teks. Boleh sama untuk beberapa anggota. Jangan isi dengan angka pengganti |
| I • Hubungan KK | Kepala, Pasangan, Anak atau Lainnya. Isi bila KK tersedia |
| J • Domisili | Tetap atau Sementara. Perjelas definisi keduanya bersama RW |
| K • Hunian | Milik, Kontrak, Kos atau Menumpang. Penghuni kontrakan bisa berdomisili tetap |
| L • Tanggal Lahir | Tanggal Excel atau YYYY-MM-DD. Tolak tanggal mendatang |
| M • Mulai Tinggal | Tanggal aktual. Jika tidak diketahui, gunakan tanggal pendataan sebagai awal observasi setelah dikonfirmasi dan tandai tanggal asli tidak diketahui |
| N • Jenis Kelamin | L atau P jika tersedia. Jangan menyimpulkan dari nama |

**Sebelum menempel data**, pastikan RT, kode dan kedua nomor identitas berformat Text di Excel atau Plain text di Sheets. Tempel nilai saja. Jika nomor 16 digit sudah tersimpan sebagai angka, perubahan format belakangan tidak mengembalikan digit yang hilang. Minta pengurus memeriksa sumber asli. Tahan nomor dalam notasi ilmiah, angka yang dibulatkan dan sel hasil rumus. Jangan menebak digit. Lihat [panduan Microsoft](https://support.microsoft.com/id-id/excel/format-numbers-as-text).

## Menghadapi format lama

1. Simpan salinan asli terbatas. Catat tanggal potong dan total baris data menurut pengurus. Jangan sertakan baris subtotal atau judul berulang.
2. Pilih lembar dan header sebenarnya. Untuk CSV pilih UTF-8, pemisah koma atau titik koma, dan impor kolom identitas sebagai teks. Konversi XLS lama ke XLSX setelah memeriksa digit.
3. Cocokkan Nama Warga dengan Nama Lengkap, No KTP dengan NIK dan No KK dengan Nomor KK. Pisahkan TTL secara manual bila format ambigu. Jangan menafsirkan 03/04/05 tanpa konfirmasi.
4. Untuk rumah tanpa kode, kelompokkan alamat di RT yang sama lalu minta persetujuan atas kode hasil usulan. Jika tidak ada kode warga, buat kode stabil di server setelah deduplikasi dan kembalikan daftar kode kepada RT melalui unduhan terbatas. Pakai kode ini pada pembaruan berikutnya.
5. Peta kolom dapat disimpan per RT dan susunan judul. Perubahan judul mewajibkan pemeriksaan ulang. Tolak dua kolom yang dipetakan ke atribut sama.
6. Pilih tanggal observasi. Periksa sampel rumah, orang dan KK. Bandingkan jumlah baris nonkosong dengan lima kelompok hasil. Setelah persetujuan, simpan nomor proses, waktu dan ringkasan per RT.
7. Perbaiki baris yang ditahan di sumber lalu ambil pratinjau baru. Catat juga rumah kosong melalui menu Rumah. Jangan membuat warga bernama “Kosong”.

## Aturan implementasi impor

- Batasi awal 10 MiB dan 10.000 baris data per proses. Batasi pula ukuran hasil ekstraksi dan waktu kerja. Tolak berkas terkunci, makro, rumus pada kolom yang dipakai dan format tidak dikenal. Abaikan baris kosong berformat. Tampilkan baris tersembunyi dalam hitungan dan minta konfirmasi.
- Cocokkan kode warga dalam RW, lalu periksa konsistensi NIK bila ada. NIK sama dengan kode berbeda, dua nilai berbeda untuk satu kode, atau dugaan pindah RT masuk konflik. Balas “Perlu tinjauan RW” tanpa membuka data RT lain. Nama dan tanggal lahir yang mirip tidak boleh digabung otomatis.
- Prioritas klasifikasi satu baris adalah ditolak, konflik, tetap, berubah, baru. Kode duplikat dalam satu file ditahan sebagai satu kelompok. Pencocokan yang belum pasti selalu ditinjau. Nilai kosong berarti tidak ada pembaruan. Pengosongan data dilakukan lewat formulir terpisah.
- Simpan salinan pratinjau sementara, nomor versi data tujuan dan sidik isi. Perubahan sumber Sheets atau data tujuan setelah pratinjau membatalkan konfirmasi lama. Pada unggahan lokal, tampilkan waktu dan nama file karena aplikasi tidak bisa melihat perubahan file di laptop.
- Konfirmasi memeriksa ulang izin, versi dan kunci permintaan. Simpan rumah, KK, orang dan hunian terkait dalam transaksi yang sama. Pisahkan kelompok lintas RT yang saling bergantung untuk tinjauan RW. Klik ganda mengembalikan hasil proses yang sama.
- Sediakan pembatalan dalam 24 jam sebagai usulan awal. Tampilkan dampak lebih dahulu. Pulihkan hanya kelompok yang versinya belum berubah tanpa relasi baru, termasuk surat atau mutasi. Sisanya masuk koreksi manual. Catatan audit tetap ada.


## Latihan rekonsiliasi

Impor Latihan.csv ke lingkungan uji kosong dengan kewenangan RW. Gunakan tanggal laporan 28 Desember 2026. Hasil yang diharapkan ialah 3 orang, 2 rumah, 2 tetap, 1 sementara, 0 KK teridentifikasi dan 3 orang belum terhubung KK. Akun RT 01 hanya boleh menyimpan dua baris pertama. Impor ulang persis menghasilkan 3 baris tetap pada tingkat RW. Ubah hunian U-003 menjadi Menumpang untuk menguji satu pembaruan. Menghapus U-002 dari file tidak boleh mengeluarkannya dari sistem.
