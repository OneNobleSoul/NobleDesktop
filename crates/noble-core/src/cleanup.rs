use std::path::PathBuf;

/// Folders the cleaner may look at. Filled by `noble_win::folders::cleanup_roots`.
#[derive(Debug, Clone, Default)]
pub struct CleanupRoots {
    pub user_temp: Option<PathBuf>,
    pub windows_temp: Option<PathBuf>,
    /// `%LOCALAPPDATA%`
    pub local_app_data: Option<PathBuf>,
    /// `%APPDATA%`
    pub roaming_app_data: Option<PathBuf>,
    /// Never touched as a whole, used by the safety check.
    pub home: Option<PathBuf>,
    pub windows_dir: Option<PathBuf>,
}
