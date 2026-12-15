pub mod conversion;
pub mod files;
pub mod projects;
pub mod search;
pub mod storage;
type Result<T> = std::result::Result<T, String>;
fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}
