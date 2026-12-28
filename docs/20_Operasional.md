# Operasional, dukungan dan siklus pelanggan

| Frekuensi | Penanggung jawab | Pekerjaan dan bukti |
|---|---|---|
| Harian | Operator | Readiness, backup, disk, antrean dan galat. Simpan ringkasan teknis |
| Mingguan | Koordinator RT | Baris tertunda, mutasi, data tanpa KK dan tiket koreksi. Catat pemilik dan tenggat |
| Bulanan | Admin RW dan operator | Rekonsiliasi, izin berakhir, undangan lama, uji restore dan peninjauan biaya infrastruktur |
| Tiap rilis | Pengembang | Catatan versi, migrasi, kompatibilitas API, tes dan rollback |
| Tiap pergantian | RW | Cabut akun lama, periksa MFA dan alihkan domain serta dukungan |

## Monitoring dan tiket

Alarm awal bila readiness gagal tiga kali berturut-turut per menit, disk mencapai 80%, umur backup melebihi 24 jam atau tugas impor tertua berjalan lebih dari 10 menit tanpa progres. Tinjau juga lonjakan 5xx. Simpan request_id, versi, waktu, jenis pekerjaan dan durasi. Saring nama, identitas, alamat, token, query dan isi file sebelum mengirim galat ke layanan pemantauan.

Prioritas kritis mencakup paparan data, saldo rusak dan layanan lumpuh. Operator segera membatasi modul, memberi kabar ke penanggung jawab dan memakai runbook pemulihan. Prioritas tinggi mencakup impor gagal berulang tanpa kehilangan data. Sediakan jalur alternatif dan jadwalkan perbaikan. Masalah kosmetik dicatat untuk sprint berikutnya. Jam layanan dan kontak ditetapkan saat serah terima.

## Onboarding RW baru

Verifikasi mandat pengurus, daftar wilayah, pemilik data, persetujuan penyedia dan ketentuan keluar. Buat tenant kosong, admin terpisah dan konfigurasi nomor. Jalankan uji dengan data fiktif, pastikan tenant lain tidak terlihat, lalu migrasikan satu RT. Rekonsiliasi dan latih pengganti sebelum memperluas.

## Penghentian layanan

Konfirmasi permintaan melalui penanggung jawab yang berwenang. Tetapkan tanggal pembekuan, buat ekspor terbatas berisi data terkait, kamus kolom, riwayat dan manifest dokumen. Serahkan lewat kanal privat. Catat checksum dan penerimaan. Cabut akun serta integrasi, tutup tenant dan hapus data sesuai jadwal yang disetujui termasuk siklus backup. Jangan menghapus data yang masih memiliki kewajiban simpan. Berikan bukti penyelesaian dan catat pengecualian.

## Perubahan versi

Gunakan penomoran mayor untuk kontrak tidak kompatibel, minor untuk tambahan kompatibel dan patch untuk perbaikan. Simpan daftar perubahan, tindakan operator dan kontrak klien yang terdampak. Jaga /api/v1 selama klien lama masih didukung. Tentukan jendela penghentian bersama pelanggan sebelum menghapus versi.
