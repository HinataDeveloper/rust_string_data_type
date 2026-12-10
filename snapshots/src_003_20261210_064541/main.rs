// main.rs
// Date: Thu Dec 10 2026
// Educational and Practice Rust Programming Language Code

// Project: Learning String Data Type in Rust Programming Language
// Goal: Capitalizing a string data type
// Dependency: ...

// Kernel Version: 7.3.7-300.fc45.x86_64

// rustc 1.102.0-nightly (6c709eb42 2026-11-25)
// binary: rustc
// commit-hash: 6c709eb428d472a3c3d93681c1ba37d44a1c27cf
// commit-date: 2026-11-25
// host: x86_64-unknown-linux-gnu
// release: 1.102.0-nightly
// LLVM version: 23.1.6

// cargo 1.102.0-nightly (ae8f06eb4 2026-11-21)
// release: 1.102.0-nightly
// commit-hash: ae8f06eb41b8c4a534d0f280f1b9d287f45ead73
// commit-date: 2026-11-21
// host: x86_64-unknown-linux-gnu
// libgit2: 1.9.6 (sys:0.21.0 vendored)
// libcurl: 8.21.0-DEV (sys:0.4.90+curl-8.21.0 vendored ssl:OpenSSL/3.6.3)
// ssl: OpenSSL 3.6.3 9 Jun 2026
// os: Fedora 45.0.0 [64-bit]

fn main() {
    println!("\n");

    let message_one = String::from("greeting");
    let char_array = message_one.chars();
    let mut message_capitalized = String::new();

    println!("before capitalize: {message_one}");

    for (index, value) in char_array.enumerate() {
        if index == 0 {
            let upper = value.to_uppercase().next().unwrap_or(' ');
            message_capitalized.push(upper);
        } else {
            message_capitalized.push(value);
        }
    }

    println!("after capitalized: {message_capitalized}");

    println!("\nThe End ...\n");
}
