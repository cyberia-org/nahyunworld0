//! Pure-Rust catalog, watchlist, and IRL prompt logic for the @nahyunworld0 landing page.

pub const CHANNEL_NAME: &str = "Nahyunworld 나현월드";
pub const HANDLE: &str = "@nahyunworld0";
pub const TAGLINE: &str = "💉Nurse+ streamer — IRL travel adventures, collabs & lifestyle streams";
pub const CHANNEL_ID: &str = "UCLfzasLeE7hmWKhyvJ9PYHQ";
pub const CHANNEL_URL: &str = "https://youtube.com/@nahyunworld0";
pub const TWITCH_URL: &str = "https://www.twitch.tv/nahyunworld";
pub const INSTAGRAM_URL: &str = "https://www.instagram.com/nahyunworld";
pub const LINKTREE_URL: &str = "https://linktr.ee/nahyunworld";

pub const CATEGORIES: &[&str] = &[
    "All",
    "Travel & IRL",
    "Creator Collabs",
    "Stream Highlights",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VideoEntry {
    pub id: u32,
    pub video_id: &'static str,
    pub title: &'static str,
    pub category: &'static str,
    pub published: &'static str,
    pub duration_mins: u32,
    pub summary: &'static str,
}

pub const VIDEOS: &[VideoEntry] = &[
    VideoEntry {
        id: 1,
        video_id: "dlGpQtGMi3c",
        title: "USA LA /MEETING FRIENDS!",
        category: "Travel & IRL",
        published: "2026-12-24",
        duration_mins: 0,
        summary: "Los Angeles IRL travel stream meeting friends and exploring the city.",
    },
    VideoEntry {
        id: 2,
        video_id: "hqW1VR1y_SE",
        title: "Give him a kiss?! #twitch #irl #stream #egypt",
        category: "Travel & IRL",
        published: "2026-12-10",
        duration_mins: 1,
        summary: "Fun Egypt travel IRL Short straight from the live stream.",
    },
    VideoEntry {
        id: 3,
        video_id: "QnoMGhUgERc",
        title: "o7 to my phone #twitch #stream #irl",
        category: "Travel & IRL",
        published: "2026-12-20",
        duration_mins: 1,
        summary: "Chaotic IRL stream moment when the phone takes a tumble.",
    },
    VideoEntry {
        id: 4,
        video_id: "YG4rvc0DIfA",
        title: "The reason why she likes costco run 🏃🏻‍♀️@cooksux #irl #twitch #stream",
        category: "Creator Collabs",
        published: "2026-12-18",
        duration_mins: 1,
        summary: "Costco IRL adventure and banter with @cooksux.",
    },
    VideoEntry {
        id: 5,
        video_id: "n9zdSuJ2JC0",
        title: "What happened? @cooksux #twitch #irl #stream",
        category: "Creator Collabs",
        published: "2026-12-19",
        duration_mins: 1,
        summary: "Unexpected IRL stream chaos alongside @cooksux.",
    },
    VideoEntry {
        id: 6,
        video_id: "GNYH5Iq6xu8",
        title: "U save my life @samxsatam #twitch #irl #stream",
        category: "Creator Collabs",
        published: "2026-12-17",
        duration_mins: 1,
        summary: "Clutch IRL save moment featuring @samxsatam.",
    },
    VideoEntry {
        id: 7,
        video_id: "_zccF28qK9k",
        title: "Streamer reacition during sleep #twitch #stream #irl",
        category: "Stream Highlights",
        published: "2026-12-22",
        duration_mins: 1,
        summary: "Hilarious sleep-stream reaction clip from Twitch.",
    },
    VideoEntry {
        id: 8,
        video_id: "SrLYSESlbqs",
        title: "She just wants a good photo💀 #twitch #irl #stream",
        category: "Stream Highlights",
        published: "2026-12-14",
        duration_mins: 1,
        summary: "Dedicated IRL photo-op moment caught on stream.",
    },
];

pub const PROMPTS: &[&str] = &[
    "Nurse Wellness Check: drink a glass of water and stretch your shoulders right now 💉",
    "IRL Passport Stamp: explore a new coffee spot or local street walk today ✈️",
    "Costco Run Challenge: grab snacks before queuing up tonight's IRL stream 🏃🏻‍♀️",
    "Co-op IRL Vibes: link up with friends and capture a fun memory on camera 🤝",
    "Seoul-to-LA Jetlag Cure: step outside for 10 minutes of sunlight and fresh air ☀️",
    "Twitch Orbit Check: drop by twitch.tv/nahyunworld and say annyeong to chat 📺",
    "Photo-Op Quest: take one aesthetic travel or lifestyle shot for Instagram 📸",
    "Sleep Stream Guard: set a bedtime alarm so you don't fall asleep on stream 😴",
];

/// Filters videos by category ("All" or empty returns all) and case-insensitive substring query.
pub fn filter_videos(category: &str, query: &str) -> Vec<&'static VideoEntry> {
    let q = query.trim().to_ascii_lowercase();
    VIDEOS
        .iter()
        .filter(|v| {
            let cat_ok = category.is_empty()
                || category.eq_ignore_ascii_case("all")
                || v.category.eq_ignore_ascii_case(category);
            if !cat_ok {
                return false;
            }
            if q.is_empty() {
                return true;
            }
            v.title.to_ascii_lowercase().contains(&q)
                || v.category.to_ascii_lowercase().contains(&q)
                || v.summary.to_ascii_lowercase().contains(&q)
        })
        .collect()
}

