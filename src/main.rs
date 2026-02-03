use std::{
    error::Error,
    fs,
    io::{BufReader, prelude::*},
    net::{TcpListener, TcpStream},
};

use http_server::enums::http_enums::{HttpMethod, HttpStatusCode};
use http_server::threading::thread_pool::ThreadPool;

fn main() {
    let listener = TcpListener::bind("127.0.0.1:7878").unwrap();
    let pool = ThreadPool::new(4);

    for stream in listener.incoming() {
        let stream = stream.unwrap();

        pool.execute(|| {
            handle_connection(stream);
        });
    }
}

fn handle_connection(mut stream: TcpStream) {
    let buf_reader = BufReader::new(&stream);
    let http_request: Vec<String> = buf_reader
        .lines()
        .map(|result| result.unwrap())
        .take_while(|line| !line.is_empty())
        .collect();

    let http_method = get_http_method(&http_request[0]).unwrap();

    let (contents, status_code) = match http_method {
        HttpMethod::Get => (
            fs::read_to_string("src/html/hello.html").unwrap(),
            HttpStatusCode::Http200,
        ),
        _ => (
            fs::read_to_string("src/html/404.html").unwrap(),
            HttpStatusCode::Http404,
        ),
    };
    let response = to_http_response(&contents, status_code);

    stream.write_all(response.as_bytes()).unwrap();
}

fn get_http_method(method_line: &str) -> Result<HttpMethod, Box<dyn Error>> {
    let http_method_str = method_line
        .split_whitespace()
        .next()
        .ok_or("The line is empty")?;

    HttpMethod::from_string(http_method_str)
        .ok_or_else(|| format!("Failed to parse HTTP method from: {}", method_line).into())
}

fn to_http_response(contents: &str, status_code: HttpStatusCode) -> String {
    let length = contents.len();
    let status_line = status_code.get_status_line();

    format!("{status_line}\r\nContent-Length: {length}\r\n\r\n{contents}")
}
