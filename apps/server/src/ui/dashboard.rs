use std::collections::{BTreeMap, BTreeSet};

use crate::server::{Response, ServerState, UiEvent};
use gpui_kit::{div, img, prelude::*, px, Context, FontWeight, ObjectFit, Render, Window};

use gpui_kit::component::{
    button::{Button, ButtonVariants as _},
    menu::{DropdownMenu as _, PopupMenuItem},
    ActiveTheme as _,
};

#[derive(Clone, Debug)]
struct RunningSegment {
    tab_id: String,
    frame_id: String,
    segment_id: String,
    filename: String,
    start: String,
    end: String,
    index: usize,
    total: usize,
    progress: f32,
    speed: String,
}

pub struct Dashboard {
    connected: bool,
    completed: usize,
    failed: usize,
    running: BTreeMap<String, RunningSegment>,
    seen_segments: BTreeSet<String>,
    state: ServerState,
    parallel_limit: usize,
}

impl Dashboard {
    pub fn new(state: ServerState) -> Self {
        Self {
            connected: false,
            completed: 0,
            failed: 0,
            running: BTreeMap::new(),
            seen_segments: BTreeSet::new(),
            parallel_limit: state.max_parallel_segments(),
            state,
        }
    }

    pub fn handle_event(&mut self, event: UiEvent) {
        match event {
            UiEvent::ClientConnected(value) => self.connected = value,
            // Logs remain available to the backend console, but are intentionally
            // not shown in the SegCut dashboard.
            UiEvent::Log(_) => {}
            UiEvent::Message(response) => self.handle_message(response),
        }
    }

    fn handle_message(&mut self, response: Response) {
        let data = &response.data;
        let tab_id = data.get("tabId").map(value_to_string).unwrap_or_default();
        let frame_id = data.get("frameId").map(value_to_string).unwrap_or_default();
        let segment_id = data
            .get("segmentId")
            .and_then(|v| v.as_str())
            .unwrap_or("segment")
            .to_string();
        let key = format!("{tab_id}:{frame_id}:{segment_id}");

        match response.kind.as_str() {
            "SEGMENT_STATUS" => {
                let status = data.get("status").and_then(|v| v.as_str()).unwrap_or("");
                if matches!(status, "STARTED" | "DONE" | "FAILED" | "CANCELLED") {
                    self.seen_segments.insert(key.clone());
                }
                match status {
                    "STARTED" => {
                        self.running.insert(
                            key.clone(),
                            RunningSegment {
                                tab_id,
                                frame_id,
                                segment_id,
                                filename: data
                                    .get("filename")
                                    .and_then(|v| v.as_str())
                                    .unwrap_or("Video")
                                    .to_string(),
                                start: data
                                    .get("start")
                                    .and_then(|v| v.as_str())
                                    .unwrap_or("")
                                    .to_string(),
                                end: data
                                    .get("end")
                                    .and_then(|v| v.as_str())
                                    .unwrap_or("")
                                    .to_string(),
                                index: 0,
                                total: 0,
                                progress: 0.0,
                                speed: String::new(),
                            },
                        );
                    }
                    "DONE" => {
                        self.running.remove(&key);
                        self.completed += 1;
                    }
                    "FAILED" => {
                        self.running.remove(&key);
                        self.failed += 1;
                    }
                    "CANCELLED" => {
                        self.running.remove(&key);
                    }
                    _ => {}
                }
            }
            "PROGRESS" => {
                if let Some(segment) = self.running.get_mut(&key) {
                    segment.progress =
                        data.get("percent").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
                    segment.speed = data
                        .get("speed")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string();
                    segment.index = data
                        .get("segmentIndex")
                        .and_then(|v| v.as_u64())
                        .unwrap_or(0) as usize;
                    segment.total = data
                        .get("segmentCount")
                        .and_then(|v| v.as_u64())
                        .unwrap_or(0) as usize;
                    if segment.filename == "Video" {
                        segment.filename = data
                            .get("filename")
                            .and_then(|v| v.as_str())
                            .unwrap_or("Video")
                            .to_string();
                    }
                }
            }
            _ => {}
        }
    }
}

fn value_to_string(value: &serde_json::Value) -> String {
    value
        .as_str()
        .map(str::to_owned)
        .unwrap_or_else(|| value.to_string())
}

