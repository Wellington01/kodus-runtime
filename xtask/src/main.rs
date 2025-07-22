//! xtask – automação de build, teste e release do workspace.
//
// Execute:  cargo xtask ci
//           cargo xtask release --fiber
//           cargo xtask bench

use clap::{Parser, Subcommand};
use xshell::{cmd, Shell};

/// ponto de entrada
fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    let sh  = Shell::new()?;

    match cli.command {
        Command::Ci { all_features }      => ci(&sh, all_features)?,
        Command::Release { fiber }        => release(&sh, fiber)?,
        Command::Bench                    => bench(&sh)?,
    }
    Ok(())
}

// -------- CLI --------
#[derive(Parser)]
#[command(name = "xtask", about = "Dev automation for kodus-runtime")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// roda fmt, clippy, tests e build do addon .node
    Ci {
        /// inclui todas as features (fiber, otel)
        #[arg(long)]
        all_features: bool,
    },
    /// build --release (com ou sem feature fiber)
    Release {
        /// ativa executor 'may' (stack-ful fibers)
        #[arg(long)]
        fiber: bool,
    },
    /// executa benchmarks Criterion
    Bench,
}

// -------- Implementações --------
fn ci(sh: &Shell, all_features: bool) -> anyhow::Result<()> {
    println!("▶ fmt & clippy & tests");
    cmd!(sh, "cargo fmt --all -- --check").run()?;
    cmd!(sh, "cargo clippy --workspace {features(all_features)} -D warnings").run()?;
    cmd!(sh, "cargo test --workspace {features(all_features)}").run()?;

    println!("▶ napi build (addon)");
    cmd!(sh, "cargo napi build --release --manifest-path crates/ts-addon/Cargo.toml").run()?;
    Ok(())
}

fn release(sh: &Shell, fiber: bool) -> anyhow::Result<()> {
    let features = if fiber { "--no-default-features --features fiber,otel" } else { "" };

    println!("▶ cargo build --release {features}");
    cmd!(sh, "cargo build --release {features}").run()?;

    println!("▶ gerar pacote npm pré-compilado (.node)");
    cmd!(sh, "cargo napi build --release --manifest-path crates/ts-addon/Cargo.toml {features}").run()?;

    // exemplo opcional: publicação
    // if std::env::var_os("CI").is_some() {
    //     cmd!(sh, "npm publish --access public").run()?;
    // }
    Ok(())
}

fn bench(sh: &Shell) -> anyhow::Result<()> {
    println!("▶ criterion benches");
    cmd!(sh, "cargo bench --workspace --all-features").run()?;
    Ok(())
}

// helper – resolve string de features para xshell
fn features(all: bool) -> &'static str {
    if all { "--all-features" } else { "" }
}