fn esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

/// Returns a JSON array of matching videos.
pub fn videos_json(category: &str, query: &str) -> String {
    let rows: Vec<String> = filter_videos(category, query)
        .iter()
        .map(|v| {
            format!(
                "{{\"id\":{},\"video_id\":\"{}\",\"title\":\"{}\",\"category\":\"{}\",\"published\":\"{}\",\"duration_mins\":{},\"summary\":\"{}\"}}",
                v.id,
                esc(v.video_id),
                esc(v.title),
                esc(v.category),
                esc(v.published),
                v.duration_mins,
                esc(v.summary)
            )
        })
        .collect();
    format!("[{}]", rows.join(","))
}

/// Deduplicates valid video IDs from a comma-separated string and sums their durations.
pub fn watchlist_summary(ids_csv: &str) -> (usize, u32) {
    let mut seen: Vec<u32> = Vec::new();
    let mut total_mins: u32 = 0;

    for part in ids_csv.split(',') {
        if let Ok(id) = part.trim().parse::<u32>() {
            if !seen.contains(&id) {
                if let Some(video) = VIDEOS.iter().find(|v| v.id == id) {
                    seen.push(id);
                    total_mins += video.duration_mins;
                }
            }
        }
    }
    (seen.len(), total_mins)
}

/// Returns `{"count":N,"total_mins":M}` for the given comma-separated watchlist IDs.
pub fn watchlist_summary_json(ids_csv: &str) -> String {
    let (count, total_mins) = watchlist_summary(ids_csv);
    format!("{{\"count\":{count},\"total_mins\":{total_mins}}}")
}

/// Deterministically selects an IRL adventure prompt for the given seed.
pub fn irl_prompt(seed: u32) -> &'static str {
    PROMPTS[(seed as usize) % PROMPTS.len()]
}

/// Returns the category filter list as a JSON array.
pub fn categories_json() -> String {
    let rows: Vec<String> = CATEGORIES
        .iter()
        .map(|c| format!("\"{}\"", esc(c)))
        .collect();
    format!("[{}]", rows.join(","))
}

/// Maps viewport width in CSS pixels to a responsive screen tier.
pub fn viewport_tier(width: u32) -> &'static str {
    match width {
        0..=379 => "xs",
        380..=767 => "mobile",
        768..=1023 => "tablet",
        1024..=1599 => "desktop",
        _ => "ultrawide",
    }
}

