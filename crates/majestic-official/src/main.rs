//! The official game executable (docs/layers.md, "How a Majestic crate plugs in").
#![forbid(unsafe_code)]

/// The game identity marker for launcher imports, retained by `main`.
static GAME_IDENTITY: [u8; majestic_game::GAME_IDENTITY.len()] = majestic_game::GAME_IDENTITY;

fn main() {
    majestic_game::run_main(|| {
        std::hint::black_box(&GAME_IDENTITY);
        majestic_official::register();
        majestic_game::main();
    });
}
