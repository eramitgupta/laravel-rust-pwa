//! The manifest's keyword values, such as `display` and an icon's `purpose`.

use std::fmt;

/// Defines a keyword enum: its manifest values, `as_str`, `Display` and a case-insensitive
/// `FromStr`, which environment variables use.
macro_rules! keywords {
    (
        $(#[$meta:meta])*
        pub enum $name:ident {
            $( $(#[$variant_meta:meta])* $variant:ident = $value:literal, )+
        }
    ) => {
        $(#[$meta])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum $name {
            $( $(#[$variant_meta])* $variant, )+
        }

        impl $name {
            /// Every value, in order.
            pub const ALL: &'static [Self] = &[$(Self::$variant),+];

            /// The value in the manifest.
            #[must_use]
            pub const fn as_str(self) -> &'static str {
                match self {
                    $( Self::$variant => $value, )+
                }
            }
        }

        impl ::std::fmt::Display for $name {
            fn fmt(&self, formatter: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                formatter.write_str(self.as_str())
            }
        }

        impl ::std::str::FromStr for $name {
            type Err = ParseValueError;

            fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
                Self::ALL
                    .iter()
                    .copied()
                    .find(|keyword| keyword.as_str().eq_ignore_ascii_case(value.trim()))
                    .ok_or(ParseValueError {
                        expected: &[$($value),+],
                    })
            }
        }
    };
}

keywords! {
    /// How the installed app is shown: the manifest's `display`.
    #[derive(Default)]
    pub enum DisplayMode {
        /// The whole screen, without any browser interface.
        Fullscreen = "fullscreen",
        /// A window of its own, like a native app.
        #[default]
        Standalone = "standalone",
        /// A window of its own, with a few browser controls such as back and reload.
        MinimalUi = "minimal-ui",
        /// A browser tab.
        Browser = "browser",
    }
}

keywords! {
    /// A display mode to try before `display`: an item of the manifest's `display_override`.
    pub enum DisplayOverride {
        /// The app draws into the title bar area of its desktop window.
        WindowControlsOverlay = "window-controls-overlay",
        /// A desktop window with tabs.
        Tabbed = "tabbed",
        /// The whole screen, without any browser interface.
        Fullscreen = "fullscreen",
        /// A window of its own, like a native app.
        Standalone = "standalone",
        /// A window of its own, with a few browser controls.
        MinimalUi = "minimal-ui",
        /// A browser tab.
        Browser = "browser",
    }
}

impl From<DisplayMode> for DisplayOverride {
    fn from(mode: DisplayMode) -> Self {
        match mode {
            DisplayMode::Fullscreen => Self::Fullscreen,
            DisplayMode::Standalone => Self::Standalone,
            DisplayMode::MinimalUi => Self::MinimalUi,
            DisplayMode::Browser => Self::Browser,
        }
    }
}

keywords! {
    /// The installed app's screen orientation: the manifest's `orientation`.
    pub enum Orientation {
        /// Any orientation.
        Any = "any",
        /// The device's natural orientation.
        Natural = "natural",
        /// Either landscape orientation.
        Landscape = "landscape",
        /// The primary landscape orientation.
        LandscapePrimary = "landscape-primary",
        /// The secondary landscape orientation.
        LandscapeSecondary = "landscape-secondary",
        /// Either portrait orientation.
        Portrait = "portrait",
        /// The primary portrait orientation.
        PortraitPrimary = "portrait-primary",
        /// The secondary portrait orientation.
        PortraitSecondary = "portrait-secondary",
    }
}

keywords! {
    /// The direction of the manifest's text: its `dir`.
    pub enum TextDirection {
        /// Left to right.
        Ltr = "ltr",
        /// Right to left.
        Rtl = "rtl",
        /// Decided by the text.
        Auto = "auto",
    }
}

keywords! {
    /// How platforms may use an icon: its `purpose`.
    #[derive(Default)]
    pub enum IconPurpose {
        /// Shown as it is.
        #[default]
        Any = "any",
        /// Has a safe zone, the middle 80%, so platforms may crop it to a circle or a rounded
        /// square.
        Maskable = "maskable",
        /// A single color with transparency, which platforms may tint.
        Monochrome = "monochrome",
    }
}

keywords! {
    /// The screens a screenshot is for: its `form_factor`.
    pub enum FormFactor {
        /// Desktops and tablets in landscape, for Chrome's richer install dialog on desktop.
        Wide = "wide",
        /// Phones, for Chrome's richer install dialog on Android.
        Narrow = "narrow",
    }
}

/// The error for a keyword that isn't one of its type's values, such as a `PWA_DISPLAY` of
/// `window`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ParseValueError {
    expected: &'static [&'static str],
}

impl fmt::Display for ParseValueError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("expected ")?;
        for (index, value) in self.expected.iter().enumerate() {
            let separator = match index {
                0 => "",
                index if index + 1 == self.expected.len() => " or ",
                _ => ", ",
            };
            write!(formatter, "{separator}`{value}`")?;
        }
        Ok(())
    }
}

impl std::error::Error for ParseValueError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_keywords_in_any_case() {
        assert_eq!("standalone".parse(), Ok(DisplayMode::Standalone));
        assert_eq!(" Minimal-UI ".parse(), Ok(DisplayMode::MinimalUi));
        assert_eq!(
            "window-controls-overlay".parse(),
            Ok(DisplayOverride::WindowControlsOverlay)
        );
        assert_eq!("PORTRAIT-PRIMARY".parse(), Ok(Orientation::PortraitPrimary));
        assert_eq!("rtl".parse(), Ok(TextDirection::Rtl));
        assert_eq!("monochrome".parse(), Ok(IconPurpose::Monochrome));
        assert_eq!("narrow".parse(), Ok(FormFactor::Narrow));
        assert_eq!(DisplayMode::default(), DisplayMode::Standalone);
        assert_eq!(IconPurpose::default(), IconPurpose::Any);
        assert_eq!(DisplayOverride::from(DisplayMode::Browser), DisplayOverride::Browser);
    }

    #[test]
    fn writes_the_manifest_values() {
        assert_eq!(DisplayMode::MinimalUi.to_string(), "minimal-ui");
        assert_eq!(DisplayOverride::Tabbed.as_str(), "tabbed");
        assert_eq!(Orientation::LandscapeSecondary.as_str(), "landscape-secondary");
        assert_eq!(TextDirection::Auto.as_str(), "auto");
        assert_eq!(FormFactor::Wide.as_str(), "wide");
    }

    #[test]
    fn explains_an_unknown_keyword() {
        let error = "window".parse::<DisplayMode>().unwrap_err();
        assert_eq!(
            error.to_string(),
            "expected `fullscreen`, `standalone`, `minimal-ui` or `browser`"
        );
        assert_eq!(
            "up".parse::<TextDirection>().unwrap_err().to_string(),
            "expected `ltr`, `rtl` or `auto`"
        );
    }
}
