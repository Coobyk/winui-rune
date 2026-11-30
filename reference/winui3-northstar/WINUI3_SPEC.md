# WinUI 3 authoritative visual specification

This document is the ground-truth reference for the Rune WinUI renderer. It was extracted on 2026-11-30 from the actual installed Windows App SDK WinUI resources, not inferred from screenshots or secondary documentation.

## Provenance

- Application: native C# WinUI 3 `WinUI3NorthStar` in this directory.
- Windows App SDK package used to build/run: `Microsoft.WindowsAppSDK` **1.8.260921001**.
- WinUI implementation package inspected: `Microsoft.WindowsAppSDK.WinUI` **1.8.260803003**.
- XAML inspected byte-for-byte: `%USERPROFILE%\.nuget\packages\microsoft.windowsappsdk.winui\1.8.260803003\lib\net6.0-windows10.0.17763.0\Microsoft.WinUI\Themes\generic.xaml`.
- Extraction artifact: `tools/extracted_winui_tokens.json`, produced by `tools/extract_winui_tokens.ps1`.
- Accent ramp artifact: `captures/accent-ramp.txt`, produced by calling the real Windows `UISettings.GetColorValue` API in the running app.
- OS: Windows 11 build-family 26300, 2560Ã—1440 primary monitor at 150% rasterization scale.
- Capture size: approximately 2378Ã—1290 physical PNG pixels. The capture surface is a real rendered WinUI visual tree rasterized by `RenderTargetBitmap` at display scale.

### XAML theme-dictionary semantics

In this `generic.xaml`, the first theme dictionary is named `Default` and contains the dark Fluent values. `Light` is explicit. `HighContrast` is explicit but is not a normal fixed palette: most of its brush resources resolve dynamically to the user's system high-contrast colors.

All long color tables below are normalized to `#AARRGGBB`. In the source XAML, six-digit `#RRGGBB` values mean opaque colors and are therefore written here as `#FFRRGGBB`.

## Dynamic accent ramp

Windows does **not** expose a published tint/shade formula to applications. WinUI reads seven OS-supplied colors through `UISettings.GetColorValue` and uses them verbatim. On this machine, with Windows default blue (`SystemAccentColor` = `#FF0078D4`), the real runtime values are:

| Runtime resource | Measured ARGB |
|---|---:|
| `SystemAccentColor` / `UIColorType.Accent` | `#FF0078D4` |
| `SystemAccentColorLight1` | `#FF0091F8` |
| `SystemAccentColorLight2` | `#FF4CC2FF` |
| `SystemAccentColorLight3` | `#FF99EBFF` |
| `SystemAccentColorDark1` | `#FF0067C0` |
| `SystemAccentColorDark2` | `#FF003E92` |
| `SystemAccentColorDark3` | `#FF001A68` |

These are the values visible in the verified PNG captures. Older Windows builds and secondary sources often list different shade constants; for this Windows build the measured values above are authoritative.

### Accent use in WinUI Fluent styles

| Brush | Light theme source | Dark (`Default`) source |
|---|---|---|
| `AccentFillColorSelectedTextBackgroundBrush` | `SystemAccentColor` | `SystemAccentColor` |
| `AccentFillColorDefaultBrush` | `SystemAccentColorDark1` | `SystemAccentColorLight2` |
| `AccentFillColorSecondaryBrush` | `SystemAccentColorDark1`, opacity `0.9` | `SystemAccentColorLight2`, opacity `0.9` |
| `AccentFillColorTertiaryBrush` | `SystemAccentColorDark1`, opacity `0.8` | `SystemAccentColorLight2`, opacity `0.8` |
| `AccentTextFillColorPrimaryBrush` | `SystemAccentColorDark2` | `SystemAccentColorLight3` |
| `AccentTextFillColorSecondaryBrush` | `SystemAccentColorDark3` | `SystemAccentColorLight3` |
| `AccentTextFillColorTertiaryBrush` | `SystemAccentColorDark1` | `SystemAccentColorLight2` |
| `SystemFillColorAttentionBrush` | `SystemAccentColor` | `SystemAccentColorLight2` |

## Theme color tokens

`Default` below means the dark Fluent dictionary in `generic.xaml`. The high-contrast column shows the literal color resources stored in the high-contrast dictionary. Those literals are mostly opaque red placeholders; the effective high-contrast brushes are described in the next section and must not be copied as red pixels.

