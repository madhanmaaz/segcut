use crate::server::{Response, ServerState, TaskData};
use anyhow::{anyhow, Context, Result};
use serde_json::json;
use std::{path::Path, process::Stdio};
use tokio::{
    io::{AsyncBufReadExt, BufReader},
    process::Command,
};
use tokio_util::sync::CancellationToken;

#[allow(clippy::too_many_arguments)]
pub async fn run_segment(
    binary: &Path,
    video_url: &str,
    start: &str,
    end: &str,
    output: &Path,
    headers: &str,
    task: &TaskData,
    segment_id: &str,
    index: usize,
    total: usize,
    state: &ServerState,
    cancel: &CancellationToken,
) -> Result<()> {
    let temp = output.with_extension("part");
    let mut command = Command::new(binary);

    #[cfg(target_os = "windows")]
    {
        // use std::os::windows::process::CommandExt;
        command.creation_flags(0x08000000); // CREATE_NO_WINDOW
    }
    command.args(["-y", "-ss", start, "-to", end]);
    if !headers.trim().is_empty() {
        command.args(["-headers", headers]);
    }
    command
        .args([
            "-i",
            video_url,
            "-c",
            "copy",
            "-movflags",
            "+faststart",
            "-progress",
            "pipe:1",
            "-stats_period",
            "0.2",
            "-nostats",
            "-nostdin",
        ])
        // The temporary file ends in `.part`, so explicitly select the MP4 muxer.
        .args(["-f", "mp4"])
        .arg(&temp)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);

    state.log(format!(
        "Starting FFmpeg: {} [{} - {}]",
        task.filename, start, end
    ));

    let mut child = command
        .spawn()
        .context("Unable to start FFmpeg; check the binary path")?;
    let stdout = child
        .stdout
        .take()
        .ok_or_else(|| anyhow!("FFmpeg stdout unavailable"))?;
    let stderr = child
        .stderr
        .take()
        .ok_or_else(|| anyhow!("FFmpeg stderr unavailable"))?;
    let state_for_stderr = state.clone();
    let stderr_task = tokio::spawn(async move {
        let mut lines = BufReader::new(stderr).lines();
        while let Ok(Some(line)) = lines.next_line().await {
            state_for_stderr.log(format!("FFmpeg: {line}"));
        }
    });
    let mut lines = BufReader::new(stdout).lines();
    let mut out_time_us: u64 = 0;
    let mut speed = String::new();
    loop {
        tokio::select! {
            _ = cancel.cancelled() => { let _ = child.kill().await; break; }
            line = lines.next_line() => {
                let Some(line) = line? else { break };

                if let Some((key, value)) = line.split_once('=') {
                    match key {
                        "out_time_us" => out_time_us = value.parse().unwrap_or(0),
                        "speed" => speed = value.to_string(),
                        "progress" => {
                            let elapsed = out_time_us as f64 / 1_000_000.0;
                            let percent = if let (Ok(s), Ok(e)) = (parse_time(start), parse_time(end)) {
                                let duration = (e - s).max(0.001);
                                (elapsed / duration * 100.0).clamp(0.0, 100.0)
                            } else { 0.0 };

                            state.emit(Response::event(true, "PROGRESS", json!({
                                "tabId": task.tab_id, "frameId": task.frame_id,
                                "segmentId": segment_id, "filename": task.filename, "segmentIndex": index + 1,
                                "segmentCount": total, "percent": percent,
                                "processedTimeUs": out_time_us, "speed": speed
                            }), "Processing segment"));
                        }
                        _ => {}
                    }
                }
            }
        }
    }

    let status = child.wait().await?;
    let _ = stderr_task.await;
    if cancel.is_cancelled() {
        let _ = tokio::fs::remove_file(&temp).await;
        return Err(anyhow!("Task cancelled"));
    }
    if !status.success() {
        let _ = tokio::fs::remove_file(&temp).await;
        return Err(anyhow!("FFmpeg exited with status {status}"));
    }
    tokio::fs::rename(&temp, output)
        .await
        .context("Unable to finalize output file")?;
    Ok(())
}

fn parse_time(value: &str) -> Result<f64> {
    let parts: Vec<f64> = value
        .split(':')
        .map(str::parse)
        .collect::<std::result::Result<_, _>>()?;
    if parts.len() != 3 {
        return Err(anyhow!("Invalid timestamp"));
    }
    Ok(parts[0] * 3600.0 + parts[1] * 60.0 + parts[2])
}
