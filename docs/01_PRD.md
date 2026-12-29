# RukunData
## Dokumen kebutuhan produk untuk pengurus RT dan RW

**Draf 2.0 • 28 Desember 2026**  
Velkira Studio / Uji coba RW 11 Merjosari, Kota Malang  
Nama produk masih sementara. Dokumen ini menjadi acuan pengembangan dan uji penerimaan.

## 1. Masalah yang ingin diselesaikan

Pengurus sudah memiliki Excel. Memindahkannya ke aplikasi harus mengurangi pekerjaan mereka. Ketua RT perlu menjawab “Siapa yang masih tinggal di rumah A1/12?” meski pemiliknya tinggal di tempat lain. Ketua RW perlu menjawab “RT mana yang sudah memeriksa data bulan ini?” tanpa mengumpulkan ulang 18 file.

Mulai dari satu RT yang memiliki data rumah, keluarga dan penghuni sementara. Siapkan RT 01–18 sebagai konfigurasi awal yang dapat diubah. Konfirmasi daftar aktif kepada RW sebelum membuka akun. Jangan memakai angka KK dari profil publik sebagai saldo awal.

**Sumber kebenaran setelah migrasi** adalah catatan terkonfirmasi di PostgreSQL. File Excel dan Google Sheets adalah sumber masukan. Perubahan di luar aplikasi baru berlaku setelah pengurus memeriksa dan menyetujui perbedaannya.

## 2. Batas rilis

| Rilis | Yang harus bisa dilakukan pengurus | Syarat selesai |
|---|---|---|
| P0 • Uji coba | Masuk, kelola wilayah, catat rumah dan KK, input manual, impor XLSX/CSV dan hasil unduhan Sheets, tinjau perubahan, catat mutasi, ekspor rekap, audit | Satu RT merekonsiliasi data dan tim berhasil memulihkan cadangan |
| P1 • Peluncuran RW | Pilih Google Sheets privat langsung, impor beberapa RT, pantau verifikasi bulanan, buat surat dan arsipkan PDF | Semua skenario akses dan impor lintas wilayah lulus sebelum perluasan |
| P2 • Pengembangan | Peta internal, Flutter dan onboarding RW kedua dengan isolasi data | Ada kebutuhan terkonfirmasi dan pengujian pemisahan RW |

Ruang lingkup tidak mencakup iuran, transaksi keuangan, akun warga, pencarian identitas publik, sinkronisasi dua arah, OCR, atau perubahan data resmi Dukcapil. Penggunaan komersial memakai perangkat lunak yang sama dengan konfigurasi tiap RW terpisah. Data uji coba Merjosari dilarang menjadi materi demo pelanggan lain.

## 3. Pengguna dan izin

Setiap orang memiliki akun pribadi. Jabatan, wilayah dan masa tugas ditentukan melalui penugasan. Izin yang tidak diberikan ditolak oleh server, termasuk untuk unduhan dan pekerjaan latar belakang.

| Tindakan | Super Admin Velkira | Admin RW | Ketua RT | Sekretaris |
|---|---|---|---|---|
| Membuat RW dan admin pertamanya | Ya | Tidak | Tidak | Tidak |
| Membuat RT dan akun pengurus RT | Ya | Dalam RW sendiri | Tidak | Tidak |
| Mengatur sekretaris | Ya | Dalam RW sendiri | Mengusulkan | Tidak |
| Rekap | Status layanan | Semua RT sendiri | RT sendiri | Sesuai tugas |
| Membaca detail dan mengubah warga | Tidak secara bawaan | Izin khusus berjangka | RT sendiri | Hanya izin yang diberikan |
| Menyiapkan impor | Tidak | Izin impor RW | RT sendiri | Jika ditugaskan |
| Menyetujui impor | Tidak | Izin impor RW | RT sendiri | Tidak |
| Ekspor identitas lengkap | Tidak | Persetujuan khusus | Persetujuan khusus | Tidak |
| Verifikasi akhir bulan | Tidak | Pantau dan buka ulang dengan alasan | RT sendiri | Siapkan draf |

