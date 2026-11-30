use cpp::cpp;

cpp! {{
    #include "src/headers/outer.h"
}}

#[test]
fn header_from_cpp_block() {
    let value = unsafe { cpp!([] -> i32 as "int" { return outer_value(); }) };
    assert_eq!(value, 3);
}

#[test]
#[cfg(not(target_env = "msvc"))]
fn headers_are_in_dependency_files() {
    let mut deps = String::new();
    for entry in std::fs::read_dir(env!("OUT_DIR")).unwrap().flatten() {
        if entry.path().extension().is_some_and(|ext| ext == "d") {
            deps += &std::fs::read_to_string(entry.path()).unwrap();
        }
    }
    for header in ["src/headers/outer.h", "src/headers/inner.h"] {
        assert!(deps.contains(header), "{header} isn't in the dependency files:\n{deps}");
    }
}
