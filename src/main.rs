//! CLI: demo | guide <file.json> | grafico [out.svg] | serve | --version [--lang en|pt|es] [--json]
use ara1847::grafico::chart_svg;
use ara1847::nucleo::{demo_report, parse_input, Report};
use ara1847::web::serve;
use std::process::ExitCode;

fn title(lang: &str) -> &'static str {
    match lang {
        "pt" => "ARA 1847 — Guia de Teleféricos e Funiculares (demo, 2026-12-18)",
        "es" => "ARA 1847 — Guía de Telecabinas y Funiculares (demo, 2026-12-18)",
        _ => "ARA 1847 — Cable Car and Funicular Guide (demo, 2026-12-18)",
    }
}
fn emit(r: &Report, args: &[String]) {
    if args.iter().any(|a| a == "--json") {
        println!("{}", r.to_json());
        return;
    }
    let lang = args.windows(2).find(|w| w[0] == "--lang").map(|w| w[1].as_str()).unwrap_or("en");
    r.print(title(lang));
}
fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(String::as_str).unwrap_or("demo");
    let rest = &args[args.len().min(1)..];
    let result: Result<(), String> = (|| {
        match cmd {
            "--version" | "version" => println!("ara1847 1.0.0"),
            "help" | "--help" | "-h" => println!("commands: demo [--json] | guide <file.json> [--json] | grafico [out.svg] | serve | --version  [--lang en|pt|es]"),
            "demo" => emit(&demo_report()?, rest),
            "guide" | "analyze" => {
                let file = rest.iter().find(|a| !a.starts_with("--"))
                    .ok_or("usage: ara1847 guide exemplo/rides.json")?;
                let raw = std::fs::read_to_string(file).map_err(|e| format!("could not read {file}: {e}"))?;
                emit(&parse_input(&raw)?, rest);
            }
            "grafico" => {
                let out = rest.iter().find(|a| !a.starts_with("--")).map(String::as_str).unwrap_or("assets/grafico.svg");
                std::fs::write(out, chart_svg()).map_err(|e| e.to_string())?;
                println!("wrote {out}");
            }
            "serve" => serve().map_err(|e| e.to_string())?,
            other => return Err(format!("unknown command: {other}")),
        }
        Ok(())
    })();
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}
