# Runbook pemulihan dan keputusan rollback

Perintah dump, restore dan konfigurasi terdapat di bagian 6–7 dokumen 17. Salin lembar ini setiap kali latihan. Target RPO 24 jam menghitung selisih antara gangguan dan snapshot konsisten terakhir. Target RTO 4 jam dihitung dari awal gangguan sampai layanan disahkan kembali.

| Kondisi | Tindakan pertama | Kapan membuka kembali |
|---|---|---|
| Rilis web gagal, skema kompatibel | Balikkan symlink dan digest setelah menahan penulisan | Readiness dan tugas utama lulus |
| Impor salah satu RT | Batasi kelompok, simulasikan undo | Rekap RT cocok tanpa menghapus perubahan RT lain |
| DB rusak atau migrasi tidak kompatibel | Bekukan penulisan dan worker, salin bukti, pulihkan di host terpisah | Saldo, identitas, izin, dokumen dan perubahan setelah snapshot diperiksa |
| Bucket hilang | Pulihkan versi objek berdasar manifest | Checksum serta akses privat sesuai |
| Kunci tidak tersedia | Aktifkan prosedur pemulihan kunci oleh pemegang yang ditunjuk | Data uji dapat dibaca dan akses lama dikendalikan |

## Lembar latihan

- [ ] Catat versi, ID snapshot, checksum, waktu insiden, waktu snapshot dan pemegang keputusan.
- [ ] Isolasi target. Nonaktifkan email, Google dan integrasi eksternal. Pastikan layanan uji tidak menunjuk produksi.
- [ ] Pulihkan role, database, objek, kunci dan konfigurasi yang cocok. Terapkan kembali pencabutan akses dan daftar penghapusan sejak snapshot.
- [ ] Cocokkan saldo per RT, KK lintas RT, tiga sampel dokumen bila tersedia, audit dan penolakan akses. Daftar perubahan setelah snapshot harus direkonsiliasi sebelum cutover.
- [ ] Aktifkan hanya satu sumber penulisan. Catat waktu siap, RPO aktual, RTO aktual dan selisih yang diterima penanggung jawab.
- [ ] Hapus salinan uji sesuai prosedur, buat backup baru, catat penanggung jawab perbaikan dan tanggal latihan berikutnya.

Jika target gagal, jangan menyatakan latihan sukses. Tinjau frekuensi backup, kapasitas restore dan kebutuhan arsip WAL sebelum memperluas cakupan.
