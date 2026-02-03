pub enum HttpMethod {
    Get,
    Post,
}

impl HttpMethod {
    pub fn from_string(method: &str) -> Option<Self> {
        match method.to_uppercase().as_str() {
            "GET" => Some(HttpMethod::Get),
            "POST" => Some(HttpMethod::Post),
            _ => None,
        }
    }
}

pub enum HttpStatusCode {
    Http200,
    Http404,
}

impl HttpStatusCode {
    pub fn get_status_line(&self) -> &'static str {
        match self {
            HttpStatusCode::Http200 => "HTTP/1.1 200 OK",
            HttpStatusCode::Http404 => "HTTP/1.1 404 NOT FOUND",
        }
    }
}
