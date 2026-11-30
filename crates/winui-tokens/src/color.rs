//! Color conversion, WCAG contrast, and precise `#AARRGGBB` token decoding.
//!
//! Rune stores colors in linear sRGB with straight alpha. WinUI/XAML writes theme
//! colors as `#AARRGGBB`, while Rune's own hex helper accepts `#RRGGBBAA`; this
//! module keeps that boundary explicit.

use rune::Color;

const SRGB_DECODE: [f32; 256] = [
    0.00000000,
    0.000303526984,
    0.000607053967,
    0.000910580951,
    0.00121410793,
    0.00151763492,
    0.00182116190,
    0.00212468888,
    0.00242821587,
    0.00273174285,
    0.00303526984,
    0.00334653576,
    0.00367650732,
    0.00402471702,
    0.00439144204,
    0.00477695348,
    0.00518151670,
    0.00560539162,
    0.00604883302,
    0.00651209079,
    0.00699541019,
    0.00749903204,
    0.00802319299,
    0.00856812562,
    0.00913405870,
    0.00972121732,
    0.0103298230,
    0.0109600940,
    0.0116122452,
    0.0122864884,
    0.0129830323,
    0.0137020830,
    0.0144438436,
    0.0152085144,
    0.0159962934,
    0.0168073758,
    0.0176419545,
    0.0185002201,
    0.0193823610,
    0.0202885631,
    0.0212190104,
    0.0221738848,
    0.0231533662,
    0.0241576324,
    0.0251868596,
    0.0262412219,
    0.0273208916,
    0.0284260395,
    0.0295568344,
    0.0307134437,
    0.0318960331,
    0.0331047666,
    0.0343398068,
    0.0356013149,
    0.0368894504,
    0.0382043716,
    0.0395462353,
    0.0409151969,
    0.0423114106,
    0.0437350293,
    0.0451862044,
    0.0466650863,
    0.0481718242,
    0.0497065660,
    0.0512694584,
    0.0528606470,
    0.0544802764,
    0.0561284900,
    0.0578054302,
    0.0595112382,
    0.0612460542,
    0.0630100177,
    0.0648032667,
    0.0666259386,
    0.0684781698,
    0.0703600957,
    0.0722718507,
    0.0742135684,
    0.0761853815,
    0.0781874218,
    0.0802198203,
    0.0822827071,
    0.0843762115,
    0.0865004620,
    0.0886555863,
    0.0908417112,
    0.0930589628,
    0.0953074666,
    0.0975873471,
    0.0998987282,
    0.102241733,
    0.104616484,
    0.107023103,
    0.109461711,
    0.111932428,
    0.114435374,
    0.116970668,
    0.119538428,
    0.122138772,
    0.124771818,
    0.127437680,
    0.130136477,
    0.132868322,
    0.135633330,
    0.138431615,
    0.141263291,
    0.144128471,
    0.147027266,
    0.149959790,
    0.152926152,
    0.155926464,
    0.158960835,
    0.162029376,
    0.165132195,
    0.168269400,
    0.171441101,
    0.174647404,
    0.177888416,
    0.181164244,
    0.184474995,
    0.187820772,
    0.191201683,
    0.194617830,
    0.198069320,
    0.201556254,
    0.205078736,
    0.208636870,
    0.212230757,
    0.215860500,
    0.219526200,
    0.223227957,
    0.226965874,
    0.230740049,
    0.234550582,
    0.238397574,
    0.242281122,
    0.246201327,
    0.250158285,
    0.254152094,
    0.258182853,
    0.262250658,
    0.266355605,
    0.270497791,
    0.274677312,
    0.278894263,
    0.283148740,
    0.287440838,
    0.291770650,
    0.296138271,
    0.300543794,
    0.304987314,
    0.309468923,
    0.313988713,
    0.318546778,
    0.323143209,
    0.327778098,
    0.332451536,
    0.337163615,
    0.341914425,
    0.346704056,
    0.351532600,
    0.356400144,
    0.361306780,
    0.366252596,
    0.371237680,
    0.376262123,
    0.381326011,
    0.386429434,
    0.391572478,
    0.396755231,
    0.401977780,
    0.407240212,
    0.412542613,
    0.417885071,
    0.423267670,
    0.428690497,
    0.434153636,
    0.439657174,
    0.445201195,
    0.450785783,
    0.456411023,
    0.462077000,
    0.467783796,
    0.473531496,
    0.479320183,
    0.485149940,
    0.491020850,
    0.496932995,
    0.502886458,
    0.508881321,
    0.514917665,
    0.520995573,
    0.527115126,
    0.533276404,
    0.539479489,
    0.545724461,
    0.552011402,
    0.558340390,
    0.564711506,
    0.571124829,
    0.577580440,
    0.584078418,
    0.590618841,
    0.597201788,
    0.603827339,
    0.610495571,
    0.617206562,
    0.623960392,
    0.630757136,
    0.637596874,
    0.644479682,
    0.651405637,
    0.658374817,
    0.665387298,
    0.672443157,
    0.679542470,
    0.686685312,
    0.693871761,
    0.701101892,
    0.708375780,
    0.715693501,
    0.723055129,
    0.730460740,
    0.737910409,
    0.745404210,
    0.752942217,
    0.760524505,
    0.768151147,
    0.775822218,
    0.783537792,
    0.791297940,
    0.799102738,
    0.806952258,
    0.814846572,
    0.822785754,
    0.830769877,
    0.838799012,
    0.846873232,
    0.854992608,
    0.863157213,
    0.871367119,
    0.879622397,
    0.887923118,
    0.896269353,
    0.904661174,
    0.913098652,
    0.921581856,
    0.930110858,
    0.938685728,
    0.947306537,
    0.955973353,
    0.964686248,
    0.973445290,
    0.982250550,
    0.991102097,
    1.00000000,
];

