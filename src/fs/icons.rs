// Windows Segoe MDL2 Assets / Segoe Fluent Icons font codepoints
// These are the same icons used by Windows Explorer

use std::path::Path;

/// Segoe MDL2 Assets icon codepoints
/// Reference: https://docs.microsoft.com/en-us/windows/apps/design/style/segoe-ui-symbol-font
#[allow(dead_code)]
pub struct Icons;

impl Icons {
    // Drives & Storage
    pub const HARD_DRIVE: &'static str = "\u{EDA2}";      // Hard drive
    pub const USB_DRIVE: &'static str = "\u{E88E}";       // USB
    pub const CD_DRIVE: &'static str = "\u{E958}";        // CD/DVD
    pub const NETWORK_DRIVE: &'static str = "\u{E8CE}";   // Network
    
    // Folders
    pub const FOLDER: &'static str = "\u{E8B7}";          // Folder
    pub const FOLDER_OPEN: &'static str = "\u{E838}";     // Open folder
    
    // Places
    pub const HOME: &'static str = "\u{E80F}";            // Home
    pub const DESKTOP: &'static str = "\u{E7F4}";         // Desktop/PC
    pub const DOCUMENTS: &'static str = "\u{E8A5}";       // Documents
    pub const DOWNLOAD: &'static str = "\u{E896}";        // Download
    pub const PICTURES: &'static str = "\u{EB9F}";        // Pictures
    pub const MUSIC: &'static str = "\u{EC4F}";           // Music
    pub const VIDEO: &'static str = "\u{E8B2}";           // Video
    pub const RECENT: &'static str = "\u{E823}";          // Recent/History
    
    // Files
    pub const FILE: &'static str = "\u{E7C3}";            // Generic file
    pub const FILE_TEXT: &'static str = "\u{E8A5}";       // Text file
    pub const FILE_CODE: &'static str = "\u{E943}";       // Code file
    pub const FILE_IMAGE: &'static str = "\u{EB9F}";      // Image file
    pub const FILE_AUDIO: &'static str = "\u{EC4F}";      // Audio file
    pub const FILE_VIDEO: &'static str = "\u{E8B2}";      // Video file
    pub const FILE_ARCHIVE: &'static str = "\u{F012}";    // Archive/Zip
    pub const FILE_PDF: &'static str = "\u{EA90}";        // PDF
    pub const FILE_WORD: &'static str = "\u{E8A5}";       // Word doc
    pub const FILE_EXCEL: &'static str = "\u{E9F9}";      // Excel
    pub const FILE_POWERPOINT: &'static str = "\u{E8A5}"; // PowerPoint
    pub const FILE_WEB: &'static str = "\u{E774}";        // Web/HTML
    pub const FILE_CONFIG: &'static str = "\u{E90F}";     // Config/Settings
    pub const FILE_EXE: &'static str = "\u{E756}";        // Executable
}

/// Get icon for a file based on its path and type
pub fn get_icon_for_path(path: &Path, is_dir: bool) -> &'static str {
    if is_dir {
        Icons::FOLDER
    } else {
        match path.extension().and_then(|e| e.to_str()).map(|s| s.to_lowercase()).as_deref() {
            // Executables
            Some("exe") | Some("msi") | Some("bat") | Some("cmd") => Icons::FILE_EXE,
            
            // Text files
            Some("txt") | Some("md") | Some("log") | Some("rtf") => Icons::FILE_TEXT,
            
            // Code files
            Some("rs") | Some("py") | Some("js") | Some("ts") | Some("c") | Some("cpp") | 
            Some("h") | Some("hpp") | Some("cs") | Some("java") | Some("go") | Some("rb") |
            Some("php") | Some("swift") | Some("kt") => Icons::FILE_CODE,
            
            // Images
            Some("jpg") | Some("jpeg") | Some("png") | Some("gif") | Some("bmp") | 
            Some("webp") | Some("ico") | Some("svg") | Some("tiff") => Icons::FILE_IMAGE,
            
            // Audio
            Some("mp3") | Some("wav") | Some("flac") | Some("ogg") | Some("m4a") | 
            Some("wma") | Some("aac") => Icons::FILE_AUDIO,
            
            // Video
            Some("mp4") | Some("avi") | Some("mkv") | Some("mov") | Some("webm") | 
            Some("wmv") | Some("flv") => Icons::FILE_VIDEO,
            
            // Archives
            Some("zip") | Some("rar") | Some("7z") | Some("tar") | Some("gz") | 
            Some("bz2") | Some("xz") => Icons::FILE_ARCHIVE,
            
            // Documents
            Some("pdf") => Icons::FILE_PDF,
            Some("doc") | Some("docx") | Some("odt") => Icons::FILE_WORD,
            Some("xls") | Some("xlsx") | Some("ods") | Some("csv") => Icons::FILE_EXCEL,
            Some("ppt") | Some("pptx") | Some("odp") => Icons::FILE_POWERPOINT,
            
            // Web
            Some("html") | Some("htm") | Some("css") | Some("scss") => Icons::FILE_WEB,
            
            // Config
            Some("json") | Some("xml") | Some("yaml") | Some("yml") | Some("toml") | 
            Some("ini") | Some("cfg") | Some("conf") => Icons::FILE_CONFIG,
            
            _ => Icons::FILE
        }
    }
}

/// Get icon for special locations
pub fn get_place_icon(place: &str) -> &'static str {
    match place {
        "Desktop" => Icons::DESKTOP,
        "Documents" => Icons::DOCUMENTS,
        "Downloads" => Icons::DOWNLOAD,
        "Pictures" => Icons::PICTURES,
        "Music" => Icons::MUSIC,
        "Videos" => Icons::VIDEO,
        "Home" => Icons::HOME,
        _ => Icons::FOLDER,
    }
}

/// Get icon for drives
pub fn get_drive_icon(drive_type: DriveType) -> &'static str {
    match drive_type {
        DriveType::Fixed => Icons::HARD_DRIVE,
        DriveType::Removable => Icons::USB_DRIVE,
        DriveType::CDRom => Icons::CD_DRIVE,
        DriveType::Network => Icons::NETWORK_DRIVE,
        DriveType::Unknown => Icons::HARD_DRIVE,
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum DriveType {
    Unknown,
    Fixed,
    Removable,
    CDRom,
    Network,
}
