use shelf_server::tunnel;

#[test]
fn quick_and_named_args() {
    let q = tunnel::quick_args(8080);
    assert!(q.contains(&"--url".to_string()));
    assert!(q.contains(&"http://127.0.0.1:8080".to_string()));

    let n = tunnel::named_run_args("af-shelf", "/etc/cf/config.yml");
    assert!(n.contains(&"run".to_string()));
    assert!(n.contains(&"af-shelf".to_string()));
}

#[test]
fn ingress_config_maps_both_origins() {
    let cfg = tunnel::ingress_config("shelf.example.com", "sbx.example.com", 8080, 8081, "uuid-123");
    assert!(cfg.contains("hostname: shelf.example.com"));
    assert!(cfg.contains("service: http://127.0.0.1:8080"));
    assert!(cfg.contains("hostname: sbx.example.com"));
    assert!(cfg.contains("service: http://127.0.0.1:8081"));
    assert!(cfg.contains("tunnel: uuid-123"));
}
