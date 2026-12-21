//! The timezones offered for world clocks.

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::{env, fs};

/// Every timezone with a city, plus UTC, sorted by identifier. Empty if the
/// system's timezone data isn't found.
pub(crate) fn load_timezones() -> Vec<String> {
    let dirs = env::var_os("TZDIR").map(PathBuf::from).into_iter().chain([
        "/usr/share/zoneinfo".into(),
        // NixOS
        "/etc/zoneinfo".into(),
    ]);
    // Not the newer zone1970.tab, which leaves out cities such as Stockholm
    // whose clocks have matched another city's since 1970.
    dirs.into_iter()
        .find_map(|dir| fs::read_to_string(dir.join("zone.tab")).ok())
        .map(|table| parse_zone_tab(&table))
        .unwrap_or_default()
}

/// Lines are `country code, coordinates, identifier, comments`, tab separated.
fn parse_zone_tab(table: &str) -> Vec<String> {
    let mut zones: BTreeSet<String> = table
        .lines()
        .filter(|line| !line.starts_with('#'))
        .filter_map(|line| line.split('\t').nth(2))
        .map(|zone| zone.trim().to_string())
        .collect();
    zones.insert("UTC".to_string());
    zones.into_iter().collect()
}

/// Whether `zone` matches what was typed into the search field.
pub(crate) fn matches_search(zone: &str, search: &str) -> bool {
    let normalize = |s: &str| s.to_lowercase().replace('_', " ");
    normalize(zone).contains(normalize(search).trim())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_the_table() {
        let table = "# comment\nJP\t+353916+1394441\tAsia/Tokyo\nUS\t+404251-0740023\tAmerica/New_York\tEastern (most areas)\n";
        assert_eq!(
            parse_zone_tab(table),
            ["America/New_York", "Asia/Tokyo", "UTC"]
        );
    }

    #[test]
    fn search_ignores_case_and_underscores() {
        assert!(matches_search("America/New_York", "new y"));
        assert!(matches_search("America/New_York", "New_York "));
        assert!(matches_search("America/New_York", "america"));
        assert!(matches_search("America/New_York", ""));
        assert!(!matches_search("America/New_York", "london"));
    }
}