**Pergantian ketua.** Admin memilih pengurus lama, calon pengganti dan tanggal efektif. Sistem menampilkan tugas terbuka. Saat pergantian, tutup penugasan lama, cabut sesi dan izin unduh, lalu aktifkan pengganti setelah undangan diterima. Jika aktivasi tertunda, tandai jabatan kosong. Data dan riwayat tetap milik wilayah. Cegah pencabutan admin RW terakhir tanpa pengganti atau prosedur pemulihan.

## 4. Alur layar dan kebutuhan fungsional

### RD-01 • Identitas dan penyiapan wilayah

Super Admin membuat RW dengan kelurahan dan kota, lalu RT satuan atau rentang nomor. Tolak RT ganda dalam RW yang sama. Akun baru menerima tautan aktivasi sekali pakai dengan masa berlaku 24 jam. Setelah kedaluwarsa, kirim undangan baru dan batalkan yang lama. Wajibkan verifikasi dua langkah untuk pengurus. Sesudah verifikasi, pengguna dapat memilih agar browser pribadi membuka kembali beranda selama 30 hari tanpa mengulangi login. Pada komputer bersama, biarkan pilihan ini kosong. Jika satu orang memegang dua jabatan, tampilkan pilihan wilayah aktif dan minta konfirmasi ketika berpindah.

### RD-02 • Beranda

Di HP, tampilkan wilayah aktif, pencarian, tombol Tambah warga dan Impor, lalu jumlah penghuni, KK teridentifikasi, rumah dan draf. Di laptop, tambahkan tabel RT dengan tanggal pembaruan, penanggung jawab dan status. Klik angka membuka daftar terfilter sesuai hak akses. Jika data belum masuk, tampilkan “Belum didata” agar tidak terbaca sebagai nol.

Urutan status bulanan adalah Belum didata, Draf, Perlu pemeriksaan dan Terverifikasi. Ketua RT melihat total, selisih dan baris tertunda sebelum menandai selesai. Setiap koreksi setelah verifikasi membuka ulang bulan terdampak, mencatat alasan dan mempertahankan versi laporan terdahulu.

### RD-03 • Rumah, kepemilikan dan penghuni

Daftarkan rumah kosong tanpa membuat warga fiktif. Simpan kode rumah per RT, alamat, blok, nomor dan unit bila ada. Bedakan rumah kosong yang telah diperiksa dari rumah yang statusnya belum diketahui. Catat pemilik secara terpisah jika diperlukan. Pemilik di luar wilayah tidak menambah jumlah penghuni. Satu rumah dapat ditempati beberapa KK dan penghuni kos. Perubahan alamat tidak menghapus riwayat.

### RD-04 • KK dan individu

Cari berdasarkan nama atau kode rumah. Pencarian NIK utuh memerlukan izin dan tidak menampilkan saran identitas lintas RT. Pilih rumah, pilih atau tambah KK jika diketahui, lalu isi orang. Gunakan kode internal stabil untuk warga tanpa NIK. KK kosong tidak membuat satu keluarga bersama. Catat hubungan keluarga secara terpisah dari hunian. Peringatkan jika ada dua kepala aktif pada KK yang sama. Alamat KK tidak otomatis ikut berubah saat pindah kos.

Simpan draf bila data wajib belum lengkap. Data opsional yang belum diketahui tetap kosong. Informasi pendidikan, pekerjaan, agama dan kontak hanya diaktifkan jika RW mendokumentasikan tujuan dan kewenangan. Jangan meminta foto KTP atau KK pada versi awal.

### RD-05 • Migrasi dan pembaruan massal

