pub mod icons;

pub use icons::{Icons, DriveType, get_icon_for_path, get_place_icon, get_drive_icon};

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

#[derive(Clone)]
pub struct FileEntry {
    pub name: String,
    pub path: PathBuf,
    pub is_dir: bool,
    pub size: u64,
    pub modified: Option<SystemTime>,
    pub extension: String,
    pub is_hidden: bool,
}

impl FileEntry {
    pub fn formatted_size(&self) -> String {
        if self.is_dir {
            String::from("")
        } else {
            format_size(self.size)
        }
    }

    pub fn formatted_modified(&self) -> String {
        match self.modified {
            Some(time) => {
                let datetime: chrono::DateTime<chrono::Local> = time.into();
                datetime.format("%Y-%m-%d %H:%M").to_string()
            }
            None => String::from(""),
        }
    }

    pub fn file_type(&self) -> &str {
        if self.is_dir {
            "Folder"
        } else if self.extension.is_empty() {
            "File"
        } else {
            &self.extension
        }
    }
}

fn format_size(bytes: u64) -> String {
    const KB: u64 = 1024;
    const MB: u64 = KB * 1024;
    const GB: u64 = MB * 1024;

    if bytes >= GB {
        format!("{:.2} GB", bytes as f64 / GB as f64)
    } else if bytes >= MB {
        format!("{:.2} MB", bytes as f64 / MB as f64)
    } else if bytes >= KB {
        format!("{:.2} KB", bytes as f64 / KB as f64)
    } else {
        format!("{} B", bytes)
    }
}

pub fn list_directory(path: &Path) -> io::Result<Vec<FileEntry>> {
    let mut entries = Vec::new();

    for entry in fs::read_dir(path)? {
        let entry = entry?;
        let metadata = entry.metadata()?;
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();

        let extension = if metadata.is_file() {
            path.extension()
                .map(|e| e.to_string_lossy().to_uppercase())
                .unwrap_or_default()
        } else {
            String::new()
        };

        let is_hidden = is_hidden_file(&path, &name);

        entries.push(FileEntry {
            name,
            path,
            is_dir: metadata.is_dir(),
            size: metadata.len(),
            modified: metadata.modified().ok(),
            extension,
            is_hidden,
        });
    }

    Ok(entries)
}

/// Check if a file is hidden (Windows hidden attribute or starts with dot)
#[cfg(windows)]
fn is_hidden_file(path: &Path, _name: &str) -> bool {
    use std::os::windows::fs::MetadataExt;
    const FILE_ATTRIBUTE_HIDDEN: u32 = 0x2;
    
    if let Ok(metadata) = fs::metadata(path) {
        return metadata.file_attributes() & FILE_ATTRIBUTE_HIDDEN != 0;
    }
    false
}

#[cfg(not(windows))]
fn is_hidden_file(_path: &Path, name: &str) -> bool {
    name.starts_with('.')
}

/// Information about a drive/volume
#[derive(Clone)]
pub struct DriveInfo {
    pub path: PathBuf,
    pub letter: char,
    pub label: String,
    pub drive_type: DriveType,
}

impl DriveInfo {
    /// Returns display name like "Local Disk (C:)" or "USB Drive (D:)"
    pub fn display_name(&self) -> String {
        if self.label.is_empty() {
            let type_name = match self.drive_type {
                DriveType::Fixed => "Local Disk",
                DriveType::Removable => "Removable Disk",
                DriveType::CDRom => "CD Drive",
                DriveType::Network => "Network Drive",
                DriveType::Unknown => "Drive",
            };
            format!("{} ({}:)", type_name, self.letter)
        } else {
            format!("{} ({}:)", self.label, self.letter)
        }
    }
}

pub fn get_drives() -> Vec<DriveInfo> {
    let mut drives = Vec::new();
    
    // Check common drive letters on Windows
    for letter in 'A'..='Z' {
        let path = PathBuf::from(format!("{}:\\", letter));
        if path.exists() {
            let (label, drive_type) = get_volume_info(&path);
            drives.push(DriveInfo {
                path,
                letter,
                label,
                drive_type,
            });
        }
    }
    
    drives
}

#[cfg(windows)]
fn get_volume_info(path: &Path) -> (String, DriveType) {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use std::iter::once;
    
    // Convert path to wide string
    let wide_path: Vec<u16> = OsStr::new(path.to_str().unwrap_or("C:\\"))
        .encode_wide()
        .chain(once(0))
        .collect();
    
    // Get drive type
    let drive_type_raw = unsafe {
        windows_sys::Win32::Storage::FileSystem::GetDriveTypeW(wide_path.as_ptr())
    };
    
    let drive_type = match drive_type_raw {
        2 => DriveType::Removable,  // DRIVE_REMOVABLE
        3 => DriveType::Fixed,      // DRIVE_FIXED
        4 => DriveType::Network,    // DRIVE_REMOTE
        5 => DriveType::CDRom,      // DRIVE_CDROM
        _ => DriveType::Unknown,
    };
    
    let mut volume_name: [u16; 261] = [0; 261];
    let mut file_system_name: [u16; 261] = [0; 261];
    let mut serial_number: u32 = 0;
    let mut max_component_len: u32 = 0;
    let mut file_system_flags: u32 = 0;
    
    let success = unsafe {
        windows_sys::Win32::Storage::FileSystem::GetVolumeInformationW(
            wide_path.as_ptr(),
            volume_name.as_mut_ptr(),
            volume_name.len() as u32,
            &mut serial_number,
            &mut max_component_len,
            &mut file_system_flags,
            file_system_name.as_mut_ptr(),
            file_system_name.len() as u32,
        )
    };
    
    let label = if success != 0 {
        let len = volume_name.iter().position(|&c| c == 0).unwrap_or(0);
        String::from_utf16_lossy(&volume_name[..len])
    } else {
        String::new()
    };
    
    (label, drive_type)
}

#[cfg(not(windows))]
fn get_volume_info(_path: &Path) -> (String, DriveType) {
    (String::new(), DriveType::Unknown)
}
