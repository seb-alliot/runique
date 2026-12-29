use axum::{
    body::Body,
    http::{Request, header},
};

/// A multipart form posted to `/upload`, made of `parts` in their order:
/// each its name, the name of its file when it is one, and its content.
pub(crate) fn multipart_request(parts: &[(&str, Option<&str>, &str)]) -> Request<Body> {
    let boundary = "----runique-test";
    let mut body = String::new();
    for (name, filename, content) in parts {
        let disposition = match filename {
            Some(f) => format!("form-data; name=\"{name}\"; filename=\"{f}\""),
            None => format!("form-data; name=\"{name}\""),
        };
        body.push_str(&format!(
            "--{boundary}\r\nContent-Disposition: {disposition}\r\n\r\n{content}\r\n"
        ));
    }
    body.push_str(&format!("--{boundary}--\r\n"));
    Request::builder()
        .method("POST")
        .uri("/upload")
        .header(
            header::CONTENT_TYPE,
            format!("multipart/form-data; boundary={boundary}"),
        )
        .body(Body::from(body))
        .unwrap()
}
