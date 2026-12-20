use core_catalog::codegen::write_typescript_catalog_to;
use core_catalog::tools::all_tools;
use std::env;
use std::path::PathBuf;

fn main() {
    let out_path = env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("packages/shared/src/catalog.generated.ts"));

    write_typescript_catalog_to(&out_path).expect("Failed to write TypeScript catalog");
    println!(
        "Generated {} with {} tools.",
        out_path.display(),
        all_tools().len()
    );
}