| Token | Dark (`Default`) ARGB | Light ARGB | HighContrast literal ARGB |
|---|---:|---:|---:|
| `SolidBackgroundFillColorBase` | `#FF202020` | `#FFF3F3F3` | `#FFFF0000` |
| `TextFillColorPrimary` | `#FFFFFFFF` | `#E4000000` | `#FFFF0000` |
| `TextFillColorSecondary` | `#C5FFFFFF` | `#9E000000` | `#FFFF0000` |
| `TextFillColorTertiary` | `#87FFFFFF` | `#72000000` | `#FFFF0000` |
| `TextFillColorDisabled` | `#5DFFFFFF` | `#5C000000` | `#FFFF0000` |
| `TextFillColorInverse` | `#E4000000` | `#FFFFFFFF` | `#FFFF0000` |
| `AccentTextFillColorDisabled` | `#5DFFFFFF` | `#5C000000` | `#FFFF0000` |
| `TextOnAccentFillColorSelectedText` | `#FFFFFFFF` | `#FFFFFFFF` | `#FFFF0000` |
| `TextOnAccentFillColorPrimary` | `#FF000000` | `#FFFFFFFF` | `#FFFF0000` |
| `TextOnAccentFillColorSecondary` | `#80000000` | `#B3FFFFFF` | `#FFFF0000` |
| `TextOnAccentFillColorDisabled` | `#87FFFFFF` | `#FFFFFFFF` | `#FFFF0000` |
| `ControlFillColorDefault` | `#0FFFFFFF` | `#B3FFFFFF` | `#FFFF0000` |
| `ControlFillColorSecondary` | `#15FFFFFF` | `#80F9F9F9` | `#FFFF0000` |
| `ControlFillColorTertiary` | `#08FFFFFF` | `#4DF9F9F9` | `#FFFF0000` |
| `ControlFillColorDisabled` | `#0BFFFFFF` | `#4DF9F9F9` | `#FFFF0000` |
| `ControlFillColorTransparent` | `#00FFFFFF` | `#00FFFFFF` | `#FFFF0000` |
| `ControlFillColorInputActive` | `#B31E1E1E` | `#FFFFFFFF` | `#FFFF0000` |
| `ControlStrongFillColorDefault` | `#8BFFFFFF` | `#72000000` | `#FFFF0000` |
| `ControlStrongFillColorDisabled` | `#3FFFFFFF` | `#51000000` | `#FFFF0000` |
| `ControlSolidFillColorDefault` | `#FF454545` | `#FFFFFFFF` | `#FFFF0000` |
| `SubtleFillColorTransparent` | `#00FFFFFF` | `#00FFFFFF` | `#FFFF0000` |
| `SubtleFillColorSecondary` | `#0FFFFFFF` | `#09000000` | `#FFFF0000` |
| `SubtleFillColorTertiary` | `#0AFFFFFF` | `#06000000` | `#FFFF0000` |
| `SubtleFillColorDisabled` | `#00FFFFFF` | `#00FFFFFF` | `#FFFF0000` |
| `ControlAltFillColorTransparent` | `#00FFFFFF` | `#00FFFFFF` | `#FFFF0000` |
| `ControlAltFillColorSecondary` | `#19000000` | `#06000000` | `#FFFF0000` |
| `ControlAltFillColorTertiary` | `#0BFFFFFF` | `#0F000000` | `#FFFF0000` |
| `ControlAltFillColorQuarternary` | `#12FFFFFF` | `#18000000` | `#FFFF0000` |
| `ControlAltFillColorDisabled` | `#00FFFFFF` | `#00FFFFFF` | `#FFFF0000` |
| `ControlOnImageFillColorDefault` | `#B31C1C1C` | `#C9FFFFFF` | `#FFFF0000` |
| `ControlOnImageFillColorSecondary` | `#FF1A1A1A` | `#FFF3F3F3` | `#FFFF0000` |
| `ControlOnImageFillColorTertiary` | `#FF131313` | `#FFEBEBEB` | `#FFFF0000` |
| `ControlOnImageFillColorDisabled` | `#FF1E1E1E` | `#00FFFFFF` | `#FFFF0000` |
| `AccentFillColorDisabled` | `#28FFFFFF` | `#37000000` | `#FFFF0000` |
| `ControlStrokeColorDefault` | `#12FFFFFF` | `#0F000000` | `#FFFF0000` |
| `ControlStrokeColorSecondary` | `#18FFFFFF` | `#29000000` | `#FFFF0000` |
| `ControlStrokeColorOnAccentDefault` | `#14FFFFFF` | `#14FFFFFF` | `#FFFF0000` |
| `ControlStrokeColorOnAccentSecondary` | `#23000000` | `#66000000` | `#FFFF0000` |
| `ControlStrokeColorOnAccentTertiary` | `#37000000` | `#37000000` | `#FFFF0000` |
| `ControlStrokeColorOnAccentDisabled` | `#33000000` | `#0F000000` | `#FFFF0000` |
| `ControlStrokeColorForStrongFillWhenOnImage` | `#6B000000` | `#59FFFFFF` | `#FFFF0000` |
| `CardStrokeColorDefault` | `#19000000` | `#0F000000` | `#FFFF0000` |
| `CardStrokeColorDefaultSolid` | `#FF1C1C1C` | `#FFEBEBEB` | `#FFFF0000` |
| `ControlStrongStrokeColorDefault` | `#8BFFFFFF` | `#72000000` | `#FFFF0000` |
| `ControlStrongStrokeColorDisabled` | `#28FFFFFF` | `#37000000` | `#FFFF0000` |
| `SurfaceStrokeColorDefault` | `#66757575` | `#66757575` | `#FFFF0000` |
| `SurfaceStrokeColorFlyout` | `#33000000` | `#0F000000` | `#FFFF0000` |
| `SurfaceStrokeColorInverse` | `#0F000000` | `#15FFFFFF` | `#FFFF0000` |
| `DividerStrokeColorDefault` | `#15FFFFFF` | `#0F000000` | `#FFFF0000` |
| `FocusStrokeColorOuter` | `#FFFFFFFF` | `#E4000000` | `#FFFF0000` |
| `FocusStrokeColorInner` | `#B3000000` | `#B3FFFFFF` | `#FFFF0000` |
| `CardBackgroundFillColorDefault` | `#0DFFFFFF` | `#B3FFFFFF` | `#FFFF0000` |
| `CardBackgroundFillColorSecondary` | `#08FFFFFF` | `#80F6F6F6` | `#FFFF0000` |
| `SmokeFillColorDefault` | `#4D000000` | `#4D000000` | `#FFFF0000` |
| `LayerFillColorDefault` | `#4C3A3A3A` | `#80FFFFFF` | `#FFFF0000` |
| `LayerFillColorAlt` | `#0DFFFFFF` | `#FFFFFFFF` | `#FFFF0000` |
| `LayerOnAcrylicFillColorDefault` | `#09FFFFFF` | `#40FFFFFF` | `#FFFF0000` |
| `LayerOnAccentAcrylicFillColorDefault` | `#09FFFFFF` | `#40FFFFFF` | `#FFFF0000` |
| `LayerOnMicaBaseAltFillColorDefault` | `#733A3A3A` | `#B3FFFFFF` | `#FFFF0000` |
| `LayerOnMicaBaseAltFillColorSecondary` | `#0FFFFFFF` | `#0A000000` | `#FFFF0000` |
| `LayerOnMicaBaseAltFillColorTertiary` | `#FF2C2C2C` | `#FFF9F9F9` | `#FFFF0000` |
| `LayerOnMicaBaseAltFillColorTransparent` | `#00FFFFFF` | `#00000000` | `#FFFF0000` |
| `SolidBackgroundFillColorSecondary` | `#FF1C1C1C` | `#FFEEEEEE` | `#FFFF0000` |
| `SolidBackgroundFillColorTertiary` | `#FF282828` | `#FFF9F9F9` | `#FFFF0000` |
| `SolidBackgroundFillColorQuarternary` | `#FF2C2C2C` | `#FFFFFFFF` | `#FFFF0000` |
| `SolidBackgroundFillColorTransparent` | `#00202020` | `#00F3F3F3` | `#FFFF0000` |
| `SolidBackgroundFillColorBaseAlt` | `#FF0A0A0A` | `#FFDADADA` | `#FFFF0000` |
| `SystemFillColorSuccess` | `#FF6CCB5F` | `#FF0F7B0F` | `#FFFF0000` |
| `SystemFillColorCaution` | `#FFFCE100` | `#FF9D5D00` | `#FFFF0000` |
| `SystemFillColorCritical` | `#FFFF99A4` | `#FFC42B1C` | `#FFFF0000` |
| `SystemFillColorNeutral` | `#8BFFFFFF` | `#72000000` | `#FFFF0000` |
| `SystemFillColorSolidNeutral` | `#FF9D9D9D` | `#FF8A8A8A` | `#FFFF0000` |
| `SystemFillColorAttentionBackground` | `#08FFFFFF` | `#80F6F6F6` | `#FFFF0000` |
| `SystemFillColorSuccessBackground` | `#FF393D1B` | `#FFDFF6DD` | `#FFFF0000` |
| `SystemFillColorCautionBackground` | `#FF433519` | `#FFFFF4CE` | `#FFFF0000` |
| `SystemFillColorCriticalBackground` | `#FF442726` | `#FFFDE7E9` | `#FFFF0000` |
| `SystemFillColorNeutralBackground` | `#08FFFFFF` | `#06000000` | `#FFFF0000` |
| `SystemFillColorSolidAttentionBackground` | `#FF2E2E2E` | `#FFF7F7F7` | `#FFFF0000` |
| `SystemFillColorSolidNeutralBackground` | `#FF2E2E2E` | `#FFF3F3F3` | `#FFFF0000` |
| `TextOnAccentFillColorDefault` | `#FFFFFFFF` | `#FFFFFFFF` | `#FFFFFFFF` |
| `TextOnAccentAAFillColorPrimary` | `#FF000000` | `#FFFFFFFF` | `#FF000000` |
| `TextOnAccentAAFillColorSecondary` | `#80000000` | `#B3FFFFFF` | `#80000000` |
| `TextOnAccentAAFillColorDisabled` | `#87FFFFFF` | `#FFFFFFFF` | `#87FFFFFF` |
| `ControlAAFillColorDefault` | `#8BFFFFFF` | `#72000000` | `#8BFFFFFF` |
| `ControlAAFillColorDisabled` | `#3FFFFFFF` | `#51000000` | `#3FFFFFFF` |
| `AccentAAFillColorDisabled` | `#28FFFFFF` | `#37000000` | `#28FFFFFF` |
| `ControlStrokeColorForAAFillOnImage` | `#6B000000` | `#59FFFFFF` | `#6B000000` |
| `ControlAAStrokeColorDefault` | `#8BFFFFFF` | `#72000000` | `#8BFFFFFF` |
| `ControlAAStrokeColorDisabled` | `#28FFFFFF` | `#37000000` | `#28FFFFFF` |

