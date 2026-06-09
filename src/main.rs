use std::{
    fs,
    io::{BufReader, prelude::*},
    net::{TcpListener, TcpStream},
};

fn main() {
    // TCl listener on port 7878
    let listener = TcpListener::bind("127.0.0.1:7878").unwrap();
    // A single strem respresent a connection between client and server
    for stream in listener.incoming() {
        let stream = stream.unwrap();
        //handle each strem
        handle_connection(stream);
    }
}

fn handle_connection(mut stream: TcpStream) {
    let buf_reader = BufReader::new(&stream);
    let request_line = buf_reader.lines().next().unwrap().unwrap();
    let content: String;
    let status_line: &str;

    match request_line.as_str() {
        "GET / HTTP/1.1" => {
            status_line = "HTTP/1.1 200 OK";
            content = fs::read_to_string("test.html").unwrap();
        }
        _ => {
            status_line = "HTTP/1.1 404 NOT FOUND";
            content = fs::read_to_string("404.html").unwrap();
        }
    }

    let length = content.len();
    let response = format!("{status_line}\r\nContent-Length: {length}\r\n\r\n{content}");
    stream.write_all(response.as_bytes()).unwrap();
}
