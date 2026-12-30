# Grast

Fokus proyek ini adalah modelling aset statis dan skin karakter GTA San Andreas PC. Gunakan binary `grast` dan `grast-mcp`.

## Build wajib di Docker Sandboxes

- Dari host, periksa `sbx --cloud ls`. Gunakan sandbox cloud `build` seperti proyek APK. Ikuti [setup](README.md) untuk menyalin sumber terbaru ke direktori Grast terpisah. Jangan kirim rahasia atau timpa workspace proyek lain.
- Jalankan semua build, Cargo, lint, tes dan binary proyek melalui `sbx --cloud exec -w "$work" build`. Jika sudah berada di direktori Grast dalam sandbox cloud tersebut, jalankan perintah langsung di sana.
- Jika sbx gagal, direktori salah atau toolchain belum ada, hentikan build dan laporkan error. Jangan beralih ke host, Docker biasa atau sandbox lain.
- Jalankan [verifikasi](docs/grast.md) setelah perubahan. Laporkan perintah yang gagal atau belum dijalankan. Jangan klaim build berhasil tanpa hasil aktual.

## Modelling

Untuk karakter, ikuti [panduan skin](docs/skin.md). Gunakan rig ped yang sesuai, cocokkan pose dan sumbu, periksa bobot serta nama tekstur. Pertahankan file asli dan jangan masukkan sampel pengguna ke repo.

Gunakan [referensi CLI](docs/reference/cli.md) dan [resep Grast](skills/grast/SKILL.md). Gunakan meter, nama part yang jelas, pivot yang sesuai, UV dan material. Awali dengan anggaran poligon yang sesuai kebutuhan aset.

Gunakan `eval --strict --critique --profile visual --scene` untuk rakitan. Periksa ukuran, orientasi, kontak, WT, NM dan B. Tinjau PNG dari beberapa sudut. Setelah revisi, ekspor ulang. Pertahankan node terpisah untuk komponen yang perlu diedit sendiri.

Untuk objek statis bertekstur, uji `eval --scene --out model.txd,model.col,model.dff,model.glb`. Hilangkan TXD bila tidak ada gambar. Periksa [tekstur dan collision](README.md#tekstur-dan-collision), preview, serta nama referensi DFF dan TXD. Jangan klaim aset siap dipasang tanpa uji game. Batasi akses MCP dengan `--root` ke direktori proyek.
