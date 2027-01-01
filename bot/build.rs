// Checks bot.json, so that a mistake in it stops the build with a clear message.
fn main() {
    gila_bot::check_at_build();
}
