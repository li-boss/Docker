use std::{fs, io::{self, Write}, path::PathBuf};

fn main() -> io::Result<()> {
    let source = "../user/src/bin";
    let target = "../user/target/riscv64gc-unknown-none-elf/release";
    println!("cargo:rerun-if-changed={source}");
    let mut apps = Vec::new();
    for entry in fs::read_dir(source)? {
        let path = entry?.path();
        if path.extension().and_then(|ext| ext.to_str()) == Some("rs") {
            apps.push(path.file_stem().unwrap().to_str().unwrap().to_owned());
        }
    }
    apps.sort();
    let out = PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    let mut file = fs::File::create(out.join("link_app.S"))?;
    writeln!(file, ".section .rodata\n.balign 8\n.global _num_app\n_num_app:\n.quad {}", apps.len())?;
    for i in 0..apps.len() {
        writeln!(file, ".quad app_{i}_start\n.quad app_{i}_end")?;
    }
    writeln!(file, ".global _app_names\n_app_names:")?;
    for name in &apps {
        writeln!(file, ".asciz {name:?}")?;
    }
    for (i, name) in apps.iter().enumerate() {
        let elf = format!("{target}/{name}");
        println!("cargo:rerun-if-changed={elf}");
        let path = fs::canonicalize(&elf)?;
        // GNU/LLVM assembler accepts forward slashes on Windows too.
        let path = path.to_str().unwrap().trim_start_matches(r"\\?\").replace('\\', "/");
        writeln!(file, ".balign 8\napp_{i}_start:\n.incbin {path:?}\napp_{i}_end:")?;
    }
    Ok(())
}
