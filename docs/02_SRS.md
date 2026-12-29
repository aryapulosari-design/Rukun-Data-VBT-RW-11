# SRS / Spesifikasi kebutuhan perangkat lunak

**RukunData 2.0 · 28 Desember 2026**  
Berlaku untuk web PWA internal, API Rust, worker dan basis data. P0 adalah pilot satu RT. P1 memperluas ke seluruh RW. P2 menyiapkan perubahan wilayah dan pelanggan baru. Seluruh butir berikut merupakan persyaratan yang akan dibuktikan, belum hasil pengujian.

## Lingkungan dan antarmuka

Browser modern pada Android dan desktop dengan HTTPS, lebar minimum 360 piksel CSS, keyboard atau sentuh. Server memakai PostgreSQL 16, penyimpanan privat, SMTP, serta OAuth Google opsional. Jika SMTP gagal, undangan tetap tertunda dan dapat dikirim ulang. Jika penyimpanan gagal, jangan menandai dokumen tersedia. Tanpa Google, gunakan XLSX. Koneksi internet diperlukan untuk data pribadi. Semua penulisan membawa konteks penugasan aktif, ID permintaan, serta versi untuk perubahan data.

## Kebutuhan fungsional

Kondisi awal untuk setiap tugas pengurus adalah sesi aktif, peran sesuai dan wilayah dipilih. Pengecualian berlaku untuk aktivasi dan pemulihan. Setiap kegagalan mempertahankan status konsisten dan menampilkan tindakan pemulihan.

