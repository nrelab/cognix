pub mod model;
pub mod schema;

// NOTE: Migration history was rewritten during the Warp -> Cognix rebrand:
// identifiers like `warp_ai_width` were renamed to `cognix_ai_width` inside
// historical migrations rather than preserved and renamed by a new migration.
// This intentionally breaks compatibility with older schemas:
//   - Stable Warp installations are unsupported (separate bundle ID,
//     `~/.warp*` directories, and `warp.sqlite` mean Cognix never opens them).
//   - Intermediate Cognix development databases created before the rebrand
//     may also be incompatible and should be backed up before upgrading.
//   - Cognix does not provide Warp database import.
// Users with an incompatible database will see a migration error rather than
// silent data loss; the database file itself is left untouched.
#[cfg(feature = "local_fs")]
pub const MIGRATIONS: diesel_migrations::EmbeddedMigrations =
    diesel_migrations::embed_migrations!("migrations");
