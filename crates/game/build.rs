fn main() {
    println!("cargo:rerun-if-changed=../../assets/icone.ico");
    let mut r = winresource::WindowsResource::new();
    r.set_icon("../../assets/icone.ico");
    r.set("ProductName", "Cafundó");
    r.set("FileDescription", "Cafundó");
    r.compile().expect("icon and version of the program");
}
