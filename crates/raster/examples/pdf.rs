//! `pdf <design.svg> <out.pdf>`: an A4 page, for checking PDF output by eye.
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let [design, out] = a.as_slice() else { return Err("usage: pdf <design.svg> <out.pdf>".into()) };
    let o = tabard_raster::PdfOptions { page: tabard_raster::PageSize::A4, margin_mm: 15.0, title: "Tabard".into(), ..Default::default() };
    std::fs::write(out, tabard_raster::to_pdf(&std::fs::read_to_string(design)?, &o)?)?;
    Ok(())
}