impl Render for Dashboard {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let connection_label = if self.connected {
            "Connected"
        } else {
            "Waiting for extension"
        };
        let theme = cx.theme();
        let background = theme.background;
        let foreground = theme.foreground;
        let muted_foreground = theme.muted_foreground;
        let border = theme.border;
        let surface = theme.secondary;
        let primary = theme.primary;
        let primary_foreground = theme.primary_foreground;
        let success = theme.success;
        let warning = theme.warning;
        let progress_track = theme.muted;
        let connection_color = if self.connected { success } else { warning };
        // A video can have multiple segments running at once. Count each
        // browser frame only once so this card reports videos, not segments.
        let active_videos = self
            .running
            .values()
            .map(|segment| format!("{}:{}", segment.tab_id, segment.frame_id))
            .collect::<BTreeSet<_>>()
            .len();

        let header = div()
            .w_full()
            .px_8()
            .py_5()
            .flex()
            .flex_row()
            .justify_between()
            .items_center()
            .border_b_1()
            .border_color(border)
            .child(
                img("assets/logo.png")
                    .id("brand-logo")
                    .h(px(50.))
                    .object_fit(ObjectFit::Cover)
                    .with_loading(|| div().child("Loading...").into_any_element())
                    .with_fallback(|| div().child("Error").into_any_element()),
            )
            .child(
                div()
                    .px_3()
                    .py_2()
                    .rounded_full()
                    .bg(surface)
                    .border_1()
                    .border_color(border)
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .child(div().size(px(8.0)).rounded_full().bg(connection_color))
                    .text_sm()
                    .text_color(foreground)
                    .child(connection_label),
            );

