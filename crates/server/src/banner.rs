//! Startup banner printed in the terminal when the server starts.
//!
//! Draws the Pixagency logo (the pixel "P") with block characters, next to
//! the version and the addresses to use. Colours are used only when the
//! output is a terminal, `NO_COLOR` is not set and `TERM` is not `dumb`;
//! `PIXAGENCY_BANNER=off` disables the banner entirely. The block characters
//! assume a UTF-8 output, the norm for terminals and `docker logs`.

use std::ffi::OsStr;
use std::fmt::Write as _;
use std::net::SocketAddr;

/// Pixel grid of the logo: `#` = letter, `A` = accent, `.` = empty.
///
/// Copy of the grid of `tools/gen_logo.py`, the source of truth for the logo:
/// change both together.
const LOGO: [&str; 7] = [
    "#####..", "##AA##.", "##AA##.", "#####..", "##.....", "##.....", "##...A.",
];

/// Accent colour of the logo (#F5C518) as a 24-bit ANSI foreground.
const ACCENT: &str = "\x1b[38;2;245;197;24m";
/// Paper colour of the logo (#F4F5F7) as a 24-bit ANSI foreground.
const PAPER: &str = "\x1b[38;2;244;245;247m";
/// ANSI bold.
const BOLD: &str = "\x1b[1m";
/// ANSI faint text, for secondary information.
const DIM: &str = "\x1b[2m";
/// Resets every ANSI attribute.
const RESET: &str = "\x1b[0m";

/// What the banner shows about the running server.
#[derive(Debug, Clone, Copy)]
pub(crate) struct BannerInfo {
    /// Version of the server (`CARGO_PKG_VERSION`).
    pub(crate) version: &'static str,
    /// Address the HTTP server is bound to.
    pub(crate) addr: SocketAddr,
    /// Whether the write routes require a bearer token.
    pub(crate) token_required: bool,
}

/// How the banner is rendered.
///
/// Implements the **Strategy** pattern: the same content is drawn either with
/// ANSI colours (interactive terminal) or as plain text (logs, `docker logs`,
/// `NO_COLOR`), the choice being made once by [`Style::detect`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Style {
    /// Plain characters only; accent pixels are drawn with a lighter block.
    Plain,
    /// 24-bit ANSI colours.
    Ansi,
}

impl Style {
    /// Chooses colours only for an interactive terminal without `NO_COLOR`
    /// (see <https://no-color.org>) and whose `TERM` is not `dumb`.
    ///
    /// Takes raw OS strings: a non-Unicode `NO_COLOR` still disables colours.
    pub(crate) fn detect(
        is_terminal: bool,
        no_color: Option<&OsStr>,
        term: Option<&OsStr>,
    ) -> Self {
        let colors_disabled = no_color.is_some_and(|value| !value.is_empty());
        let dumb_terminal = term.is_some_and(|value| value == "dumb");
        if is_terminal && !colors_disabled && !dumb_terminal {
            Self::Ansi
        } else {
            Self::Plain
        }
    }

    /// Wraps `text` in an ANSI attribute, or returns it unchanged in plain style.
    fn paint(self, code: &str, text: &str) -> String {
        match self {
            Self::Ansi => format!("{code}{text}{RESET}"),
            Self::Plain => text.to_owned(),
        }
    }

    /// Draws one logo cell, two characters wide so the pixels look square.
    fn cell(self, cell: u8) -> String {
        match (cell, self) {
            (b'#', _) => self.paint(PAPER, "██"),
            (b'A', Self::Ansi) => self.paint(ACCENT, "██"),
            // Without colours, a lighter block keeps the eye visible.
            (b'A', Self::Plain) => "░░".to_owned(),
            _ => "  ".to_owned(),
        }
    }
}

/// Tells whether the banner is enabled by `PIXAGENCY_BANNER`.
///
/// Enabled by default; `0`, `false`, `off` or `no` (any case) disable it.
pub(crate) fn enabled(setting: Option<&str>) -> bool {
    !setting.is_some_and(|value| {
        matches!(
            value.trim().to_ascii_lowercase().as_str(),
            "0" | "false" | "off" | "no"
        )
    })
}

