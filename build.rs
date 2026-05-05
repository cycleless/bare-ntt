use std::env;
use std::fs;
use std::path::Path;

fn mod_exp(mut base: u128, mut exp: u128, modulus: u128) -> u128 {
    let mut res = 1;
    base %= modulus;
    while exp > 0 {
        if exp % 2 == 1 {
            res = (res * base) % modulus;
        }
        base = (base * base) % modulus;
        exp /= 2;
    }
    res
}

fn main() {
    let out_dir = env::var_os("OUT_DIR").unwrap();
    let dest_path = Path::new(&out_dir).join("twiddles.rs");

    let p: u128 = 0xFFFFFFFF00000001;
    let g: u128 = 7;

    let n: u128 = 8;

    let p_minus_1_over_n = (p - 1) / n;
    let root_of_unity = mod_exp(g, p_minus_1_over_n, p);

    let mut twiddles = Vec::new();
    let mut current = 1u128;
    for _ in 0..(n / 2) {
        twiddles.push(current as u64);
        current = (current * root_of_unity) % p;
    }

    let target_endian =
        env::var("CARGO_CFG_TARGET_ENDIAN").unwrap_or_else(|_| "little".to_string());
    let bin_path = Path::new(&out_dir).join("twiddles.bin");
    let mut bin_content = Vec::with_capacity(twiddles.len() * 8);

    for t in twiddles.iter() {
        let bytes = if target_endian == "big" {
            t.to_be_bytes()
        } else {
            t.to_le_bytes()
        };
        bin_content.extend_from_slice(&bytes);
    }
    fs::write(&bin_path, bin_content).unwrap();

    let bin_path_str = bin_path.display().to_string().replace('\\', "/");
    let rs_content = format!(
        "core::arch::global_asm!(\n\
        \"    .pushsection .rodata\",\n\
        \"    .balign 8\",\n\
        \"    .global TWIDDLES_RAW\",\n\
        \"TWIDDLES_RAW:\",\n\
        \"    .incbin \\\"{}\\\"\",\n\
        \"    .popsection\"\n\
        );\n\
        \n\
        unsafe extern \"C\" {{\n\
            static TWIDDLES_RAW: [u64; {}];\n\
        }}\n\
        \n\
        pub struct TwiddlesTable;\n\
        impl core::ops::Deref for TwiddlesTable {{\n\
            type Target = [u64];\n\
            #[inline(always)]\n\
            fn deref(&self) -> &'static [u64] {{\n\
                unsafe {{ &TWIDDLES_RAW }}\n\
            }}\n\
        }}\n\
        pub const TWIDDLES: TwiddlesTable = TwiddlesTable;\n",
        bin_path_str,
        twiddles.len()
    );
    fs::write(&dest_path, rs_content).unwrap();

    println!("cargo:rustc-link-arg=-nostartfiles");

    println!("cargo:rerun-if-changed=build.rs");
}
