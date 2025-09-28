fn main() {
    println!("cargo:rerun-if-changed=.env");
    dotenvy::dotenv().ok();
    for (key, value) in dotenvy::vars() {
        println!("cargo:rustc-env={}={}", key, value);
    }
}
