pub mod winget;

use std::collections::HashSet;

use anyhow::Result;

pub trait Provider {
    fn new() -> Result<Self>
    where
        Self: Sized;

    fn is_available() -> bool
    where
        Self: Sized;

    fn install_tool() -> Result<()>
    where
        Self: Sized;

    /// IDs of the packages that are installed now.
    fn installed(&self) -> Result<HashSet<String>>;

    /// Install one package by its ID.
    fn install(&self, id: &str) -> Result<()>;

    #[allow(dead_code, reason = "apply does not update packages yet")]
    fn update(&self, id: &str) -> Result<bool>;

    #[allow(dead_code, reason = "apply does not remove packages yet")]
    fn remove(&self, id: &str) -> Result<()>;
}
