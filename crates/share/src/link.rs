// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! An invitation: where the hub is, which certificate is its, and a code that
//! works once. All of it is in one link, so that nothing has to be typed in.
//! There is one to join a workbook, and one to bring a new workbook to a hub.

use std::fmt;
use std::str::FromStr;

/// What a link begins with. The system hands such links to the program.
pub const SCHEME: &str = "nucleus-workbook://";

/// What a link is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum For {
    /// Joining a workbook.
    Join,
    /// Sharing one of one's own at the hub.
    Share,
}

/// An invitation.
#[derive(Clone, PartialEq, Eq)]
pub struct Link {
    /// What it is for.
    pub what: For,
    /// Where the hub may be found, the likeliest first: names or addresses, with their ports.
    pub at: Vec<(String, u16)>,
    /// The SHA-256 of the hub's certificate.
    pub fingerprint: [u8; 32],
    /// Lets one device in, once.
    pub code: [u8; 16],
}

/// Without the code, which is a secret.
impl fmt::Debug for Link {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Link").field("at", &self.at).finish_non_exhaustive()
    }
}

/// `b` as two digits for each byte.
pub fn hex(b: &[u8]) -> String {
    b.iter().map(|b| format!("{b:02x}")).collect()
}

/// The bytes [`hex`] wrote.
pub fn unhex(s: &str) -> Option<Vec<u8>> {
    if !s.len().is_multiple_of(2) || !s.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).ok()).collect()
}

impl fmt::Display for Link {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let at: Vec<String> = self
            .at
            .iter()
            .map(|(host, port)| match host.contains(':') {
                true => format!("[{host}]:{port}"),
                false => format!("{host}:{port}"),
            })
            .collect();
        let what = match self.what {
            For::Join => "join",
            For::Share => "share",
        };
        write!(f, "{SCHEME}{what}/{}/{}/{}", at.join(","), hex(&self.fingerprint), hex(&self.code))
    }
}

/// A place as it is written in a link: `name:port`, `[address]:port`.
fn place(s: &str) -> Option<(String, u16)> {
    let (host, port) = s.rsplit_once(':')?;
    let port = port.parse().ok().filter(|p| *p != 0)?;
    let bare = host.strip_prefix('[').and_then(|h| h.strip_suffix(']'));
    let good = |h: &str| !h.is_empty() && h.len() <= 253;
    let host = match bare {
        Some(h) => h.parse::<std::net::Ipv6Addr>().ok()?.to_string(),
        None if good(host) && host.bytes().all(|b| b.is_ascii_alphanumeric() || b"-.".contains(&b)) => {
            host.to_owned()
        }
        None => return None,
    };
    Some((host, port))
}

impl FromStr for Link {
    type Err = ();

    /// As it was copied: with spaces around it, or broken by a mail program.
    fn from_str(s: &str) -> Result<Self, ()> {
        let s: String = s.chars().filter(|c| !c.is_whitespace()).collect();
        let rest = s.strip_prefix(SCHEME).ok_or(())?;
        let parts: Vec<&str> = rest.trim_end_matches('/').split('/').collect();
        let [what, at, fingerprint, code] = parts[..] else { return Err(()) };
        let what = match what {
            "join" => For::Join,
            "share" => For::Share,
            _ => return Err(()),
        };
        let at: Vec<_> = at.split(',').map(place).collect::<Option<_>>().ok_or(())?;
        let bytes = |s: &str| unhex(s).ok_or(());
        Ok(Self {
            what,
            at,
            fingerprint: bytes(fingerprint)?.try_into().map_err(|_| ())?,
            code: bytes(code)?.try_into().map_err(|_| ())?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_link_is_read_as_it_was_written() {
        let link = Link {
            what: For::Join,
            at: vec![("192.168.0.10".into(), 7474), ("fe80::1".into(), 7474), ("office.example".into(), 1)],
            fingerprint: [0xab; 32],
            code: [7; 16],
        };
        let text = link.to_string();
        assert!(
            text.starts_with(
                "nucleus-workbook://join/192.168.0.10:7474,[fe80::1]:7474,office.example:1/abab"
            )
        );
        assert_eq!(text.parse(), Ok(link.clone()));
        assert_eq!(format!("  {}\n{} ", &text[..90], &text[90..]).parse(), Ok(link.clone()));
        assert!(!format!("{link:?}").contains("0707"));
        for bad in [
            "",
            "https://example.com",
            &text[..text.len() - 1],
            &text.replace(":7474", ":0"),
            &text.replace("office", "of%20fice"),
            &text.replace("/abab", "/xyab"),
            &text.replace("[fe80::1]", "fe80::1"),
            &text.replace("join", "jump"),
        ] {
            assert_eq!(bad.parse::<Link>(), Err(()), "{bad}");
        }
    }
}
