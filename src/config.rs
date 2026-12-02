use dotenvy_macro::dotenv;

pub const EMAIL: &str = dotenv!("EMAIL");
// this comes from the session cookie on `adventofcode.com`
pub const SESSION: &str = dotenv!("SESSION");
pub const YEAR: usize = 2026;
pub const REPO_URL: &str = "https://github.com/ElliottF05/advent-of-code-2026";
