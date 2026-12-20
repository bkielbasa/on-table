fn main() {
    println!("cargo:rerun-if-changed=native/audio.c");
    cc::Build::new().file("native/audio.c").opt_level(2).warnings(false).compile("ontable_audio");
    // Windows needs no libraries for sound; the others find theirs when the program starts.
    if std::env::var_os("CARGO_CFG_UNIX").is_some() {
        for lib in ["dl", "pthread", "m"] {
            println!("cargo:rustc-link-lib={lib}");
        }
    }
}
