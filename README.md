# Penghitung Gaji Karyawan

CLI Rust tema admin untuk menghitung gaji bersih karyawan dari gaji pokok, tunjangan, lembur, dan potongan. Tanpa dependensi eksternal, hanya standard library Rust.

## Cara pakai

```bash
cargo run -- <gaji_pokok> <tunjangan> <jam_lembur> <tarif_lembur_per_jam> <potongan>
```

## Contoh

```bash
cargo run -- 3000000 500000 10 25000 150000
```

Keluaran:

```text
=== Slip Gaji ===
Gaji pokok : Rp3.000.000
Tunjangan  : Rp500.000
Uang lembur: Rp250.000
Potongan   : Rp150.000
-----------------------------
Gaji bersih: Rp3.600.000
```

## Tes

```bash
cargo test
```

## Lisensi

MIT
