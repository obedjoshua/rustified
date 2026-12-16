use gpui_kit::Rgba;

const fn hex(rgb: u32) -> Rgba {
    Rgba {
        r: ((rgb >> 16) & 0xFF) as f32 / 255.0,
        g: ((rgb >> 8) & 0xFF) as f32 / 255.0,
        b: (rgb & 0xFF) as f32 / 255.0,
        a: 1.0,
    }
}

pub struct CaelestiaPalette;

impl CaelestiaPalette {
    pub const SURFACE: Rgba = hex(0x0a0f0f);
    pub const SURFACE_CONTAINER_LOWEST: Rgba = hex(0x000000);
    pub const SURFACE_CONTAINER_LOW: Rgba = hex(0x0e1514);
    pub const SURFACE_CONTAINER: Rgba = hex(0x131b1a);
    pub const SURFACE_CONTAINER_HIGH: Rgba = hex(0x192120);
    pub const SURFACE_CONTAINER_HIGHEST: Rgba = hex(0x1d2827);
    pub const SURFACE_BRIGHT: Rgba = hex(0x242e2d);

    pub const ON_SURFACE: Rgba = hex(0xdce8e6);
    pub const ON_SURFACE_VARIANT: Rgba = hex(0xa2adac);
    pub const OUTLINE: Rgba = hex(0x6d7876);
    pub const OUTLINE_VARIANT: Rgba = hex(0x3f4a49);

    pub const PRIMARY: Rgba = hex(0x9bd0cc);
    pub const ON_PRIMARY: Rgba = hex(0x0d4845);
    pub const PRIMARY_CONTAINER: Rgba = hex(0x255b58);
    pub const ON_PRIMARY_CONTAINER: Rgba = hex(0xb8ede9);

    pub const SECONDARY: Rgba = hex(0xb0ccc9);
    pub const ON_SECONDARY: Rgba = hex(0x2c4543);
    pub const SECONDARY_CONTAINER: Rgba = hex(0x27403e);
    pub const ON_SECONDARY_CONTAINER: Rgba = hex(0xa9c5c2);

    pub const TERTIARY: Rgba = hex(0xd5efff);
    pub const TERTIARY_CONTAINER: Rgba = hex(0xb6e3fe);
    pub const ON_TERTIARY_CONTAINER: Rgba = hex(0x255369);
}
