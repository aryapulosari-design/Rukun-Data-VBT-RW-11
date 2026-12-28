# Alur pengguna dan hak akses

Matriks dasar ada pada PRD bagian 3. Operator di SRS berarti sekretaris yang mendapat penugasan. Penerbit adalah ketua yang disahkan per jenis surat. Operator teknis mengurus infrastruktur dan tidak otomatis mempunyai izin aplikasi untuk melihat warga.

## Alur layanan

| Peran | Mulai | Keputusan | Akhir atau pemulihan |
|---|---|---|---|
| Super Admin | Daftar RW → tambah kelurahan dan nomor | Periksa duplikat dan undang admin pertama | Tunggu aktivasi atau batalkan undangan |
| Admin RW | Daftar RT → pilih ketua | Pastikan wilayah dan masa berlaku | Aktifkan, tampilkan status, cabut sesi lama bila penggantian |
| Ketua RT | Rumah → pilih atau buat → tambah penghuni | Cari calon duplikat, hubungkan KK bila ada | Konfirmasi dan periksa riwayat atau simpan draf |
| Sekretaris | Impor → pilih sumber → cocokkan kolom | Periksa data yang ditolak | Kirim ke antrean ketua, tanpa tombol menyetujui |
| Ketua RT | Mutasi → pilih orang dan tanggal | Jika lintas RT, tujuan harus menerima | Berhasil atomik atau tetap di asal dengan alasan penolakan |
| Ketua RW | Rekap → bulan → RT belum lengkap | Minta koreksi dan pantau versi | Unduh agregat berlabel cakupan |
| Penerbit | Surat → draf → tinjau isi | Setujui atau kembalikan dengan alasan | Nomor dialokasikan sekali. Jika PDF gagal, ulangi render nomor yang sama |

## Izin tambahan

| Izin | Bawaan | Batas |
|---|---|---|
| territory.manage | Super Admin dan Admin RW | RW sendiri untuk admin lokal |
| registry.write | Ketua RT | Sekretaris perlu pemberian tertulis per RT |
| identity.reveal | Tidak ada | Tujuan wajib, autentikasi ulang, satu objek, tercatat |
| import.prepare | Ketua RT | Sekretaris dapat diberi izin |
| import.commit | Ketua RT | Admin RW perlu izin terpisah per RW. Sekretaris selalu ditolak |
| report.aggregate | Ketua RT dan Admin RW | Sesuai wilayah aktif |
| export.personal | Tidak ada | Persetujuan independen berjangka, kolom dan cakupan eksplisit |
| letter.issue | Tidak ada | Penanda tangan yang ditetapkan per jenis dan wilayah |

Permintaan diajukan pemegang tugas. Penanggung jawab RW yang berbeda memeriksa alasan, cakupan dan waktu berakhir. Bila pemohon adalah satu-satunya pemeriksa, tunda sampai ada pemeriksa sah lain. Cabut izin jika tugas berakhir. Catat keputusan ditolak maupun diterima. Pengembang tidak boleh memberi dirinya akses rutin.

## Status

- Undangan bergerak dari tertunda ke terpakai, kedaluwarsa atau dicabut. Pengiriman ulang membatalkan tautan sebelumnya.
- Impor bergerak dari diterima ke dipetakan, divalidasi, ditinjau, diproses, lalu selesai, sebagian atau gagal. Pembatalan membentuk kejadian kompensasi tersendiri.
- Surat bergerak dari draf ke diajukan, disetujui, menunggu PDF, lalu terbit. Penolakan mengembalikan ke draf. Nomor terbit yang dibatalkan tetap tersimpan.
- Sesi yang kehilangan izin saat formulir terbuka harus menghentikan penulisan dan mengarahkan pengguna ke pilihan wilayah sah.
