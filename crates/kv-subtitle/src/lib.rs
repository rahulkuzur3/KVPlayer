//! Lightweight SRT, WebVTT, and ASS/SSA subtitle parser and cue lookup engine.

use std::path::Path;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum SubtitleError {
    #[error("Unsupported subtitle format: {0}")]
    UnsupportedFormat(String),
    #[error("I/O error reading subtitle: {0}")]
    Io(#[from] std::io::Error),
}

#[derive(Debug, Clone, PartialEq)]
pub struct SubtitleCue {
    pub start_secs: f64,
    pub end_secs: f64,
    pub text: String,
}

#[derive(Debug, Clone, Default)]
pub struct SubtitleTrack {
    pub cues: Vec<SubtitleCue>,
    /// User-configurable sync offset in seconds (positive delays subtitles).
    pub offset_secs: f64,
}

impl SubtitleTrack {
    pub fn load_from_path(path: &Path) -> Result<Self, SubtitleError> {
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_ascii_lowercase())
            .unwrap_or_default();
        let content = std::fs::read_to_string(path)?;
        match ext.as_str() {
            "srt" => Ok(Self::parse_srt(&content)),
            "vtt" => Ok(Self::parse_vtt(&content)),
            "ass" | "ssa" => Ok(Self::parse_ass(&content)),
            other => Err(SubtitleError::UnsupportedFormat(other.to_string())),
        }
    }

    pub fn parse_srt(content: &str) -> Self {
        let mut cues = Vec::new();
        let normalized = content.replace("\r\n", "\n").replace('\r', "\n");
        let content = normalized.strip_prefix('\u{feff}').unwrap_or(&normalized);

        for block in content.split("\n\n") {
            let lines: Vec<&str> = block.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
            if lines.len() < 2 {
                continue;
            }
            let timing_idx = if lines[0].contains("-->") { 0 } else { 1 };
            if let Some((start, end)) = parse_arrow_timing(lines[timing_idx], ',') {
                let text = lines[timing_idx + 1..].join("\n");
                let text = strip_basic_tags(&text);
                if !text.is_empty() && end >= start {
                    cues.push(SubtitleCue {
                        start_secs: start,
                        end_secs: end,
                        text,
                    });
                }
            }
        }
        cues.sort_by(|a, b| a.start_secs.total_cmp(&b.start_secs));
        Self {
            cues,
            offset_secs: 0.0,
        }
    }

    pub fn parse_vtt(content: &str) -> Self {
        let mut cues = Vec::new();
        let normalized = content.replace("\r\n", "\n").replace('\r', "\n");
        let content = normalized.strip_prefix('\u{feff}').unwrap_or(&normalized);

        for block in content.split("\n\n") {
            let lines: Vec<&str> = block.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
            if lines.is_empty()
                || lines[0].starts_with("WEBVTT")
                || lines[0].starts_with("NOTE")
                || lines[0].starts_with("STYLE")
            {
                continue;
            }
            let timing_idx = if lines[0].contains("-->") {
                0
            } else if lines.len() > 1 && lines[1].contains("-->") {
                1
            } else {
                continue;
            };
            if let Some((start, end)) = parse_arrow_timing(lines[timing_idx], '.') {
                let text = lines[timing_idx + 1..].join("\n");
                let text = strip_basic_tags(&text);
                if !text.is_empty() && end >= start {
                    cues.push(SubtitleCue {
                        start_secs: start,
                        end_secs: end,
                        text,
                    });
                }
            }
        }
        cues.sort_by(|a, b| a.start_secs.total_cmp(&b.start_secs));
        Self {
            cues,
            offset_secs: 0.0,
        }
    }

    pub fn parse_ass(content: &str) -> Self {
        let mut cues = Vec::new();
        let mut in_events = false;
        let mut text_field_idx = 9usize;
        let mut start_idx = 1usize;
        let mut end_idx = 2usize;

        for raw_line in content.lines() {
            let line = raw_line.trim().strip_prefix('\u{feff}').unwrap_or(raw_line.trim());
            if line.starts_with('[') && line.ends_with(']') {
                in_events = line.eq_ignore_ascii_case("[Events]");
                continue;
            }
            if !in_events {
                continue;
            }
            if let Some(rest) = line.strip_prefix("Format:") {
                let cols: Vec<&str> = rest.split(',').map(str::trim).collect();
                if let Some(i) = cols.iter().position(|c| c.eq_ignore_ascii_case("Start")) {
                    start_idx = i;
                }
                if let Some(i) = cols.iter().position(|c| c.eq_ignore_ascii_case("End")) {
                    end_idx = i;
                }
                if let Some(i) = cols.iter().position(|c| c.eq_ignore_ascii_case("Text")) {
                    text_field_idx = i;
                }
            } else if let Some(rest) = line.strip_prefix("Dialogue:") {
                let fields: Vec<&str> = rest.splitn(text_field_idx + 1, ',').collect();
                if fields.len() <= text_field_idx {
                    continue;
                }
                let start = parse_timestamp(fields[start_idx].trim(), '.');
                let end = parse_timestamp(fields[end_idx].trim(), '.');
                if let (Some(s), Some(e)) = (start, end) {
                    let cleaned = strip_ass_overrides(fields[text_field_idx])
                        .replace("\\N", "\n")
                        .replace("\\n", "\n")
                        .replace("\\h", " ");
                    let text = cleaned.trim().to_string();
                    if !text.is_empty() && e >= s {
                        cues.push(SubtitleCue {
                            start_secs: s,
                            end_secs: e,
                            text,
                        });
                    }
                }
            }
        }
        cues.sort_by(|a, b| a.start_secs.total_cmp(&b.start_secs));
        Self {
            cues,
            offset_secs: 0.0,
        }
    }

    /// Returns the active subtitle text at `position_secs`, applying `offset_secs`.
    pub fn active_text(&self, position_secs: f64) -> Option<&str> {
        let t = position_secs - self.offset_secs;
        self.cues
            .iter()
            .find(|cue| t >= cue.start_secs && t <= cue.end_secs)
            .map(|cue| cue.text.as_str())
    }
}

