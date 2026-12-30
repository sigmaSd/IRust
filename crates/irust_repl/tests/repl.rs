use irust_repl::*;

#[test]
fn repl() {
    let mut repl = Repl::default();
    repl.insert("let a = 4;");
    repl.insert("let b = 6;");
    assert_eq!(repl.eval("a+b").unwrap().output, "10");

    repl.insert(r#"let c = "hello";"#);
    assert_eq!(repl.eval("c.chars().count() < a+b").unwrap().output, "true");

    repl.set_executor(Executor::AsyncStd).unwrap();
    repl.insert("async fn d() -> usize {4}");
    assert_eq!(repl.eval("d().await").unwrap().output, "4");
}

#[test]
fn dropping_a_repl_only_removes_its_own_executables() {
    let mut repl = Repl::default();
    let mut other = Repl::default();
    assert!(repl.eval("1").unwrap().status.success());
    assert!(other.eval("2").unwrap().status.success());

    let paths = repl.cargo.paths.clone();
    let (status, output) = repl
        .cargo
        .cargo_build_output(false, true, repl.toolchain())
        .unwrap();
    assert!(status.success(), "{output}");
    assert!(paths.exe_path.is_file());
    assert!(paths.release_exe_path.is_file());
    drop(repl);

    assert!(!paths.irust_dir.exists());
    assert!(!paths.exe_path.exists());
    assert!(!paths.release_exe_path.exists());
    assert!(other.cargo.paths.exe_path.is_file());
}

#[test]
fn missing_debug_executable_does_not_prevent_release_cleanup() {
    let cargo = cargo_cmds::Cargo::default();
    cargo.cargo_new(Edition::default()).unwrap();
    let release = &cargo.paths.release_exe_path;
    std::fs::create_dir_all(release.parent().unwrap()).unwrap();
    std::fs::write(release, b"release").unwrap();

    cargo.delete_project().unwrap();
    assert!(!release.exists());
}

#[test]
fn two_repls_at_the_same_time() {
    let mut repl1 = Repl::default();
    let mut repl2 = Repl::default();
    repl1.insert("let a = 4;");
    repl2.insert("let a = 5;");

    let a1_thread =
        std::thread::spawn(move || repl1.eval("a").unwrap().output.parse::<u8>().unwrap());
    let a2_thread =
        std::thread::spawn(move || repl2.eval("a").unwrap().output.parse::<u8>().unwrap());

    assert_eq!(a1_thread.join().unwrap() + a2_thread.join().unwrap(), 9)
}