/// Returns channel and social metadata as JSON.
pub fn channel_meta_json() -> String {
    format!(
        "{{\"name\":\"{}\",\"handle\":\"{}\",\"tagline\":\"{}\",\"channel_id\":\"{}\",\"youtube\":\"{}\",\"twitch\":\"{}\",\"instagram\":\"{}\",\"linktree\":\"{}\"}}",
        esc(CHANNEL_NAME),
        esc(HANDLE),
        esc(TAGLINE),
        esc(CHANNEL_ID),
        esc(CHANNEL_URL),
        esc(TWITCH_URL),
        esc(INSTAGRAM_URL),
        esc(LINKTREE_URL)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_videos_returned_for_all_or_empty() {
        assert_eq!(filter_videos("All", "").len(), VIDEOS.len());
        assert_eq!(filter_videos("", "").len(), VIDEOS.len());
    }

    #[test]
    fn category_and_search_filter_case_insensitive() {
        assert_eq!(filter_videos("travel & irl", "").len(), 3);
        assert_eq!(filter_videos("CREATOR COLLABS", "").len(), 3);
        assert_eq!(filter_videos("Stream Highlights", "").len(), 2);
        assert_eq!(filter_videos("All", "costco").len(), 1);
        assert_eq!(filter_videos("Travel & IRL", "egypt").len(), 1);
        assert!(filter_videos("Stream Highlights", "costco").is_empty());
    }

    #[test]
    fn video_ids_are_unique() {
        for v in VIDEOS {
            assert_eq!(VIDEOS.iter().filter(|x| x.id == v.id).count(), 1);
            assert_eq!(
                VIDEOS.iter().filter(|x| x.video_id == v.video_id).count(),
                1
            );
        }
    }

    #[test]
    fn watchlist_deduplicates_and_sums_minutes() {
        // ID 2 (1m) + ID 4 (1m), duplicate 2 ignored, invalid 999 & "bad" ignored
        assert_eq!(watchlist_summary("2, 4, 2, 999, bad"), (2, 2));
        assert_eq!(watchlist_summary(""), (0, 0));
        assert_eq!(
            watchlist_summary_json("1,5"),
            "{\"count\":2,\"total_mins\":1}"
        );
    }

    #[test]
    fn videos_json_is_valid_shape_and_escaped() {
        let j = videos_json("Creator Collabs", "costco");
        assert!(j.starts_with('[') && j.ends_with(']'));
        assert!(j.contains("\"video_id\":\"YG4rvc0DIfA\""));
        assert_eq!(videos_json("Unknown", ""), "[]");
    }

    #[test]
    fn irl_prompt_wraps_deterministically() {
        assert_eq!(irl_prompt(0), PROMPTS[0]);
        assert_eq!(irl_prompt(PROMPTS.len() as u32), PROMPTS[0]);
        assert_eq!(irl_prompt(3), PROMPTS[3]);
    }

    #[test]
    fn channel_metadata_urls_are_verified() {
        let meta = channel_meta_json();
        assert!(meta.contains("@nahyunworld0"));
        assert!(meta.contains("UCLfzasLeE7hmWKhyvJ9PYHQ"));
        assert!(CHANNEL_URL.starts_with("https://youtube.com/@nahyunworld0"));
        assert!(TWITCH_URL.contains("twitch.tv/nahyunworld"));
        assert!(INSTAGRAM_URL.contains("instagram.com/nahyunworld"));
        assert!(LINKTREE_URL.contains("linktr.ee/nahyunworld"));
    }

    #[test]
    fn categories_and_viewport_tiers_work() {
        let cats = categories_json();
        assert!(cats.starts_with('[') && cats.contains("Travel & IRL"));
        assert_eq!(viewport_tier(320), "xs");
        assert_eq!(viewport_tier(390), "mobile");
        assert_eq!(viewport_tier(768), "tablet");
        assert_eq!(viewport_tier(1440), "desktop");
        assert_eq!(viewport_tier(2560), "ultrawide");
    }
}
