<div align="center">

<img src="docs/images/hero-banner.png" alt="Forminge Overlay Banner" width="100%" />

<br />

[![Latest Release](https://img.shields.io/github/v/release/abdanyak/forminge-overlay?style=for-the-badge&color=111111&label=Release)](https://github.com/abdanyak/forminge-overlay/releases/latest)
[![Platform](https://img.shields.io/badge/Windows-10%20%7C%2011-0078D4?style=for-the-badge&logo=windows&logoColor=white)](https://github.com/abdanyak/forminge-overlay/releases/latest)
[![100% Pure Rust](https://img.shields.io/badge/Desktop%20UI-100%25%20Pure%20Rust%20(Slint)-000000?style=for-the-badge&logo=rust&logoColor=white)](crates/desktop)
[![No WebView](https://img.shields.io/badge/Zero-WebView2%20%7C%20HTML%20%7C%20JS-16a34a?style=for-the-badge)](crates/desktop)
[![CI](https://img.shields.io/github/actions/workflow/status/abdanyak/forminge-overlay/ci.yml?style=for-the-badge&label=CI)](https://github.com/abdanyak/forminge-overlay/actions)

**Studio overlay stream 100% Pure Rust (`Slint 1.19` / `femtovg`) — tanpa WebView2, tanpa HTML/CSS/JS di aplikasi desktop.**  
Dirancang dengan tipografi modern **Plus Jakarta Sans**, gaya monokrom **Flork**, **10 tema overlay** (termasuk Anime, **Black Clover**, dan **Transparan Tanpa Kotak**), **MLBB Rank Card** dengan **progress bar bintang 1000+**, dukungan **ID / EN**, **AI Baca Komentar Privat**, dan **single Windows installer (`.exe`)**.

[Download Installer Windows (.exe)](https://github.com/abdanyak/forminge-overlay/releases/latest) · [Laporkan Bug](https://github.com/abdanyak/forminge-overlay/issues) · [Struktur Proyek](#struktur-proyek)

</div>

---

## v1.1.0 — Antarmuka Desktop Modern 100% Pure Rust (`Slint 1.19`)

Mulai **v1.1.0**, antarmuka desktop **Forminge Overlay** (`crates/desktop`) dimigrasikan dari `eframe`/`egui` ke **`Slint 1.19` (`renderer-femtovg`)** dengan font statis **Plus Jakarta Sans** tertanam — menghasilkan tampilan studio modern, tajam, ringan, dan **100% bebas WebView2 / HTML / CSS / JavaScript** di dalam aplikasi desktop.

> *Catatan arsitektur:* Server lokal ringan `127.0.0.1:3847` di `forminge-core` tetap berjalan di background khusus untuk melayani endpoint **Browser Source** (`/overlay/*`) agar OBS Studio dan TikTok Live Studio dapat menampilkan overlay transparan secara real-time.

<p align="center">
  <img src="docs/images/native-rust-dashboard.png" alt="Forminge Overlay Pure Rust Slint Dashboard" width="49%" />
  <img src="docs/images/native-rust-themes.png" alt="Galeri 10 Tema Native Slint" width="49%" />
</p>

<p align="center">
  <img src="docs/images/likes-studio.png" alt="Like Counter Top N Preview Slint" width="100%" />
</p>

---

## Mobile Legends (MLBB) Rank Overlay — Fitur Lengkap

<p align="center">
  <img src="docs/images/mlbb-rank.png" alt="Halaman MLBB Rank Pure Rust" width="100%" />
</p>

- **Progress Bar Bintang 1000+**: Tampilan kartu bersih dengan crest PNG transparan di kiri, judul tier emas, angka **`★ 500 / 1000`**, bar progres emas otomatis, dan baris **`WIN | LOSE`**.
- **Edit Manual Lengkap**: Atur **Tier**, **Divisi**, **Bintang**, **Target Bintang**, **Peak Tier**, serta angka **WIN** dan **LOSE** secara langsung (plus tombol cepat `+1 WIN`, `+2 WIN`, `+1 LOSE`, `-1`, dan `Reset W/L`).
- **10 Tema Overlay**: Termasuk mode **Transparan Tanpa Kotak (`transparent-minimal`)** agar teks dan crest mengambang langsung di atas gameplay.
- **Gaya & Ukuran**: Pilihan `Font Family`, `Layout` (`card`/`compact`/`pill`), warna aksen/background/teks, opasitas, kelengkungan sudut, ukuran font, dan **Skala (`0.5×–2.5×`)** + preset 1-klik **Gelap Emas**.
- **Posisi Bebas**: Tarik kartu MLBB ke mana saja di **Canvas Studio** dengan **Smart Magnetic Snap Guides** dan tombol panah presisi.
- **Sinkron Otomatis (Catatan Jujur)**: Endpoint resmi **MLBB Academy (`battlereport/*`)** ditutup Moonton pada **30 Juni 2026 (`error 10407`)** dan belum ada REST API publik resmi untuk rank & bintang. Tersedia kolom **URL Sync JSON Kustom** jika Anda menjalankan bridge sendiri; jika kosong, gunakan Edit Manual / `+1 WIN` / `+1 LOSE`.

<p align="center">
  <img src="docs/images/mlbb-ranks.png" alt="Logo Rank Mobile Legends Embedded" width="100%" />
</p>

---

## 10 Tema Overlay (Model, CSS & Bentuk Notifikasi Berbeda)

<p align="center">
  <img src="docs/images/themes-showcase.png" alt="Tema 1-3: Flork Mono, Neon Cyber, Pastel Anime" width="100%" />
</p>

<p align="center">
  <img src="docs/images/themes-anime-showcase.png" alt="Tema 4-6: Manga Shonen, EVA Mecha, Ghibli Botanical" width="100%" />
</p>

<p align="center">
  <img src="docs/images/themes-black-clover.png" alt="Tema 7-9 (Black Clover): Asta, Yuno, Capt. Yami" width="100%" />
</p>

| Tema | ID | Karakteristik |
|---|---|---|
| **Flork Mono** | `flork-mono` | Kartu komik hitam-putih tegas, hard shadow (preset gelap-emas khusus MLBB) |
| **Neon Cyber** | `neon-cyber` | HUD sudut chamfer, scanline CRT, aksen cyan-magenta |
| **Pastel Anime** | `pastel-anime` | Kartu awan rounded `28px`, renda putus-putus, sparkle `✦`/`♡` |
| **Manga Shonen** | `manga-shonen` | Panel manga miring, speedline, shadow merah aksi |
| **EVA Mecha** | `eva-mecha` | Kokpit ungu gelap, strip hazard oranye, bingkai lime |
| **Ghibli Botanical** | `ghibli-botanical` | Perkamen hangat, serif klasik, bingkai ganda sage-emas |
| **Asta** | `bc-asta` | Grimoire anti-sihir hitam & tebasan crimson `♣` |
| **Yuno** | `bc-yuno` | Golden Dawn emerald, putih, dan trim emas royal |
| **Capt. Yami** | `bc-yami` | Void dimensi gelap ungu-hitam & pilar emas |
| **Transparan (Tanpa Kotak)** | `transparent-minimal` | 100% tanpa kotak/background/border, drop-shadow tegas di atas game |

---

## Canvas Overlay Studio (`1920×1080` + Smart Magnetic Snap Guides)

<p align="center">
  <img src="docs/images/canvas-studio.png" alt="Canvas Overlay Studio Pure Rust" width="100%" />
</p>

Atur posisi bebas semua overlay (`Likes`, `Alerts`, `Valorant`, `MLBB`, `Avatar`) langsung di atas canvas transparan dengan **Smart Magnetic Snap Guides**, preset resolusi (`1920×1080`, `1280×720`, `1080×1920`, `720×1280`), zoom, resize handle, dan geser tombol panah (`Shift` = 10px), lalu tempel cukup **1 URL `/overlay/all`** di OBS / TikTok Live Studio.

---

## URL Browser Source (OBS / TikTok Live Studio)

| Overlay | URL Default | Keterangan |
|---|---|---|
| **Semua Overlay** | `http://127.0.0.1:3847/overlay/all` | Gabungan seluruh widget sesuai tata letak Canvas Studio |
| **Like Counter** | `http://127.0.0.1:3847/overlay/likes` | Tambahkan `?anchor=top` agar Top Likers memanjang ke bawah |
| **Live Alerts** | `http://127.0.0.1:3847/overlay/alerts` | Join, Follow, Share, Gift + Gift Khusus (katalog 850+ gift live) |
| **Reactive Avatar** | `http://127.0.0.1:3847/overlay/avatar` | Deteksi mic via Rust (`cpal`), tanpa Discord |
| **Valorant Rank** | `http://127.0.0.1:3847/overlay/valorant` | HenrikDev API v3 MMR + manual W/L & RR |
| **Mobile Legends Rank** | `http://127.0.0.1:3847/overlay/mlbb` | Badge PNG transparan, bar bintang `1000+`, `WIN | LOSE` |

> **Tip:** Tambahkan `?theme=transparent-minimal` (atau salah satu dari 10 ID tema) pada URL overlay mana pun untuk memaksa tema langsung.

---

## Instalasi & Auto-Update

1. Unduh **`Forminge.Overlay_x.x.x_x64-setup.exe`** terbaru dari [**GitHub Releases**](https://github.com/abdanyak/forminge-overlay/releases/latest).
2. Jalankan installer — jendela studio langsung terbuka pada launch (hanya masuk **System Tray** saat menekan `X`).
3. Fitur **Pengaturan → Cek Update** memeriksa rilis terbaru GitHub Releases dan dapat mengunduh & menjalankan installer terbaru langsung dari aplikasi (`latest.json` dengan SHA-256).
4. Log diagnostik tersimpan otomatis di `%APPDATA%\FormingeOverlay\logs\` (`app.log` & `crash.log`).

---

## Development & Build

```bash
# Unit tests (core + desktop workspace)
cargo test --workspace

# Jalankan aplikasi desktop 100% Pure Rust
cargo run --release -p forminge-desktop
```

### Rilis Installer Windows Otomatis

Push tag versi (`v*`) untuk memicu `.github/workflows/release.yml` (compile `FormingeOverlay.exe` + paket tunggal NSIS `.exe` + `latest.json`):

```bash
git tag v1.1.0
git push origin v1.1.0
```

---

## Struktur Proyek

```text
crates/core/             # Engine Rust (Axum, WS, TikTok Live, Gift Catalog, MLBB, Valorant, rodio/cpal TTS, Updater)
crates/core/assets/mlbb/ # 9 emblem PNG transparan Mobile Legends yang ditanam ke binary
crates/core/overlays/    # Browser Source overlay endpoints (10 tema struktural) untuk OBS/TikTok Live Studio
crates/desktop/          # UI Desktop 100% Pure Rust (Slint 1.19 + femtovg + Plus Jakarta Sans, Single Instance, Win32 Tray)
installer/forminge.nsi   # Script single-file NSIS installer Windows (tanpa WebView2)
docs/images/             # Banner & tangkapan layar aplikasi untuk README
.github/workflows/       # CI (pure Rust test + build) & rilis installer Windows otomatis
```
