# design-lab-slint

Design-language visualiser in [Slint](https://slint.dev), with real backdrop blur and the native window backdrops of Windows and macOS. [design-lab-iced](../design-lab-iced) and [design-lab-tauri](../design-lab-tauri) are the same app in other toolkits. Moved here from `axion-heip/examples/glass-prototype`.

## Quick start

```sh
cargo run
```

## Styles

- **Glass (10):** ultra-thin, thin, regular, thick, forced dark, forced light, clear, frosted, tinted, neon.
- **Other design languages (7):** neumorphic, brutalist, brutal pop, flat, material elevation, clay, terminal.
- **Native desktop (4):** macOS window, macOS sidebar, Windows 11 (Mica) and Windows acrylic, with traffic-light or caption-button chrome in the preview.
- **Live sliders** for the same values as design-lab-iced, plus the backdrop blur. Toggling dark/light keeps the sliders you moved. "Reset to preset" discards slider edits.
- **Saved styles:** name the live style to keep it for the next session.
- **Backdrops:** cards, orbs, stripes (animated), solid and native. Non-glass presets switch to solid automatically.
- **Native backdrop:** what the operating system draws behind the window. The app starts with it where there is one.
  - Windows: Mica, then Acrylic, then blur-behind, whichever works first.
  - macOS: vibrancy, with the sidebar material.
  - Linux: none.

## Saving and exporting

Saved styles are in `design-lab-slint/styles.json` under `%APPDATA%` (Windows), `~/Library/Application Support` (macOS) or `$XDG_CONFIG_HOME`, by default `~/.config` (Linux). Each of the three apps has its own file. A file that is damaged or from a newer version is not loaded, and is copied to `.bak` before a new one is written.

**Copy as Slint** gives a `Surface` component for any app with Slint 1.19 or newer. **CSS** and **JSON** give the same style for use elsewhere.

## Contrast

The preview shows the WCAG contrast ratio of its text, at its lowest over the colours of the current backdrop. With blur it also counts even mixes of two of those colours. A Slint drop shadow shows through a translucent fill, so that is counted too. Over the native backdrop the colours are unknown and nothing is measured.

## Layout

- `ui/`: the window. `look.slint` has the types it gets its styles in.
- `src/app.rs`: connects the window to the state.
- `src/model.rs` and `src/styles.rs`: the presets, state and saved styles, ported from design-lab-iced. They are the same files in design-lab-tauri, so change both together.
- `src/toolkit.rs`: what differs from design-lab-tauri, and the Slint export.
- `src/platform/`: the native backdrop for each operating system.

## Testing

```sh
cargo clippy --all-targets -- -D warnings
cargo test
```

## License

Apache-2.0. See [LICENSE](LICENSE). Slint is a dependency with its own licence terms.
