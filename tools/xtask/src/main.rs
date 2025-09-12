//! xtask – automação para o workspace kodus-runtime.
use clap::{Parser, Subcommand};
use xshell::{Shell, cmd};

/// Ponto de entrada
fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    let sh = Shell::new()?;

    match cli.command {
        Command::Ci { all_features } => ci(&sh, all_features)?,
        Command::Release { fiber } => release(&sh, fiber)?,
        Command::Bench => bench(&sh)?,
    }
    Ok(())
}

#[derive(Parser)]
#[command(name = "xtask", about = "Dev automation for kodus-runtime")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// fmt → clippy → test → napi build
    Ci {
        /// incluir --all-features
        #[arg(long)]
        all_features: bool,
    },
    /// build release (+ opcional feature fiber)
    Release {
        #[arg(long)]
        fiber: bool,
    },
    Bench,
}

/* ------------------------------------------------------------------------- */

fn ci(sh: &Shell, all_features: bool) -> anyhow::Result<()> {
    // 1. fmt ----------------------------------------------------------------
    cmd!(sh, "cargo fmt --all -- --check").run()?;

    if all_features {
        cmd!(sh, "cargo clippy --workspace --all-features -- -D warnings").run()?;
        cmd!(sh, "cargo test   --workspace --all-features").run()?;
    } else {
        cmd!(sh, "cargo clippy --workspace -- -D warnings").run()?;
        cmd!(sh, "cargo test   --workspace").run()?;
    }

    // 3. napi build ---------------------------------------------------------
    cmd!(sh, "napi build --release --cwd crates/ts-addon").run()?;
    Ok(())
}

fn release(sh: &Shell, fiber: bool) -> anyhow::Result<()> {
    let extra = if fiber {
        // Por ora, desabilitar fiber até implementação completa
        "--features otel"
    } else {
        "--features otel"
    };
    cmd!(sh, "cargo build --release {extra}").run()?;
    cmd!(
        sh,
        "cargo napi build --release --manifest-path crates/ts-addon/Cargo.toml {extra}"
    )
    .run()?;
    Ok(())
}

fn bench(sh: &Shell) -> anyhow::Result<()> {
    cmd!(sh, "cargo bench --workspace --all-features").run()?;
    Ok(())
}