## High Contrast resolution

The high-contrast dictionary uses the following effective system-color mappings. These are more important than the placeholder literals above:

| WinUI resource family | Effective high-contrast source |
|---|---|
| `TextFillColorPrimary/Secondary/Tertiary/InverseBrush` | `SystemColorWindowTextColor` |
| `TextFillColorDisabledBrush`, `AccentTextFillColorDisabledBrush`, `TextOnAccentFillColorDisabledBrush` | `SystemColorGrayTextColor` |
| `AccentTextFillColorPrimary/Secondary/TertiaryBrush` | `SystemColorWindowTextColor` |
| `TextOnAccentFillColorSelectedText/Primary/SecondaryBrush` | `SystemColorWindowTextColor` |
| `ControlFillColorDefault/Secondary/Tertiary/Disabled/InputActiveBrush` | `SystemColorButtonFaceColor` |
| `ControlStrongFillColor*Brush`, `ControlSolidFillColorDefaultBrush`, `ControlOnImageFillColor*Brush` | `SystemColorButtonFaceColor` |
| `SubtleFillColorSecondary/Tertiary/DisabledBrush` | `SystemColorButtonFaceColor` |
| `ControlFillColorTransparentBrush`, `SubtleFillColorTransparentBrush`, `ControlAltFillColorTransparentBrush` | `Transparent` |
| `ControlAltFillColorSecondary/Tertiary/Quarternary/DisabledBrush` | `SystemColorButtonFaceColor` |
| `AccentFillColor*Brush` | `SystemColorWindowColor` |
| `ControlStrokeColor*Brush`, `ControlStrongStrokeColor*Brush` | `SystemColorButtonTextColor` (`Disabled` uses `SystemColorGrayTextColor`) |
| `CardStrokeColor*Brush`, `SurfaceStrokeColor*Brush`, `DividerStrokeColorDefaultBrush` | `SystemColorWindowTextColor` |
| `FocusStrokeColorOuterBrush` | `SystemColorWindowTextColor` |
| `FocusStrokeColorInnerBrush` | `SystemColorWindowColor` |
| `CardBackgroundFillColor*Brush`, `LayerFillColor*Brush`, `LayerOn*FillColor*Brush`, `SolidBackgroundFillColor*Brush`, `SmokeFillColorDefaultBrush` | `SystemColorWindowColor` |
| `SystemFillColor*Brush` foreground/status colors | `SystemColorWindowTextColor` |
| `SystemFillColor*BackgroundBrush` colors | `SystemColorWindowColor` |
| `ControlElevationBorderBrush`, `CircleElevationBorderBrush`, `AccentControlElevationBorderBrush` | solid `SystemColorWindowTextColor` |

