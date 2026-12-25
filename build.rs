fn main() {
    #[cfg(windows)]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/romaslator.ico");
        res.set("ProductName", "Romaslator");
        res.set("FileDescription", "Romaslator");
        res.set("CompanyName", "Roma");
        res.set("LegalCopyright", "Roma");
        if let Err(e) = res.compile() {
            eprintln!("winresource: {e}");
        }
    }
}