fn parse_arrow_timing(line: &str, decimal_sep: char) -> Option<(f64, f64)> {
    let (left, right) = line.split_once("-->")?;
    let start = parse_timestamp(left.trim(), decimal_sep)?;
    let right_token = right.split_whitespace().next()?;
    let end = parse_timestamp(right_token.trim(), decimal_sep)?;
    Some((start, end))
}

fn parse_timestamp(ts: &str, decimal_sep: char) -> Option<f64> {
    let (hms, frac) = match ts.split_once(decimal_sep) {
        Some((a, b)) => (a, b),
        None => match ts.split_once('.').or_else(|| ts.split_once(',')) {
            Some((a, b)) => (a, b),
            None => (ts, "0"),
        },
    };
    let parts: Vec<f64> = hms.split(':').map(|p| p.trim().parse::<f64>().ok()).collect::<Option<_>>()?;
    let base_secs = match parts.as_slice() {
        [h, m, s] => h * 3600.0 + m * 60.0 + s,
        [m, s] => m * 60.0 + s,
        _ => return None,
    };
    let frac_val = frac.parse::<f64>().ok()?;
    let divisor = 10_f64.powi(frac.len().min(6) as i32);
    Some(base_secs + frac_val / divisor)
}

fn strip_basic_tags(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut in_tag = false;
    for ch in input.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => out.push(ch),
            _ => {}
        }
    }
    out.trim().to_string()
}

fn strip_ass_overrides(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut in_brace = false;
    for ch in input.chars() {
        match ch {
            '{' => in_brace = true,
            '}' => in_brace = false,
            _ if !in_brace => out.push(ch),
            _ => {}
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_srt_and_respects_offset() {
        let srt = "1\n00:00:01,500 --> 00:00:04,000\n<i>Hello</i> world\n\n2\n00:00:05,000 --> 00:00:07,000\nSecond line\n";
        let mut track = SubtitleTrack::parse_srt(srt);
        assert_eq!(track.cues.len(), 2);
        assert_eq!(track.active_text(2.0), Some("Hello world"));
        track.offset_secs = 1.0;
        assert_eq!(track.active_text(2.0), None);
        assert_eq!(track.active_text(3.0), Some("Hello world"));
    }

    #[test]
    fn parses_vtt() {
        let vtt = "WEBVTT\n\nNOTE comment\n\n00:01.000 --> 00:03.500 align:start\nLine one\nLine two\n";
        let track = SubtitleTrack::parse_vtt(vtt);
        assert_eq!(track.cues.len(), 1);
        assert_eq!(track.active_text(2.0), Some("Line one\nLine two"));
    }

    #[test]
    fn parses_ass() {
        let ass = "[Events]\nFormat: Layer, Start, End, Style, Name, MarginL, MarginR, MarginV, Effect, Text\nDialogue: 0,0:00:02.00,0:00:05.50,Default,,0,0,0,,{\\b1}Bold\\NLine\n";
        let track = SubtitleTrack::parse_ass(ass);
        assert_eq!(track.cues.len(), 1);
        assert_eq!(track.active_text(3.0), Some("Bold\nLine"));
    }
}
