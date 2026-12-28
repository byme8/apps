use std::time::Duration;

use tauri::Url;
use ureq::http::{HeaderMap, Response};
use ureq::{Agent, Body};

use super::{Site, is_local, named};

const CONNECT: Duration = Duration::from_secs(2);
const ANSWER: Duration = Duration::from_secs(30);
const MOST_REDIRECTS: usize = 5;

#[derive(Debug, PartialEq, Eq)]
pub enum Checked {
    Shown,
    Refused(String),
}

fn agent() -> Agent {
    let config = Agent::config_builder()
        .proxy(None)
        .max_redirects(0)
        .max_redirects_will_error(false)
        .http_status_as_error(false)
        .timeout_connect(Some(CONNECT))
        .timeout_recv_response(Some(ANSWER))
        .timeout_global(Some(CONNECT + ANSWER));
    config.build().new_agent()
}

fn ask(agent: &Agent, url: &Url) -> Option<Response<Body>> {
    let mut address = url.clone();
    address.set_fragment(None);
    let asked = agent
        .get(address.as_str())
        .header("Accept", "text/html")
        .header("Sec-Fetch-Dest", "iframe");
    asked.call().ok()
}

fn values(headers: &HeaderMap, name: &str) -> Vec<String> {
    let values = headers.get_all(name).iter();
    let values = values.filter_map(|value| value.to_str().ok());
    values
        .flat_map(|value| value.split(','))
        .map(|value| value.trim().to_ascii_lowercase())
        .collect()
}

fn names_ancestors(headers: &HeaderMap) -> bool {
    let policies = values(headers, "Content-Security-Policy");
    let mut directives = policies.iter().flat_map(|policy| policy.split(';'));
    directives.any(|directive| directive.split_whitespace().next() == Some("frame-ancestors"))
}

fn forbids(headers: &HeaderMap) -> bool {
    if names_ancestors(headers) {
        return true;
    }
    let mut known = values(headers, "X-Frame-Options");
    known.retain(|value| matches!(value.as_str(), "deny" | "sameorigin" | "allowall"));
    known.sort();
    known.dedup();
    !matches!(&known[..], [] | [_]) || known.first().is_some_and(|value| value != "allowall")
}

fn next(url: &Url, answer: &Response<Body>) -> Option<Url> {
    if !matches!(answer.status().as_u16(), 301 | 302 | 303 | 307 | 308) {
        return None;
    }
    let to = answer.headers().get("Location")?.to_str().ok()?;
    url.join(to).ok()
}

pub fn check(site: &Site) -> Checked {
    let agent = agent();
    let name = site.name();
    let mut url = site.0.clone();
    for _ in 0..=MOST_REDIRECTS {
        let Some(answer) = ask(&agent, &url) else {
            break;
        };
        match next(&url, &answer) {
            Some(to) if is_local(&to) => url = to,
            Some(to) => {
                let to = named(&to);
                return Checked::Refused(format!(
                    "{name} leads to {to}, which is not a local site"
                ));
            }
            None if forbids(answer.headers()) => {
                return Checked::Refused(format!("{name} does not allow itself to be shown here"));
            }
            None => return Checked::Shown,
        }
    }
    Checked::Refused(format!("{name} does not answer"))
}