## Typography ramp

The font family resource is `XamlAutoFontFamily` (on Windows this resolves to the appropriate Segoe UI variable/regular font). `BaseTextBlockStyle` uses `LineStackingStrategy="MaxHeight"` and `TextLineBounds="Full"`. Important implementation nuance: the WinUI `TextBlock` styles in `generic.xaml` do **not** set explicit `LineHeight` properties. The size/line-height pairs below are the official Windows Fluent type-ramp target values; actual rasterized advance height in WinUI comes from Segoe UI Variable font metrics unless an app explicitly overrides `LineHeight`.

| Style | Font size / line height | Weight | Notes |
|---|---:|---|---|
| `CaptionTextBlockStyle` | 12 / 16 | Normal | `CaptionTextBlockFontSize=12` |
| `BodyTextBlockStyle` | 14 / 20 | Normal | `BodyTextBlockFontSize=14`; overrides base SemiBold to Normal |
| `BodyStrongTextBlockStyle` | 14 / 20 | SemiBold | inherits base weight; `BodyStrongTextBlockFontSize=14` |
| `BodyLargeTextBlockStyle` | 18 / 24 | Normal | `BodyLargeTextBlockFontSize=18` |
| `BodyLargeStrongTextBlockStyle` | 18 / 24 | SemiBold | inherits base weight |
| `SubtitleTextBlockStyle` | 20 / 28 | SemiBold | `SubtitleTextBlockFontSize=20` |
| `TitleTextBlockStyle` | 28 / 36 | SemiBold | `TitleTextBlockFontSize=28` |
| `TitleLargeTextBlockStyle` | 40 / 52 | SemiBold | `TitleLargeTextBlockFontSize=40` |
| `DisplayTextBlockStyle` | 68 / 92 | SemiBold | `DisplayTextBlockFontSize=68` |
| Control content | 14 / 20 | Normal unless a control overrides it | `ControlContentThemeFontSize=14`, `ContentControlFontSize=14` |

