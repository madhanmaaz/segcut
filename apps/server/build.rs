fn main() {
    #[cfg(target_os = "windows")]
    {
        let mut res = winres::WindowsResource::new();

        res.set_icon("assets/segcut.ico");
        res.set("ProductName", "SegCut");
        res.set("FileDescription", "SegCut - Video Segment Downloader");
        res.set("CompanyName", "Madhanmaaz");

        res.compile().expect("Failed to compile Windows resources");
    }
}
