use iced::Color;

// Dark theme palette — inspired by xmodits (https://github.com/B0ney/xmodits)
// Three layered backgrounds: darkest → mid → lightest raised surface
pub const BG:       Color = Color { r: 0.0824, g: 0.0824, b: 0.0824, a: 1.0 }; // #151515
pub const MG:       Color = Color { r: 0.1529, g: 0.1529, b: 0.1529, a: 1.0 }; // #272727
pub const FG:       Color = Color { r: 0.2078, g: 0.2078, b: 0.2078, a: 1.0 }; // #353535

pub const BORDER:   Color = Color { r: 0.3333, g: 0.3333, b: 0.3333, a: 1.0 }; // #555555
pub const ACCENT:   Color = Color { r: 0.7294, g: 0.5176, b: 0.9882, a: 1.0 }; // #BA84FC
pub const TEXT:     Color = Color { r: 0.8784, g: 0.8784, b: 0.8784, a: 1.0 }; // #E0E0E0
pub const TEXT_DIM: Color = Color { r: 0.5569, g: 0.5569, b: 0.5765, a: 1.0 }; // #8E8E93

pub const DANGER:   Color = Color { r: 1.0,    g: 0.3333, b: 0.3333, a: 1.0 }; // #FF5555
pub const SUCCESS:  Color = Color { r: 0.2863, g: 0.9216, b: 0.4784, a: 1.0 }; // #49EB7A

