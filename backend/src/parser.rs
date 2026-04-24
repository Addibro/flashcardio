pub fn extract_text(filename: &str, bytes: &[u8]) -> Result<String, String> {
    let ext = filename.rsplit('.').next().unwrap_or("").to_lowercase();
    match ext.as_str() {
        "txt" | "md" | "markdown" | "csv" | "json" | "rs" | "py" | "js" | "ts" =>
            String::from_utf8(bytes.to_vec()).map_err(|e| format!("invalid utf8: {e}")),
        "pdf" => pdf_extract::extract_text_from_mem(bytes)
            .map_err(|e| format!("failed to extract PDF text: {e}")),
        _ => Err(format!("unsupported file type: .{ext} (supported: txt, md, csv, json, pdf, code files)")),
    }
}
