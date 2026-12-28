# Hosting RukunData di VPS Ubuntu

**Status:** panduan untuk rilis yang akan dibangun. Paket ini berisi spesifikasi dan template pendataan. Belum ada image aplikasi, domain aktif, akun Google terhubung atau server yang dipasang. Semua nama domain di bawah adalah contoh. Uji langkah di staging dengan data fiktif dahulu.

## 1. Siapkan aset yang mudah diserahterimakan

Gunakan akun organisasi untuk domain, VPS, penyimpanan dan proyek Google. Tentukan pemegang akses utama dan cadangan, aktifkan MFA serta simpan kode pemulihan di pengelola sandi. Catat jadwal perpanjangan. Untuk pilot, pertimbangkan VPS Ubuntu 24.04 LTS dengan 2 vCPU, RAM 4 GB dan SSD 60 GB. Ini titik awal uji beban. Anggarkan juga ruang cadangan terpisah, email undangan dan penyimpanan dokumen.

Gunakan subdomain khusus, misalnya data.rw11merjosari.org jika pemilik mengizinkan. Tambahkan record A subdomain ke IPv4 VPS. Hanya pasang AAAA bila IPv6 berfungsi. Biarkan domain utama dan DNS email tetap seperti semula. Contoh perintah menggunakan data.example.org yang harus diganti.

## 2. Kontrak paket rilis untuk pengembang

Sebelum mengikuti perintah, pipeline rilis harus menghasilkan paket berikut. Minta setiap versi lolos tes otomatis dan uji pemulihan di staging.

| Lokasi di VPS | Yang harus disediakan |
|---|---|
| /opt/rukundata/compose.yaml | Layanan db, api, worker dan migrate. Gunakan image versi terkunci. Jangan gunakan latest |
| /opt/rukundata/.env | Konfigurasi nonpublik dan referensi rahasia. Hak 600, pemilik operator deploy. Jangan masukkan ke Git |
| /var/www/rukundata/releases/v1/dist | Hasil npm ci dan npm run build dari frontend dengan API relatif /api/v1 |
| /var/www/rukundata/current | Symlink menuju dist yang aktif |
| Penyimpanan privat | Dokumen berversi, cadangan di lokasi terpisah dan kunci pemulihan yang dikelola terpisah |

**Kontrak Compose.** db memakai PostgreSQL 16 dengan volume permanen pada /var/lib/postgresql/data dan healthcheck pg_isready. Jangan publikasikan 5432. api mendengarkan 0.0.0.0:5150 di dalam kontainer dengan pemetaan host 127.0.0.1:5150:5150. Worker dan migrate tidak memiliki port publik. migrate adalah tugas sekali jalan yang menjalankan migrasi versi rilis lalu keluar. Gunakan akun migrasi terpisah dari akun runtime, kebijakan restart untuk layanan tetap, log berotasi dan proses aplikasi non-root. Sediakan GET /api/health/ready yang memeriksa koneksi DB dan versi skema tanpa membeberkan detail.

Pengembang harus memetakan parameter produksi ke konfigurasi Loco. Siapkan APP_ORIGIN, DATABASE_URL, kunci sesi, kunci data, SMTP, bucket privat dan OAuth Google bila aktif. Gunakan secret store atau file rahasia di luar webroot. Semua variabel VITE_* dianggap dapat dibaca publik. Pisahkan kunci dan database staging dari produksi.

## 3. Persiapan server

Masuk sebagai operator dengan SSH key dan sudo. Batasi SSH ke IP admin atau VPN pada firewall penyedia. Izinkan publik hanya TCP 80 dan 443. Verifikasi akses operator kedua sebelum mengubah akses administrasi. Gunakan sistem yang baru disiapkan. Jalankan perintah Linux berikut setelah login dari PowerShell dengan ssh operator@IP_VPS.

