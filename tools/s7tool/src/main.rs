//! s7tool: Galaxy S7 (herolte) port helper.
//!
//! The first subcommand, `build-loader`, reproduces `shim/herolte/build.sh`
//! with a Windows-native Arm GNU Toolchain (no POSIX shell or awk needed).

use std::env;
use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Output};

const CFLAGS: &[&str] = &[
    "-c",
    "-O2",
    "-ffreestanding",
    "-fno-builtin",
    "-fno-stack-protector",
    "-fno-pic",
    "-fno-pie",
    "-nostdlib",
    "-fno-asynchronous-unwind-tables",
    "-fno-jump-tables",
    "-mgeneral-regs-only",
    "-mstrict-align",
    "-mcpu=cortex-a53",
    "-Wall",
    "-Wextra",
    "-Werror",
];

const IMAGES: &[(&str, &[&str])] = &[
    ("probe", &["probe.S", "probe.c", "fbtext.c", "../fdt.c"]),
    (
        "xnu_boot",
        &["xnu_boot.S", "xnu_boot.c", "fbtext.c", "../fdt.c"],
    ),
];

fn print_usage() {
    println!("s7tool - Galaxy S7 (herolte) port helper");
    println!();
    println!("Usage:");
    println!("  s7tool build-loader [--cross PREFIX] [--shim-dir DIR]");
    println!();
    println!("build-loader compiles shim/herolte and writes out/probe.Image and");
    println!("out/xnu_boot.Image. It does not package or flash anything.");
    println!();
    println!("  --cross PREFIX    tool prefix, e.g. C:\\path\\bin\\aarch64-none-elf-");
    println!("                    (default: $CROSS, else aarch64-none-elf-)");
    println!("  --shim-dir DIR    shim source directory (default: shim/herolte,");
    println!("                    or the current directory if it has image.ld)");
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("build-loader") => match build_loader(&args[1..]) {
            Ok(()) => ExitCode::SUCCESS,
            Err(err) => {
                eprintln!("s7tool build-loader: {err}");
                ExitCode::FAILURE
            }
        },
        Some("--help") | Some("-h") | Some("help") | None => {
            print_usage();
            ExitCode::SUCCESS
        }
        Some(cmd) => {
            eprintln!("s7tool: unknown command '{cmd}'");
            print_usage();
            ExitCode::from(2)
        }
    }
}

fn parse_args(args: &[String]) -> Result<(String, PathBuf), String> {
    let mut cross = env::var("CROSS")
        .ok()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "aarch64-none-elf-".to_string());
    let mut shim_dir: Option<PathBuf> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--cross" => {
                i += 1;
                cross = args
                    .get(i)
                    .ok_or_else(|| "--cross needs a value".to_string())?
                    .clone();
            }
            "--shim-dir" => {
                i += 1;
                shim_dir = Some(PathBuf::from(
                    args.get(i)
                        .ok_or_else(|| "--shim-dir needs a value".to_string())?,
                ));
            }
            "--help" | "-h" => {
                return Err("help requested".to_string());
            }
            other => return Err(format!("unknown option '{other}' (try --help)")),
        }
        i += 1;
    }
    if cross.is_empty() {
        return Err("--cross must not be empty".to_string());
    }
    let dir = shim_dir.unwrap_or_else(|| {
        let default = PathBuf::from("shim/herolte");
        if default.is_dir() {
            default
        } else {
            PathBuf::from(".")
        }
    });
    if !dir.join("image.ld").is_file() {
        return Err(format!(
            "{} is not the shim directory (image.ld not found); run from the repo root or pass --shim-dir",
            dir.display()
        ));
    }
    Ok((cross, dir))
}

fn object_rel(image_name: &str, src: &str) -> String {
    let file = Path::new(src)
        .file_name()
        .and_then(OsStr::to_str)
        .unwrap_or(src);
    format!("out/{}_{}.o", image_name, file.replace('.', "_"))
}

fn parse_image_end(nm_stdout: &str) -> Result<u64, String> {
    for line in nm_stdout.lines() {
        let cols: Vec<&str> = line.split_whitespace().collect();
        if cols.len() >= 3 && cols[2] == "_image_end" {
            return u64::from_str_radix(cols[0], 16)
                .map_err(|_| format!("invalid _image_end address '{}'", cols[0]));
        }
    }
    Err("symbol _image_end not found in nm output".to_string())
}

fn check_image(bytes: &[u8], image_end: u64) -> Result<(), String> {
    if bytes.len() < 60 {
        return Err(format!(
            "image is too small for an arm64 Image header ({} bytes)",
            bytes.len()
        ));
    }
    if &bytes[56..60] != b"ARMd" {
        return Err("missing arm64 Image magic".to_string());
    }
    let padded = ((bytes.len() as u64 + 4095) / 4096) * 4096;
    if padded != image_end {
        return Err(format!(
            "_image_end mismatch: 4 KiB-padded image is 0x{padded:x}, _image_end is 0x{image_end:x}"
        ));
    }
    Ok(())
}

