use tokio::{
    fs,
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
    net::{TcpListener, TcpStream},
};

#[tokio::main]
async fn main() {
    let mut counter = 0;
    let listener = TcpListener::bind("127.0.0.1:7878").await.unwrap();

    println!("server is listening now!");

    loop {
        let (stream, _) = listener.accept().await.unwrap();

        counter += 1;
        println!("accepted connection number {counter}");

        tokio::spawn(async move {
            handle_connection_stream(stream).await;
        });
    }
}

async fn handle_connection_stream(mut stream: TcpStream) {
    let reader = BufReader::new(&mut stream);
    let mut lines = reader.lines();
    let mut request_lines = Vec::new();

    while let Some(line) = lines.next_line().await.unwrap() {
        if line.is_empty() {
            break;
        }
        request_lines.push(line);
    }

    println!("request was:\n{request_lines:#?}");

    if !request_lines.is_empty() {
        let (resp, file_path) = match request_lines[0].as_str() {
            "GET / HTTP/1.1" => ("HTTP/1.1 200 OK", "hello.html"),
            _ => ("HTTP/1.1 404 NOT FOUND", "404.html"),
        };

        let contents = fs::read_to_string(file_path)
            .await
            .expect("Не удалось прочитать html документ");

        let response = format!(
            "{}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            resp,
            contents.len(),
            contents,
        );

        stream.write_all(response.as_bytes()).await.unwrap();
    };
}