| ID | Rilis | Modul | Aktor | Perilaku wajib | Bukti penerimaan | Uji |
|---|---|---|---|---|---|---|
| FR-01 | P0 | Wilayah | Super Admin | Buat RW dan RT unik per induk | Duplikat kedua ditolak, RW 12 tetap bisa dibuatkan RT 01 | AT-01 |
| FR-02 | P0 | Akun | Admin RW | Undang ketua RT dalam wilayahnya | Aktivasi pertama yang sah berhasil sekali, sisanya ditolak | AT-02 |
| FR-03 | P0 | Akun | Pengurus | Masuk dengan sandi dan faktor kedua | Tidak ada sesi bisnis hingga faktor kedua valid | AT-03 |
| FR-04 | P0 | Akun | Pengurus | Pulihkan sandi melalui tautan sekali pakai | Tautan lama gagal, sesi lama dicabut setelah reset berhasil | AT-04 |
| FR-05 | P0 | Akun | Admin RW | Ganti ketua dan hentikan akses lama | Pengurus lama tidak dapat mengunduh, riwayat tetap ada | AT-05 |
| FR-06 | P0 | Akses | Sekretaris | Batasi tindakan sesuai penugasan | Draf tersimpan dan konfirmasi ditolak | AT-06 |
| FR-07 | P0 | Akses | Ketua RT | Batasi seluruh pembacaan ke wilayah aktif | Tidak ada detail, jumlah atau unduhan lintas wilayah | AT-07 |
| FR-08 | P0 | Rumah | Ketua RT | Daftarkan rumah tanpa penghuni | Rumah bertambah satu, jumlah orang tetap | AT-08 |
| FR-09 | P0 | Rumah | Ketua RT | Simpan riwayat kepemilikan | Hanya riwayat rumah terpilih berubah, jumlah penghuni tetap | AT-09 |
| FR-10 | P0 | Warga | Operator | Simpan draf dan aktifkan setelah data wajib lengkap | Draf tidak dihitung sampai konfirmasi | AT-10 |
| FR-11 | P0 | KK | Ketua RT | Hubungkan beberapa KK pada satu rumah | Satu rumah, dua KK dan satu orang tanpa relasi KK | AT-11 |
| FR-12 | P0 | KK | Ketua RT | Tutup keanggotaan lama saat pemisahan KK | Laporan Januari memakai KK lama, Februari memakai KK baru | AT-12 |
| FR-13 | P0 | KK | Ketua RT | Tangani perubahan kepala KK | Status menunggu sampai disetujui, maksimal satu kepala aktif | AT-13 |
| FR-14 | P0 | Pencarian | Pengurus | Cari nama, alamat atau kode dengan hasil tersaring | Dua hasil terpisah dengan alamat dan identitas tersamarkan | AT-14 |
| FR-15 | P0 | Impor | Ketua RT | Baca XLSX, CSV dan XLSX hasil unduhan Sheets | Setiap jalur menghasilkan dua orang dan satu rumah | AT-15 |
| FR-16 | P0 | Impor | Operator | Petakan judul lama dan tinjau nilai | Lanjut diblokir sampai hanya satu sumber dipilih | AT-16 |
| FR-17 | P0 | Impor | Operator | Tahan identitas yang berisiko berubah | Angka ditahan, teks dipertahankan tepat termasuk nol awal | AT-17 |
| FR-18 | P0 | Impor | Ketua RT | Tolak baris di luar wilayah akun | Dua baris dapat disimpan, satu ditolak | AT-18 |
| FR-19 | P0 | Impor | Ketua RT | Deduplikasi kode dan konflik NIK | Kedua baris berkonflik, tidak ada penggabungan otomatis | AT-19 |
| FR-20 | P0 | Impor | Ketua RT | Cegah penulisan berulang | Satu hasil proses, impor berikutnya nol tambahan | AT-20 |
| FR-21 | P0 | Impor | Ketua RT | Lindungi data setelah pembaruan parsial | Hunian lama tetap dan orang tidak otomatis pindah | AT-21 |
| FR-22 | P0 | Impor | Ketua RT | Batalkan kelompok yang masih memenuhi syarat | Hanya kelompok independen yang utuh dipulihkan | AT-22 |
| FR-23 | P0 | Mutasi | Ketua RT | Catat kelahiran dan kematian efektif | Saldo tetap dengan dua kejadian terpisah | AT-23 |
| FR-24 | P0 | Mutasi | Ketua RT | Pertahankan riwayat kembali tinggal | Satu orang, dua periode, jeda tidak dihitung | AT-24 |
| FR-25 | P0 | Mutasi | Ketua RT | Pindahkan rumah tanpa menambah warga | Rumah tujuan aktif dan total orang tetap | AT-25 |
| FR-26 | P0 | Konflik | Operator | Deteksi perubahan bersamaan | Penulisan kedua menerima 409 dan pilihan muat ulang | AT-26 |
| FR-27 | P0 | Rekap | Ketua RT | Hitung saldo dan ekspor agregat | Dua orang, satu rumah, dua tanpa KK dan tanpa NIK | AT-27 |
| FR-28 | P0 | Audit | Admin RW | Catat akses khusus dan tindakan pengurus | Aktor, waktu, objek dan alasan tersedia tanpa identitas mentah | AT-28 |
| FR-29 | P0 | PWA | Pengurus | Pulihkan status saat koneksi terputus | Status diambil dari server, tidak ada pengiriman ganda | AT-29 |
| FR-30 | P0 | Pemulihan | Operator teknis | Pulihkan salinan di lingkungan terpisah | Jumlah cocok, akses terpisah, usia dan durasi tercatat | AT-30 |
| FR-31 | P1 | Google | Ketua RT | Ambil rentang privat yang dipilih | Konfirmasi berhenti tanpa perubahan dan tersedia jalur XLSX | AT-31 |
| FR-32 | P1 | Google | Ketua RT | Periksa ulang versi sumber | Versi lama ditolak dan perbedaan baru ditampilkan | AT-32 |
| FR-33 | P1 | Impor | Admin RW | Impor lintas RT dengan izin aktif | Tiga orang, dua rumah, rekap per RT 2 dan 1 | AT-33 |
| FR-34 | P1 | Mutasi | Ketua RT | Alihkan warga antar-RT dengan persetujuan | Penolakan mempertahankan asal, penerimaan mengubah RT sekali | AT-34 |
| FR-35 | P1 | Rekap | Ketua RT | Verifikasi dan revisi laporan bulanan | Versi terdahulu utuh, bulan terdampak perlu verifikasi ulang | AT-35 |
| FR-36 | P1 | Rekap | Admin RW | Pantau cakupan tanpa menggandakan KK | Satu KK unik tingkat RW dan cakupan 1 dari 2 | AT-36 |
| FR-37 | P1 | Surat | Penerbit | Alokasikan nomor unik dan simpan arsip privat | Nomor berbeda, tiap PDF sesuai versi templat | AT-37 |
| FR-38 | P1 | Surat | Penerbit | Batalkan dan terbitkan pengganti | Nomor lama tidak digunakan ulang, referensi asal tersimpan | AT-38 |
| FR-39 | P1 | Dokumen | Pengurus | Batasi unduhan sesuai hak saat akses | Tautan ditolak walau belum kedaluwarsa | AT-39 |
| FR-40 | P2 | Wilayah | Admin RW | Pecah atau gabung RT dengan tanggal efektif | Aktivasi ditahan sampai pemetaan lengkap dan total RW cocok | AT-40 |
| FR-41 | P2 | Pelanggan | Super Admin | Aktifkan RW terpisah tanpa menyalin data pilot | Rekap RW baru kosong sampai datanya sendiri ditambahkan | AT-41 |
| FR-42 | P2 | Pelanggan | Admin RW | Akhiri layanan melalui serah terima terverifikasi | Akses tertutup dan jadwal penghapusan terdokumentasi | AT-42 |