Legacy `HeaderTextBlockStyle` and `SubheaderTextBlockStyle` still exist at 46 Light and 34 Light respectively, but they are not the current Windows 11 type ramp.

## Corner radius tokens

| Token/resource | Exact value | Use |
|---|---:|---|
| `ControlCornerRadius` | `4,4,4,4` | standard controls |
| `OverlayCornerRadius` | `8,8,8,8` | flyouts, dialogs, overlays, cards in this reference app |
| `ComboBoxItemCornerRadius` | `3` | combo box popup items in WASDK 1.8; note this is **3**, not 4 |
| `ComboBoxItemPillCornerRadius` | `1.5` | selection pill |
| `ComboBoxDropDownButtonBackgroundCornerRadius` | `4` | combo box dropdown button interior |
| `ComboBoxHiglightBorderCornerRadius` | `7` | popup highlight border (spelling is `Higlight` in Microsoft XAML) |
| `ListViewItemCornerRadius` / `GridViewItemCornerRadius` | `4` | collection item chrome |
| `ListViewItemSelectionIndicatorCornerRadius` | `1.5` | selection pill |
| `NavigationViewContentGridCornerRadius` | `8,0,0,0` | rounded upper-left content edge in left navigation |
| `NavigationViewSelectionIndicatorRadius` | `2` | selected navigation pill |
| `SliderTrackCornerRadius` | `2` | slider track |
| `SliderThumbCornerRadius` | `10` | effectively circular 18â€“20 px thumb |
| `ProgressBarCornerRadius` / `ProgressBarTrackCornerRadius` | `1.5` / `0.5` | progress fill/track |
| `ScrollBarCornerRadius` | `3` | scrollbar thumb |
| `ColorPickerSliderCornerRadius` | `6` | color slider |
| `InfoBarActionButtonCornerRadius` | `2` | small InfoBar actions |
| `TabViewItem` visual pill/track geometry | uses template-specific rounded chrome, with `TabViewItemBorderThickness=1` | tabs |

