use std::env;
use std::process;

#[derive(Debug, PartialEq)]
struct SlipGaji {
    gaji_pokok: f64,
    tunjangan: f64,
    uang_lembur: f64,
    potongan: f64,
    gaji_bersih: f64,
}

fn hitung_gaji(gaji_pokok: f64, tunjangan: f64, jam_lembur: f64, tarif_lembur: f64, potongan: f64) -> Result<SlipGaji, String> {
    for (nama, nilai) in [("gaji pokok", gaji_pokok), ("tunjangan", tunjangan), ("jam lembur", jam_lembur), ("tarif lembur", tarif_lembur), ("potongan", potongan)] {
        if nilai < 0.0 || !nilai.is_finite() {
            return Err(format!("{nama} tidak boleh negatif"));
        }
    }
    let uang_lembur = jam_lembur * tarif_lembur;
    let gaji_bersih = gaji_pokok + tunjangan + uang_lembur - potongan;
    if gaji_bersih < 0.0 {
        return Err("potongan lebih besar dari total pendapatan".to_string());
    }
    Ok(SlipGaji { gaji_pokok, tunjangan, uang_lembur, potongan, gaji_bersih })
}

fn format_rupiah(nilai: f64) -> String {
    let bulat = nilai.round() as i64;
    let teks = bulat.abs().to_string();
    let mut hasil = String::new();
    for (i, c) in teks.chars().enumerate() {
        if i > 0 && (teks.len() - i) % 3 == 0 { hasil.push('.'); }
        hasil.push(c);
    }
    if bulat < 0 { format!("-Rp{hasil}") } else { format!("Rp{hasil}") }
}

fn parse_angka(s: &str) -> Option<f64> {
    s.replace('.', "").replace(',', ".").parse::<f64>().ok()
        .or_else(|| s.replace(',', ".").parse::<f64>().ok())
}

fn bantuan() {
    println!("Penghitung Gaji Karyawan");
    println!("Cara pakai:");
    println!("  cargo run -- <gaji_pokok> <tunjangan> <jam_lembur> <tarif_lembur_per_jam> <potongan>");
    println!("Contoh:");
    println!("  cargo run -- 3000000 500000 10 25000 150000");
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() || args[0] == "--help" || args[0] == "-h" { bantuan(); return; }
    if args.len() != 5 {
        eprintln!("Butuh tepat 5 angka. Jalankan dengan --help untuk contoh.");
        process::exit(2);
    }
    let mut angka = Vec::new();
    for a in &args {
        match parse_angka(a) {
            Some(v) => angka.push(v),
            None => { eprintln!("Angka tidak valid: {a}"); process::exit(2); }
        }
    }
    match hitung_gaji(angka[0], angka[1], angka[2], angka[3], angka[4]) {
        Ok(slip) => {
            println!("=== Slip Gaji ===");
            println!("Gaji pokok : {}", format_rupiah(slip.gaji_pokok));
            println!("Tunjangan  : {}", format_rupiah(slip.tunjangan));
            println!("Uang lembur: {}", format_rupiah(slip.uang_lembur));
            println!("Potongan   : {}", format_rupiah(slip.potongan));
            println!("-----------------------------");
            println!("Gaji bersih: {}", format_rupiah(slip.gaji_bersih));
        }
        Err(e) => { eprintln!("Error: {e}"); process::exit(1); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hitung_normal() {
        let s = hitung_gaji(3_000_000.0, 500_000.0, 10.0, 25_000.0, 150_000.0).unwrap();
        assert_eq!(s.uang_lembur, 250_000.0);
        assert_eq!(s.gaji_bersih, 3_600_000.0);
    }
    #[test]
    fn tanpa_lembur_dan_potongan() {
        let s = hitung_gaji(2_000_000.0, 0.0, 0.0, 0.0, 0.0).unwrap();
        assert_eq!(s.gaji_bersih, 2_000_000.0);
    }
    #[test]
    fn potongan_terlalu_besar_ditolak() {
        assert!(hitung_gaji(1_000_000.0, 0.0, 0.0, 0.0, 2_000_000.0).is_err());
    }
    #[test]
    fn nilai_negatif_ditolak() {
        assert!(hitung_gaji(-1.0, 0.0, 0.0, 0.0, 0.0).is_err());
    }
    #[test]
    fn format_rupiah_ribuan() {
        assert_eq!(format_rupiah(3_600_000.0), "Rp3.600.000");
        assert_eq!(format_rupiah(500.0), "Rp500");
    }
    #[test]
    fn parse_desimal_koma() {
        assert_eq!(parse_angka("2,5"), Some(2.5));
    }
}
