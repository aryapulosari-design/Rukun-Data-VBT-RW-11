# Pedoman desain aplikasi

Gunakan latar putih hangat dan aksen hijau gelap. Fokus utama adalah nama wilayah, tugas pengurus dan status pemeriksaan. Hindari dekorasi yang menggeser tabel ke bawah.

| Token | Nilai usulan | Pemakaian |
|---|---|---|
| canvas / surface | #F6F7F4 / #FFFFFF | Latar halaman dan panel |
| ink / muted | #152C29 / #49625E | Teks utama dan keterangan |
| primary | #075C47 | Tombol dengan teks putih, tautan bergaris bawah |
| warning | #784412 pada #FFF2D9 | Perlu tinjauan |
| danger | #982C2C pada #FDECEC | Tindakan ditolak atau pembatalan |
| focus | #195FBE | Garis fokus 3 px di luar kontrol |
| type | system-ui, Arial, sans-serif | Judul 28/36, subjudul 20/28, teks 16/24, metadata 14/20 px |
| spacing | 4, 8, 12, 16, 24, 32 px | Jarak kontrol, bagian dan margin |

Gunakan lebar konten maksimum 1280 px. Di bawah 768 px, sembunyikan navigasi samping dan tampilkan ringkasan per baris dengan tombol detail. Di atas 1024 px, gunakan sidebar 232 px. HP memakai margin 16 px. Setiap target sentuh minimal 44 × 44 px.

- **Tabel.** Header tetap terlihat. Mulai 25 baris per halaman. Tampilkan rentang dan total jika berwenang. Pertahankan posisi sesudah kembali dari detail.
- **Input.** Label di atas, petunjuk contoh, status wajib dan pesan kesalahan di bawah. Nomor identitas memakai input teks dengan keyboard numerik. Hindari input angka yang dapat membulatkan nilai.
- **Dialog.** Sebut objek dan dampak. Fokus awal pada pilihan aman, Escape membatalkan, fokus kembali ke tombol pembuka. Hindari dialog bertumpuk.
- **Aksesibilitas.** Target kontras teks biasa 4,5:1. Uji keyboard, pembaca layar, pembesaran dan preferensi gerakan berkurang. Teks status selalu menyertai warna. Umumkan progres impor tanpa memindahkan fokus.
- **Bahasa.** Gunakan “Nomor KK perlu diperiksa di file asal” dan “Data sudah diubah pengurus lain. Muat versi terbaru.” Hindari menampilkan kode teknis sebagai satu-satunya penjelasan.