## Elevation, contour, and shadows

There are two related but distinct systems that must not be conflated:

1. **Windows elevation depth** is a z-value used by `ThemeShadow` and composition.
2. **Fluent shadow blur/offset** is the rendered shadow recipe/approximation. A z-depth is not itself a CSS blur radius.

### Windows 11 elevation ladder

These are the current Microsoft Windows values; all use a 1 px stroke/contour:

| Surface/state | Elevation value | Stroke |
|---|---:|---:|
| Layer | 1 | 1 |
| Control at rest | 2 | 1 |
| Control hover | 2 | 1 |
| Control pressed | 1 | 1 |
| Card | 8 | 1 |
| Tooltip | 16 | 1 |
| Flyout / MenuFlyout / light-dismiss popup | 32 | 1 |
| Dialog | 128 | 1 |
| Window | 128 | 1 |

The WinUI XAML also contains `IsDefaultShadowEnabled=True` and `ThemeShadowIsUsingDropShadows=True`. Resource-level depths explicitly present include `NumberBoxPopupShadowDepth=16`, `PaneOverlayShadowDepth=16`, and `TabViewShadowDepth=16`; CommandBar flyout overflow uses a keyed `ThemeShadow`; the CommandBar overflow popup content is translated to z=32. Microsoft documents MenuFlyout as a 32 px-depth control, ToolTip as 16 px, and dialogs/windows as 128 px in the current Windows 11 system.

### Fluent shadow recipe

Fluent shadows combine a sharp directional shadow and a soft ambient shadow. Windows uses strokes instead of key shadows for edge definition. The low-elevation ramp equation is:

- blur = `1 * n`
- x = `0`
- y = `0.5 * n`
- light theme: both shadows at 14% opacity
- dark theme: first shadow 28%, second shadow 14%

The high-elevation ramp uses the same directional term but a constant ambient term: light high elevation directional opacity 24%, ambient blur 8 / y 0 / opacity 20%; dark high elevation directional opacity 28%, ambient blur 2 / y 0 / opacity 20%.

Practical mapping for Rune: implement the z/elevation ladder above as the authoritative semantic values, then use the Fluent equations for rasterized/drop-shadow approximations. Do not hard-code â€œflyout = 32 px blurâ€ or â€œdialog = 64 px blurâ€ as semantic tokens; those are raster approximations, while WinUI's semantic depths are 32 and 128 respectively.

### Elevation border brushes

`ControlElevationBorderBrush` is a `LinearGradientBrush` with `MappingMode="Absolute"`, `StartPoint="0,0"`, `EndPoint="0,3"`:

- gradient stop offset `0.33`: `ControlStrokeColorSecondary`
- gradient stop offset `1.0`: `ControlStrokeColorDefault`
- light theme includes `ScaleTransform ScaleY="-1" CenterY="0.5"`; dark `Default` does not for this brush

`AccentControlElevationBorderBrush` uses the same absolute 3 px ramp, with `ScaleY=-1` in both themes:

- offset `0.33`: `ControlStrokeColorOnAccentSecondary`
- offset `1.0`: `ControlStrokeColorOnAccentDefault`

`CircleElevationBorderBrush` uses `MappingMode="RelativeToBoundingBox"`, start `(0,0)`, end `(0,1)`; dark orders secondary at `0.70` then default at `0.50`, while light reverses the visual direction with default at `0.50` then secondary at `0.70`.

Text-input surfaces use separate 2 px elevation brushes. `TextControlElevationBorderBrush` has `MappingMode="Absolute"`, start `(0,0)`, end `(0,2)`, and `ScaleY=-1`; in normal Light/Dark its stops are `ControlStrongStrokeColorDefault` at offset `0.5` and `ControlStrokeColorDefault` at `1.0` (HighContrast uses `ControlAAStrokeColorDefault` for the first stop). `TextControlElevationBorderFocusedBrush` uses the same 2 px inverted ramp and, exactly as shipped, contains two offset-`1.0` stops: first the theme accent (`SystemAccentColorLight2` in dark, `SystemAccentColorDark1` in light) and then `ControlStrokeColorDefault`.

