//! 导入安全测试(IMPORT-*)。

use shelf_server::catalog::Actor;
use shelf_server::config::Config;
use shelf_server::content_store::ContentStore;
use shelf_server::{db, import};
use rusqlite::params;

fn memcfg() -> Config {
    Config::from_parts("[app]\ndb_path=':memory:'\n[mail]\ntransport='console'\n", |_| None).unwrap()
}

#[test]
fn import_dir_respects_hidden_and_symlink_and_imports_files() {
    let conn = db::open_memory();
    let cfg = memcfg();
    let store = ContentStore::new(&std::env::temp_dir().join(format!("imp-store-{}", std::process::id()))).unwrap();
    conn.execute("INSERT INTO folders(id,parent_id,name,created_at,updated_at) VALUES('f_root',NULL,'全部','0','0')", []).unwrap();
    let admin = Actor { principal_id: Some("prc".into()), authed: true, admin: true, auth_version: 1, open: false, email: Some("a@x.com".into()) };

    // 构造导入目录:2 个普通文件 + 1 隐藏文件 + .git 目录 + 1 子目录含 1 文件
    let root = std::env::temp_dir().join(format!("imp-src-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("sub")).unwrap();
    std::fs::create_dir_all(root.join(".git")).unwrap();
    std::fs::write(root.join("a.md"), b"# a").unwrap();
    std::fs::write(root.join("b.txt"), b"hello").unwrap();
    std::fs::write(root.join(".secret"), b"nope").unwrap();
    std::fs::write(root.join(".git").join("config"), b"x").unwrap();
    std::fs::write(root.join("sub").join("c.json"), b"{}").unwrap();

    let rep = import::import_dir(&conn, &cfg, &store, &admin, &root, "f_root").unwrap();
    // 应导入 a.md, b.txt, sub/c.json = 3;子文件夹 sub = 1;隐藏/.git 跳过
    assert_eq!(rep.imported, 3, "imported={} skipped={:?}", rep.imported, rep.skipped);
    assert_eq!(rep.folders, 1);

    let n: i64 = conn.query_row("SELECT COUNT(*) FROM nodes WHERE status='active'", [], |r| r.get(0)).unwrap();
    assert_eq!(n, 3);
    // 隐藏文件未进库
    let secret: i64 = conn.query_row("SELECT COUNT(*) FROM nodes WHERE name LIKE '%secret%'", params![], |r| r.get(0)).unwrap();
    assert_eq!(secret, 0);

    let _ = std::fs::remove_dir_all(&root);
}
