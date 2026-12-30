# Grast

Fokus proyek ini adalah modelling aset statis dan skin karakter GTA San Andreas PC: mesh, UV, material, preview, lalu ekspor DFF, TXD, COL3 dan GLB.

## Fokus saat ini

- Objek statis bertekstur: `eval --scene --out model.txd,model.col,model.dff,model.glb`
- Skin karakter: `grast skin` untuk skeleton dan bobot DFF
- Verifikasi dan budget: `/grast` CLI dan MCP dibatasi `--root`

## Belum didukung

- Warna per vertex dan klip animasi pada DFF
- Pendaftaran model dan penempatan di peta (konfigurasi mod terpisah)
- Ekspor yang belum diuji di game