```bash
sudo apt update
sudo apt install -y ca-certificates curl nginx certbot python3-certbot-nginx
sudo install -m 0755 -d /etc/apt/keyrings
sudo curl -fsSL https://download.docker.com/linux/ubuntu/gpg -o /etc/apt/keyrings/docker.asc
sudo chmod a+r /etc/apt/keyrings/docker.asc
. /etc/os-release
echo "deb [arch=$(dpkg --print-architecture) signed-by=/etc/apt/keyrings/docker.asc] https://download.docker.com/linux/ubuntu $VERSION_CODENAME stable" | sudo tee /etc/apt/sources.list.d/docker.list
sudo apt update
sudo apt install -y docker-ce docker-ce-cli containerd.io docker-buildx-plugin docker-compose-plugin
sudo systemctl enable --now docker nginx
sudo docker compose version
sudo install -d -m 0750 -o "$USER" /opt/rukundata
sudo install -d -m 0755 /var/www/rukundata/releases
```

Salin paket rilis terverifikasi ke lokasi pada tabel melalui kanal privat. Periksa checksum dan izin baca Nginx pada dist. Masuk ke registry privat jika diperlukan. Jangan menempatkan .env di dist.

## 4. Jalankan aplikasi

```bash
cd /opt/rukundata
chmod 600 .env
sudo docker compose config --quiet
sudo docker compose pull
sudo docker compose up -d --wait db
sudo docker compose run --rm migrate
sudo docker compose up -d --wait api worker
sudo docker compose ps
curl -fsS http://127.0.0.1:5150/api/health/ready
sudo ln -sfn /var/www/rukundata/releases/v1/dist /var/www/rukundata/current
```

Jalankan bertahap. Hentikan jika migrasi gagal atau readiness tidak memberi HTTP 200. Pada pemasangan pertama buat Super Admin melalui prosedur bootstrap sekali pakai yang harus disediakan rilis, lalu tutup bootstrap dan aktifkan MFA. Jangan membuka registrasi publik.

## 5. Nginx dan HTTPS

Simpan konfigurasi ini sebagai /etc/nginx/sites-available/rukundata. Ganti domain. Batas proxy memberi ruang untuk metadata formulir. Aplikasi tetap membatasi file 10 MiB.

```nginx
server {
    listen 80;
    server_name data.example.org;
    root /var/www/rukundata/current;
    index index.html;
    client_max_body_size 12m;

    location /api/ {
        proxy_pass http://127.0.0.1:5150;
        proxy_set_header Host $host;
        proxy_set_header X-Real-IP $remote_addr;
        proxy_set_header X-Forwarded-For $remote_addr;
        proxy_set_header X-Forwarded-Proto $scheme;
        add_header Cache-Control "no-store" always;
        access_log off;
    }
    location / {
        try_files $uri $uri/ /index.html;
    }
}
```

Gunakan log aplikasi tersamarkan untuk audit. Pada aktivasi awal, batasi akses aplikasi hingga TLS aktif. Pastikan DNS sudah mengarah ke server dan jalur verifikasi sertifikat dapat diakses.

```bash
sudo ln -s /etc/nginx/sites-available/rukundata /etc/nginx/sites-enabled/rukundata
sudo nginx -t && sudo systemctl reload nginx
sudo certbot --nginx -d data.example.org --redirect
sudo certbot renew --dry-run
curl -fsS https://data.example.org/api/health/ready
```

Daftarkan callback OAuth produksi persis seperti yang disediakan backend. Uji login, akses RT berbeda, PWA di HP, unggah templates/Latihan.csv dan unduhan privat sebelum membuka akses. Pastikan halaman masuk tidak menampilkan data setelah logout dan tombol kembali.

## 6. Cadangan dan simulasi pemulihan

Jadwalkan harian pukul 01.00 WIB melalui systemd timer atau layanan backup terkelola. Pastikan zona waktu scheduler sesuai. Berikut potongan untuk menghasilkan dump lokal di volume terenkripsi. Diasumsikan POSTGRES_USER dan POSTGRES_DB tersedia di kontainer db dan akun backup berhak membaca seluruh data. Verifikasi cakupan RLS. Gunakan akun khusus backup di produksi.