Masuk ke Manajemen Data, pilih sumber, wilayah, lembar dan baris judul. Cocokkan kolom lama, periksa sampel tersamarkan lalu jalankan validasi. Tampilkan jumlah baru, berubah, tetap, konflik dan ditolak per RT. Jumlah kelima kelompok harus sama dengan baris nonkosong. Unduh laporan koreksi berisi nomor baris, kolom, kode masalah dan tindakan. Jangan menyalin NIK atau KK penuh ke laporan ini.

Mode awal hanya menambahkan data baru. Mode pembaruan memerlukan pilihan eksplisit per perubahan. Sel kosong tidak menimpa nilai lama. Baris yang hilang tidak menandakan pindah. Pengurus dapat menyimpan hanya kelompok valid yang seluruh relasinya siap. Jika satu kelompok gagal, batalkan transaksi kelompok itu dan tampilkan hasil lainnya. Rincian ada di panduan 11.

### RD-06 • Mutasi dan koreksi

| Kejadian | Data minimum | Dampak pada tanggal efektif |
|---|---|---|
| Lahir | Nama, tanggal, rumah, wali atau relasi bila tersedia | Tambah individu dan hunian setelah dikonfirmasi |
| Masuk | Warga, tujuan, tanggal, domisili | Buka hunian setelah pemeriksaan duplikat |
| Pindah rumah satu RT | Rumah baru dan tanggal | Tutup hunian lama lalu buka hunian baru |
| Pindah antar-RT satu RW | Usulan RT asal, tujuan, tanggal dan penerimaan RT tujuan | Alihkan hak lihat aktif dan hunian dalam satu transaksi |
| Keluar RW | Tanggal dan alasan minimum | Tutup hunian aktif. Jangan salin identitas ke RW lain |
| Meninggal | Tanggal dan verifikasi pengurus | Akhiri hunian serta keanggotaan aktif, pertahankan riwayat sesuai retensi |

Selama usulan pindah menunggu atau ditolak, warga tetap dihitung di asal. Tujuan hanya melihat data yang perlu untuk mengambil keputusan. Jika salah tanggal, pengurus membuat koreksi beralasan. Tolak rentang tumpang tindih, tanggal sebelum lahir dan mutasi aktif setelah meninggal. Perubahan mundur wajib memperlihatkan bulan laporan yang ikut berubah.

### RD-07 • Rekap dan ekspor

Pilih tanggal acuan, RT dan jenis rekap. Rekap PDF mencantumkan periode, wilayah, waktu pembuatan WIB, cakupan verifikasi dan versi. XLSX berisi angka agregat secara bawaan. Ekspor detail memerlukan tujuan, izin terpisah, autentikasi ulang dan catatan audit. Batasi tautan unduh privat hingga 15 menit, cek kembali izin saat diunduh.

| Ukuran | Definisi |
|---|---|
| Penghuni aktif | Orang unik dengan hunian terkonfirmasi yang mencakup tanggal laporan |
| Tetap dan sementara | Dua kategori domisili yang jumlahnya sama dengan penghuni aktif |
| KK teridentifikasi | KK unik yang memiliki sedikitnya satu penghuni aktif dalam cakupan. Hitung ulang di RW agar KK lintas RT tidak terhitung dua kali |
| Belum terhubung KK | Orang aktif yang belum memiliki relasi KK. Laporkan terpisah |
| Rumah dihuni | Rumah unik dengan sedikitnya satu penghuni aktif |
| Cakupan verifikasi | Banyak RT terverifikasi dibagi jumlah RT aktif pada periode itu. Tampilkan “Belum tersedia” jika penyebut nol |
| Saldo akhir | Saldo awal ditambah lahir dan masuk, dikurangi meninggal dan keluar, ditambah koreksi bersih. Pindah internal RW berdampak nol pada total RW |

### RD-08 • Persuratan dan folder dokumen

Pengurus memilih warga dan templat yang disetujui RW, memeriksa isian, menyimpan draf, lalu mengajukan persetujuan sesuai jenis surat. Setelah disetujui, sistem mengalokasikan nomor unik per penerbit, jenis dan tahun secara atomik. Simpan PDF privat beserta versi templat. Surat dibatalkan tetap memiliki nomor dan alasan. Pengganti memperoleh nomor baru dan referensi ke surat lama. Konfirmasi format nomor, penandatangan dan jenis surat dengan pengurus sebelum aktivasi.