/// Renders the banner: the logo on the left, the server information on the right.
pub(crate) fn render(info: &BannerInfo, style: Style) -> String {
    let url = if info.addr.ip().is_unspecified() {
        // 0.0.0.0 is not an address a browser can open: suggest localhost.
        format!(
            "http://localhost:{} {}",
            info.addr.port(),
            style.paint(DIM, &format!("(listening on {})", info.addr))
        )
    } else {
        format!("http://{}", info.addr)
    };
    let auth = if info.token_required {
        style.paint(DIM, "bearer token required")
    } else {
        style.paint(ACCENT, "no token: open to anyone")
    };
    // Typed with the logo height: adding or removing a line fails to compile
    // instead of being silently cut by `zip`.
    let side: [String; LOGO.len()] = [
        String::new(),
        format!(
            "{} {}",
            style.paint(BOLD, "pixagency"),
            style.paint(DIM, &format!("v{}", info.version))
        ),
        style.paint(DIM, "Claude session monitor"),
        String::new(),
        format!("{}  {url}", style.paint(DIM, "web UI")),
        format!("{}   POST /api/hooks · {auth}", style.paint(DIM, "hooks")),
        String::new(),
    ];

    let mut out = String::from("\n");
    for (row, text) in LOGO.iter().zip(side) {
        let pixels: String = row.bytes().map(|cell| style.cell(cell)).collect();
        let line = format!("  {pixels}    {text}");
        // Writing to a String cannot fail.
        let _ = writeln!(out, "{}", line.trim_end());
    }
    out.push('\n');
    out
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn info(addr: &str, token_required: bool) -> BannerInfo {
        BannerInfo {
            version: "1.2.3",
            addr: addr.parse().unwrap(),
            token_required,
        }
    }

    #[test]
    fn plain_banner_has_no_escape_codes_and_shows_the_essentials() {
        let text = render(&info("0.0.0.0:8080", false), Style::Plain);
        assert!(!text.contains('\x1b'));
        assert!(text.contains("pixagency v1.2.3"));
        assert!(text.contains("http://localhost:8080 (listening on 0.0.0.0:8080)"));
        assert!(text.contains("no token: open to anyone"));
        // Seven logo rows, framed by blank lines.
        assert_eq!(text.lines().count(), 9);
        assert!(
            text.contains("░░"),
            "accent pixels stay visible without colours"
        );
    }

    #[test]
    fn specific_address_and_token_are_reported() {
        let text = render(&info("192.168.1.10:9000", true), Style::Plain);
        assert!(text.contains("http://192.168.1.10:9000"));
        assert!(text.contains("bearer token required"));
    }

    #[test]
    fn ipv6_addresses_are_shown_as_urls() {
        let any = render(&info("[::]:8080", true), Style::Plain);
        assert!(any.contains("http://localhost:8080 (listening on [::]:8080)"));
        let loopback = render(&info("[::1]:8080", true), Style::Plain);
        assert!(loopback.contains("http://[::1]:8080"));
    }

    #[test]
    fn ansi_banner_colours_the_logo() {
        let text = render(&info("0.0.0.0:8080", true), Style::Ansi);
        assert!(text.contains(ACCENT));
        assert!(!text.contains("░░"));
    }

    #[test]
    fn colours_only_on_a_capable_terminal_without_no_color() {
        let os = |value| Some(OsStr::new(value));
        assert_eq!(Style::detect(true, None, os("xterm-256color")), Style::Ansi);
        assert_eq!(Style::detect(true, os(""), None), Style::Ansi);
        assert_eq!(Style::detect(true, os("1"), None), Style::Plain);
        assert_eq!(Style::detect(true, None, os("dumb")), Style::Plain);
        assert_eq!(Style::detect(false, None, None), Style::Plain);
    }

    #[test]
    fn banner_can_be_switched_off() {
        assert!(enabled(None));
        assert!(enabled(Some("on")));
        for off in ["0", "false", "OFF", " no "] {
            assert!(!enabled(Some(off)), "{off}");
        }
    }
}
