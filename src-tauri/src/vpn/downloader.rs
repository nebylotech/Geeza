use crate::i18n::AppMessage;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::fs;
use std::io::{Read, Write};
use std::path::PathBuf;
use std::time::Duration;

const MAX_ARCHIVE_BYTES: u64 = 128 * 1024 * 1024;

pub async fn download_sing_box(dest_path: PathBuf) -> Result<String, AppMessage> {
    let client = reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(120))
        .user_agent("GEEZA-Client/0.1")
        .build()
        .map_err(|e| AppMessage::new("err.httpClient").detail(e.to_string()))?;

    let release: Value = client
        .get("https://api.github.com/repos/SagerNet/sing-box/releases/latest")
        .send()
        .await
        .and_then(reqwest::Response::error_for_status)
        .map_err(|e| AppMessage::new("err.githubRequest").detail(e.to_string()))?
        .json()
        .await
        .map_err(|e| AppMessage::new("err.githubParse").detail(e.to_string()))?;

    let tag = release["tag_name"]
        .as_str()
        .filter(|tag| !tag.is_empty())
        .ok_or_else(|| AppMessage::new("err.singBoxNoTag"))?
        .to_string();
    let version = tag.trim_start_matches('v');
    let expected_name = format!("sing-box-{version}-windows-amd64.zip");
    let asset = release["assets"]
        .as_array()
        .ok_or_else(|| AppMessage::new("err.singBoxNoAssets"))?
        .iter()
        .find(|asset| asset["name"].as_str() == Some(expected_name.as_str()))
        .ok_or_else(|| AppMessage::new("err.singBoxNoWindowsZip"))?;
    let download_url = asset["browser_download_url"]
        .as_str()
        .ok_or_else(|| AppMessage::new("err.singBoxNoDownloadUrl"))?;
    let expected_size = asset["size"]
        .as_u64()
        .filter(|size| *size > 0 && *size <= MAX_ARCHIVE_BYTES)
        .ok_or_else(|| AppMessage::new("err.singBoxIntegrity"))?;
    let expected_digest = asset["digest"]
        .as_str()
        .and_then(|digest| digest.strip_prefix("sha256:"))
        .filter(|digest| digest.len() == 64)
        .ok_or_else(|| AppMessage::new("err.singBoxIntegrity"))?;

    let mut response = client
        .get(download_url)
        .send()
        .await
        .and_then(reqwest::Response::error_for_status)
        .map_err(|e| AppMessage::new("err.singBoxDownload").detail(e.to_string()))?;
    let mut bytes = Vec::with_capacity(expected_size as usize);
    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|e| AppMessage::new("err.singBoxArchiveLoad").detail(e.to_string()))?
    {
        if bytes.len() as u64 + chunk.len() as u64 > expected_size {
            return Err(AppMessage::new("err.singBoxIntegrity"));
        }
        bytes.extend_from_slice(&chunk);
    }
    if bytes.len() as u64 != expected_size
        || !Sha256::digest(&bytes)
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>()
            .eq_ignore_ascii_case(expected_digest)
    {
        return Err(AppMessage::new("err.singBoxIntegrity"));
    }

    let executable = extract_executable(&bytes)?;
    let parent = dest_path
        .parent()
        .ok_or_else(|| AppMessage::new("err.singBoxExtract"))?;
    fs::create_dir_all(parent).map_err(|e| {
        AppMessage::new("err.createDir")
            .with("path", parent.display().to_string())
            .detail(e.to_string())
    })?;
    let staged = parent.join(format!("sing-box-{}.exe", uuid::Uuid::new_v4()));
    let result: Result<(), AppMessage> = async {
        let write_error = |error: std::io::Error| {
            AppMessage::new("err.writeFile")
                .with("path", staged.display().to_string())
                .detail(error.to_string())
        };
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&staged)
            .map_err(write_error)?;
        file.write_all(&executable).map_err(write_error)?;
        file.sync_all().map_err(write_error)?;
        drop(file);

        let mut command = crate::win_sys::hidden_tokio_command(staged.to_string_lossy().as_ref());
        command.arg("version").kill_on_drop(true);
        let output = tokio::time::timeout(Duration::from_secs(10), command.output())
            .await
            .map_err(|_| AppMessage::new("err.singBoxIntegrity"))?
            .map_err(|e| AppMessage::new("err.singBoxSpawn").detail(e.to_string()))?;
        let text = String::from_utf8_lossy(&output.stdout);
        let installed = text
            .lines()
            .next()
            .and_then(|line| line.split_whitespace().last());
        if !output.status.success() || installed != Some(version) {
            return Err(AppMessage::new("err.singBoxIntegrity"));
        }

        fs::rename(&staged, &dest_path).map_err(|e| {
            AppMessage::new("err.writeFile")
                .with("path", dest_path.display().to_string())
                .detail(e.to_string())
        })?;
        Ok(())
    }
    .await;
    let _ = fs::remove_file(&staged);
    result?;
    Ok(tag)
}

fn extract_executable(bytes: &[u8]) -> Result<Vec<u8>, AppMessage> {
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(bytes))
        .map_err(|e| AppMessage::new("err.singBoxOpenZip").detail(e.to_string()))?;
    for index in 0..archive.len() {
        let file = archive
            .by_index(index)
            .map_err(|e| AppMessage::new("err.zipRead").detail(e.to_string()))?;
        if file.name().rsplit('/').next() != Some("sing-box.exe") {
            continue;
        }
        if file.size() == 0 || file.size() > MAX_ARCHIVE_BYTES {
            return Err(AppMessage::new("err.singBoxIntegrity"));
        }
        let mut executable = Vec::new();
        file.take(MAX_ARCHIVE_BYTES + 1)
            .read_to_end(&mut executable)
            .map_err(|e| AppMessage::new("err.singBoxExtract").detail(e.to_string()))?;
        if executable.len() as u64 > MAX_ARCHIVE_BYTES || !executable.starts_with(b"MZ") {
            return Err(AppMessage::new("err.singBoxIntegrity"));
        }
        return Ok(executable);
    }
    Err(AppMessage::new("err.singBoxExeMissing"))
}
