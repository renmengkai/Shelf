use shelf_server::multipart;

#[test]
fn parses_fields_and_file() {
    let boundary = "BOUND";
    let body = b"--BOUND\r\nContent-Disposition: form-data; name=\"folderId\"\r\n\r\nf_root\r\n--BOUND\r\nContent-Disposition: form-data; name=\"file\"; filename=\"a.txt\"\r\nContent-Type: text/plain\r\n\r\nhello world\r\n--BOUND--\r\n";
    let parts = multipart::parse(boundary, body);
    assert_eq!(parts.len(), 2);
    let folder = parts.iter().find(|p| p.name == "folderId").unwrap();
    assert_eq!(String::from_utf8_lossy(&folder.data), "f_root");
    let file = parts.iter().find(|p| p.name == "file").unwrap();
    assert_eq!(file.filename.as_deref(), Some("a.txt"));
    assert_eq!(String::from_utf8_lossy(&file.data), "hello world");
}

#[test]
fn boundary_extracted_from_content_type() {
    assert_eq!(multipart::boundary("multipart/form-data; boundary=abc123").as_deref(), Some("abc123"));
}