```bash
cd /opt/rukundata
umask 077
mkdir -p backup
file="backup/rd-$(date -u +%Y%m%dT%H%M%SZ).dump"
sudo docker compose exec -T db sh -c 'pg_dump -U "$POSTGRES_USER" -d "$POSTGRES_DB" -Fc' > "$file" &&
sudo docker compose exec -T db pg_restore --list < "$file" > /dev/null
```

Dump ini belum terenkripsi secara mandiri. Enkripsi dengan alat backup organisasi, kirim ke lokasi berbeda, verifikasi checksum dan beri alarm saat salah satu tahap gagal. Cadangkan pula dokumen privat beserta manifest versi, konfigurasi, definisi role dan prosedur akses kunci. Dump database tunggal tidak mencakup semuanya. Jangan hapus salinan baik terakhir. Terapkan rotasi 14 hari setelah disepakati.

**Latihan bulanan di server pemulihan terisolasi.** Siapkan PostgreSQL dengan role yang sama, salinan berkas privat dan kunci pemulihan. Matikan pengiriman email dan integrasi eksternal. Verifikasi checksum lalu buka enkripsi di ruang terlindungi. Jalankan hanya pada database uji baru. Berhenti jika nama sudah dipakai.

```bash
cd /opt/rukundata
test -s backup/restore.dump &&
sudo docker compose exec -T db sh -c 'createdb -U "$POSTGRES_USER" rd_restore_test' &&
sudo docker compose exec -T db sh -c 'pg_restore --exit-on-error --single-transaction -U "$POSTGRES_USER" -d rd_restore_test' < backup/restore.dump
```

Arahkan salinan aplikasi ke rd_restore_test. Cocokkan jumlah orang, KK, rumah dan mutasi per RT dengan manifest. Buka sampel surat, periksa pembatasan wilayah dan data terenkripsi. Catat waktu pulih dan usia snapshot. Hentikan akses uji dan bersihkan salinan sesuai prosedur organisasi.

## 7. Pembaruan, gangguan dan pindah VPS

1. Pantau readiness, kegagalan worker, usia backup, masa berlaku TLS dan disk. Mulai beri peringatan saat disk 80% atau cadangan terakhir lebih dari 24 jam.
2. Uji rilis berikutnya di staging. Catat tag image lama, symlink dan versi skema. Batasi penulisan, tunggu antrean selesai lalu ambil backup. Terapkan migrasi kompatibel mundur, perbarui api dan worker, arahkan symlink ke dist baru dan uji ulang.
3. Bila rilis gagal dan skema kompatibel, kembalikan tag lama serta symlink, jalankan kembali layanan dan periksa readiness. Bila tidak kompatibel, tahan penulisan dan pulihkan ke lingkungan terpisah. Rekonsiliasi perubahan sejak backup sebelum peralihan. Jangan menjalankan docker compose down -v pada produksi.
4. Untuk pindah VPS, turunkan TTL DNS sehari sebelumnya. Siapkan server baru, lakukan simulasi pemulihan, hentikan penulisan dan worker lama, salin snapshot final dan dokumen, lalu verifikasi. Alihkan DNS setelah TLS siap. Aktifkan satu worker dan satu sumber penulisan saja. Pertahankan server lama dalam mode baca selama masa pengamatan.
5. Jika muncul 502, periksa readiness lokal dan status api. Untuk 413 cek batas proxy dan aplikasi. Jika halaman kosong, cek symlink dist dan izin baca. Jika impor tertahan, cek worker dan antrean sebelum mencoba ulang. Hindari mengirim log mentah berisi identitas.

Panduan resmi [Docker Ubuntu](https://docs.docker.com/engine/install/ubuntu/), [Docker Compose](https://docs.docker.com/compose/install/linux/), [Certbot](https://certbot.eff.org/), [pg_dump](https://www.postgresql.org/docs/current/app-pgdump.html) dan [pg_restore](https://www.postgresql.org/docs/current/app-pgrestore.html).
