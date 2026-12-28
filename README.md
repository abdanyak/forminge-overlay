<div align="center">

<img src="docs/images/hero-banner.png" alt="Forminge Overlay Banner" width="100%" />

<br />

[![Latest Release](https://img.shields.io/github/v/release/abdanyak/forminge-overlay?style=for-the-badge&color=111111&label=Release)](https://github.com/abdanyak/forminge-overlay/releases/latest)
[![Platform](https://img.shields.io/badge/Windows-10%20%7C%2011-0078D4?style=for-the-badge&logo=windows&logoColor=white)](https://github.com/abdanyak/forminge-overlay/releases/latest)
[![Rust](https://img.shields.io/badge/Rust-Engine-000000?style=for-the-badge&logo=rust&logoColor=white)](crates/core)
[![Tauri v2](https://img.shields.io/badge/Tauri-v2-24C8DB?style=for-the-badge&logo=tauri&logoColor=white)](src-tauri)
[![CI](https://img.shields.io/github/actions/workflow/status/abdanyak/forminge-overlay/ci.yml?style=for-the-badge&label=CI)](https://github.com/abdanyak/forminge-overlay/actions)

**Studio overlay stream ringan & modern berbasis Rust + Tauri v2 untuk TikTok Live, Valorant, Mobile Legends, dan Reactive Avatar.**  
Didesain dengan UI minimalis hitam-putih ala **Flork**, dukungan **Bahasa Indonesia / English**, **9 tema CSS dengan struktur & bentuk notifikasi berbeda** (termasuk Anime & **Black Clover**: Asta, Yuno, Capt. Yami), kustomisasi warna bebas di atas tema mana pun, dan **auto-update bertanda tangan Ed25519**.

[Download Installer Windows (.exe)](https://github.com/abdanyak/forminge-overlay/releases/latest) · [Laporkan Bug](https://github.com/abdanyak/forminge-overlay/issues) · [Struktur Proyek](#struktur-proyek)

</div>

---

## 9 Tema Overlay (Model, CSS & Bentuk Notifikasi Berbeda)

Bukan sekadar ganti warna — setiap tema memiliki **struktur kartu, tipografi, progress bar, animasi masuk, dan bentuk notifikasi yang benar-benar berbeda**. Bisa diterapkan ke **seluruh overlay sekaligus** maupun **satuan per overlay** tanpa refresh OBS, dan **warna aksen / background / teks / kelengkungan sudut tetap bebas di-custom!**

<p align="center">
  <img src="docs/images/themes-showcase.png" alt="Tema 1-3: Flork Comic Sticker, Cyber HUD Tactical, Pastel Ribbon Cloud" width="100%" />
</p>

<p align="center">
  <img src="docs/images/themes-anime-showcase.png" alt="Tema 4-6 (Inspirasi Anime): Manga Shonen Action, Mecha Sync Unit, Botanical Stationery" width="100%" />
</p>

<p align="center">
  <img src="docs/images/themes-black-clover.png" alt="Tema 7-9 (Black Clover): Asta, Yuno, Capt. Yami" width="100%" />
</p>

| Tema | Model Kartu | Bentuk Notifikasi | Progress Bar |
|---|---|---|---|
| **Flork Comic Sticker** (`flork-mono`) | Stiker kertas tinta tebal `2.5px`, hard offset shadow, tag stiker miring | **Balon bicara komik** miring + tab `EVENT LIVE!` & ekor speech bubble | Belang diagonal hitam-abu |
| **Cyber HUD Tactical** (`neon-cyber`) | Terminal sci-fi sudut **chamfer (`clip-path`)**, scanline CRT, rail laser kiri | **Banner HUD taktis** meluncur dari kiri + ikon heksagon & prefix `//` | Segmented LED cyan |
| **Pastel Ribbon Cloud** (`pastel-anime`) | Kartu awan rounded `28px` + garis renda putus-putus & sparkle `✦`/`♡` | **Kartu vertikal tengah** dengan medali bulat melayang di atas & halo pink | Tabung permen glossy |
| **Manga Shonen Action** (`manga-shonen`) | Panel manga miring (`skewX`), speedline & halftone, shadow merah tegas | **Hentakan panel aksi** miring + tab kuning `EVENT LIVE!` & ikon miring | Belang diagonal merah-kuning |
| **Mecha Sync Unit** (`eva-mecha`) | Konsol kokpit ungu-obsidian, pita hazard oranye-hitam, retikel hijau neon | **Banner peringatan darurat** + pita hazard atas/bawah & rail vertikal `ALERT` | Gauge energi oranye-lime |
| **Botanical Stationery** (`ghibli-botanical`) | Kertas perkamen bergaris hangat, serif klasik, border ganda sage-emas | **Surat segel lilin** (`❦`) dengan bingkai ganda & tipografi serif miring | Gradien sage-emas lembut |
| **Asta • Anti-Magic Grimoire** (`bc-asta`) | Grimoire hitam hangus berpotongan sudut bilah, goresan merah crimson, tanda `♣` | **Tebasan grimoire** berpotongan diagonal + rail kiri merah & bar bergerigi | Belang diagonal crimson-hitam |
| **Yuno • Four-Leaf Wind** (`bc-yuno`) | Golden Dawn emerald-putih-emas, bingkai ganda royal, ikon wajik 45° | **Pennant sayap angin** runcing kiri-kanan + ikon wajik emas `45°` | Gradien emerald-emas |
| **Capt. Yami • Dark Magic** (`bc-yami`) | Void hitam pekat, bingkai emas Black Bulls, aura ungu gelap | **Dimension Slash** — retakan ungu-putih menyala memotong sisi atas kartu | Gradien void-ungu-emas |

---

## Fitur Utama

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>TikTok Live Like Counter + Top N Likers</h3>
      <ul>
        <li>Menghitung jumlah <strong>tap/like real-time</strong> + goal bar & jumlah penonton.</li>
        <li>Leaderboard <strong>Top 1–10 Pemberi Like</strong> (default top 5), memanjang ke bawah dari jangkar atas (<code>?anchor=top</code>).</li>
        <li>Simulasi multi-penonton langsung untuk pengujian tanpa harus live.</li>
      </ul>
    </td>
    <td width="50%" valign="top">
      <h3>Live Alerts & Dropdown Gift TikTok Live</h3>
      <ul>
        <li>Event <strong>Join Live, Follow, Share, dan Gift</strong> (antrean FIFO anti-tumpuk).</li>
        <li><strong>Gift Khusus (Custom Gift Alert)</strong> lengkap dengan pencarian dropdown langsung dari katalog live TikTok (<strong>850+ gift</strong> beserta ikon & diamond) + tombol <code>Update List Gift</code>.</li>
        <li>Suara notifikasi WAV bawaan + upload suara custom (<code>MP3/WAV/OGG/M4A</code>).</li>
      </ul>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>AI Baca Alert & Baca Komentar Privat</h3>
      <ul>
        <li>Diputar langsung melalui engine audio native <strong>Rust (<code>rodio</code> + <code>cpal</code>)</strong> — tetap bunyi meski aplikasi diminimize ke System Tray.</li>
        <li><strong>9 karakter suara AI</strong> tanpa API key: <code>Normal</code>, <code>Anime Imut</code>, <code>Anime JP</code>, <code>Soft / VTuber</code>, <code>Energik</code>, <code>Suara Berat</code>, <code>Boss / Demon</code>, <code>Robot / Mecha</code>, dan <code>Brian (EN)</code>.</li>
        <li>Mode <strong>Baca Komentar Privat</strong> dengan pilihan perangkat output audio (headphone / Virtual Cable) agar tidak bocor ke penonton.</li>
      </ul>
    </td>
    <td width="50%" valign="top">
      <h3>Reactive Avatar Tanpa Discord</h3>
      <ul>
        <li>Deteksi suara mikrofon langsung dari backend <strong>Rust (<code>cpal</code>)</strong> tanpa join Discord dan tanpa izin mic browser.</li>
        <li>Bebas upload gambar <strong>Idle & Talking</strong> (<code>PNG/JPG/GIF/WebP</code>).</li>
        <li>Nameplate menyesuaikan 3 tema aktif (stiker komik / HUD comms / ribbon cloud).</li>
      </ul>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>Mobile Legends (MLBB) Rank Overlay</h3>
      <ul>
        <li>Logo rank <strong>PNG transparan resolusi tinggi</strong> yang ditanam langsung di aplikasi (<code>Warrior</code> hingga <code>Mythical Immortal</code>).</li>
        <li>Kontrol cepat <code>+1 Win</code>, <code>+1 Lose</code>, Undo, Reset Sesi, auto-promosi Mythic (<code>25/50/100★</code>), serta editor manual Tier/Divisi/Bintang/Peak.</li>
      </ul>
    </td>
    <td width="50%" valign="top">
      <h3>Valorant Rank Overlay</h3>
      <ul>
        <li>Integrasi <strong>HenrikDev API v3 MMR</strong> dengan ikon rank & fallback SVG offline.</li>
        <li>Pelacakan otomatis <strong>W/L & delta RR sesi</strong>, plus tombol manual penuh.</li>
        <li>Tiga pilihan layout: <code>Card</code>, <code>Compact</code>, dan <code>Pill</code>.</li>
      </ul>
    </td>
  </tr>
</table>

---

## Galeri Tampilan

### Mobile Legends Rank Crests (Embedded Transparent PNG)

<p align="center">
  <img src="docs/images/mlbb-ranks.png" alt="Logo Rank Mobile Legends Embedded" width="100%" />
</p>

> *Catatan: `Master` menggunakan fallback badge SVG sementara hingga ikon resminya ditambahkan.*

### Canvas Overlay Studio (`1920×1080` + Smart Magnetic Snap Guides)

Atur seluruh overlay secara manual di atas canvas kosong lengkap dengan preset resolusi (`1920×1080`, `1280×720`, vertikal `1080×1920`), **Smart Magnetic Snap Guides**, zoom presisi, dan auto-fit frame (`?tight=1`), lalu tempel cukup **1 URL `Semua Overlay`** di OBS / TikTok Live Studio.

<p align="center">
  <img src="docs/images/canvas-studio.png" alt="Canvas Overlay Studio" width="100%" />
</p>

### Kontrol Rank MLBB & AI Suara / Komentar Privat

<p align="center">
  <img src="docs/images/mlbb-rank.png" alt="Halaman MLBB Rank" width="49%" />
  <img src="docs/images/voice-chat.png" alt="Halaman Suara & Chat AI TTS" width="49%" />
</p>

---

## URL Browser Source (OBS / TikTok Live Studio)

Tambahkan **Browser Source** baru dengan latar transparan otomatis:

| Overlay | URL Default | Keterangan |
|---|---|---|
| **Semua Overlay** | `http://127.0.0.1:3847/overlay/all` | Gabungan seluruh widget sesuai tata letak Canvas Studio |
| **Like Counter** | `http://127.0.0.1:3847/overlay/likes` | Tambahkan `?anchor=top` agar Top Likers memanjang ke bawah |
| **Live Alerts** | `http://127.0.0.1:3847/overlay/alerts` | Tambahkan `?demo=1&muted=1` untuk pratinjau cepat |
| **Reactive Avatar** | `http://127.0.0.1:3847/overlay/avatar` | Tidak memerlukan izin mic browser |
| **Valorant Rank** | `http://127.0.0.1:3847/overlay/valorant` | Support mode `Card` / `Compact` / `Pill` |
| **Mobile Legends Rank** | `http://127.0.0.1:3847/overlay/mlbb` | Badge PNG transparan + tracking bintang & W/L |

> **Tip:** Tambahkan `?theme=<id>` (`flork-mono`, `neon-cyber`, `pastel-anime`, `manga-shonen`, `eva-mecha`, `ghibli-botanical`, `bc-asta`, `bc-yuno`, `bc-yami`) pada URL overlay mana pun (gunakan `&theme=` jika sudah ada parameter `?` lain) untuk memaksa tema tertentu secara langsung.

---

## Instalasi & Auto-Update

1. Unduh **`Forminge.Overlay_x.x.x_x64-setup.exe`** terbaru dari halaman [**GitHub Releases**](https://github.com/abdanyak/forminge-overlay/releases/latest).
2. Jalankan installer — aplikasi otomatis membuka jendela studio (dan hanya masuk **System Tray** saat Anda menekan tombol `X`).
3. Untuk update berikutnya, cukup buka menu **Pengaturan → Cek Update** di dalam aplikasi. Update diverifikasi dengan tanda tangan kriptografis **Ed25519**.
4. Log diagnostik tersimpan otomatis di `%APPDATA%\FormingeOverlay\logs\` (`app.log` & `crash.log`) dan bisa dibuka langsung lewat tombol **Buka Log** di Ringkasan.

### Keamanan & Fitur Aplikasi Desktop
- **Single Instance:** Mencegah aplikasi terbuka ganda secara tidak sengaja.
- **Anti-XSS & Validasi Upload:** Teks penonton dirender via `textContent`; upload divalidasi ekstensi + magic bytes + UUID acak.
- **Local-only Server:** Secara default hanya bind ke `127.0.0.1:3847`.

---

## Catatan Transparansi

- **Koneksi TikTok Live** memakai [`piratetok-live-rs`](https://github.com/PirateTok/live-rs) (tidak resmi) dengan multi-source `ttwid` resolver & cache 30 menit agar koneksi lebih cepat dan tahan gagal `no ttwid cookie`.
- **AI Suara TTS** memanfaatkan Google TTS (`id`/`en`/`ja`), StreamElements `Brian` (`en`), serta pemrosesan DSP **pitch-shift & ring-mod** langsung di Rust (gratis tanpa API key).
- **Rank MLBB** memakai tombol cepat & input manual karena Mobile Legends belum menyediakan API rank publik gratis yang stabil.
- **Valorant API** memakai HenrikDev v3 MMR (API key gratis opsional; kontrol manual selalu tersedia).

---

## Menjalankan Mode Development

```bash
# 1. Build frontend React
npm install
npm run build

# 2. Jalankan server Rust (melayani API + WebSocket + Overlay + Dashboard dist/)
cargo run --bin forminge-server
```

Buka `http://127.0.0.1:3847` di browser.

### Menjalankan Unit Tests

```bash
cargo test --workspace
```

---

## Rilis Installer Windows Otomatis (GitHub Actions)

Workflow `.github/workflows/release.yml` otomatis membangun installer NSIS `.exe` dan file `latest.json` bertanda tangan Ed25519 setiap kali tag versi (`v*`) di-push:

```bash
git tag v0.6.0
git push origin v0.6.0
```

Pastikan GitHub Actions Secrets `TAURI_SIGNING_PRIVATE_KEY` dan `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` sudah dikonfigurasi di **Settings → Secrets and variables → Actions**.

---

## Struktur Proyek

```text
crates/core/             # Engine Rust (Axum, WebSocket, TikTok Live, Gift Catalog, MLBB, Valorant, rodio/cpal TTS, Updater)
crates/core/assets/mlbb/ # 9 emblem PNG transparan Mobile Legends yang ditanam ke binary
crates/core/overlays/    # Overlay HTML/CSS/JS ringan dengan 9 tema struktural berbeda
src/                     # Dashboard React + TypeScript + Vanilla CSS (gaya Flork B&W, ID/EN)
src-tauri/               # Shell desktop Tauri v2 (Single Instance, System Tray, Auto-Updater)
docs/images/             # Banner & tangkapan layar aplikasi untuk README
.github/workflows/       # CI (test + build) & rilis installer Windows otomatis
```
