//! JMAP servers the address's own organization does not vouch for. An address's JMAP server
//! can be named by a DNS record alone, and anyone on the network can answer for DNS, with a
//! server of theirs whose certificate is good for its own name. Such a server is shown by
//! name, and gets no password before the user agreed to it.

use super::{CertificateFix, Problem};
use crate::jmap::Discovered;

/// `jmap::discover`, but for a provider whose servers are known (Yahoo, iCloud) and which
/// has no JMAP: no DNS answer can say otherwise. Fastmail has its own. Network.
pub(in crate::app) fn find_jmap(email: &str) -> anyhow::Result<Option<Discovered>> {
    if crate::discover::known(email).is_some() && !crate::jmap::is_fastmail_address(email) {
        return Ok(None);
    }
    crate::jmap::discover(email)
}

/// The name of the server found for `email`, when it is of another organization than the
/// address: a name under the address's domain, or of its registered domain
/// (`mail::organisation`), is one no one else can have a certificate for.
pub(super) fn foreign_host(found: &Discovered, email: &str) -> Option<String> {
    if found.fastmail {
        return None;
    }
    let host = url::Url::parse(&found.session_url)
        .ok()
        .and_then(|url| url.host_str().map(str::to_ascii_lowercase))
        .unwrap_or_default();
    let domain = domain_of(email);
    let own = !domain.is_empty()
        && (host == domain
            || host
                .strip_suffix(&domain)
                .is_some_and(|rest| rest.ends_with('.'))
            || super::same_organisation(&host, &domain, email));
    (!own).then_some(host)
}

/// The server a sign-in must stop at: `foreign_host`, unless it is the one `agreed` to.
pub(super) fn unagreed_host(
    found: &Discovered,
    email: &str,
    agreed: Option<&str>,
) -> Option<String> {
    foreign_host(found, email).filter(|host| agreed != Some(host.as_str()))
}

/// What the form says of such a server, with the button to agree to it.
pub(super) fn problem(email: &str, host: String) -> Problem {
    let fix = CertificateFix::UseForeignJmap {
        host,
        asked: domain_of(email),
    };
    Problem {
        text: fix.explain("incoming"),
        app_password: None,
        fix: Some(fix),
    }
}

fn domain_of(email: &str) -> String {
    email
        .trim()
        .rsplit_once('@')
        .map_or("", |(_, domain)| domain)
        .trim_end_matches('.')
        .to_ascii_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(url: &str) -> Discovered {
        Discovered {
            foreign: None,
            session_url: url.into(),
            fastmail: false,
        }
    }

    #[test]
    fn a_server_of_another_organization_has_to_be_agreed_to_by_name() {
        let own = [
            ("ana@example.com", "https://example.com/.well-known/jmap"),
            (
                "ana@example.com",
                "https://jmap.example.com:8443/.well-known/jmap",
            ),
            (
                "Ana@Staff.Example.com",
                "https://jmap.example.com/.well-known/jmap",
            ),
            ("ana@office.lan", "https://mail.office.lan/.well-known/jmap"),
        ];
        for (email, url) in own {
            assert_eq!(foreign_host(&at(url), email), None, "{email} {url}");
        }
        let foreign = [
            ("ana@example.com", "jmap.mallory.com"),
            ("ana@example.com", "example.com.mallory.com"),
            ("ana@example.com", "notexample.com"),
            ("ana@example.co.uk", "mallory.co.uk"),
            ("ana@office.lan", "mail.other.lan"),
        ];
        for (email, host) in foreign {
            let found = at(&format!("https://{host}/.well-known/jmap"));
            assert_eq!(unagreed_host(&found, email, None).as_deref(), Some(host));
            assert_eq!(unagreed_host(&found, email, Some(host)), None);
            assert_eq!(
                unagreed_host(&found, email, Some("jmap.agreed.com")).as_deref(),
                Some(host),
                "agreeing to one server is not agreeing to the next"
            );
        }
        let fastmail = Discovered {
            foreign: None,
            session_url: "https://api.fastmail.com/jmap/session".into(),
            fastmail: true,
        };
        assert_eq!(foreign_host(&fastmail, "ana@example.com"), None);
    }

    #[test]
    fn a_provider_with_known_servers_is_not_looked_up() {
        for email in ["ana@yahoo.com", "ana@icloud.com", "ana@gmx.net"] {
            assert!(find_jmap(email).unwrap().is_none(), "{email}");
        }
        let fastmail = find_jmap("ana@fastmail.com").unwrap().unwrap();
        assert!(fastmail.fastmail);
    }
}
