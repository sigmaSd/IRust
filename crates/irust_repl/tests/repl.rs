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

/// Everything under `dir` that has `name` in its path, sorted
fn find_by_name(dir: &std::path::Path, name: &str) -> Vec<std::path::PathBuf> {
    let mut found = vec![];
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.is_dir() {
            found.extend(find_by_name(&path, name));
        }
        if path.to_string_lossy().contains(name) {
            found.push(path);
        }
    }
    found.sort();
    found
}

// Uses `Cargo` directly, `Repl::new` starts a build in the background that could still be writing
#[test]
fn deleting_a_project_removes_only_its_own_artifacts() {
    let build = || {
        let cargo = cargo_cmds::Cargo::default();
        cargo.cargo_new(Edition::default()).unwrap();
        for release in [false, true] {
            let (status, output) = cargo
                .cargo_build_output(false, release, ToolChain::default())
                .unwrap();
            assert!(status.success(), "{output}");
        }
        assert!(cargo.paths.exe_path.exists());
        assert!(cargo.paths.release_exe_path.exists());
        cargo
    };
    let cargo = build();
    let other = build();
    let target = &cargo.paths.irust_target_dir;
    let other_artifacts = find_by_name(target, &other.name);
    assert!(!find_by_name(target, &cargo.name).is_empty());

    cargo.delete_project().unwrap();

    assert!(!cargo.paths.irust_dir.exists());
    assert!(find_by_name(target, &cargo.name).is_empty());
    assert_eq!(find_by_name(target, &other.name), other_artifacts);
    other.delete_project().unwrap();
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
