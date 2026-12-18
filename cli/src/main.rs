use anyhow::{Context, Result, bail};
use pcb_engine::*;
use std::{env, fs, path::Path};
fn main() -> Result<()> {
    let args: Vec<_> = env::args().skip(1).collect();
    let input = || {
        fs::read_to_string(args.get(1).context("Girdi dosyası gerekli")?).context("Dosya okunamadı")
    };
    let command = args.first().map(String::as_str).unwrap_or("help");
    match command {
        "demo" | "design" => {
            let demo = command == "demo";
            let circuit: Circuit =
                serde_json::from_str(if demo { DEMO.to_string() } else { input()? }.as_str())?;
            let index = if demo { 1 } else { 2 };
            let config = args
                .get(index + 1)
                .map(String::as_str)
                .unwrap_or("rules.toml");
            let r = if args.get(index + 1).is_some() || Path::new(config).exists() {
                toml::from_str(&fs::read_to_string(config)?)?
            } else {
                Rules::default()
            };
            let b = design(&circuit, &r)?;
            let path = Path::new(args.get(index).map(String::as_str).unwrap_or(if demo {
                "output/pil-buton-led"
            } else {
                "output/design"
            }));
            println!(
                "{}",
                serde_json::to_string_pretty(&render::export(&b, path)?)?
            );
        }
        "inspect" | "roundtrip" => {
            let value = easyeda::read(&input()?)?;
            if command == "roundtrip" {
                let out = args.get(2).context("Çıktı yolu gerekli")?;
                let data = easyeda::write(&value)?;
                anyhow::ensure!(easyeda::read(&data)? == value, "Veri değişti");
                anyhow::ensure!(!Path::new(out).exists(), "Çıktı zaten var");
                fs::write(out, data)?;
            }
            println!("{}", easyeda::stats(&value));
        }
        "help" | "--help" => println!(
            "pcb-ai demo [output] [rules.toml]\npcb-ai design input.json [output] [rules.toml]\npcb-ai inspect easyeda.json\npcb-ai roundtrip input.json output.json"
        ),
        _ => bail!("Bilinmeyen komut. pcb-ai --help"),
    }
    Ok(())
}