## Control dimensions and geometry

All values are effective pixels/dips at 100% scale. They are extracted from scalar resources and default control templates in `generic.xaml`.

| Control family | Exact geometry/resources |
|---|---|
| Button | `ButtonPadding=11,5,11,6`; `ButtonBorderThemeThickness=1`; `ControlCornerRadius=4`; font 14; normal visual height 32 from padding+text metrics; `FocusVisualMargin=-3`; background transition 83 ms |
| HyperlinkButton | `HyperlinkButtonPadding=0,6,0,7`; `HyperlinkButtonBorderThemeThickness=1`; `HyperlinkUnderlineVisible=False` in Windows 11 style |
| ToggleButton | `ToggleButtonBorderThemeThickness=1`; same base button padding/radius; checked-state background sizing `OuterBorderEdge` |
| SplitButton | `SplitButtonPadding=11,6,11,7`; `SplitButtonBorderThemeThickness=1`; `SplitButtonPrimaryButtonSize=35`; `SplitButtonSecondaryButtonSize=35` |
| CheckBox | `CheckBoxHeight=32`; `CheckBoxMinWidth=120`; box `CheckBoxSize=20Ã—20`; `CheckBoxBorderThickness=1`; `CheckBoxGlyphSize=12`; padding `8,5,0,0`; `CheckBoxFocusVisualMargin=-7,-3,-7,-3` |
| RadioButton | min width 120; outer ellipse 20Ã—20 in a 32-high hit/layout area; border thickness 1; glyph normal 12, pointer-over 14, pressed 10; padding `8,6,0,0`; radius circular |
| ToggleSwitch | `ToggleSwitchThemeMinWidth=154`; track 40Ã—20, radius 10; knob grid 20Ã—20; normal knob 12Ã—12 radius 7; pointer-over knob 14Ã—14; on-state knob translation X=20; pre/post content margins 10 |
| Slider | `SliderHorizontalHeight=32`; `SliderHorizontalThumbWidth/Height=18`; inner thumb 12Ã—12, hover scale `1.167` (to ~14), pressed scale `0.71` (to ~10); `SliderThumbCornerRadius=10`; `SliderTrackCornerRadius=2`; pre/post content margins 14 |
| ComboBox | `ComboBoxMinHeight=32`; `ComboBoxThemeMinWidth=64`; padding `12,5,0,7`; editable padding `11,5,38,6`; max dropdown height 504; popup min width 80; item padding `11,5,11,7`; item radius 3; selection pill 3Ã—16 radius 1.5 |
| RatingControl | glyph rendering font size 32; item spacing 8; caption top margin `-12.5` |
| TextBox/PasswordBox/AutoSuggestBox | `TextControlThemeMinHeight=32`; `TextControlThemeMinWidth=64`; border thickness 1; focused border thickness `1,1,1,2` in normal themes; header top margin `0,0,0,8`; left header margin `0,5,32,0`; max left header width 296 |
| NumberBox | `NumberBoxMinWidth=120`; inline spin-button border `0,1,1,1`; popup shadow depth 16; popup horizontal/vertical offsets `-21`/`-27` |
| NavigationView | compact pane 48; item min height 36; icon column/box width 40; selection indicator 3Ã—16 radius 2; auto-suggest area height 40; item button margin `4,2`; content grid corner `8,0,0,0`; pane overlay shadow depth 16 |
| TabView | item min height 32, min width 100, max width 240; header font 12; header padding `8,3,4,3`; close target 32Ã—24 with 16 px glyph box; add button 32Ã—24; shadow depth 16 |
| BreadcrumbBar | item text line height 20; current item padding `1,3` in template |
| SelectorBar | item spacing 8; pill width 4, height 3; icon scale 0.8 |
| PipsPager | normal pip glyph 4, selected pip glyph 6; navigation buttons 24Ã—24; pip button logical sizes include 20Ã—12 / orientation-specific 12Ã—24 |
| InfoBar | min height 48; icon font 16; close button 38; close glyph 16; content root padding `16,0,0,0`; action min width 96, min height 24, padding `8,0,8,1`, radius 2 |
| ProgressBar | min/fill height 3; track height 1; fill radius 1.5; track radius 0.5 |
| ProgressRing | stroke thickness 4 |
| ListView | item min height 40; item corner radius 4; checkbox glyph box radius 3; selection indicator radius 1.5 |
| TreeView | item min height 28; multi-select checkbox min height 28 |
| Expander | min height 48; header padding `16,0,0,0`; content padding 16; chevron button 32; chevron glyph 12; chevron margin `20,0,8,0` |
| CommandBar | compact height 40 (`AppBarThemeCompactHeight`); minimal height 24; normal AppBar min height 56; overflow presenter margin `0,4,0,4` |
| Calendar/Date/Time pickers | `DatePickerThemeMinWidth=296`, max 456; `TimePickerThemeMinWidth=242`, max 456; picker flyout item height 40; highlight height 40; accept/dismiss host height 41; host padding `0,3,0,6` |
| ColorPicker | vertical orientation min 312Ã—312; max 392Ã—392; slider inner thumb 10Ã—10; slider corner radius 6; horizontal-orientation text-input margin 122 |
| ContentDialog | min width 320; max width 548; min height 184; max height 756; title max height 56; buttons min width 130, max width 202, height/min height 32 |
| Flyout | min width 96, max width 456; min height 40, max height 758; content padding `16,15,16,17` |
| MenuFlyoutItem | margin `4,2,4,2`; padding `11,8,11,9`; narrow padding `11,4,11,5`; chevron margin `24,0,0,-1` |
| TeachingTip | min width 320, max width 336; min height 40, max height 520; border thickness 1; content margin 12; alternate close button 40; button panel top margin 12 |
| ToolTip | max width 320; border padding `9,6,9,8`; elevation depth 16 |

