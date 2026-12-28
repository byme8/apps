pub const HOSTS: [&str; 7] = [
    "https://cdn.jsdelivr.net",
    "https://unpkg.com",
    "https://cdnjs.cloudflare.com",
    "https://esm.sh",
    "https://cdn.tailwindcss.com",
    "https://fonts.googleapis.com",
    "https://fonts.gstatic.com",
];

pub fn of_page(own: Option<&str>) -> String {
    let hosts = HOSTS.join(" ");
    let files = own.map_or_else(|| hosts.clone(), |own| format!("{own} {hosts}"));
    [
        "default-src 'none'".to_string(),
        format!("script-src 'unsafe-inline' 'unsafe-eval' data: blob: {files}"),
        format!("style-src 'unsafe-inline' data: blob: {files}"),
        format!("font-src data: blob: {files}"),
        format!("img-src data: blob: {files}"),
        format!("connect-src {hosts}"),
        "form-action 'none'".to_string(),
        "base-uri 'none'".to_string(),
        "object-src 'none'".to_string(),
        "frame-src 'none'".to_string(),
        "sandbox allow-scripts allow-forms".to_string(),
    ]
    .join("; ")
}

pub fn of_wrapper(frames: &str) -> String {
    [
        "default-src 'none'",
        "style-src 'unsafe-inline'",
        &format!("frame-src {frames}"),
        "form-action 'none'",
        "base-uri 'none'",
    ]
    .join("; ")
}

pub fn of_ui(connect: &str, frames: &str, pictures: &str) -> String {
    [
        "default-src 'none'",
        "script-src 'self'",
        "style-src 'self' 'unsafe-inline'",
        "font-src 'self'",
        &format!("img-src 'self' data: {pictures}"),
        &format!("connect-src {connect}"),
        &format!("frame-src {frames}"),
        "form-action 'none'",
        "base-uri 'none'",
        "object-src 'none'",
        "frame-ancestors 'none'",
    ]
    .join("; ")
}
