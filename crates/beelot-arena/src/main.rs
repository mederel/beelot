//! Runs the bot arena from the command line, in both variants by default, and writes the report to
//! a file.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use beelot_arena::{BotArena, Dealing};
use beelot_game::bot::arena::arena_bot;
use beelot_game::{ClassicRules, Variant};
use clap::{Parser, ValueEnum};

/// Plays two arena bots against each other on seeded duplicate deals.
#[derive(Parser)]
#[command(version, about)]
struct Options {
    /// The first bot, whose results the report shows.
    #[arg(long, default_value = "current")]
    first: String,
    /// The second bot.
    #[arg(long, default_value = "random")]
    second: String,
    /// The number of duplicate deal pairs, at least two.
    #[arg(long, default_value_t = 10_000, value_parser = clap::value_parser!(u32).range(2..))]
    deals: u32,
    /// The seed the deals are dealt from.
    #[arg(long, default_value_t = 1, allow_negative_numbers = true)]
    seed: i64,
    /// The variant, or both one after the other.
    #[arg(long, value_enum, default_value_t = VariantChoice::Both)]
    variant: VariantChoice,
    /// Whether players declare announcements.
    #[arg(long, value_enum, default_value_t = Switch::On)]
    announcements: Switch,
    /// Whether Contrée deals play all trumps and no trumps, as public tables do.
    #[arg(long, value_enum, default_value_t = Switch::On)]
    all_trumps: Switch,
    /// How each deal pair gets its cards: its own shuffled deck, so that the deals are
    /// independent, or the previous pair's cards, gathered and cut as at a real table.
    #[arg(long, value_enum, default_value_t = DealingChoice::Shuffled)]
    dealing: DealingChoice,
    /// How many play Differenzler.
    #[arg(long, default_value_t = 4, value_parser = clap::value_parser!(u8).range(3..=4))]
    players: u8,
    /// Where to write the report.
    #[arg(long, default_value = "target/bot-arena/report.txt")]
    report: PathBuf,
}

#[derive(Clone, Copy, ValueEnum)]
enum VariantChoice {
    Classic,
    /// Classic Belote with the Moroccan rule options (US-225); not part of `both`.
    Moroccan,
    Contree,
    /// Bela (US-218); not part of `both`, which stays the two Belote variants.
    Bela,
    /// Klaverjas, Amsterdam rules (US-213); not part of `both` either.
    Klaverjas,
    /// Bazar Blot (US-216); not part of `both` either.
    BazarBlot,
    /// Pilotta (US-217); not part of `both` either.
    Pilotta,
    /// Schieber Jass (US-220); not part of `both` either.
    Schieber,
    /// Coiffeur Jass (US-221), each deal from an empty slate; not part of `both` either.
    Coiffeur,
    /// Differenzler Jass (US-222), for `--players` players; not part of `both` either.
    Differenzler,
    Both,
}

const CLASSIC: (Variant, ClassicRules) = (Variant::Classic, ClassicRules::classic());
const MOROCCAN: (Variant, ClassicRules) = (Variant::Classic, ClassicRules::moroccan());
const CONTREE: (Variant, ClassicRules) = (Variant::Contree, ClassicRules::classic());
const BELA: (Variant, ClassicRules) = (Variant::Bela, ClassicRules::classic());
const KLAVERJAS: (Variant, ClassicRules) = (Variant::Klaverjas, ClassicRules::classic());
const BAZAR_BLOT: (Variant, ClassicRules) = (Variant::BazarBlot, ClassicRules::classic());
const PILOTTA: (Variant, ClassicRules) = (Variant::Pilotta, ClassicRules::classic());
const SCHIEBER: (Variant, ClassicRules) = (Variant::Schieber, ClassicRules::classic());
const COIFFEUR: (Variant, ClassicRules) = (Variant::Coiffeur, ClassicRules::classic());
const DIFFERENZLER: (Variant, ClassicRules) = (Variant::Differenzler, ClassicRules::classic());

impl VariantChoice {
    /// The runs: each with its variant and its Classic rule options (US-225).
    fn runs(self) -> &'static [(Variant, ClassicRules)] {
        match self {
            VariantChoice::Classic => std::slice::from_ref(&CLASSIC),
            VariantChoice::Moroccan => std::slice::from_ref(&MOROCCAN),
            VariantChoice::Contree => std::slice::from_ref(&CONTREE),
            VariantChoice::Bela => std::slice::from_ref(&BELA),
            VariantChoice::Klaverjas => std::slice::from_ref(&KLAVERJAS),
            VariantChoice::BazarBlot => std::slice::from_ref(&BAZAR_BLOT),
            VariantChoice::Pilotta => std::slice::from_ref(&PILOTTA),
            VariantChoice::Schieber => std::slice::from_ref(&SCHIEBER),
            VariantChoice::Coiffeur => std::slice::from_ref(&COIFFEUR),
            VariantChoice::Differenzler => std::slice::from_ref(&DIFFERENZLER),
            VariantChoice::Both => &[CLASSIC, CONTREE],
        }
    }
}

#[derive(Clone, Copy, ValueEnum)]
enum DealingChoice {
    Shuffled,
    Table,
}

#[derive(Clone, Copy, ValueEnum)]
enum Switch {
    On,
    Off,
}

fn main() -> ExitCode {
    match run(Options::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::FAILURE
        }
    }
}

fn run(options: Options) -> Result<(), String> {
    let first = arena_bot(&options.first).map_err(|error| error.to_string())?;
    let second = arena_bot(&options.second).map_err(|error| error.to_string())?;
    let dealing = match options.dealing {
        DealingChoice::Shuffled => Dealing::Shuffled,
        DealingChoice::Table => Dealing::Table,
    };
    let arena = BotArena::with_dealing(first, second, dealing);
    let announcements = matches!(options.announcements, Switch::On);
    let all_trumps = matches!(options.all_trumps, Switch::On);
    let mut report = String::new();
    for &(variant, classic_rules) in options.variant.runs() {
        if variant == Variant::Differenzler {
            // Everyone for themselves: no teams to swap and no match to 1,000.
            let section = beelot_arena::differenzler::report(
                &*arena_bot(&options.first).map_err(|error| error.to_string())?,
                &*arena_bot(&options.second).map_err(|error| error.to_string())?,
                usize::from(options.players),
                options.deals as usize,
                options.seed,
            );
            println!("{section}");
            report.push_str(&section);
            continue;
        }
        let section = arena
            .run(
                variant,
                options.deals as usize,
                options.seed,
                announcements,
                all_trumps,
                classic_rules,
            )
            .format();
        let section = if dealing == Dealing::Table {
            format!("Dealing: from the gathered tricks, cut, no shuffle\n{section}")
        } else {
            section
        };
        println!("{section}");
        report.push_str(&section);
        report.push('\n');
    }
    write_report(&options.report, &report)
}

fn write_report(path: &Path, report: &str) -> Result<(), String> {
    let failed = |error: std::io::Error| format!("cannot write {}: {error}", path.display());
    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        fs::create_dir_all(parent).map_err(failed)?;
    }
    fs::write(path, report).map_err(failed)?;
    let absolute = std::path::absolute(path).map_err(failed)?;
    println!("Report written to {}", absolute.display());
    Ok(())
}
