# Roadmap berbasis hasil

Setiap tahap selesai setelah hasilnya didemonstrasikan. Urutan ini tidak menyatakan tanggal selesai. Siapkan sampel tersamarkan, keputusan privasi dan akses organisasi bersamaan dengan pengembangan lokal.

| Urutan | Pekerjaan | Dependensi | Gerbang |
|---|---|---|---|
| A | Lingkungan lokal, autentikasi, wilayah dan izin | Data sintetis | AT-01–07 lulus pada dua RW |
| B | Rumah, KK, warga dan pencarian | A | AT-08–14, tidak ada hitung ganda |
| C | Impor, pratinjau, transaksi dan undo | B | AT-15–22, angka Excel terjaga |
| D | Mutasi, rekap, audit, PWA dan restore | A–C | AT-23–30, seluruh NFR dan persetujuan pilot |
| E | Picker Google dan impor terotorisasi lintas RT | Pilot diterima dan persetujuan Google | AT-31–33 |
| F | Pindah lintas RT, verifikasi dan surat | D dan keputusan sekretariat | AT-34–39, regresi, peluncuran bertahap |
| G | Perubahan wilayah, onboarding dan keluar | Kesiapan layanan | AT-40–42, uji isolasi tenant |
| Opsional | Flutter dan peta internal | Riset kebutuhan setelah pilot | Susun spesifikasi baru sebelum implementasi |

Rencana per modul tersimpan di superpowers/plans. Setiap tahap mempunyai tes integrasi Rust dan pemeriksaan layar. Jangan mengaktifkan rute P1 jika masih pada P0. Terbitkan versi pra-rilis untuk staging sebelum pilot nyata.

## Definisi selesai per perubahan

Kriteria SRS teruji, pemeriksaan format dan tipe lulus, migrasi dari versi sebelumnya berhasil, akses lintas wilayah ditolak, antarmuka HP bisa dipakai, perubahan sensitif tercatat dan tersedia cara kembali. Lampirkan bukti sintetis serta daftar yang belum diuji.
