//! Common layout spacing constants retained from the Wave 1 token crate.

pub const XS: f32 = 4.0;
pub const SM: f32 = 8.0;
pub const MD: f32 = 12.0;
pub const LG: f32 = 16.0;
pub const XL: f32 = 24.0;
pub const XXL: f32 = 32.0;

/// Standard spacing scale as a copyable struct.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WinUiSpacing {
    pub xs: f32,
    pub sm: f32,
    pub md: f32,
    pub lg: f32,
    pub xl: f32,
    pub xxl: f32,
}

impl Default for WinUiSpacing {
    fn default() -> Self {
        Self {
            xs: XS,
            sm: SM,
            md: MD,
            lg: LG,
            xl: XL,
            xxl: XXL,
        }
    }
}