/// Decode one 8-bit sRGB channel to linear sRGB.
pub const fn srgb8(value: u8) -> f32 {
    SRGB_DECODE[value as usize]
}

/// Build a Rune color from 8-bit sRGB channels and opaque alpha.
pub const fn rgb8(r: u8, g: u8, b: u8) -> Color {
    argb8(255, r, g, b)
}

/// Build a Rune color from 8-bit alpha and sRGB channels.
pub const fn argb8(a: u8, r: u8, g: u8, b: u8) -> Color {
    Color {
        r: srgb8(r),
        g: srgb8(g),
        b: srgb8(b),
        a: a as f32 / 255.0,
    }
}

fn hex_nibble(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

fn hex_byte(bytes: &[u8], offset: usize) -> Option<u8> {
    Some(hex_nibble(*bytes.get(offset)?)? * 16 + hex_nibble(*bytes.get(offset + 1)?)?)
}

/// Parse a WinUI/XAML color in `#AARRGGBB` form. A six-digit `#RRGGBB`
/// input is accepted and interpreted as opaque, matching XAML.
pub fn try_argb(input: &str) -> Option<Color> {
    let hex = input.strip_prefix('#').unwrap_or(input);
    let bytes = hex.as_bytes();
    match bytes.len() {
        6 => {
            let r = hex_byte(bytes, 0)?;
            let g = hex_byte(bytes, 2)?;
            let b = hex_byte(bytes, 4)?;
            Some(argb8(255, r, g, b))
        }
        8 => {
            let a = hex_byte(bytes, 0)?;
            let r = hex_byte(bytes, 2)?;
            let g = hex_byte(bytes, 4)?;
            let b = hex_byte(bytes, 6)?;
            Some(argb8(a, r, g, b))
        }
        _ => None,
    }
}

/// Parse a WinUI/XAML `#AARRGGBB` color, returning transparent black for malformed input.
pub fn argb(input: &str) -> Color {
    try_argb(input).unwrap_or(Color::TRANSPARENT)
}

fn srgb_encode_channel(linear: f32) -> u8 {
    let c = linear.clamp(0.0, 1.0);
    let encoded = if c <= 0.003_130_8 {
        c * 12.92
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    };
    (encoded * 255.0).round() as u8
}

fn alpha_channel(alpha: f32) -> u8 {
    (alpha.clamp(0.0, 1.0) * 255.0).round() as u8
}

/// Format a color in WinUI/XAML `#AARRGGBB` form.
pub fn to_argb_hex(color: Color) -> String {
    format!(
        "#{:02X}{:02X}{:02X}{:02X}",
        alpha_channel(color.a),
        srgb_encode_channel(color.r),
        srgb_encode_channel(color.g),
        srgb_encode_channel(color.b)
    )
}

/// Return the opaque sRGB channels as `[r, g, b, a]` bytes.
pub fn channels8(color: Color) -> [u8; 4] {
    [
        srgb_encode_channel(color.r),
        srgb_encode_channel(color.g),
        srgb_encode_channel(color.b),
        alpha_channel(color.a),
    ]
}

/// Source-over composite of `top` onto opaque or translucent `bottom`, in linear light.
pub fn source_over(top: Color, bottom: Color) -> Color {
    let a = top.a + bottom.a * (1.0 - top.a);
    if a <= f32::EPSILON {
        return Color::TRANSPARENT;
    }
    let channel = |t: f32, b: f32| (t * top.a + b * bottom.a * (1.0 - top.a)) / a;
    Color {
        r: channel(top.r, bottom.r),
        g: channel(top.g, bottom.g),
        b: channel(top.b, bottom.b),
        a,
    }
}

/// WCAG 2.x relative luminance of an opaque color. `Color` stores linear sRGB,
/// so the weighted channel sum is already the required luminance.
pub fn relative_luminance(color: Color) -> f32 {
    color.luminance()
}

/// WCAG 2.x contrast ratio, in the range `1.0..=21.0`.
pub fn contrast_ratio(first: Color, second: Color) -> f32 {
    let a = relative_luminance(first);
    let b = relative_luminance(second);
    let (lighter, darker) = if a >= b { (a, b) } else { (b, a) };
    (lighter + 0.05) / (darker + 0.05)
}

/// Pick the opaque black or white foreground with stronger WCAG contrast on `background`.
pub fn accessible_black_or_white(background: Color) -> Color {
    if contrast_ratio(Color::BLACK, background) >= contrast_ratio(Color::WHITE, background) {
        Color::BLACK
    } else {
        Color::WHITE
    }
}

/// Apply a fractional opacity to a color while preserving its RGB channels.
pub fn opacity(color: Color, opacity: f32) -> Color {
    color.alpha(opacity.clamp(0.0, 1.0))
}