        let stat_card = |label: &'static str, value: usize| {
            div()
                .flex_1()
                .p_4()
                .rounded_lg()
                .bg(surface)
                .border_1()
                .border_color(border)
                .flex()
                .flex_col()
                .gap_2()
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::BOLD)
                        .text_color(muted_foreground)
                        .child(label),
                )
                .child(
                    div()
                        .text_2xl()
                        .font_weight(FontWeight::BOLD)
                        .text_color(foreground)
                        .child(value.to_string()),
                )
        };

        let stats = div()
            .px_8()
            .pt_6()
            .flex()
            .flex_row()
            .gap_4()
            .child(stat_card("VIDEOS", active_videos))
            .child(stat_card("TOTAL SEGMENTS", self.seen_segments.len()))
            .child(stat_card("COMPLETED", self.completed))
            .child(stat_card("FAILED", self.failed));

        let view = cx.entity();
        let parallel_dropdown = Button::new("parallel-download-limit")
            .label(format!("{} at a time", self.parallel_limit))
            .outline()
            .dropdown_menu({
                let view = view.clone();
                move |menu, _, _| {
                    let mut menu = menu.label("Parallel segment downloads");
                    for limit in [1usize, 2, 3, 4, 6, 8, 12, 16] {
                        let view_for_item = view.clone();
                        menu =
                            menu.item(PopupMenuItem::new(format!("{limit} at a time")).on_click(
                                move |_, _, cx| {
                                    view_for_item.update(cx, |this, cx| {
                                        this.parallel_limit = limit;
                                        this.state.set_max_parallel_segments(limit);
                                        cx.notify();
                                    });
                                },
                            ));
                    }
                    menu
                }
            });

        let current_folder = self.state.download_dir();
        let folder_label = current_folder.display().to_string();
        let settings_bar = div()
            .mx_8()
            .mt_5()
            .p_3()
            .rounded_lg()
            .bg(surface)
            .border_1()
            .border_color(border)
            .flex()
            .flex_row()
            .items_center()
            .gap_3()
            .child(
                div()
                    .text_sm()
                    .text_color(foreground)
                    .child("Parallel downloads"),
            )
            .child(parallel_dropdown)
            .child(div().w(px(1.)).h(px(28.)).bg(border))
            .child(
                div()
                    .text_sm()
                    .text_color(muted_foreground)
                    .child("Downloads folder"),
            )
            .child(
                div()
                    .flex_1()
                    .text_sm()
                    .text_color(foreground)
                    .overflow_hidden()
                    .child(folder_label),
            )
            .child(
                Button::new("change-download-folder")
                    .label("Change folder")
                    .secondary()
                    .on_click(cx.listener(|this, _, _, cx| {
                        let current = this.state.download_dir();
                        if let Some(path) = rfd::FileDialog::new()
                            .set_title("Choose SegCut downloads folder")
                            .set_directory(&current)
                            .pick_folder()
                        {
                            if std::fs::create_dir_all(&path).is_ok() {
                                this.state.set_download_dir(path);
                                cx.notify();
                            }
                        }
                    })),
            );

        let mut rows = div().flex().flex_col().gap_3();
        if self.running.is_empty() {
            rows = rows.child(
                div()
                    .w_full()
                    .p_8()
                    .rounded_lg()
                    .bg(surface)
                    .border_1()
                    .border_color(border)
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .text_base()
                            .font_weight(FontWeight::BOLD)
                            .child("All caught up"),
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(muted_foreground)
                            .child("Start a download from your browser extension and active jobs will appear here."),
                    ),
            );
        } else {
            // Group all active segments belonging to the same video.
            // A video is identified by its title, browser tab and frame.
            let mut video_groups: BTreeMap<(String, String, String), Vec<&RunningSegment>> =
                BTreeMap::new();

            for segment in self.running.values() {
                video_groups
                    .entry((
                        segment.filename.clone(),
                        segment.tab_id.clone(),
                        segment.frame_id.clone(),
                    ))
                    .or_default()
                    .push(segment);
            }

            for ((title, tab_id, frame_id), segments) in video_groups {
                let segment_count = segments.len();
                let mut segment_rows = div().flex().flex_col().gap_2();

                for segment in segments {
                    let percent = segment.progress.clamp(0.0, 100.0);
                    let bar_width = 4.2 * percent;
                    let duration = if segment.start.is_empty() && segment.end.is_empty() {
                        "Duration unavailable".to_string()
                    } else {
                        format!("{} – {}", segment.start, segment.end)
                    };
                    let speed = if segment.speed.is_empty() {
                        "Waiting for speed data"
                    } else {
                        &segment.speed
                    };

                    segment_rows = segment_rows.child(
                        div()
                            .w_full()
                            .p_3()
                            .rounded_md()
                            .bg(background)
                            .border_1()
                            .border_color(border)
                            .flex()
                            .flex_col()
                            .gap_2()
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .justify_between()
                                    .items_center()
                                    .child(
                                        div()
                                            .text_sm()
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(foreground)
                                            .child(format!("Segment {}", segment.segment_id)),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(muted_foreground)
                                            .child(duration),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap_3()
                                    .child(
                                        div()
                                            .flex_1()
                                            .h(px(8.0))
                                            .rounded_full()
                                            .bg(progress_track)
                                            .child(
                                                div()
                                                    .h(px(8.0))
                                                    .w(px(bar_width))
                                                    .rounded_full()
                                                    .bg(primary),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .w(px(52.0))
                                            .text_sm()
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(foreground)
                                            .child(format!("{percent:.0}%")),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .justify_between()
                                    .items_center()
                                    .child(
                                        div().text_xs().text_color(muted_foreground).child("SPEED"),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(foreground)
                                            .child(speed.to_string()),
                                    ),
                            ),
                    );
                }

                rows = rows.child(
                    div()
                        .w_full()
                        .p_4()
                        .rounded_lg()
                        .bg(surface)
                        .border_1()
                        .border_color(border)
                        .flex()
                        .flex_col()
                        .gap_3()
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .justify_between()
                                .items_center()
                                .child(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .gap_1()
                                        .child(
                                            div()
                                                .text_base()
                                                .font_weight(FontWeight::BOLD)
                                                .text_color(foreground)
                                                .child(title),
                                        )
                                        .child(div().text_xs().text_color(muted_foreground).child(
                                            format!("TAB {}   /   FRAME {}", tab_id, frame_id),
                                        )),
                                )
                                .child(
                                    div()
                                        .px_3()
                                        .py_1()
                                        .rounded_full()
                                        .bg(primary)
                                        .text_xs()
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(primary_foreground)
                                        .child(format!("{} SEGMENTS", segment_count)),
                                ),
                        )
                        .child(segment_rows),
                );
            }
        }

        let running_section = div()
            .px_8()
            .py_4()
            .flex()
            .flex_col()
            .gap_4()
            .flex_1()
            .min_h_0()
            .child(
                div()
                    .flex()
                    .flex_row()
                    .justify_between()
                    .items_center()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(
                                div()
                                    .text_xl()
                                    .font_weight(FontWeight::BOLD)
                                    .child("Running videos"),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(muted_foreground)
                                    .child("Live progress from your connected browser"),
                            ),
                    )
                    .child(
                        div()
                            .px_3()
                            .py_1()
                            .rounded_full()
                            .bg(primary)
                            .text_sm()
                            .text_color(primary_foreground)
                            .child(format!("{active_videos} active")),
                    ),
            )
            .child(
                rows.id("running-segments-scroll")
                    .overflow_y_scroll()
                    .flex_1()
                    .min_h_0(),
            );

        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(background)
            .text_color(foreground)
            .child(header)
            .child(stats)
            .child(settings_bar)
            .child(running_section)
    }
}
