# Spin untuk iOS dan Android: PRD dan rancangan

Status: kode v1 untuk kedua aplikasi sudah ditulis. Kedua aplikasi sudah dikompilasi dan dicoba di emulator atau simulator, belum di ponsel sungguhan (bagian 9 dan 10).

## 1. Latar dan tujuan

Spin baru ada di Windows, Linux dan macOS. Kebanyakan orang mendengarkan musik dari ponsel, jadi Spin perlu ada di sana juga.

Tujuan v1:

1. Pengguna ponsel bisa mencari, memutar, menyimpan dan mengunduh lagu dari YouTube Music dan Bandcamp.
2. Ciri khas Spin ikut terbawa: turntable, Bandcamp di samping YouTube Music, lirik per kata dan Listen together.
3. Ponsel dan desktop bisa masuk ke ruang Listen together yang sama.
4. Satu perbaikan pada akses YouTube Music berlaku untuk desktop dan kedua ponsel sekaligus.

Bukan tujuan v1: menyamai semua fitur desktop, versi web, Apple Watch/Wear OS, CarPlay/Android Auto.

## 2. Pengguna

| Siapa | Yang dibutuhkan |
| --- | --- |
| Pengguna Spin desktop | Akun, playlist dan ruang dengar yang sama saat jauh dari komputer |
| Pendengar YouTube Music | Lagu, radio, lirik, unduhan, tanpa harus masuk akun dulu |
| Penggemar piringan hitam dan Bandcamp | Turntable yang enak disentuh, koleksi, rilisan Bandcamp |
| Pengguna tablet | Tata letak yang memakai ruangnya, bukan layar ponsel yang ditarik |

## 3. Fitur

| Fitur desktop | v1 ponsel | Catatan |
| --- | --- | --- |
| Beranda, filter suasana, jelajah, tangga lagu | Ya | Jelajah digabung ke halaman Cari |
| Cari lagu, album, artis, playlist, video | Ya | Dengan saran saat mengetik |
| Halaman album, playlist, artis | Ya | |
| Masuk akun, suka, langganan, pustaka, riwayat | Ya | Masuk lewat halaman Google di webview |
| Buat, isi dan hapus playlist | Ya | Mengurutkan isi playlist: nanti |
| Antrean, acak, ulang, radio, putar otomatis | Ya | |
| Normalisasi volume, kecepatan, pengatur waktu tidur | Ya | |
| Lirik per baris dan per kata, romanisasi | Ya | Terjemahan: nanti |
| Unduhan untuk luring | Ya | iOS: hanya selama aplikasi hidup |
| Turntable dan koleksi | Ya | 33/45, pitch ±8%, lengan digeser jari, 7″ dan 12″ |
| Bandcamp: sisi sendiri dan sebagai sumber audio | Ya | |
| Listen together: tuan rumah dan tamu | Ya | Ruang yang sama dengan desktop |
| Kenali lagu | Ya | Lewat mikrofon, bukan suara aplikasi lain |
| ListenBrainz | Ya | |
| Layar kunci, tombol headphone, putar di latar | Ya | |
| Tema terang dan gelap | Ya | 30 tema dan marketplace: nanti |
| AirPlay | iOS, lewat pemilih suara sistem | Chromecast: nanti |
| Equalizer, crossfade, lewati bagian non-musik | Nanti | |
| Last.fm | Nanti | Perlu kunci API saat build |
| Video musik, podcast, unggahan | Nanti | |
| Transfer Spotify, sumber audio tambahan, proxy | Nanti | |
| Sing (vokal dipisah) | Tidak | Terlalu berat untuk ponsel |
| Discord, tray, mini player jendela, pintasan keyboard | Tidak | Khusus desktop |

## 4. Rancangan antarmuka

Mockup yang bisa diklik: [`mockup/index.html`](mockup/index.html), buka di browser lalu ubah lebar jendelanya. Tampilan iOS dan Android serta tema terang dan gelap bisa dipilih di sana.

**Ciri khas:** sampul album adalah selongsong, dan piringannya keluar serta berputar saat lagu main. Pemutar mini memakai piringan yang sama. Bagian lain dibuat tenang.

