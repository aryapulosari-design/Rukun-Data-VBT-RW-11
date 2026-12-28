# ERD inti RukunData

Baca diagram pertama untuk membedakan domisili aktual dari KK. Kunci RW pada hubungan bisnis mengikuti kamus data. Kotak relasi menyimpan tanggal mulai dan akhir.

```mermaid
erDiagram
    RWS ||--o{ RTS : menaungi
    RTS ||--o{ HOUSES : memiliki
    HOUSES ||--o{ STAYS : ditempati
    RESIDENTS ||--o{ STAYS : menghuni
    RESIDENTS ||--o{ MEMBERSHIPS : tercatat
    FAMILIES ||--o{ MEMBERSHIPS : memuat
    HOUSES ||--o{ OWNERSHIPS : dimiliki
    RESIDENTS o|--o{ OWNERSHIPS : pemilik
    RESIDENTS ||--o{ MOVEMENTS : mengalami
```

## Akses dan impor

```mermaid
erDiagram
    USERS ||--o{ SESSIONS : masuk
    USERS ||--o{ ASSIGNMENTS : bertugas
    RWS ||--o{ ASSIGNMENTS : membatasi
    RTS o|--o{ ASSIGNMENTS : membatasi
    ASSIGNMENTS ||--o{ GRANTS : menerima
    ASSIGNMENTS ||--o{ IMPORT_BATCHES : menyiapkan
    IMPORT_BATCHES ||--o{ IMPORT_ROWS : memvalidasi
    IMPORT_BATCHES ||--o{ CHANGE_SETS : menyimpan
    ASSIGNMENTS ||--o{ REQUEST_KEYS : mengajukan
```

## Pelaporan dan arsip

```mermaid
erDiagram
    RTS ||--o{ MONTHLY_REVIEWS : melaporkan
    RESIDENTS ||--o{ LETTERS : terkait
    LETTERS o|--o{ DOCUMENTS : menghasilkan
    ASSIGNMENTS ||--o{ DOCUMENTS : meminta
    USERS o|--o{ AUDIT_EVENTS : bertindak
```

Satu orang dapat memiliki banyak catatan hunian sepanjang waktu. Di satu tanggal, jumlah catatan aktifnya maksimal satu per RW. Pemilik eksternal dapat tidak memiliki baris residents.
