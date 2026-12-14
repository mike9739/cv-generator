use laravel::http::UploadedFile;

pub async fn extract_text(file: &UploadedFile) -> laravel::Result<String> {
    let bytes = file.bytes().await?;

    if matches!(file.extension(), Some(extension) if extension == "pdf") {
        return Ok(pdf_extract::extract_text_from_mem(&bytes)?);
    }

    Ok(String::from_utf8_lossy(&bytes).into_owned())
}