**Aturan responsif**, sama di mockup, `Frame` (Android) dan `AppFrame` (iOS). Ukuran dalam dp/pt:

| Ruang | Navigasi | Turntable | Sedang diputar |
| --- | --- | --- | --- |
| Lebar < 600 | Tab bawah, pemutar mini di atasnya | Dek di atas, rak di bawah | Satu kolom |
| Lebar 600–839 | Rel samping 84 | Dek di atas, rak di bawah | Dua kolom bila lebar ≥ tinggi |
| Lebar ≥ 840 | Bilah samping 228, ditambah Dengar bareng dan Setelan | Dek di samping rak | Dua kolom bila lebar ≥ tinggi |
| Tinggi ≤ 480 (ponsel rebah) | Rel samping | Dek di samping rak | Dua kolom bila lebar ≥ 600 |

Target sentuh minimal 44 pt (iOS) dan 48 dp (Android). Ukuran teks mengikuti setelan ponsel. Animasi piringan berhenti bila pengguna memilih gerakan minimal. Setiap tombol ikon punya nama untuk VoiceOver dan TalkBack.

**Warna** (nama yang sama di `mockup.css`, `Theme.swift` dan `Theme.kt`):

| Nama | Gelap | Terang |
| --- | --- | --- |
| ground | `#0B0B0D` | `#F3F3F5` |
| surface | `#17171B` | `#FFFFFF` |
| raised | `#232329` | `#E6E6EA` |
| ink | `#F2F0EE` | `#17171B` |
| dim | `#A5A2AB` | `#5E5B66` |
| red | `#D7263D` | `#D7263D` |
| redText | `#FF6474` | `#B91C31` |

## 5. Arsitektur

```
SwiftUI + AVFoundation        Compose + Media3
        │  Swift                     │  Kotlin
        └────────── UniFFI ──────────┘
                      │
            mobile/core (Rust, spin-core)
                      │  #[path]
        src/ desktop: ytmapi, ytm, innertube, webmusic,
        bandcamp, lyrics, jam, recognize, turntable
```

- **Antarmuka dan pemutaran native** di tiap platform. Tidak ada webview kecuali untuk masuk akun.
- **Core bersama** memakai file desktop langsung dari `src/`, bukan salinannya. Bagian yang hanya masuk akal di desktop diganti versi kecil di `mobile/core/src/shim/`.
- **Pembagian tugas:** core mencari alamat audio, metadata, lirik, unduhan, sinkronisasi ruang dan hitungan turntable. Aplikasi memutar, menggambar, dan menyimpan rahasia di Keychain/Keystore.
- **Aliran audio:** iOS memakai HLS dulu lalu file AAC, karena AVPlayer tidak memutar Opus dalam WebM. Android memakai file dulu, diambil per potong 1 MiB, lalu HLS. Kalau gagal, aplikasi meminta lagi `resolve(track, without: …)` dengan sumber yang sudah dicoba.
- **Teks** diambil dari terjemahan desktop (`locales/`) dan `mobile/strings/`, ditulis ke format tiap platform oleh `mobile/tools/strings.py`. Inggris dan Indonesia lengkap. 21 bahasa lain memakai Inggris untuk teks yang hanya ada di ponsel.

Versi minimum: iOS 17 dan Android 8 (API 26).

## 6. Data dan privasi

Tidak ada server baru dan tidak ada analitik. Cookie akun disimpan di Keychain (iOS) atau dienkripsi dengan Keystore (Android) dan tidak ikut cadangan. Saat mengenali lagu, yang dikirim hanya sidik puncak suaranya, bukan rekamannya. Rinciannya ada di [`PRIVACY.md`](../../PRIVACY.md).

## 7. Risiko

