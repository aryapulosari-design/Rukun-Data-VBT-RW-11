# Keputusan teknis • 28 Desember 2026

## Audit fase 0

Panduan AGENTS, README, buku HTML (salinan awal), dokumen 00–20 termasuk dua dokumen 15, tujuh rencana, tujuh prompt, OpenAPI dan kedua templat membentuk satu paket rancangan. Awalnya tidak ada Git, aplikasi, lockfile atau skema. SRS dan matriks masing-masing mencakup 42 pasangan. FR-01–07 adalah tahap A dalam P0. Fase 1 tidak berarti seluruh rilis P1. Data latihan tiga baris untuk dua RT dan contoh berkas kosong disimpan tanpa perubahan. U05–06 memakai dua baris pada P0.

- PRD membolehkan Admin RW mengelola RT sendiri. FR-01 menyebut Super Admin sebagai aktor uji. Keduanya dapat membuat RT, hanya Super Admin dapat membuat RW dan Admin RW. Penugasan platform tidak memperoleh RW fiktif.
- AT-05–07 bergantung pada ekspor, impor dan warga tahap berikut. Uji kebijakan akses sekarang dan uji kembali pada operasi sebenarnya saat modul tersedia. Jangan membuka menu fiktif.
- Kunci permintaan, audit dan isolasi dalam kamus baru muncul di M003 tetapi diperlukan sejak tindakan pertama. Majukan bagian akses ke M001. Identitas platform, sesi dan pemulihan lintas penugasan terpisah dari data wilayah. Tidak ada perubahan urutan rilis.
- Nomor RT/RW ditampilkan minimal dua digit. Tanggal tugas memakai WIB dan akhir eksklusif. Nama wilayah mencakup kelurahan serta kota. Tidak melakukan seed 18 RT pada DB pengguna.
- Windows memiliki Node dan MSVC tetapi belum ada Rust, Docker atau PostgreSQL di PATH. Gunakan Rust stable privat, PostgreSQL 16 loopback dengan login runtime nonpemilik dan DB uji terpisah. Kotak surat berkas lokal privat untuk data sintetis. Tidak mengirim email keluar, tidak menjalankan migrasi produksi.
- Rujukan versi [Loco](https://docs.rs/crate/loco-rs/1.4.0), [PostgreSQL](https://www.postgresql.org/docs/16/), [React](https://react.dev/versions), [Vite](https://vite.dev/guide/), [Tailwind](https://tailwindcss.com/docs/installation/using-vite) dan [shadcn/ui](https://ui.shadcn.com/docs/installation/vite). Versi hasil resolusi ada di kedua lockfile. Pustaka pengolah data, grafik dan integrasi ditambahkan saat modul memakainya.
- Keputusan lapangan masih diperlukan untuk RT pilot, daftar 18 RT, kewenangan, retensi, tanggal potong, kolom, SMTP organisasi, Google dan persuratan. Gunakan data sintetis saja.

## Aset visual

Ilustrasi dibuat dengan Imagegen bawaan untuk `frontend/public/kampung.webp`. Prompt akhir berikut disimpan untuk reproduksi.

Use case: illustration-story. Create a single square, full bleed original editorial illustration for the lower half of a login page. Art only, no letters, signs, numbers, marks or text. A handsome contemporary Indonesian kampung in Malang, East Java, with a gently curving narrow cream lane at center leading through a cluster of modest single storey Indonesian houses with white plaster walls, dark green shutters, gates and weathered warm terracotta clay tiled roofs, a scooter parked on the left, potted plants, arching tropical leaves and a slender palm, a couple of tiny distant neighbors. Layered misty green hills and a distant volcano silhouette. Bright tranquil morning, lush emerald and sage shadows, oatmeal and soft ivory highlights, limited warm rust and muted ochre accents. Sophisticated hand-printed travel poster, confident crisp flat shapes with delicate ink grain and architectural detail, elegant light and shade. No cartoon, no 3D, no photorealism. A single cohesive perspective. Let the upper 25% be plain very pale warm cream sky with treetops lower down so website background can blend into it. Houses and landscape extend to both edges and bottom, no frame.

## Perilaku akses lokal

- Pembuatan RT mengikuti PRD dengan satu nomor atau rentang inklusif. Jika ada konflik, tidak ada RT dalam permintaan tersebut yang disimpan. Pratinjau tersedia sebelum konfirmasi.
- Pemberian jabatan kepada diri sendiri melalui undangan atau penggantian ditolak. Penugasan ganda yang diberikan pihak lain tetap didukung.
- Pembatasan hak dilakukan per penugasan. Pengurus dari RW yang berbeda tidak boleh kehilangan akses karena tindakan Admin RW lain. Pengganti ketua dipilih dari sekretaris dengan penugasan aktif pada RT terkait. Batas ini perlu diputuskan kembali sebelum penerapan lapangan.
- Untuk mencegah pemilihan jabatan saat login, pemilihan konteks hanya ditawarkan sesudah MFA. Sesi dijaga server dan token CSRF hanya berada di memori browser. Sesi biasa dibatasi 12 jam dan 30 menit tanpa aktivitas. Sejak 29 Desember, pilihan perangkat pribadi setelah MFA memberi sesi tetap 30 hari. Siapa pun yang dapat membuka profil browser tersebut bisa memakai sesi aktif.
- Kode pemulihan sekali pakai, sandi dan akses ke surat diperlukan untuk mendaftarkan faktor pengganti. Pendaftaran ulang yang sukses mengganti kode lama. Tidak tersedia verifikasi manual di aplikasi lokal.
- Gunakan [paginasi TanStack Table 8](https://tanstack.com/table/v8/docs/guide/pagination) untuk 25 baris per layar. Tunda grafik sampai tersedia data sumber. Ilustrasi berubah menjadi pita kecil di bawah form HP yang cukup tinggi.
- Mode pekerja Loco lokal ForegroundBlocking. Tidak ada pemrosesan impor, ekspor atau integrasi eksternal di fase ini. Setup portabel memakai PostgreSQL 16.16 melalui pembungkus npm @embedded-postgres/windows-x64 16.16.0-beta.19 hanya untuk latihan Windows. Jalur Docker memakai image resmi [PostgreSQL](https://hub.docker.com/_/postgres) dan [Rust](https://hub.docker.com/_/rust).
