use gpui::*;

/// Modern dark theme colors inspired by Windows 11 Explorer
pub struct Theme;

impl Theme {
    // Background colors - using rgb instead of hsla for const
    pub const BG_PRIMARY: Rgba = Rgba { r: 0.125, g: 0.125, b: 0.125, a: 1.0 };
    pub const BG_SECONDARY: Rgba = Rgba { r: 0.157, g: 0.157, b: 0.157, a: 1.0 };
    pub const BG_TERTIARY: Rgba = Rgba { r: 0.196, g: 0.196, b: 0.196, a: 1.0 };
    pub const BG_ELEVATED: Rgba = Rgba { r: 0.216, g: 0.216, b: 0.216, a: 1.0 };
    
    // Accent colors
    #[allow(dead_code)]
    pub const ACCENT: Rgba = Rgba { r: 0.376, g: 0.647, b: 0.98, a: 1.0 };      // Blue
    pub const ACCENT_DIM: Rgba = Rgba { r: 0.235, g: 0.392, b: 0.627, a: 1.0 }; // Dim blue
    
    // Text colors
    pub const TEXT_PRIMARY: Rgba = Rgba { r: 0.941, g: 0.941, b: 0.941, a: 1.0 };
    pub const TEXT_SECONDARY: Rgba = Rgba { r: 0.627, g: 0.627, b: 0.627, a: 1.0 };
    pub const TEXT_DISABLED: Rgba = Rgba { r: 0.392, g: 0.392, b: 0.392, a: 1.0 };
    
    // Border colors
    pub const BORDER: Rgba = Rgba { r: 0.235, g: 0.235, b: 0.235, a: 1.0 };
    
    // Semantic colors
    pub const ERROR: Rgba = Rgba { r: 0.97, g: 0.443, b: 0.443, a: 1.0 };
    
    // File type colors
    pub const FOLDER: Rgba = Rgba { r: 0.98, g: 0.784, b: 0.353, a: 1.0 };  // Yellow
    pub const FILE: Rgba = Rgba { r: 0.549, g: 0.549, b: 0.549, a: 1.0 };   // Gray
    
    // Transparent
    pub const TRANSPARENT: Rgba = Rgba { r: 0.0, g: 0.0, b: 0.0, a: 0.0 };
}