## Motion timings and easing

`generic.xaml` tokenizes these durations as strings:

| Resource | Exact value | Milliseconds |
|---|---:|---:|
| `ControlFasterAnimationDuration` | `00:00:00.083` | 83 |
| `ControlFastAnimationDuration` | `00:00:00.167` | 167 |
| `ControlFastAnimationAfterDuration` | `00:00:00.168` | 168 |
| `ControlNormalAnimationDuration` | `00:00:00.250` | 250 |

There is no `ControlSlowAnimationDuration` resource in this WinUI build. Longer popup sequences use literal key times such as 240 ms, 333 ms, 467 ms, and 500 ms where needed.

| Curve | Exact cubic BÃ©zier / KeySpline | Use |
|---|---|---|
| Fast out, slow in | `cubic-bezier(0,0,0,1)` / KeySpline `0,0,0,1` | entering/arriving motion; resource `ControlFastOutSlowInKeySpline` |
| Slow out, fast in | `cubic-bezier(1,0,1,1)` / KeySpline `1,0,1,1` | exiting motion |
| Linear | KeySpline `1,1,0,1` or direct linear keyframes | opacity/brush transitions and specialized sequences |

Important control-specific examples found in the shipped templates:

- Button `BrushTransition` duration: 83 ms.
- ToggleSwitch knob grow/fade: 83 ms with `ControlFastOutSlowInKeySpline`.
- Slider thumb return to normal: 167 ms; pointer-over/pressed size changes: 250 ms.
- ComboBox/flyout overlay opening opacity: 250 ms; closing opacity: 167 ms.
- CommandBar overlay opening: 250 ms; closing: 167 ms.

## Capture inventory

The automated capture mode is:

```powershell
dotnet run --project reference/winui3-northstar/WinUI3NorthStar.csproj -- --capture "C:\Users\Coobyk\Projects\winui-rune\reference\winui3-northstar\captures"
```

Verified nonblank, crisp PNGs:

- `captures/basic_input_light.png`
- `captures/basic_input_dark.png`
- `captures/text_inputs_light.png`
- `captures/text_inputs_dark.png`
- `captures/navigation_status_light.png`
- `captures/navigation_status_dark.png`
- `captures/collections_layout_light.png`
- `captures/collections_layout_dark.png`

High-contrast capture was not forced because WinUI desktop applications do not expose a supported per-window `RequestedTheme=HighContrast` override; high contrast is an OS mode whose effective values are user/system dependent. The high-contrast mappings above are therefore the correct implementation reference.