| Risiko | Penanganan |
| --- | --- |
| YouTube mengubah atau membatasi alamat audio | Beberapa jalur di core, perbaikan bersama desktop |
| App Store dan Play Store bisa menolak klien YouTube Music tidak resmi yang juga mengunduh | Anggap distribusinya APK dan pemasangan lewat Xcode. TestFlight publik juga melewati tinjauan Apple |
| Lisensi GPL-3.0 dan ketentuan App Store | GPL dianggap tidak cocok dengan ketentuan App Store, dan kode Aeri milik banyak kontributor. Perlu diputuskan sebelum mencoba App Store |
| Google menolak masuk akun dari webview | Webview memakai identitas browser biasa. Harus dites di perangkat asli, karena bisa berubah kapan saja |
| Baterai dan panas karena animasi | Animasi berhenti saat musik berhenti. Ukur dengan Instruments dan Android Studio Profiler |
| Cache lirik dan relay Listen together masih milik Aeri | Sama seperti desktop. Lonjakan pengguna ponsel sebaiknya dibicarakan dengan pengelolanya |

## 8. Fase

| Fase | Isi | Status |
| --- | --- | --- |
| 0 | Mockup responsif, PRD | Selesai |
| 1 | `mobile/core`: API untuk ponsel di atas modul desktop, tes | Selesai, dites di Linux |
| 2 | Generator teks dan ikon | Selesai |
| 3 | Aplikasi Android | Kode selesai, build Debug dan Release berhasil |
| 4 | Aplikasi iOS dan iPadOS | Kode selesai, build Release berhasil di Codemagic |
| 5 | Pemeriksaan statis dan panduan build | Selesai |
| 6 | Tes di ponsel dan tablet sungguhan | Belum |
| 7 | Uji coba terbatas, lalu fitur "nanti" di bagian 3 | Setelah fase 6 |

## 9. Yang sudah dan belum diperiksa

Sudah: `cargo clippy` dan tes core di Linux, termasuk tes yang benar-benar meminta halaman, mencari alamat audio dan mengunduh satu lagu; pembuatan binding Swift dan Kotlin; mockup di tujuh ukuran layar; sintaks Swift dan Kotlin lewat parser, serta kecocokan nama fungsi core, teks dan ikon yang dipakai.

Android: core untuk arm64, armv7 dan x86_64, build Debug dan Release, dan lint. Di emulator Android 12: Home, playlist, Bandcamp, turntable, pemutar dan ukuran tablet, dengan satu album Bandcamp yang benar-benar diputar.

iOS: build Release dengan Xcode 26.6 tanpa peringatan dari kode Swift. Di simulator iPhone 17 dan iPad Air (`mobile/ios/tour.sh`): Home, Search, Library, Bandcamp, album, turntable dan pemutar terbuka dengan data asli, dan alamat audio lagunya ditemukan.

Belum: memutar dari YouTube di Android (alamat jaringan emulatornya diminta masuk akun dulu), masuk akun, unduhan, dan semua perilaku di ponsel sungguhan. Di iOS suara sama sekali belum terbukti keluar: Mac sewaan Codemagic tidak memutar apa pun, juga nada buatan tes sendiri di luar aplikasi.

## 10. Kriteria terima untuk fase 6

Di minimal satu iPhone, satu iPad atau tablet, dan satu ponsel Android:

1. Build Debug dan Release berhasil dengan langkah di [`mobile/README.md`](../../mobile/README.md).
2. Tanpa akun: cari lagu, putar, lalu lagu berikutnya main sendiri tanpa jeda.
3. Musik tetap main saat layar terkunci. Tombol layar kunci dan headphone bekerja. Panggilan masuk menjeda musik.
4. Masuk akun Google, lalu suka dan playlist yang diubah muncul juga di YouTube Music.
5. Unduh album, nyalakan mode pesawat, dan albumnya tetap bisa diputar.
6. Turntable: lengan bisa ditaruh di lagu mana saja, tombol 33/45 dan pitch mengubah kecepatan dan nada, mengangkat lengan menjeda.
7. Ruang Listen together antara ponsel dan desktop memainkan lagu yang sama pada posisi yang sama, selisih maksimal dua detik.
8. Tata letak benar saat perangkat diputar, dalam Split View, dan dengan ukuran teks terbesar.
9. VoiceOver dan TalkBack bisa memutar lagu dari hasil pencarian.
