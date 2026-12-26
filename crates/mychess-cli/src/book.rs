//! `book`: a Polyglot opening book from the games of a database (D4019).

use anyhow::{Context, Result, bail};
use mychess_book::{BookBuilder, BuildOptions};
use mychess_db::si4::Si4Database;

use crate::args::BookArgs;
use crate::paths::strip_db_extension;
use crate::{Ctx, EXIT_FAILURE};

pub(crate) fn run(ctx: &mut Ctx<'_>, args: &BookArgs) -> Result<u8> {
    if args.book.exists() && !args.force {
        bail!(
            "{} already exists (use --force to overwrite it)",
            args.book.display()
        );
    }
    let stem = strip_db_extension(&args.base);
    let mut db = Si4Database::open(&stem)
        .with_context(|| format!("cannot open the database {}", stem.display()))?;
    let options = BuildOptions {
        max_ply: args.max_ply,
        min_game: args.min_games,
        ..BuildOptions::default()
    };
    let mut builder = BookBuilder::new(options);
    let mut unreadable = 0_u64;
    for number in 1..=db.len() {
        if ctx.cancel.is_cancelled() {
            writeln!(ctx.err, "interrupted: no book was written")?;
            return Ok(EXIT_FAILURE);
        }
        let Ok(game) = db.game(number) else {
            unreadable += 1;
            continue;
        };
        let moves: Vec<_> = game.mainline().filter_map(|n| game.mv(n).ok()).collect();
        // A game with an illegal move or a set-up start is counted by the
        // builder and left out.
        drop(builder.add_game_from(game.start_position(), moves, game.tags().result));
    }
    let (mut book, report) = builder.finish();
    book.save_as(&args.book)
        .with_context(|| format!("cannot write the book {}", args.book.display()))?;
    writeln!(
        ctx.out,
        "Book {}: {} entries from {} of {} games.",
        args.book.display(),
        report.entries_kept,
        report.games_used,
        report.games_seen
    )?;
    if unreadable > 0 {
        writeln!(ctx.err, "warning: {unreadable} games could not be read")?;
    }
    Ok(u8::from(unreadable > 0))
}