Arsip menampilkan folder wilayah, tahun, bulan dan jenis surat. Pencarian memakai nomor atau tanggal. Simpan berkas dengan ID acak tanpa NIK di nama file. Pemeriksaan izin berlaku juga saat membuka tautan langsung. Jangan menyimpan dokumen identitas dalam repositori proyek.

### RD-09 • Pengalaman penggunaan

Gunakan bahasa Indonesia, tanggal lokal, ukuran teks utama minimal 16 px dan sasaran sentuh minimal 44 px. Tampilkan label selain warna. Di layar 360 px gunakan kartu ringkas dan detail yang dapat dibuka. Saat jaringan putus, hentikan pengiriman dan sediakan pemeriksaan status sebelum mencoba lagi. PWA hanya menyimpan aset statis publik. Jangan menyimpan daftar warga, dokumen atau respons API di cache luring.

## 5. Target penerimaan yang diusulkan

- Pada data uji 10.000 penghuni dan 20 pengguna bersamaan, 95% pencarian selesai dalam 2 detik dan beranda dalam 3 detik. Catat konfigurasi server dan beban saat mengukur.
- Pratinjau 1.000 baris standar selesai dalam 60 detik pada server uji. Impor besar menampilkan progres. Semua angka ini target pengujian.
- Impor ulang tanpa perubahan menghasilkan nol warga tambahan. Selisih rekap harus terjelaskan per baris. Setiap kasus akses lintas wilayah tanpa izin wajib ditolak.
- Dua pengurus uji dapat mencari rumah, mencatat penghuni dan mengunduh rekap tanpa pendamping setelah satu sesi pelatihan.
- Target kehilangan data maksimal 24 jam dan pemulihan maksimal 4 jam. Uji dengan pemulihan nyata sebelum data produksi.

## 6. Keputusan sebelum peluncuran

RW mengesahkan daftar wilayah, pemegang izin, tujuan penggunaan atribut, periode simpan, prosedur koreksi warga serta format surat. Tim teknis menguji 2–3 struktur Excel yang sudah disamarkan, menilai lokasi penyimpanan dan menyiapkan akun organisasi. Pengurus dan pengembang menandatangani hasil uji pada dokumen 15. Jika izin integrasi Google belum siap, tetap gunakan jalur unduh XLSX.

Rujukan wilayah tersedia pada [profil RW XI](https://rw11merjosari.org/tentang-kami/) dan [kegiatan RT 01–18](https://rw11merjosari.org/2026/08/27/rw-xi-merjosari-sambut-tim-verifikasi-lapangan-proklim-utama-2026-klhk-dan-dlh-jatim/).

## 7. Ukuran keberhasilan produk

Pada bulan pertama pilot, ukur waktu menghasilkan rekap dari permintaan sampai unduhan. Bandingkan median tiga tugas yang sama di Excel dan RukunData dengan pengurus yang sama. Target usulan adalah penurunan waktu 30% tanpa selisih yang tidak dijelaskan. Jika baseline belum diukur, laporkan menit aktual. Catat juga jumlah koreksi per 100 baris, tiket dukungan dan penyebab penundaan. Jangan mengirim isi catatan warga ke analitik.

## 8. Prioritas dan keputusan

Dokumen MVP menetapkan urutan rilis. SRS mendefinisikan perilaku terukur. Aturan bisnis mengatur pengecualian. Jika terjadi pertentangan, hentikan perubahan yang berisiko pada data, catat keputusan pengurus dan perbarui semua artefak terkait. Versi ini menambahkan persyaratan pemulihan akun, pemekaran RT, pengalihan kepemilikan, pergantian KK, konflik pembaruan, operasional dan pengujian.
