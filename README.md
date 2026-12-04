# Laravel for Rust + React Starter

Starter fullstack dengan [Laravel for Rust](https://laravel.com/rust/docs) di backend, React TSX lewat Inertia di frontend, dan Postgres sebagai database. Repo ini turunan tidak resmi dari [laravel/rust](https://github.com/laravel/rust) dan tidak dibuat oleh tim Laravel.

| Bagian | Yang dipakai |
| --- | --- |
| Backend | Rust, Laravel for Rust 0.2 (masih beta) |
| Frontend | React 19, TypeScript, Inertia 3, Tailwind CSS 4, Vite Plus |
| Database | Postgres 18 (lokal lewat Docker) |
| Deploy | Sudah ada `Dockerfile.vercel` dan `vercel.json` untuk Vercel |

## Prasyarat

| Alat | Versi | Cek |
| --- | --- | --- |
| [Git](https://git-scm.com/downloads) | bebas | `git --version` |
| [Rust](https://rustup.rs) | 1.99 atau lebih baru | `rustc --version` |
| [Node.js](https://nodejs.org) | 22.18+, 24.11+, atau 26+ | `node --version` |
| [Docker Desktop](https://www.docker.com/products/docker-desktop/) | harus dalam keadaan menyala | `docker info` |

Di Windows, pasang juga **Visual Studio Build Tools** dengan workload "Desktop development with C++". Rust membutuhkannya untuk proses kompilasi.

## Setup

Semua perintah dijalankan dari folder project.

### 1. Clone repo

```sh
git clone https://github.com/andinoferdi/laravel-rust-react-starter.git
cd laravel-rust-react-starter
```

### 2. Pasang dependency frontend

```sh
npm ci
```

### 3. Buat file `.env`

Windows (PowerShell):

```powershell
Copy-Item .env.example .env
```

macOS atau Linux:

```sh
cp .env.example .env
```

Isi bawaannya sudah cocok dengan database lokal di langkah berikutnya.

### 4. Nyalakan Postgres

```sh
docker compose up -d --wait
```

Postgres hanya dibuka di `127.0.0.1:5432` dan tidak memakai password. Konfigurasi ini khusus untuk development di komputer sendiri.

### 5. Buat application key

```sh
cargo run -- key:generate
```

Kompilasi pertama mengunduh dan membangun semua crate, jadi makan waktu beberapa menit. Setelah itu jauh lebih cepat.

### 6. Jalankan migrasi database

```sh
cargo run -- migrate
```

### 7. Jalankan server

```sh
npm run dev
```

Perintah ini menyalakan tiga proses sekaligus:

| Proses | Tugasnya |
| --- | --- |
| `server` | Aplikasi Rust, dibangun ulang otomatis saat file `.rs` berubah |
| `queue` | Worker untuk job antrean |
| `vite` | Aset React dan hot reload |

Buka **http://localhost:8000**. Tunggu sampai log `server` menampilkan `Server running`.

Hentikan dengan `Ctrl+C`. Untuk mematikan Postgres:

```sh
docker compose down
```

Data database tetap tersimpan. Tambahkan `-v` hanya jika datanya memang ingin dihapus.

## Tes dan pemeriksaan

Postgres harus menyala saat menjalankan tes.

```sh
cargo test
cargo fmt --check
cargo clippy --all-targets -- -D warnings
npm run types:check
npm run check
npm run build
```

## Perintah yang sering dipakai

| Perintah | Kegunaan |
| --- | --- |
| `cargo run -- list` | Daftar semua perintah aplikasi |
| `cargo run -- route:list` | Daftar route |
| `cargo run -- migrate:status` | Status migrasi |

Struktur folder dan konvensi kode ada di [AGENTS.md](AGENTS.md).

## Memakai starter ini untuk project baru

Ganti nama bawaan `belajar-app` dengan nama project Anda:

| File | Yang diganti |
| --- | --- |
| `Cargo.toml` | `name = "belajar-app"` |
| `Dockerfile.vercel` | `belajar-app` di baris `COPY --from=builder` dan `CMD` |
| `compose.yaml` | `name: belajar` |

Setelah itu jalankan `cargo build` supaya `Cargo.lock` ikut diperbarui, lalu commit file tersebut. Build Docker memakai `--locked` dan akan gagal jika `Cargo.lock` tertinggal.

Nama di `compose.yaml` menentukan nama container dan volume. Dua project dengan nama yang sama akan berbagi database.

## Mengambil update dari laravel/rust

Sekali saja:

```sh
git remote add upstream https://github.com/laravel/rust
```

Setiap ada update:

```sh
git fetch upstream
git switch -c update/upstream
git merge upstream/0.x
```

Jalankan tes dan pemeriksaan di atas sebelum menggabungkannya. Untuk menaikkan versi framework saja, gunakan `cargo update -p laravel-rust`.

## Kendala yang mungkin muncul

| Gejala | Penyebab dan solusi |
| --- | --- |
| `docker compose` gagal tersambung | Docker Desktop belum menyala |
| Port `5432` sudah dipakai | Ada Postgres lain yang berjalan. Matikan dulu |
| Port `8000` sudah dipakai | Ada server lain yang berjalan. Matikan dulu |
| Error `link.exe not found` di Windows | Visual Studio Build Tools belum terpasang |

## Lisensi

[MIT](LICENSE.md). Berdasarkan [laravel/rust](https://github.com/laravel/rust), hak cipta Laravel Holdings Inc.
