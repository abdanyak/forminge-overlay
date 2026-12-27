# Forminge Overlay

Aplikasi overlay stream ringan berbasis **Rust + Tauri v2** dengan gaya UI hitam-putih minimalis ala **Flork**.
Dirancang untuk **Windows 10/11** (WebView2 bawaan, konsumsi RAM jauh lebih rendah dibanding Electron) dengan dukungan penuh dua bahasa (**Bahasa Indonesia / English**) dan kustomisasi overlay bebas.

---

## Fitur Utama / Features

1. **TikTok Live Like Counter + Overlay (`/overlay/likes`)**
   - Hitung like real-time + target/goal bar + partikel hati + jumlah penonton + liker terakhir.
   - Kustom judul, target, warna, opasitas, font, border radius, posisi, dan kontrol manual (`+10`, `+100`, `+1000`, `-100`, `Reset`).
2. **Live Alert Interaction (`/overlay/alerts`)**
   - Event **Join Live, Follow, Berlangganan (Subscribe), Share, dan Gift** (dengan filter minimum diamond & anti-spam streak gift).
   - Antrean FIFO (tidak bertumpuk), animasi (`slide-up`, `slide-down`, `pop`, `fade`), template teks bebas (`{user}`, `{gift}`, `{count}`, `{diamonds}`, `{months}`).
   - **Suara notifikasi bawaan** (synthesized WAV) + **upload suara custom** (`MP3`, `WAV`, `OGG`, `M4A`).
3. **Reactive Avatar Tanpa Discord (`/overlay/avatar`)**
   - Capture mikrofon langsung dari backend **Rust (`cpal`)** — tetap jalan mulus di OBS & TikTok Live Studio tanpa perlu izin mic browser atau join Discord.
   - **Bebas custom gambar Idle & Talking** (`PNG`, `JPG`, `GIF`, `WebP`, drag-and-drop, maks 15 MB) + tombol kembali ke default.
   - Pengaturan threshold, gain, release hold, smoothing, bounce, glow, dim/grayscale saat idle, flip horizontal, ukuran, dan name tag.
4. **Valorant Rank + Win/Lose + RR Overlay (`/overlay/valorant`)**
   - Integrasi **HenrikDev API v3 MMR** + ikon rank dari `valorant-api.com` (dengan fallback badge SVG offline).
   - Auto-tracking Win/Lose & delta RR sesi + tombol **kontrol manual** (`+1 Win`, `+1 Loss`, undo, reset sesi, set Rank/RR manual).
   - Tiga layout: `Card`, `Compact`, `Pill`.
5. **Auto-Update Otomatis (GitHub Releases)**
   - Versi desktop Windows menggunakan **`tauri-plugin-updater`** dengan verifikasi tanda tangan kriptografis **Ed25519** dan file `latest.json` dari GitHub Releases.
   - Mode web/standalone memeriksa rilis terbaru melalui GitHub Releases API.
6. **Simulator Event Terintegrasi**
   - Uji seluruh overlay, animasi, dan suara kapan saja tanpa harus sedang live (termasuk mode **Auto-Simulasi** berkelanjutan).

---

## Catatan Penting (Safety & Reliability)

- **Koneksi TikTok Live** menggunakan [`piratetok-live-rs`](https://github.com/PirateTok/live-rs) (tidak resmi, karena TikTok tidak menyediakan API publik LIVE). Jika suatu saat TikTok mengubah protokol atau akun sedang offline, kamu tetap bisa menguji overlay lewat tab **Simulator**.
- **HenrikDev Valorant API** membutuhkan API key gratis dari [api.henrikdev.xyz/dashboard](https://api.henrikdev.xyz/dashboard). Tanpa API key pun overlay rank & W/L manual tetap berfungsi penuh.
- **Keamanan Overlay**: Seluruh teks penonton dirender dengan `textContent` (bebas XSS). File upload divalidasi ekstensi + magic bytes + nama UUID acak (bebas path traversal). Server lokal hanya bind ke `127.0.0.1:3847` secara default.

---

## Cara Menggunakan di OBS / TikTok Live Studio

Tambahkan **Browser Source** baru dengan URL berikut (latar otomatis transparan):

| Widget | URL Default |
|---|---|
| Like Counter | `http://127.0.0.1:3847/overlay/likes` |
| Live Alerts | `http://127.0.0.1:3847/overlay/alerts` |
| Reactive Avatar | `http://127.0.0.1:3847/overlay/avatar` |
| Valorant Rank | `http://127.0.0.1:3847/overlay/valorant` |
| Semua Overlay | `http://127.0.0.1:3847/overlay/all` |

---

## Menjalankan di Mode Development (Standalone Server + Browser)

```bash
# 1. Build frontend React
npm install
npm run build

# 2. Jalankan Rust server (melayani API + WS + Overlay + Dashboard dist/)
cargo run --bin forminge-server
```

Buka `http://127.0.0.1:3847` di browser.

---

## Build Installer Windows 10/11 (`.exe`) & Setup Auto-Update

Repository ini sudah dilengkapi GitHub Actions workflow `.github/workflows/release.yml` yang otomatis membangun installer **NSIS `.exe`** untuk Windows 10/11 dan mengunggah `latest.json`.

Langkah sekali di awal untuk mengaktifkan **signed auto-update**:

1. Generate pasangan kunci Ed25519:
   ```bash
   npx @tauri-apps/cli signer generate -w ~/.tauri/forminge.key
   ```
2. Salin isi **public key** (`forminge.key.pub`) ke `plugins.updater.pubkey` di `src-tauri/tauri.conf.json`.
3. Di GitHub repo **Settings → Secrets and variables → Actions**, tambahkan:
   - `TAURI_SIGNING_PRIVATE_KEY` = isi file `forminge.key`
   - `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` = password saat generate (kalau ada)
4. Setiap ingin merilis versi baru (misal `0.2.0`), naikkan `version` di `Cargo.toml`, `package.json`, `src-tauri/Cargo.toml`, dan `src-tauri/tauri.conf.json`, lalu push tag:
   ```bash
   git tag v0.2.0
   git push origin v0.2.0
   ```
   GitHub Actions akan otomatis membuat Release dengan installer Windows `.exe` dan `latest.json`.

---

## Struktur Proyek

```
crates/core/        # Engine Rust (Axum server, WebSocket, TikTok Live, Valorant, cpal Audio, Alert Queue, Simulator)
crates/core/overlays/ # Overlay HTML/CSS/JS statis super ringan
src/                # Dashboard React + TypeScript + Vanilla CSS (tema hitam-putih ala Flork, ID/EN)
src-tauri/          # Shell desktop Tauri v2 (System Tray, WebView2, Auto-Updater)
.github/workflows/  # CI & rilis installer Windows 10/11 otomatis
```