fn run_tool(program: &str, args: &[String], dir: &Path) -> Result<Output, String> {
    let output = Command::new(program)
        .args(args)
        .current_dir(dir)
        .output()
        .map_err(|e| format!("failed to run '{program}': {e} (check --cross or PATH)"))?;
    if !output.status.success() {
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!(
            "'{program}' failed with {}\n{}{}",
            output.status, stdout, stderr
        ));
    }
    Ok(output)
}

fn build_image(cross: &str, shim_dir: &Path, name: &str, sources: &[&str]) -> Result<(), String> {
    let mut objs: Vec<String> = Vec::new();
    for src in sources {
        let obj = object_rel(name, src);
        let gcc = format!("{cross}gcc");
        let mut args: Vec<String> = CFLAGS.iter().map(|s| s.to_string()).collect();
        args.push((*src).to_string());
        args.push("-o".to_string());
        args.push(obj.clone());
        run_tool(&gcc, &args, shim_dir).map_err(|e| format!("compile {src}: {e}"))?;
        objs.push(obj);
    }

    let ld = format!("{cross}ld");
    let mut ld_args = vec![
        "-static".to_string(),
        "-T".to_string(),
        "image.ld".to_string(),
        "--build-id=none".to_string(),
        "--no-warn-rwx-segments".to_string(),
    ];
    ld_args.extend(objs.iter().cloned());
    ld_args.push("-o".to_string());
    ld_args.push(format!("out/{name}.elf"));
    run_tool(&ld, &ld_args, shim_dir).map_err(|e| format!("link {name}: {e}"))?;

    let readelf = format!("{cross}readelf");
    let mut rel_args = vec!["-r".to_string()];
    rel_args.extend(objs.iter().cloned());
    let relocs = run_tool(&readelf, &rel_args, shim_dir)
        .map_err(|e| format!("read elf relocations for {name}: {e}"))?;
    if String::from_utf8_lossy(&relocs.stdout).contains("ABS64") {
        return Err(format!("{name}: absolute relocation found"));
    }

    let objcopy = format!("{cross}objcopy");
    let objcopy_args = vec![
        "-O".to_string(),
        "binary".to_string(),
        format!("out/{name}.elf"),
        format!("out/{name}.Image"),
    ];
    run_tool(&objcopy, &objcopy_args, shim_dir).map_err(|e| format!("objcopy {name}: {e}"))?;

    let nm = format!("{cross}nm");
    let nm_out = run_tool(&nm, &[format!("out/{name}.elf")], shim_dir)
        .map_err(|e| format!("read symbols for {name}: {e}"))?;
    let image_end = parse_image_end(&String::from_utf8_lossy(&nm_out.stdout))
        .map_err(|e| format!("{name}: {e}"))?;

    let image_path = shim_dir.join("out").join(format!("{name}.Image"));
    let bytes = fs::read(&image_path).map_err(|e| format!("read {}: {e}", image_path.display()))?;
    check_image(&bytes, image_end).map_err(|e| format!("{name}: {e}"))?;
    println!(
        "out/{name}.Image: {} bytes; arm64 Image header OK",
        bytes.len()
    );
    Ok(())
}

fn build_loader(args: &[String]) -> Result<(), String> {
    if args.iter().any(|a| a == "--help" || a == "-h") {
        print_usage();
        return Ok(());
    }
    let (cross, shim_dir) = parse_args(args)?;
    fs::create_dir_all(shim_dir.join("out"))
        .map_err(|e| format!("create {}: {e}", shim_dir.join("out").display()))?;
    for (name, sources) in IMAGES {
        build_image(&cross, &shim_dir, name, sources)?;
    }
    println!("built with prefix {cross}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn object_names_match_build_sh() {
        assert_eq!(object_rel("probe", "probe.S"), "out/probe_probe_S.o");
        assert_eq!(object_rel("probe", "probe.c"), "out/probe_probe_c.o");
        assert_eq!(
            object_rel("xnu_boot", "fbtext.c"),
            "out/xnu_boot_fbtext_c.o"
        );
        assert_eq!(object_rel("probe", "../fdt.c"), "out/probe_fdt_c.o");
    }

    #[test]
    fn parses_image_end_symbol() {
        let nm = "0000000000000000 T _start\n0000000000004000 A _image_end\n";
        assert_eq!(parse_image_end(nm).unwrap(), 0x4000);
        assert!(parse_image_end("0000000000000000 T _start\n").is_err());
        assert!(parse_image_end("zzzz A _image_end\n").is_err());
    }

    #[test]
    fn accepts_valid_image_and_padding() {
        let mut bytes = vec![0u8; 4000];
        bytes[56..60].copy_from_slice(b"ARMd");
        assert!(check_image(&bytes, 4096).is_ok());

        let mut exact = vec![0u8; 4096];
        exact[56..60].copy_from_slice(b"ARMd");
        assert!(check_image(&exact, 4096).is_ok());
    }

    #[test]
    fn rejects_bad_magic_or_end() {
        let mut bytes = vec![0u8; 4096];
        assert!(check_image(&bytes, 4096).unwrap_err().contains("magic"));
        bytes[56..60].copy_from_slice(b"ARMd");
        assert!(check_image(&bytes, 8192).unwrap_err().contains("mismatch"));
        assert!(check_image(&bytes[..59], 4096).is_err());
    }
}
