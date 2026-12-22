//! OmniMorph CLI: convert images locally, inspect files through the
//! security guard, and plan conversion paths from the 280-tool catalog.

use core_catalog::format_graph::solve_conversion_path;
use core_catalog::tools::all_tools;
use image_engine::{convert, Options, Target};
use security_guard::{validate_file, Limits};
use std::path::Path;
use std::process::ExitCode;

fn usage() {
    eprintln!(
        "OmniMorph 0.2.0 - local-first file converter\n\n\
         USAGE:\n  \
         omnimorph convert <input> <output> [--quality 1-100] [--max-dimension N]\n  \
         omnimorph inspect <input>\n  \
         omnimorph plan <from-ext> <to-ext>\n  \
         omnimorph catalog\n\n\
         Working today: PNG, JPG, WebP, GIF, BMP conversion with resize and\n\
         JPEG quality. The catalog lists 280 planned tools; plan shows the\n\
         conversion path the registry would take for any format pair."
    );
}

fn ext_of(path: &Path) -> String {
    path.extension()
        .map(|e| e.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default()
}

fn cmd_convert(args: &[String]) -> Result<(), String> {
    let input = args.first().ok_or("convert needs an input file")?;
    let output = args.get(1).ok_or("convert needs an output file")?;
    let mut options = Options::default();
    let mut i = 2;
    while i < args.len() {
        match args[i].as_str() {
            "--quality" => {
                i += 1;
                options.quality = args
                    .get(i)
                    .and_then(|v| v.parse().ok())
                    .ok_or("--quality needs a number 1-100")?;
            }
            "--max-dimension" => {
                i += 1;
                options.max_dimension = Some(
                    args.get(i)
                        .and_then(|v| v.parse().ok())
                        .ok_or("--max-dimension needs a number")?,
                );
            }
            other => return Err(format!("unknown option {other}")),
        }
        i += 1;
    }
    let bytes = std::fs::read(input).map_err(|e| format!("cannot read {input}: {e}"))?;
    validate_file(&bytes, &ext_of(Path::new(input)), &Limits::default())
        .map_err(|e| format!("security guard rejected {input}: {e}"))?;
    let target = Target::from_ext(&ext_of(Path::new(output))).map_err(|e| e.to_string())?;
    let (out, report) = convert(&bytes, target, &options).map_err(|e| e.to_string())?;
    std::fs::write(output, &out).map_err(|e| format!("cannot write {output}: {e}"))?;
    println!(
        "{input} -> {output}: {}x{}, {} -> {} bytes",
        report.width, report.height, report.input_bytes, report.output_bytes
    );
    Ok(())
}

fn cmd_inspect(args: &[String]) -> Result<(), String> {
    let input = args.first().ok_or("inspect needs a file")?;
    let bytes = std::fs::read(input).map_err(|e| format!("cannot read {input}: {e}"))?;
    let sniffed = validate_file(&bytes, &ext_of(Path::new(input)), &Limits::default())
        .map_err(|e| format!("security guard rejected {input}: {e}"))?;
    println!(
        "{input}: {} bytes, sniffed format: {}, guard verdict: clean",
        bytes.len(),
        sniffed.unwrap_or("unknown")
    );
    Ok(())
}

fn cmd_plan(args: &[String]) -> Result<(), String> {
    let from = args.first().ok_or("plan needs a source extension")?;
    let to = args.get(1).ok_or("plan needs a target extension")?;
    match solve_conversion_path(from, to, 4) {
        Ok(path) => {
            for hop in &path.hops {
                println!("{} -> {} via {}", hop.from_ext, hop.to_ext, hop.tool_slug);
            }
            Ok(())
        }
        Err(_) => Err(format!(
            "no conversion path from {from} to {to} in the catalog"
        )),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.first().map(|s| s.as_str()) {
        Some("convert") => cmd_convert(&args[1..]),
        Some("inspect") => cmd_inspect(&args[1..]),
        Some("plan") => cmd_plan(&args[1..]),
        Some("catalog") => {
            println!("{} tools in the OmniMorph catalog", all_tools().len());
            Ok(())
        }
        _ => {
            usage();
            return ExitCode::from(2);
        }
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::FAILURE
        }
    }
}
