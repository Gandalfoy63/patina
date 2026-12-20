//! Prints a summary of the local Steam library: `cargo run -p patina-importers --example scan_steam`.

use patina_importers::LibrarySource;
use patina_importers::steam::SteamSource;

fn main() {
    let Some(steam) = SteamSource::detect() else {
        println!("Steam is not installed");
        return;
    };
    let games = match steam.scan() {
        Ok(games) => games,
        Err(error) => {
            println!("scan failed: {error}");
            return;
        }
    };
    let installed = games.iter().filter(|game| game.is_installed).count();
    let with_cover = games
        .iter()
        .filter(|game| game.artwork.cover.is_some())
        .count();
    let with_playtime = games
        .iter()
        .filter(|game| game.playtime_minutes > 0)
        .count();
    println!(
        "{} games, {installed} installed, {with_cover} with a cover, {with_playtime} with playtime",
        games.len()
    );
    for game in games.iter().take(5) {
        println!("  {} ({} min)", game.title, game.playtime_minutes);
    }
}
