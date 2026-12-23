use nsh_core::{Prop, Style, StyleValue, element::TsTypes, js::host::HostProps};

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rustc-check-cfg=cfg(nsh_has_macos_backdrop)");
    println!("cargo:rustc-check-cfg=cfg(nsh_has_windows_backdrop)");
    println!("cargo:rustc-check-cfg=cfg(nsh_has_glass_tint)");
    println!("cargo:rustc-check-cfg=cfg(nsh_has_glass_interactive)");
    println!("cargo:rustc-check-cfg=cfg(nsh_has_accent_color)");
    println!("cargo:rustc-check-cfg=cfg(nsh_has_window_controls)");
    println!("cargo:rustc-check-cfg=cfg(nsh_has_web_element)");
    println!("cargo:rustc-check-cfg=cfg(nsh_has_focus_routes)");
    println!("cargo:rustc-check-cfg=cfg(nsh_has_tizen)");
    println!("cargo:rustc-check-cfg=cfg(nsh_has_accessibility_description)");
    println!("cargo:rustc-check-cfg=cfg(nsh_has_scrollbar_inset)");
    println!("cargo:rustc-check-cfg=cfg(nsh_has_smooth_wheel)");
    println!("cargo:rustc-check-cfg=cfg(nsh_has_fading_edge)");
    println!("cargo:rustc-check-cfg=cfg(nsh_has_header_shadow_visible)");
    println!("cargo:rustc-check-cfg=cfg(nsh_has_header_background_on_scroll)");
    println!("cargo:rustc-check-cfg=cfg(nsh_has_header_title_align)");
    println!("cargo:rustc-check-cfg=cfg(nsh_has_select_text_on_focus)");
    println!("cargo:rustc-check-cfg=cfg(nsh_has_paste_max_size)");
    println!("cargo:rustc-check-cfg=cfg(nsh_has_clip_path)");
    println!("cargo:rustc-check-cfg=cfg(nsh_has_clip_polygon)");
    println!("cargo:rustc-check-cfg=cfg(nsh_has_font_variations)");
    println!("cargo:rustc-check-cfg=cfg(nsh_has_pan_edge)");
    println!("cargo:rustc-check-cfg=cfg(nsh_has_allow_origin)");
    println!("cargo:rustc-check-cfg=cfg(nsh_has_webview_zoomable)");
    println!("cargo:rustc-check-cfg=cfg(nsh_has_linear_color)");
    println!("cargo:rustc-check-cfg=cfg(nsh_has_base_look)");
    println!("cargo:rustc-check-cfg=cfg(nsh_has_resolved_tokens)");
    println!("cargo:rustc-check-cfg=cfg(nsh_has_text_box_trim)");

    // The checker must still compile against NSH checkouts predating these
    // fields, so detect the public API before referring to their Rust fields.
    let mut specs = Vec::new();
    Prop::specs(&mut TsTypes::default(), &mut specs);
    if specs
        .iter()
        .any(|spec| spec.name == "backdrop" && format!("{:?}", spec.platform) == "Macos")
    {
        println!("cargo:rustc-cfg=nsh_has_macos_backdrop");
    }
    if specs
        .iter()
        .any(|spec| spec.name == "backdrop" && format!("{:?}", spec.platform) == "Windows")
        && nsh_core::js::host::declarations().contains("export interface WindowsBackdrop {")
    {
        println!("cargo:rustc-cfg=nsh_has_windows_backdrop");
    }
    if specs.iter().any(|spec| spec.name == "windowControl") {
        println!("cargo:rustc-cfg=nsh_has_window_controls");
    }
    // `preferredFocus` came with views' `autoFocus`, the `nextFocus…`
    // routes and focus groups.
    if specs.iter().any(|spec| spec.name == "preferredFocus") {
        println!("cargo:rustc-cfg=nsh_has_focus_routes");
    }
    // By the platform's name: older checkouts have no `Platform::Web`.
    if specs
        .iter()
        .any(|spec| spec.name == "element" && format!("{:?}", spec.platform) == "Web")
    {
        println!("cargo:rustc-cfg=nsh_has_web_element");
    }
    // `Os::Tizen` has no name to look it up by, so read the checkout's
    // `platform.rs`, the file `nsh-core` above is built from.
    let platform = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../nsh/crates/nsh-core/src/platform.rs"
    );
    println!("cargo:rerun-if-changed={platform}");
    if std::fs::read_to_string(platform).is_ok_and(|source| source.contains("    Tizen,")) {
        println!("cargo:rustc-cfg=nsh_has_tizen");
    }
    // `Color` was its packed `0xRRGGBBAA` before it held linear channels.
    // The fork moved `style.rs` into `nsh-tailwind`, so check both locations.
    let style_paths = [
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../nsh/crates/nsh-core/src/style.rs"
        ),
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../nsh/crates/nsh-tailwind/src/style.rs"
        ),
    ];
    for style in style_paths {
        println!("cargo:rerun-if-changed={style}");
    }
    if style_paths
        .iter()
        .any(|style| std::fs::read_to_string(style).is_ok_and(|source| source.contains("fn from_srgb_u32(")))
    {
        println!("cargo:rustc-cfg=nsh_has_linear_color");
    }
    // `nsh/base`'s theme kept the tokens it was made of before it was a look.
    let theme = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../nsh/crates/nsh-base/src/theme.rs"
    );
    println!("cargo:rerun-if-changed={theme}");
    if std::fs::read_to_string(theme).is_ok_and(|source| source.contains("pub struct BaseLook ")) {
        println!("cargo:rustc-cfg=nsh_has_base_look");
    }
    let token_paths = [
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../nsh/crates/nsh-core/src/element/tokens.rs"
        ),
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../nsh/crates/nsh-tailwind/src/tokens.rs"
        ),
    ];
    for tokens in token_paths {
        println!("cargo:rerun-if-changed={tokens}");
    }
    if token_paths.iter().any(|tokens| {
        std::fs::read_to_string(tokens)
            .is_ok_and(|source| source.contains("pub struct ResolvedTokens"))
    }) {
        println!("cargo:rustc-cfg=nsh_has_resolved_tokens");
    }
    if specs
        .iter()
        .any(|spec| spec.name == "accessibilityDescription")
    {
        println!("cargo:rustc-cfg=nsh_has_accessibility_description");
    }
    if specs.iter().any(|spec| spec.name == "scrollbarInset") {
        println!("cargo:rustc-cfg=nsh_has_scrollbar_inset");
    }
    if specs.iter().any(|spec| spec.name == "smoothWheel") {
        println!("cargo:rustc-cfg=nsh_has_smooth_wheel");
    }
    if specs.iter().any(|spec| spec.name == "fadingEdgeLength") {
        println!("cargo:rustc-cfg=nsh_has_fading_edge");
    }
    if specs.iter().any(|spec| spec.name == "headerShadowVisible") {
        println!("cargo:rustc-cfg=nsh_has_header_shadow_visible");
    }
    if specs
        .iter()
        .any(|spec| spec.name == "headerBackgroundOnScroll")
    {
        println!("cargo:rustc-cfg=nsh_has_header_background_on_scroll");
    }
    if specs.iter().any(|spec| spec.name == "headerTitleAlign") {
        println!("cargo:rustc-cfg=nsh_has_header_title_align");
    }
    if specs.iter().any(|spec| spec.name == "selectTextOnFocus") {
        println!("cargo:rustc-cfg=nsh_has_select_text_on_focus");
    }
    if specs.iter().any(|spec| spec.name == "pasteMaxSize") {
        println!("cargo:rustc-cfg=nsh_has_paste_max_size");
    }
    // `panActivation`'s `direction` and `edge` came with the pan payload's
    // `origin`.
    if nsh_core::js::host::declarations().contains("edge?: PanEdge;") {
        println!("cargo:rustc-cfg=nsh_has_pan_edge");
    }
    if specs.iter().any(|spec| spec.name == "allowOrigin") {
        println!("cargo:rustc-cfg=nsh_has_allow_origin");
    }
    // Scroll views had `zoomable` first: the web view's is its own spec.
    if specs
        .iter()
        .any(|spec| spec.name == "zoomable" && spec.on & nsh_core::js::host::on::WEBVIEW != 0)
    {
        println!("cargo:rustc-cfg=nsh_has_webview_zoomable");
    }
    if Style::default()
        .set("glassTintColor", StyleValue::Str("#ff0000"))
        .is_ok()
    {
        println!("cargo:rustc-cfg=nsh_has_glass_tint");
    }
    if Style::default()
        .set("glassEffect", StyleValue::Str("regular interactive"))
        .is_ok()
    {
        println!("cargo:rustc-cfg=nsh_has_glass_interactive");
    }
    if Style::default()
        .set("accentColor", StyleValue::Str("#ff0000"))
        .is_ok()
    {
        println!("cargo:rustc-cfg=nsh_has_accent_color");
    }
    if Style::default()
        .set("clipPath", StyleValue::Str("inset(1px)"))
        .is_ok()
    {
        println!("cargo:rustc-cfg=nsh_has_clip_path");
    }
    if Style::default()
        .set("textBoxTrim", StyleValue::Str("trim-both"))
        .is_ok()
    {
        println!("cargo:rustc-cfg=nsh_has_text_box_trim");
    }
    // `ClipPath` took the place of a lone `ClipInset` with `polygon()`.
    if Style::default()
        .set("clipPath", StyleValue::Str("polygon(0 0, 1px 0, 0 1px)"))
        .is_ok()
    {
        println!("cargo:rustc-cfg=nsh_has_clip_polygon");
    }
    if Style::default()
        .set("fontVariationSettings", StyleValue::Str("'wdth' 75"))
        .is_ok()
    {
        println!("cargo:rustc-cfg=nsh_has_font_variations");
    }
}