## Kebutuhan nonfungsional

| ID | Batas penerimaan | Metode pembuktian |
|---|---|---|
| NFR-01 | p95 pencarian ≤2 detik dan dashboard ≤3 detik | 20 sesi serentak pada 10.000 penghuni sintetis, 5 menit setelah pemanasan, catat latensi dari browser dan tingkat gagal |
| NFR-02 | 1.000 baris standar siap ditinjau ≤60 detik | Ulang tiga kali dan laporkan yang paling lambat beserta beban server |
| NFR-03 | Batas 10 MiB dan 10.000 baris data | Uji tepat batas dan tambah satu byte atau satu baris secara terpisah. Tolak kelebihan sebelum commit |
| NFR-04 | Tidak ada detail pribadi lintas wilayah atau dalam cache luring | Uji dua RW bernomor RT sama, logout lalu kembali, audit respons API, ekspor dan worker |
| NFR-05 | Kehilangan data maksimal 24 jam dan pemulihan maksimal 4 jam | Ukur umur snapshot dan durasi sampai aplikasi serta dokumen lolos pemeriksaan bulanan |
| NFR-06 | Tampilan 360 px, teks utama 16 px, target sentuh 44 px | Uji keyboard, fokus, pembesaran 200%, status dengan teks dan tugas di Android tanpa gulir horizontal halaman |
| NFR-07 | Tidak ada mutasi atau impor ganda saat percobaan ulang | Simulasikan respons hilang, dua klik dan dua pekerja mengambil tugas sama. Cocokkan jumlah transaksi |
| NFR-08 | Seluruh perubahan sensitif dapat ditelusuri tanpa data mentah di log | Sampel akses khusus, perubahan jabatan, koreksi, ekspor ditolak dan berhasil |
| NFR-09 | Dua pengurus menyelesaikan tiga tugas secara mandiri | Setelah pelatihan, amati pencarian rumah, penambahan penghuni dan unduhan rekap |
| NFR-10 | Sesi biasa diam 30 menit, perangkat pribadi 30 hari, undangan 24 jam | Majukan jam uji sampai sesaat sebelum batas dan tepat pada batas. Akses kedaluwarsa pada batas |

