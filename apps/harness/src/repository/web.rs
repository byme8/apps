const SCHEMES: [&str; 4] = ["https", "http", "ssh", "git"];
const GITHUB: &str = "github.com";
const NAMED: [(&str, &str); 3] = [
    (GITHUB, "GitHub"),
    ("gitlab.com", "GitLab"),
    ("bitbucket.org", "Bitbucket"),
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WebPage {
    pub site: String,
    pub url: String,
    pub is_github: bool,
}

fn host_of(authority: &str) -> &str {
    let host = authority.rsplit('@').next().unwrap_or(authority);
    host.split(':').next().unwrap_or(host)
}

fn place(remote: &str) -> Option<(&str, &str)> {
    if let Some((scheme, rest)) = remote.split_once("://") {
        let (authority, path) = rest.split_once('/')?;
        return SCHEMES
            .contains(&scheme)
            .then(|| (host_of(authority), path));
    }
    let (authority, path) = remote.split_once(':')?;
    Some((host_of(authority), path))
}

fn is_plain(text: &str) -> bool {
    let is_allowed = |c: char| c.is_ascii_alphanumeric() || "-_./~".contains(c);
    !text.is_empty() && text.chars().all(is_allowed)
}

pub fn page(remote: &str, branch: Option<&str>) -> Option<WebPage> {
    let (host, path) = place(remote)?;
    let path = path.trim_matches('/');
    let path = path.strip_suffix(".git").unwrap_or(path);
    let host = host.to_ascii_lowercase();
    if !host.contains('.') || !is_plain(&host) || !is_plain(path) {
        return None;
    }
    let is_github = host == GITHUB;
    let tree = branch
        .filter(|branch| is_github && is_plain(branch))
        .map(|branch| format!("/tree/{branch}"))
        .unwrap_or_default();
    let site = NAMED
        .iter()
        .find(|(known, _)| *known == host)
        .map_or_else(|| host.clone(), |(_, name)| (*name).to_string());
    Some(WebPage {
        site,
        url: format!("https://{host}/{path}{tree}"),
        is_github,
    })
}
