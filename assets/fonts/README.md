# App fonts

The app expects its first font here:

    assets/fonts/OpenSans_SemiCondensed-SemiBold.ttf

It is Open Sans, SemiCondensed width, SemiBold weight. The font is licensed under the SIL Open Font License (OFL).

Get it from Google Fonts: family "Open Sans", style SemiCondensed SemiBold
(<https://fonts.google.com/specimen/Open+Sans>). Download the family and take the static
`OpenSans_SemiCondensed-SemiBold.ttf` from the archive.

The font is committed here together with its license (`OFL.txt`, from the official Open Sans repository).
Source: the static file from the Google Fonts "Open Sans" download bundle (version 196805,
sha256 `d4baec1280b3c9be62f48abfd8acfd09a04958d663d316d16c4e567a32440828`).

`build.rs` detects the file: with the file present it is embedded and becomes the first
`Proportional` font; without it the app builds and runs with egui's built-in fonts. After adding or removing the
file, `cargo build` picks the change up automatically.

## The fonts to choose from

THEMES has a choice of fonts (`src/fonts.rs`, `NAMES`). They are the static files of the Google Fonts repository
(<https://github.com/google/fonts>, `ofl/`), unchanged, each under the SIL Open Font License 1.1:

| In the app | File | License |
|---|---|---|
| Studio | `BarlowSemiCondensed-SemiBold.ttf` | `OFL-Barlow.txt` |
| Digital | `ChakraPetch-SemiBold.ttf` | `OFL-ChakraPetch.txt` |
| Tech | `Rajdhani-Bold.ttf` | `OFL-Rajdhani.txt` |