## Integritas dan keluaran

Istilah penghuni aktif, KK teridentifikasi dan cakupan verifikasi mengikuti PRD bagian RD-07. Jam audit UTC, tampilan Asia/Jakarta, tanggal sipil tanpa konversi zona. UUID eksternal berbeda dari kode warga dan NIK. Keluaran harus menyatakan periode, wilayah, versi dan status kelengkapan. Jika kolom opsional kosong, tampilkan “Belum tersedia”. Jangan menganggap nol atau mengisi otomatis dari nama.

## Perubahan kebutuhan

Pemilik produk mencatat alasan, ID terdampak, skema, migrasi, dampak izin, strategi pemulihan dan penguji. Pengurus RW menerima aturan pelayanan. Pengembang menjaga konsistensi kontrak. Bukti penerimaan mencatat versi dan tanggal. Perubahan belum disetujui tidak mengubah data historis.

## Penerapan lokal 0.1.0 • FR-01–07

FR-01 menerima satu nomor RT atau rentang berurutan 1–999 pada RW yang berwenang. Sistem menampilkan pratinjau jumlah. Seluruh rentang disimpan dalam satu transaksi atau dibatalkan bersama jika ada duplikat. Untuk FR-02 dan FR-05, pemberi tugas tidak boleh mengundang atau menunjuk dirinya sendiri sebagai pengganti.

Super Admin dibuat lewat bootstrap terbatas, tanpa registrasi publik. Admin RW hanya mengelola RT dan penugasan Ketua RT atau Sekretaris di RW aktif. Super Admin mengelola Admin RW, termasuk kewajiban menjaga admin aktif terakhir. Satu akun dapat memiliki beberapa penugasan, pemilihan dilakukan sesudah MFA. Penonaktifan berlaku pada penugasan sehingga RW lain tidak kehilangan haknya.

Undangan berlaku 24 jam, tautan pemulihan 15 menit, challenge MFA 5 menit dan sesi biasa 30 menit tanpa aktivitas atau 12 jam absolut. FR-03 memberi pilihan eksplisit saat MFA untuk mengingat perangkat pribadi selama 30 hari sejak verifikasi tanpa batas diam tersebut. Sesi aktif dipulihkan di / dan /masuk. Tab aktif dalam profil browser yang sama menyelaraskan sesi setelah login, keluar dan pergantian penugasan. Halaman Akun menunjukkan jenis sesi dan batas waktu perangkat pribadi. Keluar, reset sandi dan pencabutan akses tetap berlaku. TOTP enam digit dengan periode 30 detik. Sandi baru sedikitnya 12 karakter. Kode pemulihan tunggal diperbarui sesudah pendaftaran ulang. Lingkungan lokal hanya memakai surat berkas privat. Batas pengiriman delapan percobaan per operasi dan pengenal selama lima menit.

FR-07. Filter rt_id pada beranda harus membatasi RW induk, daftar RT, pengurus, undangan dan izin ke penugasan yang memang dapat diakses di RT pilihan. Aktivitas audit tingkat RW hanya ditampilkan saat tidak ada filter RT.

Pergantian ketua lokal mengalihkan sisa periode ke sekretaris aktif di RT yang sama. Pengajuan sekretaris terbatas pada registry.write dan import.prepare dengan tenggat maksimal 30 hari, formulir memilih tujuh hari. Persetujuan oleh Admin RW yang berbeda. Hak import.commit untuk sekretaris selalu ditolak. Pengujian kewenangan pada registri, impor dan ekspor tetap mengikuti kriteria asli.

Tampilan ini menggunakan Plus Jakarta Sans lokal dengan fallback system-ui dan menampilkan beranda untuk empat peran. Status penduduk tetap belum didata sampai modul registri hadir. Hasil aktual tercatat di [hasil uji](TEST_RESULTS.md).
