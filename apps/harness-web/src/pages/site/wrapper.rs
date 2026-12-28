use super::Site;
use crate::pages::policy;
use crate::pages::serve::Answer;

const LOCAL: &str = "http://localhost:* http://127.0.0.1:*";
const ANY: &str = "http:";
const STYLE: &str = "html,body{height:100%;margin:0}iframe{display:block;width:100%;height:100%;border:0;background:#fff}";

fn escaped(text: &str) -> String {
    let text = text.replace('&', "&amp;").replace('"', "&quot;");
    text.replace('<', "&lt;").replace('>', "&gt;")
}

fn answer(status: u16, frames: &str, body: String) -> Answer {
    Answer {
        status,
        headers: vec![
            ("Content-Type", "text/html; charset=utf-8".into()),
            ("Content-Security-Policy", policy::of_wrapper(frames)),
            ("Referrer-Policy", "no-referrer".into()),
            ("X-Content-Type-Options", "nosniff".into()),
            ("Cache-Control", "no-store".into()),
        ],
        body: body.into_bytes(),
    }
}

pub fn around(site: Option<&Site>) -> Answer {
    let Some(site) = site else {
        return answer(404, "'none'", String::new());
    };
    let frames = if site.is_numbered_six() { ANY } else { LOCAL };
    let (address, name) = (escaped(site.url()), escaped(&site.name()));
    let frame = format!(
        r#"<iframe sandbox="allow-scripts allow-forms allow-same-origin" src="{address}" title="{name}"></iframe>"#
    );
    let html = format!("<!doctype html><title>{name}</title><style>{STYLE}</style>{frame}");
    answer(200, frames, html)
}

#[cfg(test)]
mod tests {
    use tauri::Url;

    use super::*;

    fn wrapped(url: &str) -> (String, String) {
        let url = Url::parse(url).expect("an address");
        let answer = around(Site::of(&url).as_ref());
        let policy = answer.headers.iter();
        let mut policy = policy.filter(|(name, _)| *name == "Content-Security-Policy");
        let (_, policy) = policy.next().expect("a policy");
        let html = String::from_utf8(answer.body).expect("a text");
        (html, policy.clone())
    }

    #[test]
    fn an_address_cannot_leave_its_attribute() {
        let (html, _) = wrapped(r#"http://localhost/?a="><script>alert(1)</script>&b=1#"><b>"#);

        assert!(!html.contains("<script") && !html.contains("<b>"));
        assert_eq!(html.matches('"').count(), 6);
        assert!(html.contains("&amp;b=1"));
    }

    #[test]
    fn the_wrapper_frames_local_sites_and_loads_nothing() {
        let (_, policy) = wrapped("http://localhost:3000/");
        assert!(policy.starts_with("default-src 'none'; style-src 'unsafe-inline'"));
        assert!(policy.contains("frame-src http://localhost:* http://127.0.0.1:*;"));

        let (_, policy) = wrapped("http://[::1]:3000/");
        assert!(policy.contains("frame-src http:;"));
    }

    #[test]
    fn without_a_site_there_is_an_empty_answer_with_a_policy() {
        let answer = around(None);
        assert_eq!((answer.status, answer.body.len()), (404, 0));
        assert!(answer.headers[1].1.contains("frame-src 'none'"));
    }
}
