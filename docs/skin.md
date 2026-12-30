# Skin karakter GTA San Andreas PC

Gunakan DFF pedestrian dengan skeleton yang sudah cocok dengan animasi target. Grast membaca frame HAnim, matriks inverse bind, indeks tulang dan bobot dari template. File TXD menyimpan tekstur dan tidak dibutuhkan untuk membaca rig.

## Periksa template

Ikuti [setup sbx](../README.md#siapkan-workspace). Contoh mengasumsikan template yang boleh dipakai sudah berada di direktori kerja sandbox sebagai `rig.dff`. Semua perintah berikut dijalankan dari host.

```bash
sbx --cloud exec -w "$work" build target/release/grast skin rig.dff --dump original.json
```

Ringkasan JSON berisi jumlah tulang, vertex, segitiga, batas koordinat dan daftar ID HAnim sesuai urutan palet. Periksa pose awal, arah hadap, ukuran dan letak pelvis di editor DFF. Jangan memindahkan origin ke kaki jika pelvis berada di origin.

## Pasang rig ke mesh baru

Contoh [Unit 07](../examples/body.grast) adalah robot dengan 37 bagian. Panel saling menembus di sejumlah sendi agar tidak tampak celah saat bergerak. Sesuaikan posisi dengan pose awal template. Untuk tubuh organik, tambahkan penampang pada siku dan lutut agar sendi bisa menekuk. Hilangkan output TXD bila tidak ada tekstur.

```bash
sbx --cloud exec -w "$work" build target/release/grast eval --strict --scene \
  --out custom.txd,body.dff --render body.png --view quad examples/body.grast
sbx --cloud exec -w "$work" build target/release/grast skin rig.dff \
  --mesh body.dff --z-up --out custom.dff --dump custom.json
```

Gunakan `--z-up` untuk model Grast yang berdiri di sumbu Z dan menghadap −Y, bila template berdiri di X dan menghadap +Y. Transformasi ini memetakan (x, y, z) ke (z, −y, x). Hilangkan opsi itu jika sumbu sudah sama.

Grast mencari titik terdekat pada permukaan acuan. Bobot tiga sudut segitiga diinterpolasi, lalu empat pengaruh terbesar dinormalisasi. Vertex yang berjarak lebih dari 25 cm perlu penyesuaian posisi atau bobot manual. Dekat ketiak dan paha, periksa apakah pengaruh berasal dari anggota tubuh yang benar.

## Koreksi bobot

File `--dump` memakai indeks vertex DFF sesudah pemisahan UV dan normal. Setiap pasangan berisi indeks palet mulai dari nol dan bobot antara 0 dan 1. Misalnya, isi `edit.json` berikut memberi vertex 42 dua pengaruh dan mengikat vertex 43 ke satu tulang.

```json
{"42": [[2, 0.75], [3, 0.25]], "43": [[3, 1.0]]}
```

```bash
sbx --cloud exec -w "$work" build target/release/grast skin custom.dff \
  --weights edit.json --out corrected.dff --dump corrected.json
```

Tanpa `--mesh`, vertex lain mempertahankan bobot lama. Indeks palet merujuk ke posisi dalam `bone_ids`. Gunakan nama file baru untuk setiap output. DFF hasil koreksi memakai tekstur yang sama dengan DFF masukan.

## Batas dan pengujian

Arsip contoh Unit 07 memakai rig sintetis 32 tulang untuk uji format dan gerak sendi. Orientasi tulang acuan tersebut belum dikalibrasi untuk klip IFP GTA. Gunakan template ped yang sudah teruji untuk target game. File `rigid.json` dalam arsip hanya cocok untuk urutan vertex dan palet Unit 07 yang disertakan.

Didukung satu atomic, satu geometri non-native dengan normal, satu morph target dan Skin PLG tanpa split di RenderWare 3.6.0.3. Mesh baru harus berupa DFF statis dengan transformasi sudah diterapkan, seperti keluaran Grast. Perintah ini tidak membuat skeleton dari nol atau menulis klip IFP.

Buka DFF dan TXD bersama di DragonFF. Periksa pose awal, lalu coba rotasi bahu, siku dan lutut. Uji karakter saat berjalan, jongkok dan memegang senjata di GTA SA sebelum distribusi. Simpan salinan asli mod.
