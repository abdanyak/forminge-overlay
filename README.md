<div align="center">

<img src="docs/images/hero-banner.png" alt="Forminge Overlay Banner" width="100%" />

<br />

[![Latest Release](https://img.shields.io/github/v/release/abdanyak/forminge-overlay?style=for-the-badge&color=111111&label=Release)](https://github.com/abdanyak/forminge-overlay/releases/latest)
[![Platform](https://img.shields.io/badge/Windows-10%20%7C%2011-0078D4?style=for-the-badge&logo=windows&logoColor=white)](https://github.com/abdanyak/forminge-overlay/releases/latest)
[![100% Pure Rust](https://img.shields.io/badge/Slint%20Edition-Pure%20Rust%20(~42MB%20RAM)-000000?style=for-the-badge&logo=rust&logoColor=white)](crates/desktop)
[![WebView2 Edition](https://img.shields.io/badge/WebView2%20Edition-Tauri%20v2%20HTML%2FJS-24C8DB?style=for-the-badge&logo=tauri&logoColor=white)](src-tauri)
[![CI](https://img.shields.io/github/actions/workflow/status/abdanyak/forminge-overlay/ci.yml?style=for-the-badge&label=CI)](https://github.com/abdanyak/forminge-overlay/actions)

**Studio overlay stream tersedia dalam 2 edisi Windows: `Slint 1.19` Pure Rust (~42 MB RSS, tanpa WebView2) & `Tauri v2` WebView2 (HTML/CSS/JS).**  
Tipografi modern **Plus Jakarta Sans**, gaya monokrom **Flork**, **10 tema seragam** (termasuk Anime, **Black Clover**, dan **Transparan Tanpa Kotak**), **MLBB Rank** (termasuk emblem **Master** & aturan bintang **Warrior–Legend**), **26 emblem PNG Valorant resmi offline**, **ID / EN**, dan **AI Baca Komentar Privat**.

[Download Dual Installers (.exe)](https://github.com/abdanyak/forminge-overlay/releases/latest) · [Laporkan Bug](https://github.com/abdanyak/forminge-overlay/issues) · [Struktur Proyek](#struktur-proyek)

</div>

---

## v1.4.10 — Goals di Canvas Overlay, Like Counter Utama & Fix Layout Ringkasan

| Edisi | Installer Windows | Engine UI | Catatan |
|---|---|---|---|
| **Slint Pure Rust (Default)** | `Forminge.Overlay_1.4.10_x64-setup.exe` | `Slint 1.19` (`renderer-software`) | **~11.8 MB installer** (`v1.4.9`: `12.41 MB`), **< 100 MB RAM**, LZMA + `strip` + `yt-dlp` auto-download |
| **WebView2 (Tauri v2)** | `Forminge.Overlay.WebView_1.4.10_x64-setup.exe` | `Tauri v2` + Edge WebView2 (React) | **~7.1 MB installer** (`v1.4.9`: `7.45 MB`), solid bubble cards, `strip` + `yt-dlp` auto-download |

**Pembaruan `v1.4.10`:**
- **5 Widget `Goals` di Canvas Overlay Studio & `/overlay/all`**: Kini **`goal_followers`**, **`goal_shares`**, **`goal_subscribers`**, **`goal_coins`**, dan **`goal_viewers`** dapat diaktifkan, digeser, di-flip/rotasi, dan disimpan ke profil di **Canvas Overlay Studio** (`WebView2` & `Slint`) serta otomatis tampil di **`/overlay/all`**.
- **Hapus Kartu `TARGET LIKES` → `Like Counter` Kembali di Slot #1**: Pada halaman **`Goals`**, kartu `TARGET LIKES` dihapus dan diganti **`Like Counter` (`/overlay/likes`)** langsung di posisi pertama dengan tombol **`Salin`**, **`Buka`**, dan **`Atur`** (membuka editor klasik & Top N di bawahnya). URL `/overlay/likes` tetap aktif dan kompatibel.
- **Fix Koneksi WebSocket `goals.html`**: Memperbaiki bug `FM.connectWs` → `FM.connectWS({ onMessage })` agar seluruh overlay `/overlay/goals/{kind}` langsung menerima update realtime di OBS.
- **Fix Layout Halaman `Ringkasan` (Anti-Stretch & Anti-Overflow)**: Ukuran jendela default dinaikkan ke **`1360×840`** di kedua edisi, memperbaiki `.app-shell` & `.url-row` (`min-width: 0`) agar tombol **`Salin`/`Buka`** tidak keluar kartu, merapikan baris kontrol PiP kanan (`Opasitas`, `Zoom`, `Transparan`), grid stat adaptif (`auto-fit` di WebView2, **2×3** di Slint), serta kolom **`Log Event Terbaru`** sejajar penuh di sisi kanan.
- *Termasuk seluruh fitur `v1.4.8–v1.4.9`:* Installer ringan (`yt-dlp.exe` auto-download + cek `SHA2-256SUMS` + refresh mingguan, `SetCompressor /SOLID lzma`, `opt-level = 3`, `lto = "fat"`, `strip = true`), bubble chat solid opaque, Canvas Flip/Rotasi/Profil/1 px, fallback 4 tahap `yt-dlp` anti-403.

**Fitur Utama `v1.4.x`:**
- **Built-in Music Player + Prioritas Aeri Asli**: Pemutar musik mandiri clean-room (`yt-dlp` otomatis + `symphonia`/`rodio` native; `"Cadangan Web"` opsional bila diblokir) tanpa wajib membuka aplikasi [Aeri](https://github.com/grapedjuice/aeri). Saat Aeri asli (`ws://127.0.0.1:26540`) aktif, otomatis sinkron dan diberi **prioritas penuh**.
- **2 Antrean Terpisah & Drag-to-Reorder**: **`Request Queue`** (prioritas utama) & **`Playlist Queue`**, batas tampilan **10 baris + scroll**, plus drag-and-drop urutan Host (`▲`/`▼` di Slint).
- **Fix Pencarian Lagu YouTube (Judul / Artis / Link)** & dukungan durasi titik Indonesia (`"3.31"`, `"1.20.51"`).
- **Command & Izin**: `!req`/`!play` & `!skip` (6 kategori termasuk **`Top Gift 1–N`**), `!revoke`/`!remove`/`!cancel` & `;` prefix, serta **`!up`/`;up`** khusus **`Top Gift 1–N`** (atau Host).
- **Halaman Record Gifter (`/overlay/gifters`)**: Akumulasi koin gift asli ke `gifters.json`, mode **Leaderboard** & **Running Text / Marquee**.
- **Laporan Perkembangan Live (`Hari Ini`, `7 Hari`, `30 Hari`)** & **10 Tema Seragam**.

> *Catatan arsitektur:* Kedua edisi berbagi engine **`crates/core`** (`127.0.0.1:3847/overlay/*`) untuk melayani **Browser Source** OBS Studio dan TikTok Live Studio.

<p align="center">
  <img src="docs/images/native-rust-dashboard.png" alt="Forminge Overlay Slint Dashboard" width="49%" />
  <img src="docs/images/native-rust-themes.png" alt="Galeri 10 Tema Seragam Slint" width="49%" />
</p>

<p align="center">
  <img src="docs/images/valorant-studio.png" alt="Valorant Rank Emblem PNG Offline" width="100%" />
</p>

---

## Mobile Legends (MLBB) Rank Overlay — Fitur Lengkap

<p align="center">
  <img src="docs/images/mlbb-rank.png" alt="Halaman MLBB Rank Master III Slint" width="100%" />
</p>

- **10 Emblem PNG Lengkap (`0..=9`)**: Kini termasuk logo **Master** (`2_master.png`) transparan — tidak lagi fallback ke Immortal!
- **Aturan Bintang Realistis**: **Warrior (3★)**, **Elite/Master (4★)**, **Grandmaster–Legend (5★)** per divisi dengan promosi/demosi otomatis saat `+1 WIN` / `+1 LOSE`; **Mythic+** tetap memakai counter bintang tak terbatas **`★ 500 / 1000`** dengan progress bar emas.
- **Edit Manual Lengkap**: Atur **Tier**, **Divisi**, **Bintang**, **Target Bintang (Mythic+)**, **Peak Tier**, serta **WIN** dan **LOSE**.
- **10 Tema Overlay Seragam**: Tombol `MLBB` satuan pada kartu tema dihapus; **`Pakai Semua`** menerapkan warna/tema secara seragam ke seluruh overlay tanpa belang-belang (preset **Gelap Emas** tetap tersedia di halaman MLBB).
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

Atur posisi bebas semua overlay (`Likes`, `Alerts`, `Gifters`, `Goals: Followers/Shares/Subscribers/Coins/Viewers`, `Valorant`, `MLBB`, `Avatar`, `Music`) langsung di atas canvas transparan dengan **Smart Magnetic Snap Guides**, preset resolusi (`1920×1080`, `1280×720`, `1080×1920`, `720×1280`), zoom, resize handle, flip/rotasi, profil canvas, dan geser tombol panah (`Shift` = 10px), lalu tempel cukup **1 URL `/overlay/all`** di OBS / TikTok Live Studio.

---

## URL Browser Source (OBS / TikTok Live Studio)

| Overlay | URL Default | Keterangan |
|---|---|---|
| **Semua Overlay** | `http://127.0.0.1:3847/overlay/all` | Gabungan seluruh widget sesuai tata letak Canvas Studio |
| **Like Counter** | `http://127.0.0.1:3847/overlay/likes` | Tambahkan `?anchor=top` agar Top Likers memanjang ke bawah |
| **Goals (5 Kartu)** | `http://127.0.0.1:3847/overlay/goals/{kind}` | `followers`, `shares`, `subscribers`, `coins`, `viewers` (ikut 10 tema aktif) |
| **Live Alerts** | `http://127.0.0.1:3847/overlay/alerts` | Join, Follow, Share, Gift + Gift Khusus (katalog 850+ gift live) |
| **Record Gifter** | `http://127.0.0.1:3847/overlay/gifters` | Mode **Leaderboard** atau **Running Text / Marquee** (`?mode=marquee`) |
| **Reactive Avatar** | `http://127.0.0.1:3847/overlay/avatar` | Deteksi mic via Rust (`cpal`), tanpa Discord |
| **Valorant Rank** | `http://127.0.0.1:3847/overlay/valorant` | HenrikDev API v3 MMR + manual W/L & RR |
| **Mobile Legends Rank** | `http://127.0.0.1:3847/overlay/mlbb` | Badge PNG transparan, bar bintang `1000+`, `WIN | LOSE` |
| **Musik & Request** | `http://127.0.0.1:3847/overlay/music` | Layout `card` / `compact` / `pill` (`?layout=compact`), antrean Request & Playlist |
| **Web Music Player** | `http://127.0.0.1:3847/player` | Pemutar YouTube IFrame mandiri (cadangan bila tanpa `yt-dlp`) |

> **Tip:** Tambahkan `?theme=transparent-minimal` (atau salah satu dari 10 ID tema) pada URL overlay mana pun untuk memaksa tema langsung.

---

## Instalasi, Auto-Update & Catatan Windows Defender

1. Unduh installer sesuai edisi dari [**GitHub Releases**](https://github.com/abdanyak/forminge-overlay/releases/latest):
   - **Slint Pure Rust:** `Forminge.Overlay_x.x.x_x64-setup.exe` (manifest `latest.json`)
   - **WebView2 (Tauri v2):** `Forminge.Overlay.WebView_x.x.x_x64-setup.exe` (manifest `latest-webview.json`)
2. Jalankan installer — jendela studio langsung terbuka pada launch (hanya masuk **System Tray** saat menekan `X`).
3. Fitur **Pengaturan → Cek Update** memeriksa manifest sesuai edisi (`latest.json` untuk Slint, `latest-webview.json` untuk WebView2), mengunduh installer ke folder **`Downloads/`**, memverifikasi **SHA-256**, lalu menjalankannya.
4. **Catatan Jujur tentang Windows Defender / SmartScreen:** Build ini memakai `opt-level = 3`, `lto = "fat"`, `strip = true`, LZMA solid, metadata PE lengkap (`VIProductVersion`/`VIAddVersionKey`), unduhan ke `Downloads/` (bukan `%TEMP%`), dan verifikasi SHA-256 tanpa membundel `yt-dlp.exe`. Namun karena proyek open-source ini **belum memakai sertifikat EV/OV Authenticode berbayar**, Windows SmartScreen/Defender masih mungkin menampilkan peringatan pada file `.exe` baru. Anda dapat memeriksa hash SHA-256 file terhadap `latest.json` / `latest-webview.json` atau mengaudit source/build di GitHub Actions.
5. Log diagnostik tersimpan otomatis di `%APPDATA%\FormingeOverlay\logs\` (`app.log` & `crash.log`).

---

## Development & Build

```bash
# Unit tests (core + desktop workspace)
cargo test --workspace

# Jalankan aplikasi desktop 100% Pure Rust
cargo run --release -p forminge-desktop

# Build frontend edisi WebView2
npm run build
```

### Rilis Installer Windows Otomatis

Push tag versi (`v*`) untuk memicu `.github/workflows/release.yml` (compile edisi **Slint** & **WebView2** + paket tunggal NSIS `.exe` + `latest.json` + `latest-webview.json`):

```bash
git tag v1.4.0
git push origin v1.4.0
```

---

## Struktur Proyek

```text
crates/core/                 # Engine Rust (Axum, WS, TikTok Live, Gift Catalog, Gifters, Music Player, Aeri, MLBB, Valorant, rodio/cpal TTS, Updater)
crates/core/assets/mlbb/     # 10 emblem PNG transparan Mobile Legends (Warrior–Mythical Immortal, termasuk Master)
crates/core/assets/valorant/ # 26 emblem PNG resmi Valorant (Unranked, Iron 1–Radiant) tertanam offline
crates/core/overlays/        # Browser Source overlay endpoints (10 tema seragam, termasuk gifters.html & player.html)
crates/desktop/              # Edisi Slint Pure Rust (< 150 MB RSS, renderer-software, zero WebView2/HTML/JS)
src-tauri/ & src/            # Edisi WebView2 (Tauri v2 + React/TypeScript)
installer/forminge.nsi       # Script single-file NSIS installer edisi Slint dengan PE metadata lengkap
docs/images/                 # Banner & tangkapan layar aplikasi untuk README
.github/workflows/           # CI (Rust + React) & rilis otomatis 2 installer Windows + manifest SHA-256
```
