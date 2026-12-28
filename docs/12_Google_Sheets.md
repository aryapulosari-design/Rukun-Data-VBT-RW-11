# Koneksi langsung Google Sheets untuk pengembang

1. Siapkan proyek Google Cloud organisasi. Aktifkan Sheets API dan Google Picker API, serta Drive API bila memakai metadata versi. Konfigurasikan consent screen, OAuth web client, domain dan callback HTTPS untuk uji dan produksi secara terpisah.
2. Usulkan Google Picker dan scope drive.file untuk file yang dipilih. Scope ini dapat memberi hak tulis pada file tersebut. Batasi kode integrasi pada operasi baca, tanpa endpoint tulis. Jika organisasi mewajibkan izin hanya baca pada tingkat penyedia, evaluasi alternatif yang disetujui sebelum rilis.
3. Simpan kredensial rahasia di server. Gunakan state dan PKCE, batasi origin serta kunci Picker. Ambil akses hanya selama sesi impor. Tidak perlu refresh token untuk sinkronisasi berkala. Akun Google tidak menggantikan penugasan RT.
4. Ambil hanya tab dan rentang pilihan. Untuk template baca B5:N505. Periksa tipe userEnteredValue dengan spreadsheets.get dan field mask terbatas agar rumus dan identitas bertipe angka dapat ditandai. Tangani tanggal berdasarkan format sel dan locale. Validasi cakupan RT di server.
5. Jika Google menolak izin, hentikan proses tanpa perubahan. Jika kuota sementara habis, coba ulang terbatas dengan jeda bertambah. Jika sumber berubah, tampilkan perbedaan baru. Tombol Putuskan koneksi menghapus akses tersimpan dan membatalkan proses tertunda.
6. Uji kebijakan organisasi dan kebutuhan verifikasi OAuth sebelum peluncuran. Jalur XLSX tetap tersedia saat layanan Google bermasalah.

[Ruang lingkup Sheets API](https://developers.google.com/workspace/sheets/api/scopes) • [Picker](https://developers.google.com/workspace/drive/picker/guides/overview) • [Pembacaan spreadsheet](https://developers.google.com/workspace/sheets/api/reference/rest/v4/spreadsheets/get)


## Skenario penerimaan P1

Pengurus memilih file privat per RT. Tampilkan nama file, tab, rentang dan waktu baca WIB. Simpan pemetaan berdasarkan sidik judul, tanpa token di browser persisten. Ambil ulang rentang saat konfirmasi dan cocokkan dengan versi pratinjau. Commit memakai salinan persis yang telah ditinjau. Jika sumber berubah sesudah pembacaan terakhir, laporkan pada impor berikutnya. Tidak ada transaksi lintas Google dan PostgreSQL.

Untuk lebih dari 500 baris perluas rentang eksplisit dan periksa baris terakhir. Sebelum mengizinkan lanjut, tampilkan peringatan jika ada isi di luar rentang terpilih. Bila 429, coba maksimal tiga kali dengan jeda 1, 2 dan 4 detik ditambah variasi acak dan hormati Retry-After. Jika gagal, kembali ke pemilihan sumber. Untuk 401 minta sambung ulang, untuk 403 periksa hak file, untuk 404 minta pilih ulang. Tutup koneksi saat jabatan berakhir.
